use crate::encoding::{devices, Control, Engine, Outcome, Settings};
use crate::repair::{Region, Repair};
use std::os::windows::process::CommandExt;
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
};
pub type Res<T> = Result<T, String>;
pub type Stop = Arc<AtomicBool>;
#[derive(Clone, Debug)]
pub struct Video {
    pub path: PathBuf,
    pub w: usize,
    pub h: usize,
    pub fps: f64,
    pub rate: String,
    pub duration: f64,
    pub hd: bool,
    pub copy_audio: bool,
    pub web_audio: bool,
    pub audio_tracks: u32,
    pub audio_rate: u32,
    pub sar: String,
}
impl Video {
    pub fn bytes(&self) -> usize {
        self.w * self.h * 3 / 2
    }
    pub fn last(&self) -> f64 {
        (self.duration - 1. / self.fps).max(0.)
    }
    fn filter(&self) -> String {
        format!(
            "scale={}:{}:out_range=tv:out_color_matrix={},format=yuv420p",
            self.w,
            self.h,
            if self.hd { "bt709" } else { "bt601" }
        )
    }
}
pub(crate) fn cmd(name: &str) -> Command {
    let local = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.join(format!("{name}.exe"))));
    let mut c = Command::new(
        local
            .filter(|s| s.is_file())
            .unwrap_or_else(|| PathBuf::from(name)),
    );
    c.creation_flags(0x08000000)
        .args(["-v", "error"])
        .stdin(Stdio::null());
    c
}
fn io(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound {
        "未找到 FFmpeg 或 FFprobe，请放在程序旁或加入 PATH".into()
    } else {
        e.to_string()
    }
}
fn err(b: &[u8]) -> String {
    String::from_utf8_lossy(b)
        .trim()
        .chars()
        .take(480)
        .collect()
}
fn run(c: &mut Command) -> Res<Vec<u8>> {
    let out = c.output().map_err(io)?;
    if !out.status.success() {
        return Err(format!("读取失败  {}", err(&out.stderr)));
    }
    Ok(out.stdout)
}
fn ratio(s: &str) -> Option<f64> {
    let (a, b) = s.split_once('/')?;
    let v = a.parse::<f64>().ok()? / b.parse::<f64>().ok()?;
    (v.is_finite() && v > 0.).then_some(v)
}
pub fn inspect(path: PathBuf) -> Res<Video> {
    if !path.is_file() {
        return Err("视频文件不存在".into());
    }
    let bytes = run(cmd("ffprobe")
        .args(["-show_streams", "-show_format", "-of", "json"])
        .arg(&path))?;
    let info: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let streams = info["streams"].as_array().ok_or("无法读取媒体信息")?;
    let s = streams
        .iter()
        .find(|s| s["codec_type"] == "video" && s["disposition"]["attached_pic"] != 1)
        .ok_or("文件中没有视频轨")?;
    let mut w = s["width"].as_u64().unwrap_or(0) as usize;
    let mut h = s["height"].as_u64().unwrap_or(0) as usize;
    let rotation = s["side_data_list"]
        .as_array()
        .and_then(|l| l.iter().find_map(|x| x["rotation"].as_i64()))
        .unwrap_or(0);
    let mut sar = s["sample_aspect_ratio"]
        .as_str()
        .unwrap_or("1:1")
        .to_string();
    if !sar
        .split_once(':')
        .is_some_and(|(a, b)| [a, b].iter().all(|v| v.parse::<u32>().is_ok_and(|n| n > 0)))
    {
        sar = "1:1".into();
    }
    if rotation.abs() % 180 == 90 {
        std::mem::swap(&mut w, &mut h);
        if let Some((a, b)) = sar.split_once(':') {
            sar = format!("{b}:{a}");
        }
    }
    w = (w + 1) & !1;
    h = (h + 1) & !1;
    if w < 8 || h < 8 || w * h > 40000000 {
        return Err("不支持此画面尺寸".into());
    }
    let duration = [&s["duration"], &info["format"]["duration"]]
        .into_iter()
        .find_map(|x| {
            x.as_str()?
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite() && *v > 0.)
        })
        .ok_or("无法读取视频时长")?;
    let raw = s["r_frame_rate"].as_str().unwrap_or("");
    let avg = s["avg_frame_rate"].as_str().unwrap_or("");
    let rate = if ratio(raw)
        .is_some_and(|r| r <= 240. && ratio(avg).is_none_or(|a| (r / a - 1.).abs() < 0.012))
    {
        raw
    } else {
        avg
    };
    let fps = ratio(rate)
        .filter(|r| *r <= 240.)
        .ok_or("无法识别视频帧率")?;
    let hd = match s["color_space"].as_str() {
        Some("bt709") => true,
        Some("smpte170m" | "bt470bg") => false,
        _ => h >= 720,
    };
    let copy_audio = streams
        .iter()
        .filter(|s| s["codec_type"] == "audio")
        .all(|s| {
            matches!(
                s["codec_name"].as_str(),
                Some("aac" | "mp3" | "alac" | "ac3" | "eac3")
            )
        });
    Ok(Video {
        path,
        w,
        h,
        fps,
        rate: rate.to_owned(),
        duration,
        hd,
        copy_audio,
        web_audio: streams
            .iter()
            .filter(|s| s["codec_type"] == "audio")
            .all(|s| matches!(s["codec_name"].as_str(), Some("opus" | "vorbis"))),
        audio_tracks: streams
            .iter()
            .filter(|s| s["codec_type"] == "audio")
            .count() as u32,
        audio_rate: streams
            .iter()
            .filter(|s| s["codec_type"] == "audio")
            .map(|s| {
                s["bit_rate"]
                    .as_str()
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(192000)
                    / 1000
            })
            .sum(),
        sar,
    })
}
pub fn frame(v: &Video, t: f64) -> Res<Vec<u8>> {
    let seek = t.clamp(0., v.last());
    for pos in [seek, (seek - 2. / v.fps).max(0.), 0.] {
        let data = run(cmd("ffmpeg")
            .args(["-ss", &format!("{pos:.6}"), "-i"])
            .arg(&v.path)
            .args([
                "-map",
                "0:V:0",
                "-frames:v",
                "1",
                "-vf",
                &v.filter(),
                "-f",
                "rawvideo",
                "pipe:1",
            ]))?;
        if data.len() == v.bytes() {
            return Ok(data);
        }
    }
    Err("未能读取这一帧".into())
}
pub fn rgb(v: &Video, frame: &[u8]) -> Vec<u8> {
    let mut out = vec![0; v.w * v.h * 3];
    let n = v.w * v.h;
    let (rv, gu, gv, bu) = if v.hd {
        (459, 55, 136, 541)
    } else {
        (409, 100, 208, 516)
    };
    for (i, p) in out.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let j = n + (i / v.w / 2) * (v.w / 2) + (i % v.w) / 2;
        let y = (frame[i] as i32 - 16) * 298 + 128;
        let u = frame[j] as i32 - 128;
        let b = frame[j + n / 4] as i32 - 128;
        for (d, a) in p
            .iter_mut()
            .zip([y + rv * b, y - gu * u - gv * b, y + bu * u])
        {
            *d = (a >> 8).clamp(0, 255) as u8;
        }
    }
    out
}
struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
/// Decode a bounded stream of luma samples. Frame numbers use the same CFR
/// grid as export. No frame cache is kept, even for a long tracking pass.
pub(crate) fn sample_luma(
    v: &Video,
    start: f64,
    end: f64,
    step: usize,
    mut consume: impl FnMut(f64, &[u8]) -> Res<bool>,
) -> Res<()> {
    let first = (start * v.fps - 1e-6).ceil().max(0.) as usize;
    let last =
        ((end * v.fps - 1e-6).ceil() as usize).min((v.duration * v.fps).round().max(1.) as usize);
    if first >= last {
        return Err("无法获取采样帧".into());
    }
    let count = (last - first).div_ceil(step);
    let seek = first as f64 / v.fps;
    let filter = format!(
        "fps={}:round=near,select='not(mod(n,{}))',{},extractplanes=y",
        v.rate,
        step,
        v.filter()
    );
    let mut child = Running(
        cmd("ffmpeg")
            .args(["-ss", &format!("{seek:.8}"), "-i"])
            .arg(&v.path)
            .args([
                "-map",
                "0:V:0",
                "-vf",
                &filter,
                "-fps_mode",
                "passthrough",
                "-frames:v",
                &count.to_string(),
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(io)?,
    );
    let errors = stderr(&mut child.0);
    let mut pipe = child.0.stdout.take().unwrap();
    let mut raw = vec![0; v.w * v.h];
    for i in 0..count {
        if pipe.read(&mut raw[..1]).map_err(io)? == 0 {
            break;
        }
        pipe.read_exact(&mut raw[1..]).map_err(io)?;
        if !consume((first + i * step) as f64 / v.fps, &raw)? {
            return Ok(());
        }
    }
    drop(pipe);
    if !child.0.wait().map_err(io)?.success() {
        return Err(format!("解码失败  {}", errors.join().unwrap_or_default()));
    }
    Ok(())
}

fn calibrate(v: &Video, r: &Region, ctl: &Control) -> Res<Repair> {
    ctl.checkpoint()?;
    r.validate(v.w, v.h, v.duration)?;
    let anchor = r.reference(v.w, v.h);
    let c = anchor.padded(v.w, v.h);
    let mut samples = vec![];
    if r.mode.is_text() && !r.keys.is_empty() {
        let end = r.end.min(r.start + 30.);
        let count = (96_000_000 / (c.w * c.h)).clamp(3, 90);
        let step = (((end - r.start) * v.fps / count as f64).ceil() as usize).max(1);
        sample_luma(v, r.start, end, step, |time, frame| {
            ctl.checkpoint()?;
            let a = r.area_at(time);
            let delta = [
                a.x as isize - anchor.x as isize,
                a.y as isize - anchor.y as isize,
            ];
            samples.push(crate::repair::sample(frame, v.w, c, delta));
            Ok(samples.len() < count)
        })?;
    } else if r.mode.is_text() {
        let sec = (r.end - r.start).min(30.);
        let num = (96000000 / (c.w * c.h)).clamp(3, 90);
        let rate = (num as f64 / sec).min(v.fps);
        let vf = format!(
            "fps={rate:.8}:round=up,{},crop={}:{}:{}:{},extractplanes=y",
            v.filter(),
            c.w,
            c.h,
            c.x,
            c.y
        );
        let mut f = Running(
            cmd("ffmpeg")
                .args([
                    "-ss",
                    &format!("{:.7}", r.start),
                    "-t",
                    &format!("{sec:.7}"),
                    "-i",
                ])
                .arg(&v.path)
                .args([
                    "-map",
                    "0:V:0",
                    "-vf",
                    &vf,
                    "-frames:v",
                    &num.to_string(),
                    "-f",
                    "rawvideo",
                    "pipe:1",
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(io)?,
        );
        let mut pipe = f.0.stdout.take().unwrap();
        for _ in 0..num {
            ctl.checkpoint()?;
            let mut b = vec![0; c.w * c.h];
            if pipe.read_exact(&mut b).is_err() {
                break;
            }
            samples.push(b);
        }
        drop(pipe);
        if !f.0.wait().map_err(io)?.success() {
            return Err("多帧采样失败，请检查视频或切换到区域填补".into());
        }
    }
    ctl.checkpoint()?;
    Repair::calibrate(r.clone(), v.w, v.h, &samples)
}
pub fn prepare(v: &Video, regions: &[Region], stop: &Stop) -> Res<Vec<Repair>> {
    prepare_control(
        v,
        regions,
        &Control {
            stop: stop.clone(),
            ..Default::default()
        },
    )
}
pub fn prepare_control(v: &Video, regions: &[Region], ctl: &Control) -> Res<Vec<Repair>> {
    regions
        .iter()
        .enumerate()
        .filter(|(_, r)| r.enabled)
        .map(|(i, r)| calibrate(v, r, ctl).map_err(|e| format!("区域 {}  {e}", i + 1)))
        .collect()
}
pub fn apply(v: &Video, t: f64, frame: &mut [u8], plans: &[Repair]) {
    // Opaque redactions must survive overlapping repairs, regardless of draw order.
    for blackout in [false, true] {
        for p in plans {
            if (p.region.mode == crate::repair::Mode::Black) == blackout {
                p.apply(frame, v.w, v.h, t);
            }
        }
    }
}
fn stderr(c: &mut Child) -> thread::JoinHandle<String> {
    let mut pipe = c.stderr.take().unwrap();
    thread::spawn(move || {
        let mut buf = Vec::new();
        let mut block = [0; 4096];
        while let Ok(n) = pipe.read(&mut block) {
            if n == 0 {
                break;
            }
            if buf.len() < 8192 {
                buf.extend_from_slice(&block[..n]);
            }
        }
        err(&buf)
    })
}
static NEXT_PART: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
struct PartialFile(PathBuf);
impl Drop for PartialFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
// Move within the output directory without replacing a file created by another process.
fn commit_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    let wide = |path: &Path| {
        path.as_os_str()
            .encode_wide()
            .chain([0])
            .collect::<Vec<_>>()
    };
    let (src, dst) = (wide(src), wide(dst));
    // SAFETY: both UTF-16 buffers are NUL-terminated and live until the synchronous call returns.
    if unsafe { windows_sys::Win32::Storage::FileSystem::MoveFileW(src.as_ptr(), dst.as_ptr()) }
        == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
pub fn export(
    v: &Video,
    plans: &[Repair],
    dest: &Path,
    crf: u8,
    stop: &Stop,
    progress: impl Fn(f32),
) -> Res<usize> {
    let opt = Settings {
        quality: crf,
        engine: Engine::Cpu,
        ..Settings::default()
    };
    export_with(
        v,
        plans,
        dest,
        &opt,
        &Control {
            stop: stop.clone(),
            ..Default::default()
        },
        |n, _| progress(n),
    )
    .map(|r| r.frames)
}
pub fn export_with(
    v: &Video,
    plans: &[Repair],
    dest: &Path,
    opt: &Settings,
    ctl: &Control,
    progress: impl Fn(f32, Engine),
) -> Res<Outcome> {
    ctl.checkpoint()?;
    opt.validate()?;
    let (w, h) = opt.dimensions(v);
    if w * h > 40_000_000 {
        return Err("目标分辨率过大".into());
    }
    let engine = if opt.engine == Engine::Cpu {
        Engine::Cpu
    } else {
        devices().choose(opt.codec, opt.engine)
    };
    let fallback = (opt.engine != Engine::Auto && engine != opt.engine)
        .then(|| format!("{} 不可用，已改用 CPU", opt.engine.label()));
    let run = |e| {
        progress(0., e);
        export_once(v, plans, dest, opt, ctl, e, |f| progress(f, e))
    };
    match run(engine) {
        Ok(frames) => Ok(Outcome {
            frames,
            engine,
            fallback,
        }),
        Err(e) if engine != Engine::Cpu && e.starts_with("编码失败") => {
            ctl.checkpoint()?;
            let frames = run(Engine::Cpu)
                .map_err(|cpu| format!("{} 失败，CPU 重试也失败。{cpu}", engine.label()))?;
            Ok(Outcome {
                frames,
                engine: Engine::Cpu,
                fallback: Some(e),
            })
        }
        Err(e) => Err(e),
    }
}
fn export_once(
    v: &Video,
    plans: &[Repair],
    dest: &Path,
    opt: &Settings,
    ctl: &Control,
    engine: Engine,
    progress: impl Fn(f32),
) -> Res<usize> {
    ctl.checkpoint()?;
    if dest.exists() {
        return Err("文件已存在，请换一个文件名，以免覆盖原文件".into());
    }
    if plans.is_empty() {
        return Err("请先在画面上框选水印".into());
    }
    let part = dest.with_file_name(format!(
        ".clean-{}-{}-{}.{}",
        std::process::id(),
        NEXT_PART.fetch_add(1, Ordering::Relaxed),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        opt.format.ext()
    ));
    if part.exists() {
        return Err("临时文件名冲突，请重试".into());
    }
    let tmp = PartialFile(part);
    let mut dec = Running(
        cmd("ffmpeg")
            .args(["-xerror", "-i"])
            .arg(&v.path)
            .args([
                "-map",
                "0:V:0",
                "-vf",
                &format!("{},fps={}:round=near", v.filter(), v.rate),
                "-frames:v",
                &((v.fps * v.duration).round().max(1.) as u64).to_string(),
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(io)?,
    );
    let de = stderr(&mut dec.0);
    let mut enc = cmd("ffmpeg");
    enc.args([
        "-n",
        "-f",
        "rawvideo",
        "-pixel_format",
        "yuv420p",
        "-video_size",
        &format!("{}x{}", v.w, v.h),
        "-framerate",
        &v.rate,
        "-i",
        "pipe:0",
        "-i",
    ])
    .arg(&v.path)
    .args([
        "-map",
        "0:v:0",
        "-color_range",
        "tv",
        "-colorspace",
        if v.hd { "bt709" } else { "smpte170m" },
    ]);
    if v.hd {
        enc.args(["-color_primaries", "bt709", "-color_trc", "bt709"]);
    }
    opt.configure(&mut enc, v, engine);
    let mut enc = Running(
        enc.arg(&tmp.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(io)?,
    );
    let ee = stderr(&mut enc.0);
    let mut input = dec.0.stdout.take().unwrap();
    let mut output = enc.0.stdin.take().unwrap();
    let mut frame = vec![0; v.bytes()];
    let mut count = 0;
    loop {
        ctl.checkpoint()?;
        if input.read(&mut frame[..1]).map_err(io)? == 0 {
            break;
        }
        input.read_exact(&mut frame[1..]).map_err(io)?;
        apply(v, count as f64 / v.fps, &mut frame, plans);
        if output.write_all(&frame).is_err() {
            drop(output);
            let _ = enc.0.wait();
            return Err(format!("编码失败  {}", ee.join().unwrap_or_default()));
        }
        count += 1;
        if count % 3 == 0 {
            progress((count as f64 / (v.fps * v.duration)).min(0.995) as f32);
        }
    }
    drop(output);
    drop(input);
    if !dec.0.wait().map_err(io)?.success() || count == 0 {
        return Err(format!("解码失败  {}", de.join().unwrap_or_default()));
    }
    if !enc.0.wait().map_err(io)?.success() {
        return Err(format!("编码失败  {}", ee.join().unwrap_or_default()));
    }
    ctl.checkpoint()?;
    if dest.exists() {
        return Err("输出文件已存在，请换名导出".into());
    }
    commit_file(&tmp.0, dest).map_err(io)?;
    Ok(count)
}

/// Silent review stream. Only one pending preview frame can be queued by the UI.
pub fn play(
    v: &Video,
    start: f64,
    plans: Option<&[Repair]>,
    stop: &Stop,
    mut callback: impl FnMut(f64, Vec<u8>, Option<Vec<u8>>),
) -> Res<()> {
    // Keep the displayed timestamp on the same source frame as the moving
    // repair, even when the preview drops frames to stay under 18 fps.
    let step = (v.fps / 18.).max(1.);
    let filter = format!(
        "fps={}:round=near,select='eq(n,round(selected_n*{step:.12}))',{}",
        v.rate,
        v.filter()
    );
    let mut dec = Running(
        cmd("ffmpeg")
            .args(["-ss", &format!("{start:.7}"), "-i"])
            .arg(&v.path)
            .args([
                "-map",
                "0:V:0",
                "-vf",
                &filter,
                "-fps_mode",
                "passthrough",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(io)?,
    );
    let mut pipe = dec.0.stdout.take().unwrap();
    let mut data = vec![0; v.bytes()];
    let mut tick = 0usize;
    let mut begin = std::time::Instant::now();
    while !stop.load(Ordering::Relaxed) {
        if pipe.read(&mut data[..1]).map_err(io)? == 0 {
            if !dec.0.wait().map_err(io)?.success() {
                return Err("播放失败，请检查视频文件".into());
            }
            break;
        }
        pipe.read_exact(&mut data[1..]).map_err(io)?;
        if tick == 0 {
            begin = std::time::Instant::now();
        }
        let offset = (tick as f64 * step).round() / v.fps;
        tick += 1;
        let t = start + offset;
        if t > v.duration {
            break;
        }
        if offset + 0.1 < begin.elapsed().as_secs_f64() {
            continue;
        }
        let original = rgb(v, &data);
        let fixed = plans.map(|p| {
            apply(v, t, &mut data, p);
            rgb(v, &data)
        });
        while begin.elapsed().as_secs_f64() < offset && !stop.load(Ordering::Relaxed) {
            thread::sleep(std::time::Duration::from_millis(4));
        }
        if !stop.load(Ordering::Relaxed) {
            callback(t, original, fixed);
        }
    }
    Ok(())
}
