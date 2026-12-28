//! Opt-in in-process smoke test. Injects egui events only into this instance.
use super::*;
use eframe::egui::Event as Input;
use std::{collections::HashMap, io::Write};
#[derive(Default)]
pub struct Probe {
    pub boxes: HashMap<&'static str, Rect>,
    step: usize,
    errors: Vec<String>,
}
pub fn input(app: &mut App, ctx: &Context, raw: &mut RawInput) {
    if app.job == Job::Play && app.time > 0.32 {
        app.stop.store(true, Ordering::Relaxed);
    }
    if app.job != Job::Idle || app.video.is_none() || !app.probe.boxes.contains_key("image") {
        return;
    }
    let s = app.probe.step + 1;
    app.probe.step = s;
    let dst = app.probe.boxes["image"];
    let pt = |x: f32, y: f32| dst.min + vec2(x * dst.width() / 1440., y * dst.height() / 1080.);
    let mut point = |p: Pos2, pressed: Option<bool>| {
        raw.events.push(Input::PointerMoved(p));
        if let Some(pressed) = pressed {
            raw.events.push(Input::PointerButton {
                pos: p,
                pressed,
                button: PointerButton::Primary,
                modifiers: Modifiers::NONE,
            });
        }
    };
    for (start, from, to) in [
        (4, pt(1080., 584.), pt(1262., 682.)),
        (10, pt(1160., 630.), pt(1190., 650.)),
        (15, pt(1292., 702.), pt(1312., 722.)),
        (44, pt(720., 540.), pt(1160., 540.)),
        (57, pt(330., 570.), pt(540., 660.)),
        (65, pt(432., 590.), pt(432., 644.)),
    ] {
        if s == start {
            point(from, Some(true));
        }
        if s == start + 1 {
            point(to, None);
        }
        if s == start + 2 {
            point(to, Some(false));
        }
    }
    for (at, name) in [
        (20, "undo"),
        (23, "redo"),
        (26, "undo"),
        (29, "undo"),
        (36, "side"),
        (41, "wipe"),
        (49, "edit"),
        (52, "new"),
        (54, "brush"),
        (62, "erase"),
        (69, "undo"),
        (72, "redo"),
        (75, "result"),
        (81, "play"),
    ] {
        if s == at || s == at + 1 {
            if let Some(b) = app.probe.boxes.get(name) {
                point(b.center(), Some(s == at));
            } else {
                app.probe.errors.push(format!("Missing {name}"));
            }
        }
    }
    for (at, key, mods) in [
        (32, Key::D, Modifiers::CTRL),
        (34, Key::Delete, Modifiers::NONE),
    ] {
        if s == at || s == at + 1 {
            raw.modifiers = mods;
            raw.events.push(Input::Key {
                key,
                physical_key: None,
                pressed: s == at,
                repeat: false,
                modifiers: mods,
            });
        }
    }
    ctx.request_repaint();
}
pub fn render(app: &mut App, ctx: &Context) {
    std::fs::create_dir_all("checks").unwrap();
    let s = app.probe.step;
    ctx.request_repaint_after(Duration::from_millis(24));
    if app.job == Job::Idle {
        let d = &app.editor.doc;
        let a = d.current().map(|r| r.area).unwrap_or(Mark {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        });
        let test = match s {
            8 => a.x.abs_diff(1080) < 5 && a.w.abs_diff(182) < 5,
            13 | 21 | 28 => a.x.abs_diff(1110) < 6 && a.w.abs_diff(182) < 6,
            18 | 25 => a.w.abs_diff(202) < 6,
            31 => a.x.abs_diff(1080) < 6,
            33 => d.layers.len() == 2,
            35 => d.layers.len() == 1,
            39 => app.view == View::Side && app.fixed.is_some(),
            47 => app.view == View::Wipe && app.split > 0.77,
            60 | 71 => {
                d.layers.len() == 2
                    && d.current()
                        .is_some_and(|r| r.mask.is_some() && r.contains(432, 614))
            }
            68 | 74 => {
                d.layers.len() == 2
                    && d.current()
                        .is_some_and(|r| r.mask.is_some() && !r.contains(432, 614))
            }
            79 => app.view == View::Result && app.fixed.is_some(),
            85 => app.time > 0.3,
            _ => true,
        };
        if !test {
            app.probe.errors.push(format!(
                "step {s} area={a:?} n={} view={:?} tool={:?} split={:.3}",
                d.layers.len(),
                app.view,
                app.tool,
                app.split
            ));
        }
        for (n, name) in [
            (2, "start"),
            (8, "selection"),
            (39, "side"),
            (47, "wipe"),
            (68, "brush"),
            (79, "result"),
        ] {
            if n == s {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::new(name)));
            }
        }
    }
    ctx.input(|i| {
        for ev in &i.events {
            if let Input::Screenshot {
                user_data, image, ..
            } = ev
            {
                let name = user_data
                    .data
                    .as_ref()
                    .unwrap()
                    .downcast_ref::<&str>()
                    .unwrap();
                let mut f = std::fs::File::create(format!("checks/v02-{name}.ppm")).unwrap();
                writeln!(f, "P6\n{} {}\n255", image.width(), image.height()).unwrap();
                f.write_all(
                    &image
                        .pixels
                        .iter()
                        .flat_map(|c| [c.r(), c.g(), c.b()])
                        .collect::<Vec<_>>(),
                )
                .unwrap();
            }
        }
    });
    if s >= 86 || app.error.is_some() {
        std::fs::write(
            "checks/ui02.txt",
            format!(
                "step={s} time={:.3} error={:?} failures={:?}",
                app.time, app.error, app.probe.errors
            ),
        )
        .unwrap();
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}
