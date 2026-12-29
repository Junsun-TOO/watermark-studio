//! Export options and live FFmpeg encoder tests. No driver installation or system changes.
use crate::media::{cmd, Res, Stop, Video};
use serde::{Deserialize, Serialize};
use std::{
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, OnceLock,
    },
    time::{Duration, Instant},
};

macro_rules! choice {
    ($name:ident,$($item:ident=>$title:literal),+) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
        pub enum $name{$($item),+}
        impl $name{
            pub const ALL:&'static [Self]=&[$(Self::$item),+];
            pub fn label(self)->&'static str{match self{$(Self::$item=>$title),+}}
        }
    }
}
choice!(Container,Mp4=>"MP4",Mkv=>"MKV",Mov=>"MOV",Webm=>"WebM");
choice!(Codec,Avc=>"H.264",Hevc=>"H.265",Av1=>"AV1");
choice!(Engine,Auto=>"自动选择",Nvenc=>"NVIDIA NVENC",QuickSync=>"Intel QSV",Amf=>"AMD AMF",Cpu=>"CPU 软件编码");
choice!(Audio,Keep=>"保留原音频",Encode=>"重新编码",Mute=>"移除音频");
impl Container {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Mov => "mov",
            Self::Webm => "webm",
        }
    }
    pub fn allows(self, c: Codec) -> bool {
        match self {
            Self::Webm => c == Codec::Av1,
            Self::Mov => c != Codec::Av1,
            _ => true,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub format: Container,
    pub codec: Codec,
    pub engine: Engine,
    pub audio: Audio,
    pub quality: u8,
    pub bitrate: Option<u32>,
    pub short_side: u32,
    pub fps: u32,
    pub audio_kbps: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            format: Container::Mp4,
            codec: Codec::Avc,
            engine: Engine::Auto,
            audio: Audio::Keep,
            quality: 18,
            bitrate: None,
            short_side: 0,
            fps: 0,
            audio_kbps: 192,
        }
    }
}
impl Settings {
    pub fn dimensions(&self, v: &Video) -> (usize, usize) {
        if self.short_side == 0 {
            return (v.w, v.h);
        }
        let s = self.short_side as usize;
        let even = |x: usize, base: usize| ((s * x + base) / (2 * base)).max(1) * 2;
        if v.w >= v.h {
            (even(v.w, v.h), s)
        } else {
            (s, even(v.h, v.w))
        }
    }
    pub fn validate(&self) -> Res<()> {
        if !self.format.allows(self.codec)
            || !(1..=50).contains(&self.quality)
            || self.bitrate.is_some_and(|v| !(100..=200000).contains(&v))
            || !matches!(self.short_side, 0 | 480 | 720 | 1080 | 1440 | 2160)
            || !matches!(self.fps, 0 | 24 | 25 | 30 | 50 | 60)
            || !(64..=320).contains(&self.audio_kbps)
        {
            return Err("导出参数不兼容，请检查格式、编码和画质".into());
        }
        Ok(())
    }
    pub fn estimate_mb(&self, v: &Video) -> Option<f64> {
        let audio = if self.audio == Audio::Mute {
            0
        } else if self.audio == Audio::Keep && v.copy_audio && self.format != Container::Webm {
            v.audio_rate
        } else {
            v.audio_tracks * self.audio_kbps
        };
        Some((self.bitrate? as f64 + audio as f64) * v.duration / 8000.)
    }
    pub fn configure(&self, cmd: &mut Command, v: &Video, e: Engine) {
        let mut filters = vec![];
        let (w, h) = self.dimensions(v);
        if (w, h) != (v.w, v.h) {
            filters.push(format!("scale={w}:{h}:flags=lanczos"));
        }
        filters.push(format!("setsar={}", v.sar.replace(':', "/")));
        if self.fps > 0 {
            filters.push(format!("fps={}", self.fps));
        }
        if e == Engine::QuickSync {
            filters.push("format=nv12".into());
        }
        cmd.args(["-vf", &filters.join(",")]);
        self.video_args(cmd, e);
        if matches!(self.format, Container::Mp4 | Container::Mov) {
            cmd.args(["-movflags", "+faststart"]);
            if self.codec == Codec::Hevc {
                cmd.args(["-tag:v", "hvc1"]);
            }
        }
        if self.audio == Audio::Mute {
            cmd.arg("-an");
        } else {
            cmd.args(["-map", "1:a?"]);
            let copy = self.audio == Audio::Keep
                && match self.format {
                    Container::Webm => v.web_audio,
                    Container::Mkv => v.copy_audio || v.web_audio,
                    _ => v.copy_audio,
                };
            if copy {
                cmd.args(["-c:a", "copy"]);
            } else {
                cmd.args([
                    "-c:a",
                    if self.format == Container::Webm {
                        "libopus"
                    } else {
                        "aac"
                    },
                    "-b:a",
                    &format!("{}k", self.audio_kbps),
                ]);
            }
        }
    }
    pub fn video_args(&self, c: &mut Command, e: Engine) {
        let q = self.quality.to_string();
        c.args(["-c:v", &encoder(self.codec, e)]);
        match e {
            Engine::Nvenc => {
                c.args(["-preset", "p4"]);
                if self.bitrate.is_none() {
                    c.args(["-rc", "vbr", "-cq", &q, "-b:v", "0"]);
                }
            }
            Engine::QuickSync => {
                c.args(["-preset", "medium"]);
                if self.bitrate.is_none() {
                    c.args(["-global_quality", &q]);
                }
            }
            Engine::Amf => {
                c.args(["-quality", "balanced"]);
                if self.bitrate.is_none() {
                    if self.codec == Codec::Av1 {
                        c.args(["-rc", "qvbr", "-qvbr_quality_level", &q]);
                    } else {
                        c.args(["-rc", "cqp", "-qp_i", &q, "-qp_p", &q]);
                    }
                }
            }
            _ => {
                c.args([
                    "-preset",
                    if self.codec == Codec::Av1 {
                        "10"
                    } else {
                        "veryfast"
                    },
                ]);
                if self.bitrate.is_none() {
                    c.args(["-crf", &q]);
                }
                if self.codec == Codec::Hevc {
                    c.args(["-x265-params", "log-level=error:pools=4"]);
                }
                if self.codec == Codec::Av1 {
                    c.args(["-svtav1-params", "lp=4"]);
                }
            }
        }
        if let Some(b) = self.bitrate {
            c.args(["-b:v", &format!("{b}k")]);
        }
    }
}
pub fn encoder(codec: Codec, e: Engine) -> String {
    let prefix = match codec {
        Codec::Avc => "h264",
        Codec::Hevc => "hevc",
        Codec::Av1 => "av1",
    };
    let suffix = match e {
        Engine::Nvenc => "nvenc",
        Engine::QuickSync => "qsv",
        Engine::Amf => "amf",
        _ => {
            return match codec {
                Codec::Avc => "libx264",
                Codec::Hevc => "libx265",
                Codec::Av1 => "libsvtav1",
            }
            .into()
        }
    };
    format!("{prefix}_{suffix}")
}

