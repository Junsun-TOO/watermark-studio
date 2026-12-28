#![windows_subsystem = "windows"]
use eframe::egui::*;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
    time::Duration,
};
use watermark_studio::editor::{Document, Editor};
use watermark_studio::{
    media::{self, Res, Stop, Video},
    repair::{Area as Mark, Mode, Region, Repair},
};
mod canvas;
mod workspace;
use canvas::{Gesture, MaskTexture};
const INK: Color32 = Color32::from_rgb(237, 242, 246);
const MUTED: Color32 = Color32::from_rgb(161, 174, 190);
const ACCENT: Color32 = Color32::from_rgb(75, 218, 186);
const AQUA: Color32 = Color32::from_rgb(86, 239, 206);
const PALE: Color32 = Color32::from_rgb(29, 64, 61);
const BG: Color32 = Color32::from_rgb(16, 19, 25);
const PANEL: Color32 = Color32::from_rgb(27, 32, 40);
const TILE: Color32 = Color32::from_rgb(38, 45, 56);
const LINE: Color32 = Color32::from_rgb(55, 64, 78);
const CANVAS: Color32 = Color32::from_rgb(10, 13, 17);
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum View {
    #[default]
    Edit,
    Result,
    Side,
    Wipe,
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Tool {
    #[default]
    Rect,
    Brush,
    Erase,
}
fn style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let dir =
        PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into())).join("Fonts");
    if let Some(bytes) = ["msyh.ttc", "simhei.ttf", "simsun.ttc"]
        .iter()
        .find_map(|n| std::fs::read(dir.join(n)).ok())
    {
        fonts
            .font_data
            .insert("cn".into(), Arc::new(FontData::from_owned(bytes)));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts.families.get_mut(&family).unwrap().push("cn".into());
        }
    }
    ctx.set_fonts(fonts);
    let mut v = Visuals::dark();
    v.panel_fill = PANEL;
    v.override_text_color = Some(INK);
    v.extreme_bg_color = BG;
    v.selection.bg_fill = PALE;
    v.selection.stroke = Stroke::new(1_f32, ACCENT);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, LINE);
    v.widgets.inactive.weak_bg_fill = TILE;
    v.widgets.inactive.bg_fill = LINE;
    v.widgets.inactive.bg_stroke = Stroke::new(1_f32, LINE);
    v.widgets.hovered.bg_stroke = Stroke::new(1_f32, ACCENT);
    v.widgets.hovered.weak_bg_fill = LINE;
    v.widgets.active.weak_bg_fill = PALE;
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.hovered.bg_fill = ACCENT;
    v.window_fill = PANEL;
    v.slider_trailing_fill = true;
    ctx.set_theme(Theme::Dark);
    ctx.set_visuals_of(Theme::Dark, v);
    ctx.style_mut_of(Theme::Dark, |s| {
        s.spacing.item_spacing = vec2(8., 8.);
        s.spacing.button_padding = vec2(10., 6.);
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
    });
}
fn pill(label: &str, selected: bool) -> Button<'_> {
    Button::new(RichText::new(label).color(if selected { ACCENT } else { INK }))
        .fill(if selected { PALE } else { TILE })
        .stroke(Stroke::new(1.0_f32, if selected { ACCENT } else { LINE }))
        .corner_radius(7)
}
fn primary(label: &str) -> Button<'_> {
    Button::new(RichText::new(label).color(BG).strong())
        .fill(ACCENT)
        .stroke(Stroke::NONE)
        .corner_radius(7)
}
fn timestamp(t: f64) -> String {
    let n = (t * 1000.).round() as u64;
    format!("{:02}:{:02}.{:03}", n / 60000, n / 1000 % 60, n % 1000)
}
fn logo(p: &Painter, c: Pos2) {
    p.rect_filled(Rect::from_center_size(c, vec2(34., 34.)), 9, ACCENT);
    for (idx, len) in [7., 13., 18., 12., 6.].iter().enumerate() {
        let x = c.x + 4. * (idx as f32 - 2.);
        p.line_segment(
            [pos2(x, c.y - len / 2. + 1.), pos2(x, c.y + len / 2. + 1.)],
            Stroke::new(2.3_f32, BG),
        );
    }
}
enum Event {
    Opened(Video, Vec<u8>),
    Frame(Vec<u8>, Option<Vec<u8>>, Option<Arc<Vec<Repair>>>),
    Playback(f64, Vec<u8>, Option<Vec<u8>>, Stop),
    Stopped,
    Progress(f32),
    Done(PathBuf),
    Error(String),
}
#[derive(Clone, Copy, PartialEq)]
enum Job {
    Idle,
    Open,
    Seek,
    Play,
    Preview,
    Export,
}
struct App {
    video: Option<Video>,
    time: f64,
    original: Option<TextureHandle>,
    fixed: Option<TextureHandle>,
    plans: Option<Arc<Vec<Repair>>>,
    editor: Editor,
    shown_layer: Option<usize>,
    tool: Tool,
    brush: usize,
    gesture: Option<Gesture>,
    textures: Vec<MaskTexture>,
    view: View,
    split: f32,
    #[cfg(feature = "ui-check")]
    probe: ui_check::Probe,
    quality: u8,
    job: Job,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    stop: Stop,
    progress: f32,
    error: Option<String>,
    saved: Option<PathBuf>,
    first: Option<PathBuf>,
    closing: bool,
}
impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        style(&cc.egui_ctx);
        let (tx, rx) = mpsc::channel();
        Self {
            video: None,
            time: 0.,
            original: None,
            fixed: None,
            plans: None,
            editor: Editor::default(),
            shown_layer: None,
            tool: Tool::Rect,
            brush: 28,
            gesture: None,
            textures: Vec::new(),
            view: View::Edit,
            split: 0.5,
            #[cfg(feature = "ui-check")]
            probe: ui_check::Probe::default(),
            quality: 18,
            job: Job::Idle,
            tx,
            rx,
            stop: Arc::new(AtomicBool::new(false)),
            progress: 0.,
            error: None,
            saved: None,
            first: std::env::args_os().nth(1).map(PathBuf::from),
            closing: false,
        }
    }
    fn invalidate(&mut self) {
        self.view = View::Edit;
        self.gesture = None;
        self.textures.clear();
        self.fixed = None;
        self.plans = None;
        self.error = None;
        self.saved = None;
    }
    fn start(
        &mut self,
        job: Job,
        task: impl FnOnce(Stop, Sender<Event>) -> Res<Event> + Send + 'static,
    ) {
        if self.job != Job::Idle {
            return;
        }
        self.error = None;
        self.job = job;
        self.progress = 0.;
        self.stop = Arc::new(AtomicBool::new(false));
        let stop = self.stop.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| task(stop, tx.clone())))
                    .unwrap_or_else(|_| Err("处理失败，请缩小选区后重试".into()));
            let _ = tx.send(result.unwrap_or_else(Event::Error));
        });
    }
    fn open(&mut self, p: PathBuf) {
        self.start(Job::Open, move |_, _| {
            let v = media::inspect(p)?;
            let pixels = media::rgb(&v, &media::frame(&v, 0.)?);
            Ok(Event::Opened(v, pixels))
        });
    }
    fn dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new()
            .set_title("打开视频")
            .add_filter(
                "视频文件",
                &[
                    "mp4", "mov", "mkv", "avi", "webm", "m4v", "ts", "flv", "wmv", "mpg",
                ],
            )
            .add_filter("所有文件", &["*"])
            .pick_file()
        {
            self.open(p);
        }
    }
    fn play(&mut self) {
        let Some(v) = self.video.clone() else { return };
        let start = if self.time >= v.last() - 0.001 {
            0.
        } else {
            self.time
        };
        let plans = self.plans.clone();
        self.start(Job::Play, move |stop, tx| {
            let pending = Arc::new(AtomicBool::new(false));
            media::play(
                &v,
                start,
                plans.as_deref().map(|p| p.as_slice()),
                &stop,
                |t, orig, fixed| {
                    if !pending.swap(true, Ordering::AcqRel) {
                        let _ = tx.send(Event::Playback(t, orig, fixed, pending.clone()));
                    }
                },
            )?;
            Ok(Event::Stopped)
        });
    }
    fn seek(&mut self, preview: bool) {
        let Some(v) = self.video.clone() else { return };
        let t = self.time;
        let regs = self.editor.doc.layers.clone();
        let cache = self.plans.clone();
        self.start(
            if preview { Job::Preview } else { Job::Seek },
            move |stop, _| {
                let mut pixels = media::frame(&v, t)?;
                let original = media::rgb(&v, &pixels);
                if !preview {
                    return Ok(Event::Frame(original, None, cache));
                }
                let plans = match cache {
                    Some(p) => p,
                    None => Arc::new(media::prepare(&v, &regs, &stop)?),
                };
                media::apply(&v, t, &mut pixels, &plans);
                Ok(Event::Frame(
                    original,
                    Some(media::rgb(&v, &pixels)),
                    Some(plans),
                ))
            },
        );
    }
    fn export(&mut self) {
        let Some(v) = self.video.clone() else { return };
        let stem = v.path.file_stem().unwrap_or_default().to_string_lossy();
        let Some(mut dest) = rfd::FileDialog::new()
            .set_title("导出去水印视频")
            .set_directory(v.path.parent().unwrap())
            .set_file_name(format!("{stem}_去水印.mp4"))
            .add_filter("MP4 视频", &["mp4"])
            .save_file()
        else {
            return;
        };
        dest.set_extension("mp4");
        if dest.exists() {
            self.error = Some("该文件已存在。请换一个文件名，原文件会保留。".into());
            return;
        }
        let cache = self.plans.clone();
        let regs = self.editor.doc.layers.clone();
        let crf = self.quality;
        self.saved = None;
        self.start(Job::Export, move |stop, tx| {
            let plans = match cache {
                Some(p) => p,
                None => Arc::new(media::prepare(&v, &regs, &stop)?),
            };
            media::export(&v, &plans, &dest, crf, &stop, |amount| {
                let _ = tx.send(Event::Progress(amount));
            })?;
            Ok(Event::Done(dest))
        });
    }
    fn events(&mut self, ctx: &Context) {
        let texture = |v: &Video, p: Vec<u8>| {
            ctx.load_texture(
                "video",
                ColorImage::from_rgb([v.w, v.h], &p),
                TextureOptions::LINEAR,
            )
        };
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Event::Progress(n) => {
                    self.progress = n;
                    continue;
                }
                Event::Error(s) => {
                    if self.fixed.is_none() {
                        self.view = View::Edit;
                    }
                    if !self.stop.load(Ordering::Relaxed) {
                        self.error = Some(s);
                    }
                }
                Event::Done(p) => self.saved = Some(p),
                Event::Stopped => {}
                Event::Playback(t, orig, fixed, pending) => {
                    let v = self.video.as_ref().unwrap();
                    self.time = t.min(v.last());
                    self.original = Some(texture(v, orig));
                    self.fixed = fixed.map(|p| texture(v, p));
                    pending.store(false, Ordering::Release);
                    continue;
                }
                Event::Opened(v, f) => {
                    self.time = 0.;
                    self.editor = Editor::default();
                    self.tool = Tool::Rect;
                    self.split = 0.5;
                    self.invalidate();
                    self.original = Some(texture(&v, f));
                    self.video = Some(v);
                }
                Event::Frame(original, fixed, plans) => {
                    let v = self.video.as_ref().unwrap();
                    self.original = Some(texture(v, original));
                    self.fixed = fixed.map(|p| texture(v, p));
                    if self.fixed.is_none() {
                        self.view = View::Edit;
                    }
                    self.plans = plans;
                }
            }
            self.job = Job::Idle;
        }
        if self.job != Job::Idle {
            ctx.request_repaint_after(Duration::from_millis(40));
        }
    }
    fn status(&mut self, ctx: &Context) {
        if matches!(self.job, Job::Play | Job::Seek)
            || (self.job == Job::Idle && self.error.is_none() && self.saved.is_none())
        {
            return;
        }
        TopBottomPanel::bottom("status")
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(22, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| match self.job {
                    Job::Idle => {
                        if let Some(e) = self.error.clone() {
                            if ui.button("关闭").clicked() {
                                self.error = None;
                            }
                            ui.colored_label(Color32::from_rgb(255, 148, 130), e);
                        } else if let Some(dest) = self.saved.clone() {
                            ui.colored_label(ACCENT, "导出完成");
                            if ui.button("打开所在文件夹").clicked() {
                                let _ = std::process::Command::new("explorer.exe")
                                    .arg(dest.parent().unwrap())
                                    .spawn();
                            }
                            if ui.button("关闭").clicked() {
                                self.saved = None;
                            }
                            ui.add(Label::new(dest.to_string_lossy()).truncate());
                        }
                    }
                    Job::Open => {
                        ui.label("正在读取视频…");
                    }
                    Job::Seek | Job::Play => {
                        ui.label("正在定位画面…");
                    }
                    Job::Preview | Job::Export => {
                        if ui.button("取消").clicked() {
                            self.stop.store(true, Ordering::Relaxed);
                        }
                        ui.label(if self.progress > 0. {
                            "正在导出"
                        } else {
                            "正在分析选区…"
                        });
                        if self.job == Job::Export {
                            ui.add(
                                ProgressBar::new(self.progress)
                                    .show_percentage()
                                    .desired_width(ui.available_width() - 10.),
                            );
                        }
                    }
                });
            });
    }
}
#[cfg(feature = "ui-check")]
mod ui_check;
impl eframe::App for App {
    #[cfg(feature = "ui-check")]
    fn raw_input_hook(&mut self, ctx: &Context, raw: &mut RawInput) {
        if std::env::var_os("WATERMARK_UI_CHECK").is_some() {
            ui_check::input(self, ctx, raw);
        }
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.events(ctx);
        if ctx.input(|i| i.viewport().close_requested()) && self.job == Job::Export {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.stop.store(true, Ordering::Relaxed);
            self.closing = true;
        }
        if self.closing && self.job == Job::Idle {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        if self.job == Job::Idle {
            if let Some(p) = self
                .first
                .take()
                .or_else(|| ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone())))
            {
                self.open(p)
            } else if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::O)) {
                self.dialog();
            }
        }
        if !ctx.input(|i| i.pointer.primary_down()) {
            self.editor.finish_drag();
        }
        self.shortcuts(ctx);
        self.header(ctx);
        self.status(ctx);
        self.tools(ctx);
        self.canvas(ctx);
        #[cfg(feature = "ui-check")]
        if std::env::var_os("WATERMARK_UI_CHECK").is_some() {
            ui_check::render(self, ctx);
        }
        if self.job != Job::Idle {
            ctx.request_repaint_after(Duration::from_millis(35));
        }
    }
}
fn main() -> eframe::Result<()> {
    let mut rgba = vec![0; 64 * 64 * 4];
    for y in 0..64i32 {
        for x in 0..64i32 {
            let i = ((y * 64 + x) * 4) as usize;
            if ((x - 32).abs() - 19).max(0).pow(2) + ((y - 32).abs() - 19).max(0).pow(2) < 13 * 13 {
                let bar = (0..5).any(|j| {
                    (x - 16 - 8 * j).abs() <= 2 && (y - 32).abs() < [7, 13, 18, 12, 6][j as usize]
                });
                rgba[i..i + 4].copy_from_slice(if bar {
                    &[222, 255, 249, 255]
                } else {
                    &[0, 118, 111, 255]
                });
            }
        }
    }
    let initial = [1240., 800.];
    #[cfg(feature = "ui-check")]
    let initial = if std::env::var_os("WATERMARK_COMPACT_CHECK").is_some() {
        [1000., 650.]
    } else {
        initial
    };
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size(initial)
            .with_min_inner_size([1000., 650.])
            .with_icon(IconData {
                rgba,
                width: 64,
                height: 64,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "净影 0.2 · 视频去水印",
        opts,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
