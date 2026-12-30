//! Small, versioned sidecar projects. They reference a source and never embed media.
use crate::{
    editor::Document,
    encoding::Settings,
    media::{self, Res, Video},
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const FORMAT: u32 = 1;
const MAX_BYTES: u64 = 64 * 1024 * 1024;
const CORRUPT: &str = "工程文件损坏或格式无效";
const LARGE: &str = "工程文件超过 64 MB，请减少选区或笔画";
pub const EXTENSION: &str = "wmstudio";

pub fn is_project(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Project {
    version: u32,
    pub source: PathBuf,
    width: usize,
    height: usize,
    duration: f64,
    fps: f64,
    pub time: f64,
    pub doc: Document,
    pub settings: Settings,
}
impl Project {
    pub fn capture(v: &Video, doc: &Document, time: f64, settings: Settings) -> Res<Self> {
        let project = Self {
            version: FORMAT,
            source: std::path::absolute(&v.path).map_err(|e| e.to_string())?,
            width: v.w,
            height: v.h,
            duration: v.duration,
            fps: v.fps,
            time: time.clamp(0., v.last()),
            doc: doc.clone(),
            settings,
        };
        project.validate()?;
        Ok(project)
    }
    fn validate(&self) -> Res<()> {
        if self.version != FORMAT {
            return Err("此工程版本不受支持".into());
        }
        if self.width < 8
            || self.height < 8
            || (self.width | self.height) & 1 != 0
            || self
                .width
                .checked_mul(self.height)
                .is_none_or(|n| n > 40_000_000)
            || !self.duration.is_finite()
            || self.duration <= 0.
            || !self.fps.is_finite()
            || self.fps <= 0.
            || self.fps > 240.
            || !self.time.is_finite()
            || self.time < 0.
            || self.time > self.duration
            || self.source.file_name().is_none()
            || !self.source.is_absolute()
            || is_project(&self.source)
            || self
                .doc
                .selected
                .is_some_and(|i| i >= self.doc.layers.len())
        {
            return Err(CORRUPT.into());
        }
        self.settings.validate()?;
        for r in &self.doc.layers {
            r.validate(self.width, self.height, self.duration)?;
        }
        Ok(())
    }
    pub fn read(path: &Path) -> Res<Self> {
        let file = File::open(path).map_err(|e| format!("无法读取工程 · {e}"))?;
        let mut data = vec![];
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut data)
            .map_err(|e| e.to_string())?;
        if data.len() as u64 > MAX_BYTES {
            return Err(LARGE.into());
        }
        let mut this: Self = serde_json::from_slice(&data).map_err(|_| CORRUPT.to_owned())?;
        if !this.source.is_absolute() {
            // The only relative form we write is a sibling filename. Never
            // resolve arbitrary relative paths against the process directory.
            let name = this.source.file_name().ok_or(CORRUPT)?;
            if name != this.source.as_os_str() {
                return Err(CORRUPT.into());
            }
            this.source =
                std::path::absolute(path.with_file_name(name)).map_err(|e| e.to_string())?;
        }
        this.validate()?;
        for r in &mut this.doc.layers {
            r.sync_anchor();
        }
        Ok(this)
    }
    /// Try the original video, then a same-named file next to the project.
    /// If neither exists the UI asks the user to locate their copy.
    pub fn locate(&self, project: &Path) -> Option<PathBuf> {
        if self.source.is_file() {
            return Some(self.source.clone());
        }
        let sibling = project.with_file_name(self.source.file_name()?);
        sibling.is_file().then_some(sibling)
    }
    pub fn open_source(&self, source: PathBuf) -> Res<Video> {
        let v = media::inspect(source)?;
        if (v.w, v.h) != (self.width, self.height)
            || (v.duration - self.duration).abs() > 0.0001
            || (v.fps - self.fps).abs() > 0.0001
        {
            return Err("视频尺寸、帧率或时长与工程不匹配".into());
        }
        Ok(v)
    }
    /// Create an exclusive scratch file in the same folder and only replace
    /// the destination after a complete, flushed write.
    pub fn write(&self, path: &Path) -> Res<()> {
        self.validate()?;
        if !is_project(path) || path == self.source {
            return Err("请使用 .wmstudio 工程扩展名".into());
        }
        let mut stored = self.clone();
        let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
        if absolute.parent() == self.source.parent() {
            stored.source = PathBuf::from(self.source.file_name().ok_or(CORRUPT)?);
        }
        let data = serde_json::to_vec(&stored).map_err(|e| e.to_string())?;
        if data.len() as u64 > MAX_BYTES {
            return Err(LARGE.into());
        }
        let tmp = path.with_file_name(format!(
            ".wmstudio-{}-{}.tmp",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp)
            .map_err(|e| format!("无法保存工程 · {e}"))?;
        let write = file.write_all(&data).and_then(|()| file.sync_all());
        drop(file);
        if let Err(e) = write.and_then(|()| fs::rename(&tmp, path)) {
            let _ = fs::remove_file(tmp);
            return Err(format!("无法保存工程 · {e}"));
        }
        Ok(())
    }
}