#[derive(Clone, Debug)]
pub struct Device {
    pub codec: Codec,
    pub engine: Engine,
    pub error: Option<String>,
}
#[derive(Default, Debug)]
pub struct Devices(pub Vec<Device>);
impl Devices {
    pub fn detect() -> Self {
        let mut found = vec![];
        for &e in &[Engine::Nvenc, Engine::QuickSync, Engine::Amf] {
            for &codec in Codec::ALL {
                let error = probe(codec, e).err();
                found.push(Device {
                    codec,
                    engine: e,
                    error,
                });
            }
        }
        Self(found)
    }
    pub fn choose(&self, c: Codec, e: Engine) -> Engine {
        if e == Engine::Cpu {
            return e;
        }
        self.0
            .iter()
            .find(|r| r.codec == c && r.error.is_none() && (e == Engine::Auto || r.engine == e))
            .map_or(Engine::Cpu, |r| r.engine)
    }
}
pub static DEVICES: OnceLock<Devices> = OnceLock::new();
pub fn devices() -> &'static Devices {
    DEVICES.get_or_init(Devices::detect)
}
fn probe(codec: Codec, engine: Engine) -> Res<()> {
    let mut c = cmd("ffmpeg");
    c.args([
        "-f",
        "lavfi",
        "-i",
        "color=s=640x360:r=30:d=0.15",
        "-frames:v",
        "3",
    ]);
    if engine == Engine::QuickSync {
        c.args(["-vf", "format=nv12"]);
    }
    Settings {
        codec,
        ..Settings::default()
    }
    .video_args(&mut c, engine);
    let mut child = c
        .args(["-f", "null", "-"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    while child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if start.elapsed() > Duration::from_secs(6) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("试编码超时".into());
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(err
            .lines()
            .next()
            .unwrap_or("试编码失败")
            .chars()
            .take(180)
            .collect())
    }
}
#[derive(Clone, Default)]
pub struct Control {
    pub stop: Stop,
    pub pause: Arc<AtomicBool>,
}
impl Control {
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Release);
    }
    pub fn paused(&self) -> bool {
        self.pause.load(Ordering::Acquire)
    }
    pub fn checkpoint(&self) -> Res<()> {
        loop {
            if self.stop.load(Ordering::Acquire) {
                return Err("已取消".into());
            }
            if !self.paused() {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(45));
        }
    }
}
#[derive(Clone, Debug)]
pub struct Outcome {
    pub frames: usize,
    pub engine: Engine,
    pub fallback: Option<String>,
}
