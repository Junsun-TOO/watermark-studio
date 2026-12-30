#![windows_subsystem = "windows"]
mod project_io;
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};
use tauri::{ipc::Response, AppHandle, Emitter, Manager};
use watermark_studio::{
    editor::Editor,
    encoding::{self, Control, Settings},
    media::{self, Res, Stop, Video},
    queue::{Queue, State, Template},
    repair::{Area, Mode, Region, Repair},
};

#[derive(Default)]
struct Session {
    video: Option<Video>,
    editor: Editor,
    plans: Option<Arc<Vec<Repair>>>,
    revision: u64,
    project_path: Option<PathBuf>,
    saved: Vec<Region>,
    saved_settings: Option<Settings>,
    options_changed: bool,
    relinked: bool,
}
impl Session {
    fn current(&self) -> Res<&Video> {
        self.video.as_ref().ok_or_else(|| "请先打开视频".into())
    }
    fn modified(&self) -> bool {
        self.relinked || self.editor.doc.layers != self.saved
    }
    fn snapshot(&self) -> Value {
        let e = &self.editor;
        json!({"video":self.video.as_ref().map(|v|json!({"path":v.path,"w":v.w,"h":v.h,"duration":v.duration,"fps":v.fps,"audio":v.audio_tracks,"audioRate":v.audio_rate})),
            "project":self.project_path,"modified":self.modified(),"relinked":self.relinked,
            "layers":e.doc.layers,"selected":e.doc.selected,"undo":e.can_undo(),"redo":e.can_redo(),"revision":self.revision})
    }
    fn changed(&mut self) {
        self.revision += 1;
        self.plans = None;
    }
    fn edit(&mut self, a: &Value) -> Res<Value> {
        let v = self.current()?;
        let (w, h, dur) = (v.w, v.h, v.duration);
        let time = a["time"].as_f64().unwrap_or(0.).clamp(0., v.last());
        let tolerance = 0.45 / v.fps;
        let mut doc = self.editor.doc.clone();
        let action = a["kind"].as_str().unwrap_or_default();
        if action == "undo" || action == "redo" {
            if self.editor.history(action == "redo") {
                self.changed();
            }
            return Ok(self.snapshot());
        }
        if let Some(i) = a.get("index") {
            doc.selected = i
                .as_u64()
                .map(|n| n as usize)
                .filter(|&n| n < doc.layers.len());
        }
        let set_method = |r: &mut Region| -> Res<()> {
            if let Some(m) = a.get("mode") {
                r.mode = parse(m)?;
            }
            if let Some(b) = a.get("block") {
                r.block = parse(b)?;
            }
            Ok(())
        };
        match action {
            "select" => (),
            "remove" => doc.remove(),
            "duplicate" => doc.duplicate(w, h),
            "rect" | "transform" => {
                let area: Area = parse(&a["area"])?;
                if area.x > w
                    || area.y > h
                    || area.w > w
                    || area.h > h
                    || !area.valid(w, h)
                    || (area.x | area.y | area.w | area.h) & 1 != 0
                {
                    return Err("请只框选水印，至少留出 20% 的画面作参考".into());
                }
                if action == "rect" {
                    let mut r = Region::rect(area, dur, Mode::Light);
                    set_method(&mut r)?;
                    doc.add(r);
                } else if let Some(i) = doc.selected {
                    doc.layers[i].transform_at(area, time, tolerance, w, h)?;
                }
            }
            "key" | "clearKeys" | "hold" => {
                if let Some(i) = doc.selected {
                    let r = &mut doc.layers[i];
                    match action {
                        "key" => r.toggle_key(time, tolerance)?,
                        "clearKeys" => r.clear_keys(time),
                        _ if !r.keys.is_empty() => r.hold = a["hold"] == true,
                        _ => (),
                    }
                }
            }
            "stroke" => {
                let points: Vec<[usize; 2]> = parse(&a["points"])?;
                if points.len() > 50000 || points.iter().any(|p| p[0] > w || p[1] > h) {
                    return Err("无效笔画".into());
                }
                let count = doc.layers.len();
                doc.stroke_at(
                    &points,
                    parse::<usize>(&a["radius"])?.clamp(1, 240),
                    a["erase"] == true,
                    [w, h],
                    dur,
                    time,
                )?;
                if doc.layers.len() > count {
                    set_method(&mut doc.layers[count])?;
                }
            }
            "update" => {
                if let Some(i) = doc.selected {
                    let r = &mut doc.layers[i];
                    if let Some(b) = a["enabled"].as_bool() {
                        r.enabled = b;
                    }
                    set_method(r)?;
                    let start = a["start"].as_f64().unwrap_or(r.start);
                    let end = a["end"].as_f64().unwrap_or(r.end);
                    if start < 0. || end > dur + 0.00001 || start >= end {
                        return Err("时间范围无效".into());
                    }
                    r.start = start;
                    r.end = end.min(dur);
                }
            }
            _ => return Err("Unknown edit".into()),
        }
        if let Some(r) = doc.current() {
            r.validate(w, h, dur)?;
        }
        if self.editor.commit(doc, false) {
            self.changed();
        }
        Ok(self.snapshot())
    }
}
fn parse<T: serde::de::DeserializeOwned>(v: &Value) -> Res<T> {
    serde_json::from_value(v.clone()).map_err(|e| e.to_string())
}
#[derive(Default)]
struct Playback {
    stop: Stop,
    pending: Option<Vec<u8>>,
    error: Option<String>,
    running: bool,
}
#[derive(Default)]
struct Export {
    control: Control,
    running: bool,
    progress: f32,
    engine: Option<encoding::Engine>,
    dest: Option<PathBuf>,
    error: Option<String>,
    fallback: bool,
}
struct Studio {
    session: Mutex<Session>,
    queue: Mutex<Queue>,
    playback: Arc<Mutex<Playback>>,
    export: Arc<Mutex<Export>>,
    preview: Mutex<Stop>,
    tracking: Mutex<Option<Stop>>,
    track_progress: AtomicU32,
    allow_close: AtomicBool,
}
type PreviewInput = (Video, Option<Arc<Vec<Repair>>>, Stop);
impl Studio {
    fn stop(&self) {
        if let Some(stop) = self.tracking.lock().unwrap().as_ref() {
            stop.store(true, Ordering::Release);
        }
        let mut p = self.playback.lock().unwrap();
        p.stop.store(true, Ordering::Release);
        p.running = false;
        p.pending = None;
        self.preview.lock().unwrap().store(true, Ordering::Release);
    }
    fn new() -> Self {
        let storage = if checking() {
            None
        } else {
            std::env::var_os("LOCALAPPDATA")
                .map(|p| PathBuf::from(p).join("WatermarkStudio/queue.json"))
        };
        Self {
            session: Mutex::default(),
            queue: Mutex::new(Queue::new(storage)),
            playback: Default::default(),
            export: Default::default(),
            preview: Default::default(),
            tracking: Default::default(),
            track_progress: Default::default(),
            allow_close: Default::default(),
        }
    }
    fn track(&self, from: f64) -> Res<Value> {
        let (v, index, r, rev) = {
            let s = self.session.lock().unwrap();
            let index = s.editor.doc.selected.ok_or("请先在画面上框选水印")?;
            (
                s.current()?.clone(),
                index,
                s.editor.doc.layers[index].clone(),
                s.revision,
            )
        };
        let stop = Stop::default();
        {
            let mut active = self.tracking.lock().unwrap();
            if active.is_some() {
                return Err("正在跟踪".into());
            }
            self.track_progress.store(0, Ordering::Release);
            *active = Some(stop.clone());
        }
        let result = watermark_studio::tracking::track(&v, &r, from, &stop, |p| {
            self.track_progress
                .store((p * 100.).round() as u32, Ordering::Release);
        });
        let mut active = self.tracking.lock().unwrap();
        *active = None;
        let mut s = self.session.lock().unwrap();
        if stop.load(Ordering::Acquire) || s.revision != rev || s.editor.doc.selected != Some(index)
        {
            return Err("已取消".into());
        }
        let result = result?;
        let mut next = s.editor.doc.clone();
        let layer = &mut next.layers[index];
        let trimmed = result.apply_to(layer, &v)?;
        if s.editor.commit(next, false) {
            s.changed();
        }
        Ok(
            json!({"doc":s.snapshot(),"until":result.until,"lost":result.lost,"trimmed":trimmed,"previousEnd":r.end,"count":result.keys.len()}),
        )
    }
    fn input(&self, fixed: bool) -> Res<PreviewInput> {
        self.stop();
        let stop = Arc::new(AtomicBool::new(false));
        *self.preview.lock().unwrap() = stop.clone();
        let (v, plans, layers, rev) = {
            let s = self.session.lock().unwrap();
            (
                s.current()?.clone(),
                s.plans.clone(),
                s.editor.doc.layers.clone(),
                s.revision,
            )
        };
        let plans = if fixed && plans.is_none() {
            let data = Arc::new(media::prepare(&v, &layers, &stop)?);
            let mut s = self.session.lock().unwrap();
            if rev != s.revision || stop.load(Ordering::Acquire) {
                return Err("已取消".into());
            }
            s.plans = Some(data.clone());
            Some(data)
        } else if fixed {
            plans
        } else {
            None
        };
        Ok((v, plans, stop))
    }
}
fn pack(t: f64, original: Vec<u8>, fixed: Option<Vec<u8>>) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(8 + original.len() + fixed.as_ref().map_or(0, Vec::len));
    bytes.extend_from_slice(&t.to_le_bytes());
    bytes.extend(original);
    if let Some(f) = fixed {
        bytes.extend(f);
    }
    bytes
}
#[tauri::command]
async fn frame(app: AppHandle, time: f64, fixed: bool, play: bool) -> Res<Response> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Studio>();
        let (v, plans, stop) = state.input(fixed)?;
        let time = time.clamp(0., v.last());
        if play {
            let output = state.playback.clone();
            *output.lock().unwrap() = Playback {
                stop: stop.clone(),
                running: true,
                ..Default::default()
            };
            thread::spawn(move || {
                let result = media::play(
                    &v,
                    time,
                    plans.as_deref().map(Vec::as_slice),
                    &stop,
                    |t, orig, after| {
                        let mut p = output.lock().unwrap();
                        if Arc::ptr_eq(&p.stop, &stop) && p.running && p.pending.is_none() {
                            p.pending = Some(pack(t, orig, after));
                        }
                    },
                );
                let mut p = output.lock().unwrap();
                if Arc::ptr_eq(&p.stop, &stop) {
                    p.error = result.err();
                    p.running = false;
                }
            });
            return Ok(Response::new(Vec::<u8>::new()));
        }
        let mut raw = media::frame(&v, time)?;
        let before = media::rgb(&v, &raw);
        let after = plans.map(|p| {
            media::apply(&v, time, &mut raw, &p);
            media::rgb(&v, &raw)
        });
        Ok(Response::new(pack(time, before, after)))
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn next_frame(state: tauri::State<'_, Studio>) -> Res<Response> {
    let mut p = state.playback.lock().unwrap();
    if let Some(e) = p.error.take() {
        return Err(e);
    }
    let running = p.running;
    Ok(Response::new(p.pending.take().unwrap_or_else(|| {
        if running {
            vec![0u8]
        } else {
            vec![]
        }
    })))
}
fn queue_info(q: &Queue) -> Value {
    let c = &q.data.config;
    let items:Vec<_>=q.data.items.iter().map(|t|json!({"id":t.id,"path":t.path,"status":t.status,"detail":t.detail,"dest":t.dest,"progress":t.progress,"encoder":t.encoder,"speed":q.speed(t),"paused":q.paused_item(t.id)})).collect();
    json!({"items":items,"started":q.started,"paused":q.paused,"warning":q.warning,
    "config":{"settings":c.settings,"folder":c.folder,"pattern":c.pattern,"relative":c.relative,"parallel":c.parallel},
    "template":c.template.as_ref().map(|t|json!({"video":t.video,"w":t.w,"h":t.h,"count":t.layers.iter().filter(|r|r.enabled).count()}))})
}
fn config(q: &mut Queue, a: &Value) -> Res<()> {
    if q.started {
        return Err("队列运行中".into());
    }
    let mut c = q.data.config.clone();
    if let Some(s) = a.get("settings") {
        c.settings = parse(s)?;
        c.settings.validate()?;
    }
    if let Some(v) = a.get("folder") {
        c.folder = parse(v)?;
    }
    if let Some(v) = a.get("pattern") {
        c.pattern = parse(v)?;
    }
    if let Some(v) = a.get("parallel") {
        c.parallel = parse::<usize>(v)?.clamp(1, 3);
    }
    if let Some(v) = a.get("relative") {
        c.relative = parse(v)?;
    }
    if c != q.data.config {
        q.data.config = c;
        q.dirty();
    }
    Ok(())
}
fn batch(st: &Studio, a: &Value) -> Res<Value> {
    let mut q = st.queue.lock().unwrap();
    let id = a["id"].as_u64();
    match a["kind"].as_str().unwrap_or_default() {
        "poll" => (),
        "pause" => q.pause(id, true),
        "resume" => q.pause(id, false),
        "cancel" => q.cancel(id),
        "retry" => q.retry(id),
        _ if q.started => return Err("队列运行中".into()),
        "save" => {
            config(&mut q, a)?;
            if a.get("settings").is_some() {
                let mut s = st.session.lock().unwrap();
                s.options_changed = s
                    .saved_settings
                    .as_ref()
                    .is_some_and(|old| *old != q.data.config.settings);
            }
        }
        "start" => {
            config(&mut q, a)?;
            q.begin()?;
        }
        "add" => {
            if q.add(parse(&a["paths"])?) == 0 {
                return Err("没有可添加的视频".into());
            }
        }
        "template" => {
            let s = st.session.lock().unwrap();
            if let Some(v) = &s.video {
                let empty = q.data.items.is_empty();
                if empty && a["include"] == true {
                    q.add(vec![v.path.clone()]);
                }
                if a["force"] == true
                    || empty
                    || q.data
                        .config
                        .template
                        .as_ref()
                        .is_none_or(|t| t.video == v.path)
                {
                    q.data.config.template = Template::capture(v, &s.editor.doc.layers);
                    q.dirty();
                }
            }
        }
        "clear" => {
            q.data.items.clear();
            q.data.config.template = None;
            q.dirty();
        }
        "completed" => {
            q.data.items.retain(|t| t.status != State::Complete);
            q.dirty();
        }
        "remove" => {
            q.data.items.retain(|t| Some(t.id) != id);
            q.dirty();
        }
        _ => return Err("Unknown queue action".into()),
    }
    Ok(queue_info(&q))
}
fn single(st: &Studio, a: &Value) -> Res<Value> {
    let opt: Settings = parse(&a["settings"])?;
    opt.validate()?;
    let (v, layers, plans) = {
        let s = st.session.lock().unwrap();
        (
            s.current()?.clone(),
            s.editor.doc.layers.clone(),
            s.plans.clone(),
        )
    };
    let ext = opt.format.ext();
    let stem = v.path.file_stem().unwrap_or_default().to_string_lossy();
    let en = a["en"] == true;
    let mut dialog = rfd::FileDialog::new()
        .set_file_name(format!(
            "{stem}_{}.{ext}",
            if en { "clean" } else { "去水印" }
        ))
        .add_filter(opt.format.label(), &[ext]);
    if let Some(d) = v.path.parent() {
        dialog = dialog.set_directory(d);
    }
    let Some(mut dest) = dialog.save_file() else {
        return Ok(Value::Null);
    };
    dest.set_extension(ext);
    if dest.exists() {
        return Err("文件已存在，请换一个文件名，以免覆盖原文件".into());
    }
    let out = st.export.clone();
    let ctl = Control::default();
    {
        let mut e = out.lock().unwrap();
        if e.running {
            return Err("正在导出".into());
        }
        *e = Export {
            running: true,
            control: ctl.clone(),
            ..Default::default()
        };
    }
    thread::spawn(move || {
        let result = std::panic::catch_unwind(|| {
            let plans = match plans {
                Some(x) => x,
                None => Arc::new(media::prepare_control(&v, &layers, &ctl)?),
            };
            media::export_with(&v, &plans, &dest, &opt, &ctl, |f, engine| {
                let mut e = out.lock().unwrap();
                e.progress = f;
                e.engine = Some(engine);
            })
        })
        .unwrap_or_else(|_| Err("处理失败".into()));
        let mut e = out.lock().unwrap();
        e.running = false;
        match result {
            Ok(done) => {
                e.dest = Some(dest);
                e.progress = 1.;
                e.fallback = done.fallback.is_some();
            }
            Err(msg) => {
                e.error = Some(if ctl.stop.load(Ordering::Acquire) {
                    "已取消".into()
                } else {
                    msg
                })
            }
        }
    });
    Ok(json!(true))
}
fn checking() -> bool {
    cfg!(feature = "ui-check") && std::env::var_os("WATERMARK_UI_CHECK").is_some()
}
fn run(st: &Studio, op: &str, a: Value) -> Res<Value> {
    match op {
        "init" => Ok(
            json!({"file":std::env::args_os().nth(1).map(PathBuf::from),"example":project_io::example(),"queue":queue_info(&st.queue.lock().unwrap()),"check":checking()}),
        ),
        "devices" => Ok(Value::Array(
            encoding::devices()
                .0
                .iter()
                .map(|d| json!({"codec":d.codec,"engine":d.engine,"error":d.error}))
                .collect(),
        )),
        "pick" => {
            let file = rfd::FileDialog::new()
                .add_filter(
                    if a["en"] == true {
                        "Video"
                    } else {
                        "视频文件"
                    },
                    &[
                        "mp4", "mov", "mkv", "m4v", "avi", "webm", "ts", "wmv", "flv", "mpg",
                        "mpeg", "mts", "m2ts",
                    ],
                )
                .add_filter("*", &["*"]);
            Ok(if a["folder"] == true {
                json!(rfd::FileDialog::new().pick_folder())
            } else if a["multiple"] == true {
                json!(file.pick_files())
            } else {
                json!(file.pick_file())
            })
        }
        "open" => project_io::open(st, &a),
        "pickProject" => Ok(project_io::pick(a["en"] == true)),
        "saveProject" => project_io::save(st, &a),
        "track" => st.track(parse(&a["time"])?),
        "trackProgress" => {
            if a["cancel"] == true {
                if let Some(stop) = st.tracking.lock().unwrap().as_ref() {
                    stop.store(true, Ordering::Release);
                }
            }
            Ok(json!(st.track_progress.load(Ordering::Acquire)))
        }
        "edit" => {
            st.stop();
            st.session.lock().unwrap().edit(&a)
        }
        "stop" => {
            st.stop();
            Ok(Value::Null)
        }
        "queue" => batch(st, &a),
        "export" => {
            st.stop();
            single(st, &a)
        }
        "progress" => {
            let e = st.export.lock().unwrap();
            if a["cancel"] == true {
                e.control.cancel();
            }
            Ok(
                json!({"running":e.running,"progress":e.progress,"engine":e.engine,"error":e.error,"dest":e.dest,"fallback":e.fallback}),
            )
        }
        "reveal" => {
            let path: PathBuf = parse(&a["path"])?;
            let dir = path
                .parent()
                .and_then(|p| p.canonicalize().ok())
                .filter(|p| p.is_dir())
                .ok_or("输出目录不存在")?;
            std::process::Command::new("explorer.exe")
                .arg(dir)
                .spawn()
                .map_err(|e| e.to_string())?;
            Ok(Value::Null)
        }
        #[cfg(feature = "ui-check")]
        "check" if checking() => {
            std::fs::create_dir_all("checks").map_err(|e| e.to_string())?;
            std::fs::write("checks/tauri-test.json", a.to_string()).map_err(|e| e.to_string())?;
            Ok(Value::Null)
        }
        _ => Err("Unknown request".into()),
    }
}
#[tauri::command]
async fn studio(app: AppHandle, op: String, args: Value) -> Res<Value> {
    if op == "closeConfirmed" {
        let win = app.get_webview_window("main").ok_or("Window unavailable")?;
        app.state::<Studio>()
            .allow_close
            .store(true, Ordering::Release);
        win.close().map_err(|e| e.to_string())?;
        return Ok(Value::Null);
    }
    #[cfg(feature = "ui-check")]
    if checking() {
        if op == "tryClose" {
            app.get_webview_window("main")
                .ok_or("Window unavailable")?
                .close()
                .map_err(|e| e.to_string())?;
            return Ok(Value::Null);
        }
        if op == "capture" {
            use webview2_com::{
                CapturePreviewCompletedHandler,
                Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
            };
            use windows::{core::HSTRING, Win32::UI::Shell::SHCreateStreamOnFileEx};
            let label = args["label"]
                .as_str()
                .filter(|s| s.chars().all(|c| c.is_ascii_alphanumeric()))
                .ok_or("invalid label")?;
            let path = std::env::current_dir()
                .unwrap()
                .join(format!("checks/tauri-{label}.png"));
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let win = app.get_webview_window("main").unwrap();
            if label == "compact" {
                let _ = win.set_size(tauri::LogicalSize::new(980., 650.));
            }
            win.with_webview(move |webview| {
                // SAFETY: WebView2 runs on its owning UI thread. The capture target is a local test artifact.
                unsafe {
                    let stream = SHCreateStreamOnFileEx(
                        &HSTRING::from(path.as_os_str()),
                        0x1011,
                        0,
                        true,
                        None,
                    )
                    .unwrap();
                    let done = CapturePreviewCompletedHandler::create(Box::new(|result| result));
                    webview
                        .controller()
                        .CoreWebView2()
                        .unwrap()
                        .CapturePreview(
                            COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                            &stream,
                            &done,
                        )
                        .unwrap();
                }
            })
            .map_err(|e| e.to_string())?;
            return Ok(Value::Null);
        }
        if op == "finish" {
            app.exit(0);
            return Ok(Value::Null);
        }
    }
    tauri::async_runtime::spawn_blocking(move || run(&app.state::<Studio>(), &op, args))
        .await
        .map_err(|e| e.to_string())?
}
fn main() {
    let state = Studio::new();
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![studio, frame, next_frame])
        .on_page_load(|webview, payload| {
            #[cfg(feature = "ui-check")]
            if checking() && matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                let _ = webview.eval(include_str!("../tests/webview.js"));
            }
            let _ = (webview, payload);
        })
        .setup(|app| {
            thread::spawn(encoding::devices);
            let handle = app.handle().clone();
            thread::spawn(move || loop {
                thread::sleep(Duration::from_millis(80));
                let st = handle.state::<Studio>();
                let mut q = st.queue.lock().unwrap();
                if q.started || q.pending_save() {
                    q.tick();
                }
                if q.closing && q.active() == 0 && !st.export.lock().unwrap().running {
                    q.save();
                    drop(q);
                    handle.exit(0);
                    break;
                }
            });
            Ok(())
        })
        .on_window_event(|win, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let st = win.state::<Studio>();
                let dirty = {
                    let s = st.session.lock().unwrap();
                    s.modified() || s.options_changed
                };
                if dirty && !st.allow_close.swap(false, Ordering::AcqRel) {
                    api.prevent_close();
                    let _ = win.emit("confirm-exit", ());
                    return;
                }
                st.stop();
                let mut q = st.queue.lock().unwrap();
                let e = st.export.lock().unwrap();
                if q.started || e.running {
                    api.prevent_close();
                    e.control.cancel();
                    q.shutdown();
                } else {
                    q.save();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Failed to run Watermark Studio");
}
