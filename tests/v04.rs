use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::Ordering,
    time::{SystemTime, UNIX_EPOCH},
};
use watermark_studio::{
    editor::Document,
    encoding::Settings,
    media::{self, Stop, Video},
    motion::Keyframe,
    project::Project,
    queue::Template,
    repair::{Area, Mode, Region, Repair},
    tracking,
};
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "净影 04-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
    fn path(&self, s: &str) -> PathBuf {
        self.0.join(s)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        // This private test folder only contains flat files created below.
        for f in fs::read_dir(&self.0).unwrap().flatten() {
            let _ = fs::remove_file(f.path());
        }
        let _ = fs::remove_dir(&self.0);
    }
}
fn video() -> Video {
    Video {
        path: "test-source.mp4".into(),
        w: 320,
        h: 180,
        fps: 30.,
        rate: "30/1".into(),
        duration: 3.,
        hd: false,
        copy_audio: true,
        web_audio: false,
        audio_tracks: 1,
        audio_rate: 128,
        sar: "1:1".into(),
    }
}
fn rect() -> Region {
    Region::rect(
        Area {
            x: 8,
            y: 20,
            w: 40,
            h: 28,
        },
        3.,
        Mode::Fill,
    )
}
fn motion() -> Region {
    let mut r = rect();
    for (time, x, y) in [(0., 8, 20), (1., 68, 36), (2., 128, 20)] {
        r.set_key(Keyframe { time, x, y }, 1e-6).unwrap();
    }
    r
}

#[test]
fn manual_motion_hold_edit_remove_and_legacy() {
    let mut r = motion();
    assert_eq!(
        r.area_at(0.5),
        Area {
            x: 38,
            y: 28,
            ..r.area
        }
    );
    assert_eq!(r.area_at(2.6).x, 128);
    r.hold = true;
    assert_eq!(r.area_at(0.999).x, 8);
    assert_eq!(r.area_at(1.).x, 68);
    let b = Area {
        x: 88,
        y: 44,
        ..r.area
    };
    r.transform_at(b, 1.5, 0.01, 320, 180).unwrap();
    assert_eq!(r.area_at(1.5), b);
    assert_eq!(r.keys.len(), 4);
    r.toggle_key(1.501, 0.01).unwrap();
    assert_eq!(r.keys.len(), 3);
    r.hold = false;
    r.clear_keys(0.5);
    assert_eq!((r.area.x, r.area.y), (38, 28));
    assert!(r.keys.is_empty());
    let legacy = r#"{"area":{"x":8,"y":20,"w":40,"h":28},"mask":null,"enabled":true,"mode":"Fill","start":0,"end":3}"#;
    assert_eq!(serde_json::from_str::<Region>(legacy).unwrap(), rect());
}

#[test]
fn brush_motion_interval_and_frame_edges() {
    let mut doc = Document::default();
    let mut r = rect();
    r.keys = vec![
        Keyframe {
            time: 0.,
            x: 0,
            y: 0,
        },
        Keyframe {
            time: 2.,
            x: 280,
            y: 152,
        },
    ];
    r.sync_anchor();
    doc.add(r);
    doc.stroke_at(&[[300, 166]], 5, true, [320, 180], 3., 2.)
        .unwrap();
    let r = doc.current().unwrap();
    let plan = Repair::calibrate(r.clone(), 320, 180, &[]).unwrap();
    for t in [0., 0.5, 1., 1.5, 2., 2.9] {
        let a = r.area_at(t);
        let mut data = vec![58; 320 * 180 * 3 / 2];
        for y in a.y..a.y + a.h {
            data[y * 320 + a.x..y * 320 + a.x + a.w].fill(195);
        }
        // A single protected bright detail sits in an otherwise dark hole.
        for j in 0..a.h {
            for i in 0..a.w {
                if r.mask.as_ref().unwrap()[j * a.w + i] == 0 && (i, j) != (20, 14) {
                    data[(a.y + j) * 320 + a.x + i] = 58;
                }
            }
        }
        plan.apply(&mut data, 320, 180, t);
        assert_eq!(data[(a.y + 14) * 320 + a.x + 20], 195, "eraser hole at {t}");
        assert!(data[(a.y + 4) * 320 + a.x + 4] < 120, "edge at {t}");
        assert_eq!(data[(179 - a.y) * 320 + 319 - a.x], 58, "background at {t}");
    }
    let mut copy = doc.clone();
    copy.duplicate(320, 180);
    copy.current().unwrap().validate(320, 180, 3.).unwrap();
    assert_eq!(copy.layers.len(), 2);
    doc.stroke_at(&[[270, 160]], 4, false, [320, 180], 3., 2.)
        .unwrap();
    let edited = doc.current().unwrap();
    edited.validate(320, 180, 3.).unwrap();
    assert_eq!(edited.area_at(2.).x, 266);
    assert!(edited.mask.is_some());
}

