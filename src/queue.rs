//! A batch shares one source-coordinate template. Each worker recalibrates it against its own frames.
use crate::{
    encoding::{Control, Engine, Outcome, Settings},
    media::{self, Res, Video},
    repair::{Area, Region},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::Ordering,
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant},
};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Template {
    pub video: PathBuf,
    pub w: usize,
    pub h: usize,
    pub duration: f64,
    pub layers: Vec<Region>,
}
impl Template {
    pub fn capture(v: &Video, layers: &[Region]) -> Option<Self> {
        if !layers.iter().any(|r| r.enabled) {
            return None;
        }
        Some(Self {
            video: v.path.clone(),
            w: v.w,
            h: v.h,
            duration: v.duration,
            layers: layers.to_vec(),
        })
    }
    pub fn adapt(&self, v: &Video, relative: bool) -> Res<Vec<Region>> {
        if self.w < 8
            || self.h < 8
            || !self.duration.is_finite()
            || self.duration <= 0.
            || self.w > 100000
            || self.h > 100000
        {
            return Err("选区模板无效，请重新设置".into());
        }
        let bounds = |start: usize, len: usize, src: usize, dst: usize| {
            let scale = |n: usize| ((n * dst + src) / (2 * src)) * 2;
            let a = scale(start).min(dst - 6);
            let b = scale(start + len).clamp(a + 6, dst);
            (a, b - a)
        };
        let mut layers = vec![];
        for r in self.layers.iter().filter(|r| r.enabled) {
            let a = r.area;
            r.validate(self.w, self.h, self.duration)?;
            let (x, w) = bounds(a.x, a.w, self.w, v.w);
            let (y, h) = bounds(a.y, a.h, self.h, v.h);
            let target = Area { x, y, w, h };
            if !target.valid(v.w, v.h) {
                return Err("缩放后选区过大，请缩小选区".into());
            }
            let mut t = r.clone();
            t.transform(target);
            if t.area != target {
                return Err("画笔过细，缩放后没有可处理的像素".into());
            }
            let time = |sec: f64| {
                if relative {
                    (sec / self.duration * v.duration).clamp(0., v.duration)
                } else {
                    sec.clamp(0., v.duration)
                }
            };
            t.start = time(r.start);
            t.end = if r.end >= self.duration - 0.00001 {
                v.duration
            } else {
                time(r.end)
            };
            if t.start < t.end {
                // Keep positions in bounds after scaling the shared brush/rectangle.
                // In absolute mode sample the cutoff before dropping later keys.
                let scale = |n: usize, src: usize, dst: usize, len: usize| {
                    (((n * dst + src) / (2 * src)) * 2).min(dst - len)
                };
                t.keys.clear();
                for k in &r.keys {
                    if !relative && k.time > v.last() {
                        let end = r.area_at(v.last());
                        t.set_key(
                            crate::motion::Keyframe {
                                time: v.last(),
                                x: scale(end.x, self.w, v.w, w),
                                y: scale(end.y, self.h, v.h, h),
                            },
                            1e-8,
                        )?;
                        break;
                    }
                    t.set_key(
                        crate::motion::Keyframe {
                            time: ((time(k.time) * v.fps).round() / v.fps).min(v.last()),
                            x: scale(k.x, self.w, v.w, w),
                            y: scale(k.y, self.h, v.h, h),
                        },
                        1e-8,
                    )?;
                }
                t.validate(v.w, v.h, v.duration)?;
                layers.push(t);
            }
        }
        if layers.is_empty() {
            return Err("选区时段不在视频内，请改用按比例适配".into());
        }
        Ok(layers)
    }
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    pub settings: Settings,
    pub template: Option<Template>,
    pub folder: Option<PathBuf>,
    pub pattern: String,
    pub relative: bool,
    pub parallel: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            template: None,
            folder: None,
            pattern: "{name}_去水印".into(),
            relative: true,
            parallel: 1,
        }
    }
}
impl Config {
    pub fn name(&self, input: &Path, index: usize) -> Res<String> {
        let stem = input.file_stem().ok_or("无文件名")?.to_string_lossy();
        let pattern = self.pattern.trim();
        let check = pattern.replace("{name}", "").replace("{n}", "");
        if pattern.is_empty()
            || check.contains(['{', '}', '/', '\\', ':', '*', '?', '"', '<', '>', '|'])
            || check.chars().any(char::is_control)
        {
            return Err("名称只支持普通文字、{name} 和 {n}，不能包含路径".into());
        }
        let name = pattern
            .replace("{n}", &format!("{:03}", index + 1))
            .replace("{name}", &stem);
        let name = name.trim_end_matches(['.', ' ']);
        let first = name.split('.').next().unwrap_or("").to_ascii_uppercase();
        if name.is_empty()
            || matches!(first.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (first.len() == 4
                && (first.starts_with("COM") || first.starts_with("LPT"))
                && first.ends_with(|c: char| c.is_ascii_digit()))
        {
            return Err("输出名称无效，请修改命名规则".into());
        }
        Ok(format!("{name}.{}", self.settings.format.ext()))
    }
    pub fn target(&self, input: &Path, index: usize, reserved: &HashSet<String>) -> Res<PathBuf> {
        let dir = self
            .folder
            .as_deref()
            .or_else(|| input.parent())
            .ok_or("找不到输出目录")?;
        if !dir.is_dir() {
            return Err(format!("输出目录不存在：{}", dir.display()));
        }
        let name = self.name(input, index)?;
        let stem = name.rsplit_once('.').unwrap().0;
        for n in 0..100000 {
            let p = if n == 0 {
                dir.join(&name)
            } else {
                dir.join(format!("{stem} ({n}).{}", self.settings.format.ext()))
            };
            if !p.try_exists().map_err(|e| e.to_string())? && !reserved.contains(&key(&p)) {
                return Ok(p);
            }
        }
        Err("无法生成唯一输出文件名".into())
    }
}
fn key(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\").to_lowercase()
}
pub fn files(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut list = vec![];
    for p in paths {
        if p.is_dir() {
            let mut group: Vec<_> = fs::read_dir(p)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.is_file()
                        && p.extension().is_some_and(|x| {
                            matches!(
                                x.to_string_lossy().to_lowercase().as_str(),
                                "mp4"
                                    | "m4v"
                                    | "mov"
                                    | "mkv"
                                    | "webm"
                                    | "avi"
                                    | "flv"
                                    | "ts"
                                    | "wmv"
                                    | "mpg"
                                    | "mpeg"
                                    | "mts"
                                    | "m2ts"
                            )
                        })
                })
                .collect();
            group.sort();
            list.extend(group);
        } else {
            list.push(p);
        }
    }
    list
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum State {
    Waiting,
    Running,
    Complete,
    Failed,
    Cancelled,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Item {
    pub id: u64,
    pub path: PathBuf,
    pub dest: Option<PathBuf>,
    pub status: State,
    pub detail: String,
    pub encoder: Option<Engine>,
    #[serde(skip)]
    pub progress: f32,
    #[serde(skip)]
    pub duration: f64,
}
impl Item {
    fn new(id: u64, path: PathBuf) -> Self {
        Self {
            id,
            path,
            dest: None,
            status: State::Waiting,
            detail: String::new(),
            encoder: None,
            progress: 0.,
            duration: 0.,
        }
    }
}
#[derive(Serialize, Deserialize, Default)]
pub struct Data {
    pub config: Config,
    pub items: Vec<Item>,
}
impl Data {
    pub fn restore(bytes: &[u8]) -> Res<Self> {
        let mut d: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        d.config.settings.validate()?;
        d.config.parallel = d.config.parallel.clamp(1, 3);
        let mut seen = HashSet::new();
        for t in &mut d.items {
            if t.id >= u64::MAX - 1_000_000 || !seen.insert(t.id) {
                return Err("队列编号重复".into());
            }
            if t.status == State::Running {
                *t = Item::new(t.id, t.path.clone());
                t.detail = "等待重新开始".into();
            }
            if t.status == State::Complete {
                t.progress = 1.;
            }
        }
        Ok(d)
    }
}
struct Worker {
    id: u64,
    control: Control,
    started: Instant,
    paused_at: Option<Instant>,
    paused_total: Duration,
}
impl Worker {
    fn pause(&mut self, pause: bool) {
        self.control.pause.store(pause, Ordering::Release);
        if pause {
            self.paused_at.get_or_insert_with(Instant::now);
        } else if let Some(t) = self.paused_at.take() {
            self.paused_total += t.elapsed();
        }
    }
    fn elapsed(&self) -> f64 {
        self.paused_at
            .unwrap_or_else(Instant::now)
            .saturating_duration_since(self.started)
            .saturating_sub(self.paused_total)
            .as_secs_f64()
    }
}
enum Update {
    Info(u64, f64, String),
    Progress(u64, f32, Engine),
    Done(u64, Res<Outcome>),
}
pub struct Queue {
    pub data: Data,
    pub started: bool,
    pub paused: bool,
    pub closing: bool,
    pub warning: Option<String>,
    workers: Vec<Worker>,
    tx: Sender<Update>,
    rx: Receiver<Update>,
    storage: Option<PathBuf>,
    _lock: Option<fs::File>,
    dirty: bool,
    last_save: Instant,
    next: u64,
}
impl Queue {
    pub fn new(storage: Option<PathBuf>) -> Self {
        let (tx, rx) = mpsc::channel();
        let mut q = Self {
            data: Data::default(),
            started: false,
            paused: false,
            closing: false,
            warning: None,
            workers: vec![],
            tx,
            rx,
            storage: None,
            _lock: None,
            dirty: false,
            last_save: Instant::now(),
            next: 1,
        };
        if let Some(file) = storage {
            let result = (|| -> Res<()> {
                let folder = file.parent().ok_or("缓存目录无效")?;
                fs::create_dir_all(folder).map_err(|e| e.to_string())?;
                let lock = fs::OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(false)
                    .open(file.with_extension("lock"))
                    .map_err(|e| e.to_string())?;
                lock.try_lock()
                    .map_err(|_| "另一窗口正在使用本地队列".to_string())?;
                if file.exists() {
                    q.data = Data::restore(&fs::read(&file).map_err(|e| e.to_string())?)?;
                }
                q.next = q
                    .data
                    .items
                    .iter()
                    .map(|x| x.id)
                    .max()
                    .unwrap_or(0)
                    .saturating_add(1);
                q._lock = Some(lock);
                q.storage = Some(file);
                Ok(())
            })();
            if let Err(e) = result {
                q.warning = Some(format!("本窗口不保存队列。{e}"));
            }
        }
        q
    }
    pub fn pending_save(&self) -> bool {
        self.dirty
    }
    pub fn dirty(&mut self) {
        self.dirty = true;
    }
    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        self.last_save = Instant::now();
        self.dirty = false;
        if let Some(path) = &self.storage {
            let out = path.with_extension("new");
            let result = (|| -> Res<()> {
                let bytes = serde_json::to_vec(&self.data).map_err(|e| e.to_string())?;
                fs::write(&out, bytes).map_err(|e| e.to_string())?;
                fs::rename(&out, path).map_err(|e| e.to_string())?;
                Ok(())
            })();
            if let Err(e) = result {
                self.warning = Some(format!("未能保存队列：{e}"));
            } else {
                self.warning = None;
            }
        }
    }
    pub fn add(&mut self, paths: Vec<PathBuf>) -> usize {
        if self.started {
            return 0;
        }
        let mut known: HashSet<_> = self.data.items.iter().map(|r| key(&r.path)).collect();
        let n = self.data.items.len();
        for path in files(paths) {
            let p = std::path::absolute(&path).unwrap_or(path);
            if known.insert(key(&p)) {
                self.data.items.push(Item::new(self.next, p));
                self.next += 1;
            }
        }
        self.dirty();
        self.data.items.len() - n
    }
    pub fn count(&self, s: State) -> usize {
        self.data.items.iter().filter(|t| t.status == s).count()
    }
    pub fn active(&self) -> usize {
        self.workers.len()
    }
    pub fn begin(&mut self) -> Res<()> {
        if self.started {
            return Err("队列运行中".into());
        }
        if self.data.config.template.is_none() {
            return Err("请先在编辑器绘制水印选区".into());
        }
        self.data.config.settings.validate()?;
        if !self.data.items.iter().any(|i| i.status == State::Waiting) {
            return Err("尚无等待中的任务".into());
        }
        self.data.config.name(Path::new("video.mp4"), 0)?;
        if self
            .data
            .config
            .folder
            .as_ref()
            .is_some_and(|d| !d.is_dir())
        {
            return Err("请选择有效的输出目录".into());
        }
        self.started = true;
        self.paused = false;
        self.closing = false;
        self.dirty();
        self.save();
        self.tick();
        Ok(())
    }
    pub fn paused_item(&self, id: u64) -> bool {
        self.workers
            .iter()
            .any(|w| w.id == id && w.control.paused())
    }
    pub fn pause(&mut self, id: Option<u64>, flag: bool) {
        if id.is_none() {
            self.paused = flag;
        }
        for w in &mut self.workers {
            if id.is_none_or(|i| i == w.id) {
                w.pause(flag);
            }
        }
    }
    pub fn cancel(&mut self, id: Option<u64>) {
        for w in &self.workers {
            if id.is_none_or(|i| i == w.id) {
                w.control.cancel();
            }
        }
        for t in &mut self.data.items {
            if id.is_none_or(|i| i == t.id) && t.status == State::Waiting {
                t.status = State::Cancelled;
            }
        }
        self.dirty();
    }
    pub fn retry(&mut self, id: Option<u64>) {
        for t in &mut self.data.items {
            if (id == Some(t.id) && matches!(t.status, State::Cancelled | State::Failed))
                || (id.is_none() && t.status == State::Failed)
            {
                *t = Item::new(t.id, t.path.clone());
            }
        }
        self.dirty();
    }
    pub fn shutdown(&mut self) {
        self.closing = true;
        self.paused = true;
        for w in &self.workers {
            w.control.cancel();
        }
        self.dirty();
        self.save();
    }
    pub fn speed(&self, t: &Item) -> Option<(f64, f64)> {
        let secs = self.workers.iter().find(|w| w.id == t.id)?.elapsed();
        if secs < 0.15 || t.progress < 0.001 {
            return None;
        }
        Some((
            t.duration * t.progress as f64 / secs,
            secs * (1. / t.progress as f64 - 1.),
        ))
    }

    fn launch(&mut self, index: usize) {
        let reserved = self
            .data
            .items
            .iter()
            .filter(|t| t.status == State::Running)
            .filter_map(|t| t.dest.as_deref().map(key))
            .collect();
        let t = &mut self.data.items[index];
        let cfg = &self.data.config;
        let dest = match cfg.target(&t.path, index, &reserved) {
            Ok(p) => p,
            Err(e) => {
                t.status = State::Failed;
                t.detail = e;
                return;
            }
        };
        let id = t.id;
        let path = t.path.clone();
        t.status = State::Running;
        t.dest = Some(dest.clone());
        t.detail = "正在读取视频".into();
        let ctl = Control::default();
        let worker = Worker {
            id,
            control: ctl.clone(),
            started: Instant::now(),
            paused_at: None,
            paused_total: Duration::ZERO,
        };
        let config = cfg.clone();
        let tx = self.tx.clone();
        let run = thread::Builder::new()
            .name(format!("batch-{id}"))
            .spawn(move || {
                let result = std::panic::catch_unwind(|| -> Res<Outcome> {
                    ctl.checkpoint()?;
                    let v = media::inspect(path)?;
                    let layers = config
                        .template
                        .as_ref()
                        .ok_or("没有选区模板")?
                        .adapt(&v, config.relative)?;
                    let (w, h) = config.settings.dimensions(&v);
                    let _ = tx.send(Update::Info(
                        id,
                        v.duration,
                        format!("{} × {}   →   {w} × {h}", v.w, v.h),
                    ));
                    let plans = media::prepare_control(&v, &layers, &ctl)?;
                    media::export_with(&v, &plans, &dest, &config.settings, &ctl, |p, engine| {
                        let _ = tx.send(Update::Progress(id, p, engine));
                    })
                })
                .unwrap_or_else(|_| Err("处理线程意外结束，请检查视频和选区".into()));
                let _ = tx.send(Update::Done(id, result));
            });
        match run {
            Ok(_) => self.workers.push(worker),
            Err(e) => {
                t.status = State::Failed;
                t.detail = e.to_string();
            }
        }
    }
    pub fn tick(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            let id = match ev {
                Update::Info(i, ..) | Update::Progress(i, ..) | Update::Done(i, _) => i,
            };
            let Some(t) = self.data.items.iter_mut().find(|t| t.id == id) else {
                continue;
            };
            match ev {
                Update::Info(_, duration, info) => {
                    t.duration = duration;
                    t.detail = info;
                }
                Update::Progress(_, p, engine) => {
                    t.progress = p;
                    t.encoder = Some(engine);
                }
                Update::Done(_, result) => {
                    let cancelled = self
                        .workers
                        .iter()
                        .any(|w| w.id == id && w.control.stop.load(Ordering::Acquire));
                    self.workers.retain(|w| w.id != id);
                    match result {
                        Ok(out) => {
                            t.status = State::Complete;
                            t.encoder = Some(out.engine);
                            t.progress = 1.;
                            if out.fallback.is_some() {
                                t.detail.push_str("  ·  已回退到 CPU");
                            }
                        }
                        Err(_) if cancelled => {
                            *t = Item::new(id, t.path.clone());
                            if !self.closing {
                                t.status = State::Cancelled;
                            }
                        }
                        Err(e) => {
                            t.status = State::Failed;
                            t.detail = e;
                        }
                    }
                    self.dirty = true;
                }
            }
        }
        while self.started
            && !self.paused
            && !self.closing
            && self.active() < self.data.config.parallel.clamp(1, 3)
        {
            let Some(index) = self
                .data
                .items
                .iter()
                .position(|t| t.status == State::Waiting)
            else {
                break;
            };
            self.launch(index);
            self.dirty = true;
        }
        if self.started
            && self.workers.is_empty()
            && (self.closing || self.count(State::Waiting) == 0)
        {
            self.started = false;
            self.paused = false;
            self.save();
        }
        if self.dirty && self.last_save.elapsed() >= Duration::from_millis(500) {
            self.save();
        }
    }
}
impl Drop for Queue {
    fn drop(&mut self) {
        for w in &self.workers {
            w.control.cancel();
        }
        self.save();
    }
}
