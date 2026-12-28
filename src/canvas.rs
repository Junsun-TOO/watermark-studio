use super::*;
use watermark_studio::editor::Point;

pub(super) struct MaskTexture {
    mask: Arc<[u8]>,
    tex: TextureHandle,
}
pub(super) enum Gesture {
    New(Point),
    Move { from: Point, area: Mark },
    Size { handle: [i8; 2], area: Mark },
    Draw { points: Vec<Point>, erase: bool },
}
#[derive(Clone, Copy)]
struct Map {
    dst: Rect,
    w: usize,
    h: usize,
}
impl Map {
    fn pixel(self, pos: Pos2) -> Point {
        let p = self.dst.clamp(pos) - self.dst.min;
        [
            (p.x * self.w as f32 / self.dst.width()).round() as usize,
            (p.y * self.h as f32 / self.dst.height()).round() as usize,
        ]
    }
    fn point(self, p: Point) -> Pos2 {
        self.dst.min
            + vec2(
                self.dst.width() * p[0] as f32 / self.w as f32,
                self.dst.height() * p[1] as f32 / self.h as f32,
            )
    }
    fn bounds(self, a: Mark) -> Rect {
        Rect::from_min_max(self.point([a.x, a.y]), self.point([a.x + a.w, a.y + a.h]))
    }
    fn diameter(self, d: usize) -> f32 {
        (d as f32 * self.dst.width() / self.w as f32).max(1.5)
    }
}
fn fit(rect: Rect, ar: f32) -> Rect {
    let width = rect.width().min(rect.height() * ar);
    Rect::from_center_size(rect.center(), vec2(width, width / ar))
}
fn handles(r: Rect) -> [(Pos2, [i8; 2]); 8] {
    [
        (r.left_top(), [-1, -1]),
        (r.right_top(), [1, -1]),
        (r.left_bottom(), [-1, 1]),
        (r.right_bottom(), [1, 1]),
        (r.left_center(), [-1, 0]),
        (r.right_center(), [1, 0]),
        (r.center_top(), [0, -1]),
        (r.center_bottom(), [0, 1]),
    ]
}
fn label(p: &Painter, c: Pos2, txt: &str, bright: bool) {
    let box_rect = Rect::from_center_size(c, vec2(65., 25.));
    p.rect_filled(box_rect, 5, Color32::from_black_alpha(188));
    p.text(
        c,
        Align2::CENTER_CENTER,
        txt,
        FontId::proportional(12.5),
        if bright { AQUA } else { Color32::WHITE },
    );
}
fn bars(p: &Painter, rect: Rect) {
    for i in 0..3 {
        let y = rect.center().y + 5. * (i as f32 - 1.);
        let t = if i == 1 { 10. } else { 7. };
        let x = rect.center().x;
        p.line_segment([pos2(x - t, y), pos2(x + t, y)], Stroke::new(1.4_f32, INK));
    }
}
// Vector icons keep a consistent stroke at different desktop scale factors.
fn tool_button(ui: &mut Ui, tool: Tool, name: &str, on: bool, enabled: bool) -> Response {
    let width = if tool == Tool::Erase { 85. } else { 72. };
    let r = ui.add_enabled(enabled, pill("", on).min_size(vec2(width, 32.)));
    let color = if !enabled {
        MUTED.gamma_multiply(0.55)
    } else if on {
        AQUA
    } else if r.hovered() {
        Color32::WHITE
    } else {
        INK
    };
    let c = pos2(r.rect.left() + 18., r.rect.center().y);
    let p = ui.painter();
    let line = Stroke::new(1.5_f32, color);
    let pt = |x, y| c + vec2(x, y);
    match tool {
        Tool::Rect => {
            p.rect_stroke(
                Rect::from_center_size(c, vec2(14., 11.)),
                1,
                line,
                StrokeKind::Middle,
            );
            for (x, y) in [(-7., -5.5), (7., 5.5)] {
                p.rect_filled(Rect::from_center_size(pt(x, y), vec2(4., 4.)), 1, color);
            }
        }
        Tool::Brush => {
            p.add(Shape::closed_line(
                vec![pt(-3., 1.), pt(5., -7.), pt(7., -5.), pt(-1., 3.)],
                line,
            ));
            p.add(Shape::convex_polygon(
                vec![
                    pt(-1., 4.),
                    pt(-3., 7.),
                    pt(-8., 7.),
                    pt(-6., 3.),
                    pt(-4., 2.),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Tool::Erase => {
            p.add(Shape::closed_line(
                vec![
                    pt(-7., 2.),
                    pt(1., -6.),
                    pt(7., 0.),
                    pt(1., 6.),
                    pt(-3., 6.),
                ],
                line,
            ));
            p.line_segment([pt(-3., -2.), pt(3., 4.)], line);
            p.line_segment([pt(1., 6.), pt(8., 6.)], line);
        }
    }
    p.text(
        pt(13., 0.),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(13.5),
        color,
    );
    r
}
impl App {
    fn toolbar(&mut self, ui: &mut Ui) {
        let allow = self.job == Job::Idle && self.video.is_some();
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 38.),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 5.;
                ui.add_enabled_ui(allow, |ui| {
                    for (tool, name, key, id) in [
                        (Tool::Rect, "矩形", "R", "rect"),
                        (Tool::Brush, "画笔", "B", "brush"),
                        (Tool::Erase, "橡皮擦", "E", "erase"),
                    ] {
                        let r = tool_button(
                            ui,
                            tool,
                            name,
                            self.tool == tool && self.view == View::Edit,
                            tool != Tool::Erase || self.editor.doc.selected.is_some(),
                        )
                        .on_hover_text(key);
                        self.mark(id, r.rect);
                        if r.clicked() {
                            self.set_tool(tool);
                        }
                    }
                    ui.add_space(3.);
                    ui.add(Separator::default().shrink(7.));
                    ui.add_space(3.);
                    for (redo, title, tip) in
                        [(false, "撤销", "Ctrl + Z"), (true, "重做", "Ctrl + Y")]
                    {
                        let can = if redo {
                            self.editor.can_redo()
                        } else {
                            self.editor.can_undo()
                        };
                        let r = ui
                            .add_enabled(
                                can,
                                Button::new(RichText::new(title).color(INK)).frame(false),
                            )
                            .on_hover_text(tip);
                        self.mark(if redo { "redo" } else { "undo" }, r.rect);
                        if r.clicked() {
                            self.undo(redo);
                        }
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for (view, name, key, id) in [
                        (View::Wipe, "滑动", "4 · 拖动分割线", "wipe"),
                        (View::Side, "分屏", "3 · 左右同步预览", "side"),
                        (View::Result, "修复", "2 · 修复结果", "result"),
                        (View::Edit, "编辑", "1 · 编辑选区", "edit"),
                    ] {
                        let res = ui
                            .add_enabled(
                                allow && (view == View::Edit || self.enabled()),
                                pill(name, self.view == view).min_size(vec2(54., 31.)),
                            )
                            .on_hover_text(key);
                        self.mark(id, res.rect);
                        if res.clicked() {
                            self.switch_view(view);
                        }
                    }
                });
            },
        );
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), 24.),
            Layout::left_to_right(Align::Center),
            |ui| {
                if self.tool != Tool::Rect && self.view == View::Edit {
                    ui.label(RichText::new("笔刷直径").color(MUTED).size(13.));
                    ui.spacing_mut().slider_width = 120.;
                    ui.add(
                        Slider::new(&mut self.brush, 4..=200)
                            .step_by(2.)
                            .suffix(" px"),
                    );
                    ui.label(
                        RichText::new(if self.editor.doc.selected.is_none() {
                            "绘制新选区"
                        } else if self.tool == Tool::Erase {
                            "擦除当前选区"
                        } else {
                            "补涂当前选区"
                        })
                        .color(ACCENT)
                        .size(13.),
                    );
                } else {
                    let hint = match self.view {
                        View::Edit => {
                            if self.video.is_none() {
                                "导入视频后即可开始编辑"
                            } else {
                                "拖动框选水印，拖动选区内部移动，拖动控制点缩放"
                            }
                        }
                        View::Side => "左侧为原画，右侧为修复结果，两侧同步播放",
                        View::Wipe => "拖动分割线对比同一位置的细节",
                        View::Result => "按住空格查看原始画面，松开返回修复结果",
                    };
                    ui.label(RichText::new(hint).color(MUTED).size(13.));
                }
                if let Some(v) = &self.video {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{} × {}    {:.2} fps", v.w, v.h, v.fps))
                                .size(12.)
                                .color(MUTED),
                        );
                    });
                }
            },
        );
    }
    fn hit_handle(&self, m: Map, pos: Pos2) -> Option<[i8; 2]> {
        let layer = self.editor.doc.current().filter(|l| l.enabled)?;
        handles(m.bounds(layer.area))
            .into_iter()
            .filter(|(p, _)| p.distance(pos) < 8.)
            .min_by(|(a, _), (b, _)| a.distance(pos).total_cmp(&b.distance(pos)))
            .map(|(_, k)| k)
    }
    fn hit_layer(&self, m: Map, pos: Pos2) -> Option<usize> {
        let [x, y] = m.pixel(pos);
        let doc = &self.editor.doc;
        let hit = |r: &Region| r.enabled && r.contains(x, y);
        doc.selected
            .filter(|&i| hit(&doc.layers[i]))
            .or_else(|| doc.layers.iter().rposition(hit))
    }
    fn begin(&mut self, m: Map, pos: Pos2) {
        let from = m.pixel(pos);
        self.gesture = Some(if self.tool != Tool::Rect {
            if self.editor.doc.current().is_some_and(|r| !r.enabled) {
                self.error = Some("请先启用当前选区，或新建选区。".into());
                return;
            }
            Gesture::Draw {
                points: vec![from],
                erase: self.tool == Tool::Erase,
            }
        } else if self.editor.doc.selected.is_none() {
            Gesture::New(from)
        } else if let Some(handle) = self.hit_handle(m, pos) {
            Gesture::Size {
                handle,
                area: self.editor.doc.current().unwrap().area,
            }
        } else if let Some(i) = self.hit_layer(m, pos) {
            self.editor.doc.selected = Some(i);
            Gesture::Move {
                from,
                area: self.editor.doc.layers[i].area,
            }
        } else {
            Gesture::New(from)
        });
    }
    fn edit_area(&self, m: Map, b: Point) -> Option<Mark> {
        match self.gesture.as_ref()? {
            Gesture::New(from) => Mark::from_points(*from, b, m.w, m.h),
            Gesture::Move { from, area } => Some(area.moved(
                b[0] as isize - from[0] as isize,
                b[1] as isize - from[1] as isize,
                m.w,
                m.h,
            )),
            Gesture::Size { handle, area } => Some(area.resized(*handle, b, m.w, m.h)),
            Gesture::Draw { .. } => None,
        }
    }
    fn finish(&mut self, m: Map, b: Point) {
        let proposed = self.edit_area(m, b);
        let Some(op) = self.gesture.take() else {
            return;
        };
        let duration = self.video.as_ref().unwrap().duration;
        let mut d = self.editor.doc.clone();
        if let Gesture::Draw { points, erase } = op {
            if let Err(msg) = d.stroke(&points, self.brush / 2, erase, [m.w, m.h], duration) {
                self.error = Some(msg);
                return;
            }
        } else if let Some(a) = proposed {
            if !a.valid(m.w, m.h) {
                self.error = Some("选区太大，请缩小范围或分开绘制。".into());
                return;
            }
            if matches!(op, Gesture::New(_)) {
                d.add(Region::rect(a, duration, Mode::Light));
            } else if let Some(i) = d.selected {
                d.layers[i].transform(a);
            }
        }
        self.commit(d, false);
    }
    fn edit_canvas(&mut self, ui: &Ui, m: Map, res: &Response, p: &Painter) {
        let ctx = ui.ctx();
        let mouse = ctx.input(|i| i.pointer.latest_pos());
        let mut pointer = mouse.map(|pos| m.dst.clamp(pos));
        let editable = self.job == Job::Idle;
        if editable {
            if res.drag_started() {
                if let Some(from) = ctx
                    .input(|i| i.pointer.press_origin())
                    .filter(|p| m.dst.expand(3.).contains(*p))
                {
                    self.begin(m, from);
                }
            }
            if res.clicked() {
                if let Some(pos) = res.interact_pointer_pos().filter(|p| m.dst.contains(*p)) {
                    if self.tool == Tool::Rect {
                        self.editor.doc.selected = self.hit_layer(m, pos);
                    } else {
                        self.begin(m, pos);
                        self.finish(m, m.pixel(pos));
                    }
                }
            }
            if let Some(pos) = res.interact_pointer_pos() {
                pointer = Some(m.dst.clamp(pos));
            }
            if let Some(pos) = pointer {
                let b = m.pixel(pos);
                if let Some(Gesture::Draw { points, .. }) = &mut self.gesture {
                    if points.last() != Some(&b) {
                        points.push(b);
                    }
                }
                if res.drag_stopped() {
                    self.finish(m, b);
                }
            }
            if !ctx.input(|i| i.pointer.primary_down()) && !res.drag_stopped() {
                self.gesture = None;
            }
        }
        let live = pointer.and_then(|pos| self.edit_area(m, m.pixel(pos)));
        let creating = matches!(self.gesture, Some(Gesture::New(_)));
        let clip = p.with_clip_rect(m.dst.expand(5.));
        for (i, r) in self.editor.doc.layers.iter().enumerate() {
            if !r.enabled {
                continue;
            }
            let active = Some(i) == self.editor.doc.selected;
            let a = if active && !creating {
                live.unwrap_or(r.area)
            } else {
                r.area
            };
            let rect = m.bounds(a);
            let col = if self.time < r.start || self.time >= r.end {
                Color32::from_rgb(240, 177, 87)
            } else if active {
                AQUA
            } else {
                Color32::WHITE
            };
            if let Some(mask) = &r.mask {
                let tex = if let Some(t) = self.textures.iter().find(|t| Arc::ptr_eq(&t.mask, mask))
                {
                    t.tex.id()
                } else {
                    let raw = mask
                        .iter()
                        .map(|&x| {
                            if x == 0 {
                                Color32::TRANSPARENT
                            } else {
                                Color32::from_white_alpha(110)
                            }
                        })
                        .collect();
                    let texture = ctx.load_texture(
                        "mask",
                        ColorImage {
                            size: [r.area.w, r.area.h],
                            pixels: raw,
                        },
                        TextureOptions::NEAREST,
                    );
                    let id = texture.id();
                    self.textures.push(MaskTexture {
                        mask: mask.clone(),
                        tex: texture,
                    });
                    id
                };
                clip.image(tex, rect, Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)), col);
            } else {
                clip.rect_filled(rect, 1, col.gamma_multiply(0.12));
            }
            clip.rect_stroke(
                rect,
                1,
                Stroke::new(if active { 1.8_f32 } else { 1_f32 }, col),
                StrokeKind::Inside,
            );
            if active && self.tool == Tool::Rect {
                for (center, _) in handles(rect) {
                    let h = Rect::from_center_size(center, vec2(7.5, 7.5));
                    clip.rect_filled(h, 2, col);
                    clip.rect_stroke(h, 2, Stroke::new(1_f32, BG), StrokeKind::Inside);
                }
            }
            let anchor = pos2(
                rect.left().min(m.dst.right() - 24.),
                (rect.top() - 24.).max(m.dst.top()),
            );
            let tag = Rect::from_min_size(anchor, vec2(24., 18.));
            clip.rect_filled(tag, 4, col);
            clip.text(
                tag.center(),
                Align2::CENTER_CENTER,
                format!("{:02}", i + 1),
                FontId::monospace(11.5),
                BG,
            );
        }
        if creating {
            if let Some(a) = live {
                let rect = m.bounds(a);
                clip.rect_filled(rect, 1, ACCENT.gamma_multiply(0.2));
                clip.rect_stroke(rect, 1, Stroke::new(2_f32, AQUA), StrokeKind::Inside);
            }
        }
        if let Some(Gesture::Draw { points, erase }) = &self.gesture {
            let color = if *erase {
                Color32::from_rgb(255, 134, 108)
            } else {
                AQUA
            };
            let width = m.diameter(self.brush);
            let pts: Vec<_> = points.iter().map(|&pt| m.point(pt)).collect();
            if let Some(&q) = pts.first() {
                clip.circle_filled(q, width / 2., color);
            }
            if pts.len() > 1 {
                clip.add(Shape::line(pts, Stroke::new(width, color)));
            }
        }
        if let Some(pos) = mouse.filter(|p| editable && m.dst.contains(*p) && res.hovered()) {
            if self.tool != Tool::Rect {
                ctx.set_cursor_icon(CursorIcon::Crosshair);
                let radius = m.diameter(self.brush) / 2.;
                clip.circle_stroke(pos, radius, Stroke::new(3_f32, Color32::BLACK));
                clip.circle_stroke(
                    pos,
                    radius,
                    Stroke::new(
                        1.5_f32,
                        if self.tool == Tool::Erase {
                            Color32::LIGHT_RED
                        } else {
                            AQUA
                        },
                    ),
                );
            } else {
                let icon = match self.hit_handle(m, pos) {
                    Some([0, _]) => CursorIcon::ResizeVertical,
                    Some([_, 0]) => CursorIcon::ResizeHorizontal,
                    Some([x, y]) if x == y => CursorIcon::ResizeNwSe,
                    Some(_) => CursorIcon::ResizeNeSw,
                    None if self.editor.doc.selected.is_some()
                        && self.hit_layer(m, pos).is_some() =>
                    {
                        CursorIcon::Move
                    }
                    _ => CursorIcon::Crosshair,
                };
                ctx.set_cursor_icon(icon);
            }
        }
    }
    fn stage(&mut self, ui: &mut Ui, size: Vec2) {
        let (rect, res) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 10, CANVAS);
        let Some(v) = self.video.as_ref() else {
            let c = rect.center();
            let top = c - vec2(0., 83.);
            let icon = Rect::from_center_size(top, vec2(80., 54.));
            p.rect_filled(icon, 11, PALE);
            p.rect_stroke(icon, 11, Stroke::new(1.6_f32, ACCENT), StrokeKind::Inside);
            p.add(Shape::convex_polygon(
                vec![
                    top + vec2(-6., -11.),
                    top + vec2(11., 0.),
                    top + vec2(-6., 11.),
                ],
                AQUA,
                Stroke::NONE,
            ));
            p.text(
                c - vec2(0., 20.),
                Align2::CENTER_CENTER,
                "拖入视频，开始去水印",
                FontId::proportional(23.),
                INK,
            );
            p.text(
                c + vec2(0., 15.),
                Align2::CENTER_CENTER,
                "MP4   ·   MOV   ·   MKV   ·   AVI   ·   WebM",
                FontId::proportional(13.),
                MUTED,
            );
            let b = Rect::from_center_size(c + vec2(0., 68.), vec2(146., 40.));
            p.rect_filled(b, 8, ACCENT);
            p.text(
                b.center(),
                Align2::CENTER_CENTER,
                "选择视频文件",
                FontId::proportional(15.),
                BG,
            );
            if res.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if res.clicked() && self.job == Job::Idle {
                self.dialog();
            }
            return;
        };
        let (w, h) = (v.w, v.h);
        let ar = w as f32 / h as f32
            * v.sar
                .split_once(':')
                .and_then(|(a, b)| Some(a.parse::<f32>().ok()? / b.parse::<f32>().ok()?))
                .unwrap_or(1.);
        let src = self.original.as_ref().unwrap().id();
        let fixed = self.fixed.as_ref().map_or(src, TextureHandle::id);
        let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
        let bounds = rect.shrink(7.);
        let dst = fit(bounds, ar);
        self.mark("image", dst);
        let compare = ui.input(|i| i.key_down(Key::Space))
            && !ui.ctx().wants_keyboard_input()
            && self.gesture.is_none();
        let view = if compare || self.fixed.is_none() && self.view != View::Edit {
            View::Result
        } else {
            self.view
        };
        match view {
            View::Edit => {
                p.image(src, dst, uv, Color32::WHITE);
                self.edit_canvas(ui, Map { dst, w, h }, &res, &p);
            }
            View::Result => {
                p.image(if compare { src } else { fixed }, dst, uv, Color32::WHITE);
                label(
                    &p,
                    dst.left_top() + vec2(44., 22.),
                    if compare || self.fixed.is_none() {
                        "原画"
                    } else {
                        "修复后"
                    },
                    !compare && self.fixed.is_some(),
                );
            }
            View::Side => {
                let half = (bounds.width() - 10.) / 2.;
                for i in 0..2 {
                    let panel = Rect::from_min_size(
                        bounds.min + vec2(i as f32 * (half + 10.), 0.),
                        vec2(half, bounds.height()),
                    );
                    let screen = fit(panel, ar);
                    p.image(if i == 0 { src } else { fixed }, screen, uv, Color32::WHITE);
                    label(
                        &p,
                        screen.left_top() + vec2(44., 22.),
                        if i == 0 { "原画" } else { "修复后" },
                        i == 1,
                    );
                }
            }
            View::Wipe => {
                if res.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
                }
                if res.dragged() || res.clicked() || res.drag_stopped() {
                    if let Some(pt) = res.interact_pointer_pos() {
                        self.split = ((pt.x - dst.left()) / dst.width()).clamp(0., 1.);
                    }
                }
                if res.double_clicked() {
                    self.split = 0.5;
                }
                let x = dst.left() + dst.width() * self.split;
                p.image(src, dst, uv, Color32::WHITE);
                p.with_clip_rect(Rect::from_min_max(pos2(x, dst.top()), dst.max))
                    .image(fixed, dst, uv, Color32::WHITE);
                p.line_segment(
                    [pos2(x, dst.top()), pos2(x, dst.bottom())],
                    Stroke::new(2_f32, Color32::WHITE),
                );
                let handle = Rect::from_center_size(pos2(x, dst.center().y), vec2(28., 38.));
                p.rect_filled(handle, 9, PANEL);
                p.rect_stroke(handle, 9, Stroke::new(1_f32, INK), StrokeKind::Inside);
                bars(&p, handle);
                if x - dst.left() > 90. {
                    label(&p, dst.left_top() + vec2(44., 22.), "原画", false);
                }
                if dst.right() - x > 90. {
                    label(&p, dst.right_top() + vec2(-44., 22.), "修复后", true);
                }
            }
        }
    }
    fn timeline(&mut self, ui: &mut Ui) {
        let Some(v) = self.video.clone() else {
            ui.add_space(14.);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("本地处理    ·    原文件保持不变").color(MUTED));
            });
            return;
        };
        let ready = self.job == Job::Idle;
        let playing = self.job == Job::Play;
        let mut seek = false;
        ui.horizontal(|ui| {
            let play = ui
                .add_enabled(
                    ready || playing,
                    pill(if playing { "暂停" } else { "播放" }, playing).min_size(vec2(60., 32.)),
                )
                .on_hover_text("静音预览，导出保留声音");
            self.mark("play", play.rect);
            if play.clicked() {
                if playing {
                    self.stop.store(true, Ordering::Relaxed);
                } else {
                    self.play();
                }
            }
            for (key, icon, dir, tip) in [
                (Key::ArrowLeft, "‹", -1., "上一帧"),
                (Key::ArrowRight, "›", 1., "下一帧"),
            ] {
                if ui
                    .add_enabled(ready, pill(icon, false).min_size(vec2(33., 31.)))
                    .on_hover_text(tip)
                    .clicked()
                    || ready && !ui.ctx().wants_keyboard_input() && ui.input(|i| i.key_pressed(key))
                {
                    self.time = ((self.time * v.fps).round() + dir).max(0.) / v.fps;
                    self.time = self.time.min(v.last());
                    seek = true;
                }
            }
            ui.label(
                RichText::new(timestamp(self.time))
                    .monospace()
                    .color(ACCENT),
            );
            ui.label(
                RichText::new(format!("/  {}", timestamp(v.duration)))
                    .monospace()
                    .color(MUTED),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("静音预览").color(MUTED).size(12.));
                ui.label(
                    RichText::new(format!("第 {} 帧", (self.time * v.fps).round() as u64 + 1))
                        .color(MUTED)
                        .size(12.),
                );
            });
        });
        let (rect, res) =
            ui.allocate_exact_size(vec2(ui.available_width(), 42.), Sense::click_and_drag());
        self.mark("timeline", rect);
        let rail = rect.shrink2(vec2(6., 0.));
        let p = ui.painter_at(rect);
        let row = rail.top() + 19.;
        let last = v.last().max(0.00001);
        let x_at = |t: f64| rail.left() + rail.width() * (t / last).clamp(0., 1.) as f32;
        if ready && res.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if ready && (res.dragged() || res.clicked() || res.drag_stopped()) {
            if let Some(pos) = res.interact_pointer_pos() {
                self.time =
                    (((pos.x - rail.left()) / rail.width()).clamp(0., 1.) as f64 * last * v.fps)
                        .round()
                        / v.fps;
                self.time = self.time.min(v.last());
                seek = res.clicked() || res.drag_stopped();
            }
        }
        for i in 0..=60 {
            let x = rail.left() + rail.width() * i as f32 / 60.;
            p.line_segment(
                [
                    pos2(x, row - 8.),
                    pos2(x, row - if i % 5 == 0 { 16. } else { 12. }),
                ],
                Stroke::new(1_f32, LINE),
            );
        }
        let head = x_at(self.time);
        p.rect_filled(
            Rect::from_min_max(pos2(rail.left(), row), pos2(rail.right(), row + 5.)),
            2,
            LINE,
        );
        p.rect_filled(
            Rect::from_min_max(pos2(rail.left(), row), pos2(head, row + 5.)),
            2,
            ACCENT,
        );
        for (i, r) in self.editor.doc.layers.iter().enumerate() {
            let selected = Some(i) == self.editor.doc.selected;
            let y = row + if selected { 10. } else { 15. };
            p.rect_filled(
                Rect::from_min_max(pos2(x_at(r.start), y), pos2(x_at(r.end), y + 3.)),
                1,
                if !r.enabled {
                    LINE
                } else if selected {
                    AQUA
                } else {
                    MUTED
                },
            );
        }
        p.line_segment(
            [pos2(head, row - 9.), pos2(head, row + 20.)],
            Stroke::new(1.6_f32, INK),
        );
        p.circle_filled(pos2(head, row + 2.), 5.5, INK);
        if seek && self.job == Job::Idle {
            self.seek(self.view != View::Edit || self.plans.is_some());
        }
    }
    pub(super) fn canvas(&mut self, ctx: &Context) {
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(18, 12)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 7.;
                self.toolbar(ui);
                let size = vec2(
                    ui.available_width(),
                    (ui.available_height() - 94.).max(180.),
                );
                self.stage(ui, size);
                ui.add_space(2.);
                self.timeline(ui);
            });
    }
}
