use super::*;

fn section(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).size(15.).color(INK).strong());
}
fn note(ui: &mut Ui, label: &str) {
    ui.label(RichText::new(label).size(12.5).color(MUTED));
}
fn divider(ui: &mut Ui) {
    let gap = if ui.ctx().screen_rect().height() < 730. {
        0.
    } else {
        3.
    };
    ui.add_space(gap);
    ui.separator();
    ui.add_space(gap);
}
fn option(ui: &mut Ui, label: &str, on: bool, width: f32) -> Response {
    ui.add_sized([width, 32.], pill(label, on))
}

impl App {
    pub(super) fn mark(&mut self, _name: &'static str, _r: Rect) {
        #[cfg(feature = "ui-check")]
        self.probe.boxes.insert(_name, _r);
    }
    pub(super) fn enabled(&self) -> bool {
        self.editor.doc.layers.iter().any(|r| r.enabled)
    }
    pub(super) fn commit(&mut self, doc: Document, dragging: bool) {
        if self.editor.commit(doc, dragging) {
            self.invalidate();
        }
        if self.editor.doc.selected.is_none() && self.tool == Tool::Erase {
            self.tool = Tool::Rect;
        }
    }
    pub(super) fn undo(&mut self, redo: bool) {
        if self.editor.history(redo) {
            self.invalidate();
            self.tool = Tool::Rect;
        }
    }
    fn remove(&mut self) {
        let mut d = self.editor.doc.clone();
        d.remove();
        self.commit(d, false);
    }
    fn duplicate(&mut self) {
        if let Some(v) = &self.video {
            let mut d = self.editor.doc.clone();
            d.duplicate(v.w, v.h);
            self.commit(d, false);
            self.tool = Tool::Rect;
        }
    }
    pub(super) fn switch_view(&mut self, target: View) {
        if self.job != Job::Idle || (target != View::Edit && !self.enabled()) {
            return;
        }
        self.gesture = None;
        self.view = target;
        if target != View::Edit && self.fixed.is_none() {
            self.seek(true);
        }
    }
    pub(super) fn set_tool(&mut self, tool: Tool) {
        if self.job != Job::Idle || (tool == Tool::Erase && self.editor.doc.selected.is_none()) {
            return;
        }
        self.view = View::Edit;
        self.tool = tool;
        self.gesture = None;
    }
    pub(super) fn shortcuts(&mut self, ctx: &Context) {
        if self.job != Job::Idle || ctx.wants_keyboard_input() || self.video.is_none() {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.gesture.take().is_none() {
                self.view = View::Edit;
                self.editor.doc.selected = None;
                self.tool = Tool::Rect;
            }
            return;
        }
        if self.gesture.is_some() {
            return;
        }
        let key = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
        if key(Modifiers::CTRL | Modifiers::SHIFT, Key::Z) || key(Modifiers::CTRL, Key::Y) {
            self.undo(true);
        } else if key(Modifiers::CTRL, Key::Z) {
            self.undo(false);
        } else if key(Modifiers::CTRL, Key::D) {
            self.duplicate();
        } else if key(Modifiers::NONE, Key::Delete) {
            self.remove();
        } else if key(Modifiers::NONE, Key::B) {
            self.set_tool(Tool::Brush);
        } else if key(Modifiers::NONE, Key::R) {
            self.set_tool(Tool::Rect);
        } else if key(Modifiers::NONE, Key::E) {
            self.set_tool(Tool::Erase);
        } else if key(Modifiers::NONE, Key::OpenBracket) {
            self.brush = self.brush.saturating_sub(4).max(4);
        } else if key(Modifiers::NONE, Key::CloseBracket) {
            self.brush = (self.brush + 4).min(200);
        } else if key(Modifiers::NONE, Key::Num1) {
            self.switch_view(View::Edit);
        } else if key(Modifiers::NONE, Key::Num2) {
            self.switch_view(View::Result);
        } else if key(Modifiers::NONE, Key::Num3) {
            self.switch_view(View::Side);
        } else if key(Modifiers::NONE, Key::Num4) {
            self.switch_view(View::Wipe);
        }
    }
    pub(super) fn header(&mut self, ctx: &Context) {
        TopBottomPanel::top("header")
            .exact_height(62.)
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(20, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(35., 36.), Sense::hover());
                    logo(ui.painter(), r.center());
                    ui.label(RichText::new("净影").color(INK).size(21.).strong());
                    ui.label(RichText::new("v0.2").color(ACCENT).size(12.));
                    ui.add_space(10.);
                    ui.add(Separator::default().spacing(4.).shrink(18.));
                    ui.add_space(6.);
                    let text = self
                        .video
                        .as_ref()
                        .and_then(|v| v.path.file_name())
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "视频去水印".to_string());
                    ui.scope(|ui| {
                        ui.set_max_width((ui.available_width() - 278.).min(485.));
                        ui.add(Label::new(RichText::new(&text).size(14.).color(MUTED)).truncate())
                            .on_hover_text(&text);
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let ready = self.job == Job::Idle;
                        if ui
                            .add_enabled(
                                ready && self.enabled(),
                                primary("导出视频").min_size(vec2(110., 36.)),
                            )
                            .clicked()
                        {
                            self.export();
                        }
                        if ui
                            .add_enabled(ready, pill("打开视频", false).min_size(vec2(100., 36.)))
                            .on_hover_text("Ctrl + O")
                            .clicked()
                        {
                            self.dialog();
                        }
                    });
                });
            });
    }
    pub(super) fn tools(&mut self, ctx: &Context) {
        SidePanel::right("inspector")
            .resizable(false)
            .exact_width(306.)
            .frame(
                Frame::new()
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(18, 14)),
            )
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let compact = ui.ctx().screen_rect().height() < 730.;
                        ui.spacing_mut().item_spacing = vec2(7., if compact { 4. } else { 8. });
                        ui.spacing_mut().button_padding = vec2(7., 4.);
                        ui.add_enabled_ui(self.job == Job::Idle, |ui| {
                            self.layers(ui);
                            self.properties(ui);
                        });
                    });
            });
    }
    fn layers(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            section(ui, "水印选区");
            ui.label(RichText::new(format!("{}", self.editor.doc.layers.len())).color(ACCENT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let b = ui
                    .add_enabled(
                        self.video.is_some(),
                        Button::new(RichText::new("＋ 新选区").color(ACCENT)).frame(false),
                    )
                    .on_hover_text("取消当前选中，下一笔会新建独立选区");
                self.mark("new", b.rect);
                if b.clicked() {
                    self.editor.doc.selected = None;
                    self.view = View::Edit;
                    if self.tool == Tool::Erase {
                        self.tool = Tool::Brush;
                    }
                }
            });
        });
        if self.editor.doc.layers.is_empty() {
            Frame::new()
                .corner_radius(8)
                .fill(TILE)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.set_min_width((ui.available_width() - 1.).max(1.));
                    ui.label(RichText::new("尚未添加选区").size(14.).strong());
                    note(ui, "用矩形框住水印，或用画笔沿不规则轮廓涂抹。");
                });
        } else {
            let mut doc = self.editor.doc.clone();
            ScrollArea::vertical()
                .id_salt("layers")
                .max_height(124.)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.;
                    for (i, r) in doc.layers.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            let active = doc.selected == Some(i);
                            let title = format!(
                                "{:02}    {}    {} × {}",
                                i + 1,
                                if r.mask.is_some() { "画笔" } else { "矩形" },
                                r.area.w,
                                r.area.h
                            );
                            let res = ui
                                .add_sized([ui.available_width() - 38., 34.], pill(&title, active));
                            if res.clicked() {
                                doc.selected = Some(i);
                                self.view = View::Edit;
                            }
                            if active && self.shown_layer != Some(i) {
                                res.scroll_to_me(None);
                            }
                            let eye = ui
                                .add_sized([29., 30.], Button::new("").frame(false))
                                .on_hover_text(if r.enabled {
                                    "停用此选区，预览和导出均跳过"
                                } else {
                                    "启用此选区"
                                });
                            let c = eye.rect.center();
                            let ink = if r.enabled { ACCENT } else { MUTED };
                            let p = ui.painter();
                            let poly = (0..=24)
                                .map(|j| {
                                    let a = std::f32::consts::TAU * j as f32 / 24.;
                                    c + vec2(8. * a.cos(), 5. * a.sin() * a.sin().abs().sqrt())
                                })
                                .collect();
                            p.add(Shape::line(poly, Stroke::new(1.4_f32, ink)));
                            p.circle_filled(c, 2.5, ink);
                            if !r.enabled {
                                p.line_segment(
                                    [c + vec2(-8., -7.), c + vec2(8., 7.)],
                                    Stroke::new(1.6_f32, ink),
                                );
                            }
                            if eye.clicked() {
                                r.enabled = !r.enabled;
                            }
                        });
                    }
                });
            self.shown_layer = doc.selected;
            self.commit(doc, false);
            ui.horizontal(|ui| {
                let selected = self.editor.doc.selected.is_some();
                if ui
                    .add_enabled(selected, pill("复制", false).min_size(vec2(78., 28.)))
                    .on_hover_text("Ctrl + D")
                    .clicked()
                {
                    self.duplicate();
                }
                if ui
                    .add_enabled(selected, pill("删除", false).min_size(vec2(78., 28.)))
                    .on_hover_text("Delete")
                    .clicked()
                {
                    self.remove();
                }
                if ui.add_sized([78., 28.], pill("清空", false)).clicked() {
                    self.commit(Document::default(), false);
                }
            });
        }
        divider(ui);
    }
    fn properties(&mut self, ui: &mut Ui) {
        if let (Some(v), Some(i)) = (&self.video, self.editor.doc.selected) {
            let mut d = self.editor.doc.clone();
            let r = &mut d.layers[i];
            let (w, h) = (v.w, v.h);
            let mut a = r.area;
            let mut dragging = false;
            ui.horizontal(|ui| {
                section(ui, "位置与尺寸");
                note(ui, "像素");
            });
            for row in 0..2 {
                ui.horizontal(|ui| {
                    for col in 0..2 {
                        let (name, field, low, high) = match (row, col) {
                            (0, 0) => ("X", &mut a.x, 0, w - a.w),
                            (0, 1) => ("Y", &mut a.y, 0, h - a.h),
                            (1, 0) => ("宽", &mut a.w, 6, w - a.x),
                            _ => ("高", &mut a.h, 6, h - a.y),
                        };
                        ui.add_sized([20., 26.], Label::new(RichText::new(name).color(MUTED)));
                        let f = ui.add_sized(
                            [94., 27.],
                            DragValue::new(field).speed(2.).range(low..=high),
                        );
                        dragging |= f.dragged();
                        *field &= !1;
                    }
                });
            }
            if a != r.area && a.valid(w, h) {
                r.transform(a);
            }
            divider(ui);
            section(ui, "修复方式");
            ui.horizontal(|ui| {
                for (mode, name) in [(Mode::Light, "浅色文字"), (Mode::Fill, "区域填补")] {
                    if option(ui, name, r.mode == mode, 128.).clicked() {
                        r.mode = mode;
                    }
                }
            });
            note(
                ui,
                if r.mode == Mode::Light {
                    "多帧识别固定的白色、半透明文字。"
                } else {
                    "从选区周围取样，填补标记的像素。"
                },
            );
            divider(ui);
            ui.horizontal(|ui| {
                section(ui, "生效时段");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(Button::new(RichText::new("全片").color(ACCENT)).frame(false))
                        .clicked()
                    {
                        r.start = 0.;
                        r.end = v.duration;
                    }
                });
            });
            let tick = (1. / v.fps).min(v.duration);
            for start in [true, false] {
                let (label, val, min, max) = if start {
                    ("开始", &mut r.start, 0., (r.end - tick).max(0.))
                } else {
                    (
                        "结束",
                        &mut r.end,
                        (r.start + tick).min(v.duration),
                        v.duration,
                    )
                };
                ui.horizontal(|ui| {
                    note(ui, label);
                    let f = ui.add_sized(
                        [109., 27.],
                        DragValue::new(val)
                            .speed(tick)
                            .range(min..=max)
                            .fixed_decimals(3)
                            .suffix(" 秒"),
                    );
                    dragging |= f.dragged();
                    if ui.add_sized([92., 27.], pill("取当前帧", false)).clicked() {
                        *val = self.time.clamp(min, max);
                    }
                });
            }
            self.commit(d, dragging);
        } else {
            section(ui, "编辑提示");
            note(ui,"拖动选区可移动，拖动边框上的控制点可调整大小。选中已有区域后，可以用画笔补涂或用橡皮擦精修。");
            ui.add_space(6.);
            for (name, key) in [
                ("矩形 / 画笔 / 橡皮擦", "R   B   E"),
                ("撤销 / 重做", "Ctrl+Z / Y"),
                ("查看原画", "按住空格"),
            ] {
                ui.horizontal(|ui| {
                    note(ui, name);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        note(ui, key);
                    });
                });
            }
        }
        divider(ui);
        section(ui, "导出画质");
        ui.horizontal(|ui| {
            for (value, name) in [(23, "标准"), (18, "高清"), (15, "精细")] {
                if option(ui, name, self.quality == value, 83.).clicked() {
                    self.quality = value;
                }
            }
        });
        note(ui, "MP4  /  H.264    ·    保留音频");
        ui.add_space(3.);
        let preview = ui
            .add_enabled_ui(self.enabled(), |ui| {
                ui.add_sized([ui.available_width(), 38.], primary("预览修复效果"))
            })
            .inner;
        self.mark("preview", preview.rect);
        if preview.clicked() {
            self.switch_view(View::Result);
        }
    }
}