#[test]
fn batch_adapts_path_and_clips_absolute_time() {
    let mut r = motion();
    r.hold = true;
    let t = Template::capture(&video(), &[r]).unwrap();
    let mut target = video();
    target.duration = 1.5;
    target.w = 640;
    target.h = 360;
    let a = t.adapt(&target, true).unwrap().remove(0);
    assert!(a.hold);
    assert_eq!(a.area_at(0.55).x, 136);
    assert_eq!(a.keys[2].time, 1.);
    let mut t = t;
    t.layers[0].hold = false;
    let b = t.adapt(&target, false).unwrap().remove(0);
    assert_eq!(b.area_at(target.last()).x, 192);
    assert_eq!(b.keys.last().unwrap().time, target.last());
    assert_eq!(b.end, 1.5);
    t.layers[0].keys[0].x = usize::MAX;
    assert!(t.adapt(&target, false).is_err());
}
#[test]
fn project_round_trip_invalid_input_and_source_safety() {
    let s = Scratch::new();
    let mut v = video();
    v.path = s.path("源 片.mp4");
    fs::write(&v.path, b"do not modify").unwrap();
    let mut doc = Document::default();
    doc.add(motion());
    doc.stroke_at(&[[80, 50]], 5, true, [320, 180], 3., 1.)
        .unwrap();
    let mut p = Project::capture(
        &v,
        &doc,
        1.5,
        Settings {
            quality: 15,
            ..Default::default()
        },
    )
    .unwrap();
    let file = s.path("项目.wmstudio");
    p.write(&file).unwrap();
    p.time = 2.;
    p.write(&file).unwrap();
    assert_eq!(p, Project::read(&file).unwrap());
    let raw: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    assert_eq!(raw["source"], "源 片.mp4");
    let second = Scratch::new();
    let copy = second.path("portable.wmstudio");
    fs::copy(&file, &copy).unwrap();
    fs::copy(&v.path, second.path("源 片.mp4")).unwrap();
    assert_eq!(
        Project::read(&copy).unwrap().locate(&copy),
        Some(second.path("源 片.mp4"))
    );
    let mut malformed = raw;
    malformed["source"] = serde_json::json!("../源 片.mp4");
    fs::write(&copy, serde_json::to_vec(&malformed).unwrap()).unwrap();
    assert!(Project::read(&copy).is_err());
    assert!(p.write(&v.path).is_err());
    assert_eq!(fs::read(&v.path).unwrap(), b"do not modify");
    let valid = serde_json::to_value(&p).unwrap();
    for field in [
        "/version",
        "/doc/selected",
        "/doc/layers/0/keys/1/time",
        "/doc/layers/0/area/w",
        "/doc/layers/0/mask/0",
        "/settings/quality",
    ] {
        let mut bad = valid.clone();
        *bad.pointer_mut(field).unwrap() = serde_json::json!(99999);
        fs::write(&file, serde_json::to_vec(&bad).unwrap()).unwrap();
        assert!(Project::read(&file).is_err(), "{field}");
    }
    fs::write(&file, b"bad json").unwrap();
    assert!(Project::read(&file).is_err());
}

fn position(n: usize) -> (usize, usize) {
    (8 + 2 * n, 20 + 2 * n.min(90 - n) / 4 * 2)
}
/// A moving high-contrast glyph on a low-contrast changing background.
fn sample(path: &Path) {
    let mut proc = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-n",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "gray",
            "-s",
            "320x180",
            "-r",
            "30",
            "-i",
            "pipe:0",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=48000:cl=stereo:d=3",
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-crf",
            "13",
            "-c:a",
            "aac",
        ])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = proc.stdin.take().unwrap();
    for n in 0..90 {
        let mut frame = vec![0u8; 320 * 180];
        for (i, p) in frame.iter_mut().enumerate() {
            *p = (35 + (i / 320 + i % 320 + n * 3) % 14) as u8;
        }
        let (x, y) = position(n);
        for j in 4..24 {
            for i in 5..35 {
                if i < 10 || j < 9 || ((18..24).contains(&i) && j > 12) || (i > 28 && j > 16) {
                    frame[(y + j) * 320 + x + i] = 243;
                }
            }
        }
        pipe.write_all(&frame).unwrap();
    }
    drop(pipe);
    assert!(proc.wait().unwrap().success());
}

