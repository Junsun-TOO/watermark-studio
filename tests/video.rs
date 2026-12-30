use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
use watermark_studio::{media::*, repair::*};
#[test]
#[ignore = "Set TEST_VIDEO, TEST_AREA and TEST_OUT for a local FFmpeg round trip"]
fn round_trip() {
    let input = std::env::var("TEST_VIDEO").unwrap();
    let out = PathBuf::from(std::env::var("TEST_OUT").unwrap());
    let area: Vec<usize> = std::env::var("TEST_AREA")
        .unwrap()
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    let v = inspect(input.into()).unwrap();
    println!("{v:?}");
    let stop = Arc::new(AtomicBool::new(false));
    let r = Region {
        mask: None,
        block: default_block(),
        enabled: true,
        area: Area {
            x: area[0],
            y: area[1],
            w: area[2],
            h: area[3],
        },
        mode: if std::env::var("FILL").is_ok() {
            Mode::Fill
        } else {
            Mode::Light
        },
        start: 0.,
        end: v.duration,
        keys: vec![],
        hold: false,
    };
    let p = prepare(&v, &[r], &stop).unwrap();
    let t = v.duration / 2.;
    let mut f = frame(&v, t).unwrap();
    let before = f.clone();
    apply(&v, t, &mut f, &p);
    assert_ne!(before, f);
    assert_eq!(rgb(&v, &f).len(), v.w * v.h * 3);
    let aborted = out.with_extension("cancelled.mp4");
    assert!(export(&v, &p, &aborted, 16, &stop, |_| stop
        .store(true, Ordering::Relaxed))
    .is_err());
    assert!(!aborted.exists());
    stop.store(false, Ordering::Relaxed);
    let frames = export(&v, &p, &out, 16, &stop, |_| {}).unwrap();
    println!("{frames} frames");
    assert!(export(&v, &p, &out, 16, &stop, |_| {}).is_err());
    let result = inspect(out).unwrap();
    assert_eq!((v.w, v.h), (result.w, result.h));
    assert!((result.duration - v.duration).abs() < 2. / v.fps);
}

#[test]
#[ignore = "Requires FFmpeg with lavfi, ffprobe and libx264"]
fn brush_hole_and_time_range_survive_encoding() {
    use watermark_studio::editor::Document;
    let folder = std::env::temp_dir().join(format!(
        "净影 画笔测试-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    std::fs::create_dir_all(&folder).unwrap();
    let input = folder.join("原始.mp4");
    let output = folder.join("结果.mp4");
    let status=std::process::Command::new("ffmpeg").args(["-v","error","-f","lavfi","-i","color=black:s=320x180:r=24:d=2,drawbox=x=68:y=78:w=12:h=12:color=white:t=fill,drawbox=x=136:y=78:w=12:h=12:color=white:t=fill,drawbox=x=208:y=78:w=12:h=12:color=white:t=fill","-an","-c:v","libx264"]).arg(&input).status().unwrap();
    assert!(status.success());
    let video = inspect(input.clone()).unwrap();
    let mut doc = Document::default();
    doc.stroke(
        &[[64, 84], [165, 84]],
        14,
        false,
        [320, 180],
        video.duration,
    )
    .unwrap();
    doc.stroke(&[[142, 84]], 11, true, [320, 180], video.duration)
        .unwrap();
    doc.layers[0].start = 0.5;
    doc.layers[0].end = 1.5;
    let mut off = Region::rect(
        Area {
            x: 196,
            y: 68,
            w: 40,
            h: 32,
        },
        2.,
        Mode::Fill,
    );
    off.enabled = false;
    doc.add(off);
    let stop = Arc::new(AtomicBool::new(false));
    let plans = prepare(&video, &doc.layers, &stop).unwrap();
    assert_eq!(plans.len(), 1);
    assert_eq!(
        export(&video, &plans, &output, 16, &stop, |_| {}).unwrap(),
        48
    );
    let result = inspect(output.clone()).unwrap();
    for t in [0.25, 0.5, 1., 1.5, 1.75] {
        let data = frame(&result, t).unwrap();
        assert_eq!(data[84 * 320 + 74] < 50, (0.5..1.5).contains(&t), "at {t}");
        assert!(
            data[84 * 320 + 142] > 215,
            "erased pixels must remain untouched at {t}"
        );
        assert!(data[84 * 320 + 214] > 215, "disabled region at {t}");
    }
    std::fs::remove_file(input).unwrap();
    std::fs::remove_file(output).unwrap();
    std::fs::remove_dir(folder).unwrap();
}
