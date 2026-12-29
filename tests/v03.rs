use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant, SystemTime},
};
use watermark_studio::{
    encoding::*,
    media::{self, Video},
    queue::*,
    repair::{Area, Mode, Region},
};

fn scratch() -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "净影 V03-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&d).unwrap();
    d
}
fn sample(p: &Path, size: &str) {
    assert!(Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-n",
            "-f",
            "lavfi",
            "-i",
            &format!("testsrc2=size={size}:duration=1.5:rate=30"),
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=48000:cl=stereo:d=1.5",
            "-c:v",
            "libx264",
            "-c:a",
            "aac"
        ])
        .arg(p)
        .status()
        .unwrap()
        .success());
}
fn region(v: &Video) -> Region {
    Region::rect(
        Area {
            x: 20,
            y: 30,
            w: 60,
            h: 44,
        },
        v.duration,
        Mode::Fill,
    )
}
fn wait(q: &mut Queue) {
    let start = Instant::now();
    while q.started {
        q.tick();
        thread::sleep(Duration::from_millis(10));
        assert!(start.elapsed() < Duration::from_secs(90), "queue timeout");
    }
}
fn streams(p: &Path) -> Vec<serde_json::Value> {
    let out = Command::new("ffprobe")
        .args(["-v", "error", "-show_streams", "-of", "json"])
        .arg(p)
        .output()
        .unwrap();
    assert!(out.status.success());
    serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()["streams"]
        .as_array()
        .unwrap()
        .clone()
}
#[test]
fn presets_and_constraints() {
    let mut c = Config::default();
    for name in [
        "../foo",
        "CON",
        "{missing}",
        "x\\y",
        "空<格",
        "NUL.mp4",
        "  ",
        "...",
    ] {
        c.pattern = name.into();
        assert!(c.name(Path::new("test.mp4"), 0).is_err());
    }
    c.pattern = "{n} {name}".into();
    assert_eq!(
        c.name(Path::new("目录/中文.mp4"), 6).unwrap(),
        "007 中文.mp4"
    );
    c.settings.format = Container::Webm;
    assert!(c.settings.validate().is_err());
    c.settings.codec = Codec::Av1;
    assert!(c.settings.validate().is_ok());
    c.settings.format = Container::Mov;
    assert!(c.settings.validate().is_err());
    let d = Devices(vec![
        Device {
            codec: Codec::Avc,
            engine: Engine::Nvenc,
            error: Some("probe failed".into()),
        },
        Device {
            codec: Codec::Avc,
            engine: Engine::QuickSync,
            error: None,
        },
    ]);
    assert_eq!(d.choose(Codec::Avc, Engine::Auto), Engine::QuickSync);
    assert_eq!(d.choose(Codec::Avc, Engine::Nvenc), Engine::Cpu);
    assert_eq!(d.choose(Codec::Av1, Engine::Auto), Engine::Cpu);
}
#[test]
fn lock_recovery_and_no_autorun() {
    let d = scratch();
    let file = d.join("queue.json");
    let mut q = Queue::new(Some(file.clone()));
    q.add(vec![d.join("a.mp4")]);
    q.data.items[0].status = State::Running;
    q.save();
    let second = Queue::new(Some(file.clone()));
    assert!(second.warning.is_some());
    drop(second);
    drop(q);
    let mut recovered = Queue::new(Some(file));
    recovered.tick();
    assert!(!recovered.started);
    assert_eq!(recovered.count(State::Waiting), 1);
    drop(recovered);
    fs::remove_dir_all(d).unwrap();
}
#[test]
#[ignore = "Requires local FFmpeg and FFprobe"]
fn queue_lifecycle() {
    let d = scratch();
    let dir = d.join("导入");
    fs::create_dir(&dir).unwrap();
    let src = dir.join("a.mp4");
    let dst = dir.join("b.mp4");
    sample(&src, "480x320");
    sample(&dst, "320x480");
    let v = media::inspect(src.clone()).unwrap();
    let mut r = region(&v);
    let mut mask = vec![1; r.area.w * r.area.h];
    mask[0] = 0;
    r.mask = Some(mask.into());
    r.start = 0.25;
    r.end = 1.;
    let tpl = Template::capture(&v, &[r]).unwrap();
    let mut other = media::inspect(dst).unwrap();
    other.duration = 3.;
    let a = tpl.adapt(&other, true).unwrap();
    assert_eq!((a[0].start, a[0].end), (0.5, 2.));
    assert_eq!(a[0].area.w, 40);
    assert_eq!(a[0].mask.as_ref().unwrap().len(), a[0].area.w * a[0].area.h);
    assert_eq!(tpl.adapt(&other, false).unwrap()[0].end, 1.);
    let missing = dir.join("c.mp4");
    let existing = d.join("成片.mp4");
    fs::write(&existing, b"keep").unwrap();
    let file = d.join("queue.json");
    let mut q = Queue::new(Some(file.clone()));
    assert_eq!(q.add(vec![dir, src.clone(), missing.clone()]), 3);
    q.data.config = Config {
        template: Some(tpl),
        parallel: 2,
        folder: Some(d.clone()),
        pattern: "成片".into(),
        settings: Settings {
            engine: Engine::Cpu,
            ..Settings::default()
        },
        ..Config::default()
    };
    q.begin().unwrap();
    assert_eq!(q.active(), 2);
    assert_ne!(q.data.items[0].dest, q.data.items[1].dest);
    q.pause(None, true);
    thread::sleep(Duration::from_millis(120));
    q.tick();
    assert!(q.paused_item(1) && q.paused_item(2));
    q.cancel(Some(1));
    q.pause(None, false);
    wait(&mut q);
    println!("first pass: {:?}", q.data.items);
    assert_eq!(q.count(State::Complete), 1);
    assert_eq!(q.count(State::Cancelled), 1);
    assert_eq!(q.count(State::Failed), 1);
    fs::copy(&src, missing).unwrap();
    q.retry(None);
    q.retry(Some(1));
    q.begin().unwrap();
    q.shutdown();
    wait(&mut q);
    drop(q);
    let mut q = Queue::new(Some(file));
    assert_eq!(q.count(State::Waiting), 2);
    assert!(!q.started);
    q.begin().unwrap();
    wait(&mut q);
    assert_eq!(q.count(State::Complete), 3);
    for t in &q.data.items {
        assert!(media::inspect(t.dest.clone().unwrap()).is_ok());
    }
    assert_eq!(fs::read(existing).unwrap(), b"keep");
    assert!(!fs::read_dir(&d).unwrap().any(|f| f
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with(".clean-")));
    drop(q);
    fs::remove_dir_all(d).unwrap();
}
#[test]
#[ignore = "Requires FFmpeg with libx264, libx265, libsvtav1, libopus"]
fn output_matrix() {
    let d = scratch();
    let src = d.join("有声 视频.mp4");
    sample(&src, "640x360");
    let v = media::inspect(src).unwrap();
    let ctl = Control::default();
    let plans = media::prepare_control(&v, &[region(&v)], &ctl).unwrap();
    println!("probes: {:?}", devices().0);
    for (format, codec, audio, engine, expected) in [
        (
            Container::Mp4,
            Codec::Avc,
            Audio::Keep,
            Engine::Auto,
            "h264",
        ),
        (
            Container::Mov,
            Codec::Hevc,
            Audio::Mute,
            Engine::Auto,
            "hevc",
        ),
        (
            Container::Mkv,
            Codec::Hevc,
            Audio::Encode,
            Engine::Cpu,
            "hevc",
        ),
        (
            Container::Webm,
            Codec::Av1,
            Audio::Encode,
            Engine::Cpu,
            "av1",
        ),
        (
            Container::Mkv,
            Codec::Avc,
            Audio::Mute,
            Engine::Nvenc,
            "h264",
        ),
    ] {
        let opt = Settings {
            format,
            codec,
            engine,
            audio,
            short_side: 480,
            fps: 24,
            bitrate: if audio == Audio::Mute {
                Some(1200)
            } else {
                None
            },
            ..Settings::default()
        };
        let out = d.join(format!("out-{expected}.{}", format.ext()));
        let result = media::export_with(&v, &plans, &out, &opt, &ctl, |_, _| {}).unwrap();
        println!(
            "{format:?} {codec:?} {audio:?} -> {:?}, fallback={:?}",
            result.engine, result.fallback
        );
        let tracks = streams(&out);
        assert_eq!(tracks[0]["codec_name"], expected);
        assert_eq!(tracks.len(), if audio == Audio::Mute { 1 } else { 2 });
        if audio != Audio::Mute {
            assert_eq!(
                tracks[1]["codec_name"],
                if format == Container::Webm {
                    "opus"
                } else {
                    "aac"
                }
            );
        }
        let check = media::inspect(out).unwrap();
        assert_eq!((check.w, check.h), (854, 480));
        assert_eq!(check.fps, 24.);
        assert!((check.duration - v.duration).abs() < 0.1);
    }
    fs::remove_dir_all(d).unwrap();
}