#[test]
#[ignore = "Requires local FFmpeg and FFprobe with libx264"]
fn track_encoded_clip_preview_export_and_relink() {
    let s = Scratch::new();
    let input = s.path("移动 测试.mp4");
    sample(&input);
    let v = media::inspect(input.clone()).unwrap();
    let stop = Stop::default();
    let mut r = rect();
    let mut progress = 0.;
    let tr = tracking::track(&v, &r, 0., &stop, |p| progress = p).unwrap();
    assert!(!tr.lost && progress > 0.98);
    assert!(tr.keys.len() < 25, "{:?}", tr.keys);
    r.keys = tr.keys;
    for n in 0..90 {
        let (x, y) = position(n);
        let a = r.area_at(n as f64 / 30.);
        assert!(
            a.x.abs_diff(x) <= 2 && a.y.abs_diff(y) <= 2,
            "{n}: {a:?} vs {x},{y}"
        );
    }
    let mut selected = r.clone();
    selected.keys = vec![
        Keyframe::at(0., r.area_at(0.)),
        Keyframe::at(1., r.area_at(1.)),
    ];
    let segment = tracking::track(&v, &selected, 0., &stop, |_| {}).unwrap();
    assert!(segment.until < 1. && segment.until > 0.92);
    let later = tracking::track(&v, &r, 1., &stop, |_| {});
    assert!(later.is_ok() || r.keys.iter().any(|k| k.time > 1. && k.time < 1.07));
    println!("{} frames, {} position keys", 90, r.keys.len());
    for mode in [Mode::Fill, Mode::Light] {
        r.mode = mode;
        let plans = media::prepare(&v, &[r.clone()], &stop).unwrap();
        let out = s.path(&format!("修复-{mode:?}.mp4"));
        assert_eq!(
            media::export(&v, &plans, &out, 15, &stop, |_| {}).unwrap(),
            90
        );
        let result = media::inspect(out).unwrap();
        assert_eq!(result.audio_tracks, 1);
        let mut played = 0;
        if mode == Mode::Fill {
            media::play(&v, 1., Some(&plans), &stop, |t, orig, fixed| {
                let n = (t * v.fps).round() as usize;
                assert!((t * v.fps - n as f64).abs() < 1e-5);
                let (x, y) = position(n);
                let ix = ((y + 6) * v.w + x + 15) * 3;
                assert!(orig[ix] > 190 && fixed.unwrap()[ix] < 105, "playhead {t}");
                played += 1;
                if played >= 8 {
                    stop.store(true, Ordering::Release);
                }
            })
            .unwrap();
            assert_eq!(played, 8);
            stop.store(false, Ordering::Release);
        }
        for n in [0, 10, 24, 45, 60, 77, 89] {
            let t = n as f64 / 30.;
            let (x, y) = position(n);
            let ix = (y + 6) * 320 + x + 15;
            let mut raw = media::frame(&v, t).unwrap();
            assert!(raw[ix] > 185, "source n={n} luma={}", raw[ix]);
            let bg = raw[160 * 320 + 240];
            media::apply(&v, t, &mut raw, &plans);
            assert!(raw[ix] < 110, "preview {mode:?} n={n} luma={}", raw[ix]);
            assert_eq!(raw[160 * 320 + 240], bg);
            let encoded = media::frame(&result, t).unwrap();
            assert!(
                encoded[ix] < 115,
                "encoded {mode:?} n={n} luma={}",
                encoded[ix]
            );
        }
    }
    let mut doc = Document::default();
    doc.add(r);
    let mut p = Project::capture(&v, &doc, 1., Settings::default()).unwrap();
    p.source = s.path("missing").join("移动 测试.mp4");
    let source = p.locate(&s.path("编辑.wmstudio")).unwrap();
    assert_eq!(p.open_source(source).unwrap().path, input);
    stop.store(true, Ordering::Release);
    assert!(tracking::track(&v, &rect(), 0., &stop, |_| {}).is_err());
    stop.store(false, Ordering::Release);
    assert_eq!(
        tracking::track(&v, &rect(), 0., &stop, |_| stop
            .store(true, Ordering::Release))
        .err()
        .unwrap(),
        "已取消"
    );
}

#[test]
fn lost_target_trims_unkeyed_tail_and_preserves_later_manual_keys() {
    let mut layer = rect();
    let v = video();
    let segment = tracking::Track {
        keys: vec![
            Keyframe::at(0., layer.area),
            Keyframe {
                time: 1.,
                x: 76,
                y: 24,
            },
        ],
        lost: true,
        until: 1.,
    };
    assert!(segment.apply_to(&mut layer, &v).unwrap());
    assert!((layer.end - 31. / 30.).abs() < 1e-6);
    let mut keep = rect();
    let manual = Keyframe {
        time: 2.,
        x: 164,
        y: 40,
    };
    keep.set_key(manual, 0.01).unwrap();
    assert!(!segment.apply_to(&mut keep, &v).unwrap());
    assert_eq!(keep.end, v.duration);
    assert_eq!(keep.keys.last(), Some(&manual));
    let mut next = rect();
    let close = Keyframe {
        time: 1.002,
        x: 132,
        y: 40,
    };
    next.set_key(close, 0.01).unwrap();
    segment.apply_to(&mut next, &v).unwrap();
    assert_eq!(next.keys.last(), Some(&close));
}
