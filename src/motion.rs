//! Position keyframes in displayed source pixels. Sizes and brush masks are shared.
use crate::{
    editor::Document,
    media::Res,
    repair::{Area, Region},
};
use serde::{Deserialize, Serialize};

pub const MAX_KEYS: usize = 100_000;
const INVALID: &str = "选区数据损坏，请重新绘制";

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keyframe {
    pub time: f64,
    pub x: usize,
    pub y: usize,
}
impl Keyframe {
    pub fn at(time: f64, a: Area) -> Self {
        Self {
            time,
            x: a.x,
            y: a.y,
        }
    }
}

/// Round to the nearest chroma sample. Keep ui/motion.js in sync.
fn interpolate(a: usize, b: usize, u: f64) -> usize {
    ((a as f64 + (b as f64 - a as f64) * u) * 0.5).round() as usize * 2
}
impl Region {
    pub fn area_at(&self, time: f64) -> Area {
        if self.keys.is_empty() {
            return self.area;
        }
        let i = self.keys.partition_point(|k| k.time <= time + 1e-8);
        let a = self.keys[i.saturating_sub(1)];
        let (x, y) = if self.hold || i == 0 || i == self.keys.len() {
            (a.x, a.y)
        } else {
            let b = self.keys[i];
            let u = ((time - a.time) / (b.time - a.time)).clamp(0., 1.);
            (interpolate(a.x, b.x, u), interpolate(a.y, b.y, u))
        };
        Area { x, y, ..self.area }
    }
    pub fn validate(&self, w: usize, h: usize, duration: f64) -> Res<()> {
        let a = self.area;
        if !a.valid(w, h)
            || !(4..=96).contains(&self.block)
            || self.block % 2 != 0
            || (a.x | a.y | a.w | a.h) & 1 != 0
            || !self.start.is_finite()
            || !self.end.is_finite()
            || self.start < 0.
            || self.end <= self.start
            || self.end > duration + 1e-5
            || self.keys.len() > MAX_KEYS
            || self.mask.as_ref().is_some_and(|m| {
                m.len() != a.w * a.h || !m.contains(&1) || m.iter().any(|&v| v > 1)
            })
        {
            return Err(INVALID.into());
        }
        let mut prev = -1.;
        for k in &self.keys {
            if !k.time.is_finite()
                || k.time < 0.
                || k.time > duration + 1e-5
                || k.time <= prev + 1e-8
                || (k.x | k.y) & 1 != 0
                || k.x > w - a.w
                || k.y > h - a.h
            {
                return Err(INVALID.into());
            }
            prev = k.time;
        }
        Ok(())
    }
    pub fn sync_anchor(&mut self) {
        if let Some(first) = self.keys.first() {
            self.area.x = first.x;
            self.area.y = first.y;
        } else {
            self.hold = false;
        }
    }
    pub fn set_key(&mut self, k: Keyframe, tolerance: f64) -> Res<()> {
        let i = self.keys.partition_point(|p| p.time < k.time - tolerance);
        let full = self.keys.len() >= MAX_KEYS;
        match self.keys.get_mut(i) {
            Some(p) if (p.time - k.time).abs() <= tolerance => {
                // Keep the original time when editing an adapted or fractional-rate key.
                p.x = k.x;
                p.y = k.y;
            }
            _ if full => return Err("关键帧过多，请分段处理".into()),
            _ => self.keys.insert(i, k),
        }
        self.sync_anchor();
        Ok(())
    }
    pub fn toggle_key(&mut self, time: f64, tolerance: f64) -> Res<()> {
        if let Some(i) = self
            .keys
            .iter()
            .position(|k| (k.time - time).abs() <= tolerance)
        {
            self.keys.remove(i);
            self.sync_anchor();
            return Ok(());
        }
        self.set_key(Keyframe::at(time, self.area_at(time)), tolerance)
    }
    pub fn clear_keys(&mut self, time: f64) {
        self.area = self.area_at(time);
        self.keys.clear();
        self.hold = false;
    }
    pub fn translate_path(&mut self, dx: isize, dy: isize, w: usize, h: usize) {
        let a = self.area;
        self.area = a.moved(dx, dy, w, h);
        for k in &mut self.keys {
            let b = Area {
                x: k.x,
                y: k.y,
                ..a
            }
            .moved(dx, dy, w, h);
            k.x = b.x;
            k.y = b.y;
        }
        self.sync_anchor();
    }
    pub fn transform_at(
        &mut self,
        to: Area,
        time: f64,
        tolerance: f64,
        w: usize,
        h: usize,
    ) -> Res<()> {
        let from = self.area_at(time);
        if from == to {
            return Ok(());
        }
        self.transform(to);
        if self.area != to {
            return Err("画笔过细，缩放后没有可处理的像素".into());
        }
        if !self.keys.is_empty() {
            for k in &mut self.keys {
                k.x = k.x.min(w - to.w);
                k.y = k.y.min(h - to.h);
            }
            if from.x != to.x || from.y != to.y {
                self.set_key(Keyframe::at(time, to), tolerance)?;
            }
            self.sync_anchor();
        }
        Ok(())
    }
}

impl Document {
    /// Paint in the current frame's coordinates, then carry the changed local mask
    /// (and any extension to its bounding box) along the whole trajectory.
    pub fn stroke_at(
        &mut self,
        points: &[[usize; 2]],
        radius: usize,
        erase: bool,
        size: [usize; 2],
        duration: f64,
        time: f64,
    ) -> Res<()> {
        let Some(i) = self.selected.filter(|&i| !self.layers[i].keys.is_empty()) else {
            return self.stroke(points, radius, erase, size, duration);
        };
        let a = self.layers[i].area_at(time);
        self.layers[i].area = a;
        let count = self.layers.len();
        self.stroke(points, radius, erase, size, duration)?;
        if self.layers.len() == count {
            let r = &mut self.layers[i];
            let b = r.area;
            r.translate_path(
                b.x as isize - a.x as isize,
                b.y as isize - a.y as isize,
                size[0],
                size[1],
            );
        }
        Ok(())
    }
}
