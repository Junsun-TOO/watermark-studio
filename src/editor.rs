//! Editing is performed in displayed video pixels. History shares unchanged brush maps.
use crate::repair::{Area, Mode, Region};

pub type Point = [usize; 2];
const MAX_PIXELS: usize = 3_000_000;

impl Area {
    pub fn valid(self, w: usize, h: usize) -> bool {
        self.w >= 6
            && self.h >= 6
            && self.w <= w
            && self.h <= h
            && self.x <= w - self.w
            && self.y <= h - self.h
            && self.w <= MAX_PIXELS / self.h
            && self.w * self.h * 10 <= w * h * 8
    }
    pub fn moved(self, dx: isize, dy: isize, w: usize, h: usize) -> Self {
        Self {
            x: self.x.saturating_add_signed(dx).min(w - self.w) & !1,
            y: self.y.saturating_add_signed(dy).min(h - self.h) & !1,
            ..self
        }
    }
    pub fn resized(self, handle: [i8; 2], p: Point, w: usize, h: usize) -> Self {
        let edge = |a: usize, n: usize, k: i8, v: usize, max: usize| match k {
            -1 => {
                let s = (v & !1).min(a + n - 6);
                (s, a + n - s)
            }
            1 => (a, (v & !1).clamp(a + 6, max) - a),
            _ => (a, n),
        };
        let (x, width) = edge(self.x, self.w, handle[0], p[0], w);
        let (y, height) = edge(self.y, self.h, handle[1], p[1], h);
        Self {
            x,
            y,
            w: width,
            h: height,
        }
    }
}
impl Region {
    pub fn rect(area: Area, duration: f64, mode: Mode) -> Self {
        Self {
            area,
            mode,
            block: crate::repair::default_block(),
            mask: None,
            enabled: true,
            start: 0.,
            end: duration,
            keys: vec![],
            hold: false,
        }
    }
    pub fn contains(&self, x: usize, y: usize) -> bool {
        let a = self.area;
        x >= a.x
            && y >= a.y
            && x < a.x + a.w
            && y < a.y + a.h
            && self
                .mask
                .as_ref()
                .is_none_or(|m| m[(y - a.y) * a.w + x - a.x] != 0)
    }
    pub fn transform(&mut self, to: Area) {
        let a = self.area;
        if let Some(m) = &self.mask {
            if (a.w, a.h) != (to.w, to.h) {
                let mut dst = vec![0; to.w * to.h];
                for (i, v) in dst.iter_mut().enumerate() {
                    let x = ((i % to.w) * 2 + 1) * a.w / (to.w * 2);
                    let y = ((i / to.w) * 2 + 1) * a.h / (to.h * 2);
                    *v = m[y * a.w + x];
                }
                if !dst.contains(&1) {
                    return;
                }
                self.mask = Some(dst.into());
            }
        }
        self.area = to;
    }
}
#[derive(Clone, Default, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Document {
    pub layers: Vec<Region>,
    pub selected: Option<usize>,
}
impl Document {
    pub fn current(&self) -> Option<&Region> {
        self.layers.get(self.selected?)
    }
    pub fn add(&mut self, r: Region) {
        self.selected = Some(self.layers.len());
        self.layers.push(r);
    }
    pub fn remove(&mut self) {
        if let Some(i) = self.selected {
            self.layers.remove(i);
            self.selected = self.layers.len().checked_sub(1).map(|n| i.min(n));
        }
    }
    pub fn duplicate(&mut self, w: usize, h: usize) {
        if let Some(mut r) = self.current().cloned() {
            let a = r.area;
            let shift = |v: usize, n: usize, total: usize| {
                if v + n + 24 <= total {
                    24
                } else if v >= 24 {
                    -24
                } else {
                    (total - n - v) as isize
                }
            };
            r.translate_path(shift(a.x, a.w, w), shift(a.y, a.h, h), w, h);
            self.add(r);
        }
    }
    /// Interpolate circular dabs along the trace. Only the local bounding box is allocated.
    pub fn stroke(
        &mut self,
        points: &[Point],
        radius: usize,
        erase: bool,
        size: Point,
        duration: f64,
    ) -> Result<(), String> {
        let [w, h] = size;
        if points.is_empty() || (erase && self.current().is_none()) {
            return Ok(());
        }
        let old = self.current();
        let mut lo = [w, h];
        let mut hi = [0; 2];
        for p in points {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k].saturating_sub(radius));
                hi[k] = hi[k].max((p[k] + radius + 1).min(size[k]));
            }
        }
        if let Some(r) = old {
            let a = r.area;
            if erase {
                lo = [a.x, a.y];
                hi = [a.x + a.w, a.y + a.h];
            } else {
                lo = [lo[0].min(a.x), lo[1].min(a.y)];
                hi = [hi[0].max(a.x + a.w), hi[1].max(a.y + a.h)];
            }
        }
        for k in 0..2 {
            lo[k] = (lo[k] & !1).min(size[k] - 6);
            hi[k] = ((hi[k] + 1) & !1).max(lo[k] + 6).min(size[k]);
        }
        let Some(area) = Area::from_points(lo, hi, w, h).filter(|a| a.valid(w, h)) else {
            return Err("画笔跨度过大，请新建选区后分开绘制".into());
        };
        let mut m = vec![0u8; area.w * area.h];
        if let Some(a) = old {
            for (i, v) in m.iter_mut().enumerate() {
                *v = a.contains(area.x + i % area.w, area.y + i / area.w) as u8;
            }
        }
        let mut changed = false;
        let mut dab = |cx: usize, cy: usize| {
            let left = area.x.max(cx.saturating_sub(radius));
            let right = (area.x + area.w).min(cx + radius + 1);
            for y in area.y.max(cy.saturating_sub(radius))..(area.y + area.h).min(cy + radius + 1) {
                for x in left..right {
                    if x.abs_diff(cx).pow(2) + y.abs_diff(cy).pow(2) <= radius * radius {
                        let i = (y - area.y) * area.w + x - area.x;
                        changed |= m[i] != (!erase) as u8;
                        m[i] = (!erase) as u8;
                    }
                }
            }
        };
        dab(points[0][0], points[0][1]);
        for pair in points.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let steps = a[0]
                .abs_diff(b[0])
                .max(a[1].abs_diff(b[1]))
                .div_ceil((radius / 3).max(1))
                .max(1);
            for k in 1..=steps {
                let val = |j: usize| (a[j] * (steps - k) + b[j] * k + steps / 2) / steps;
                dab(val(0), val(1));
            }
        }
        if !changed {
            return Ok(());
        }
        if !m.contains(&1) {
            self.remove();
            return Ok(());
        }
        if let Some(i) = self.selected {
            self.layers[i].area = area;
            self.layers[i].mask = Some(m.into());
        } else {
            let mut r = Region::rect(area, duration, Mode::Fill);
            r.mask = Some(m.into());
            self.add(r);
        }
        Ok(())
    }
}
#[derive(Default)]
pub struct Editor {
    pub doc: Document,
    past: Vec<Document>,
    future: Vec<Document>,
    merging: bool,
}
impl Editor {
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    pub fn finish_drag(&mut self) {
        self.merging = false;
    }
    pub fn commit(&mut self, next: Document, dragging: bool) -> bool {
        if next.layers == self.doc.layers {
            self.doc.selected = next.selected;
            return false;
        }
        let prev = std::mem::replace(&mut self.doc, next);
        if !dragging || !self.merging {
            self.past.push(prev);
            if self.past.len() > 60 {
                self.past.remove(0);
            }
        }
        self.merging = dragging;
        self.future.clear();
        true
    }
    pub fn history(&mut self, redo: bool) -> bool {
        self.merging = false;
        let (from, to) = if redo {
            (&mut self.future, &mut self.past)
        } else {
            (&mut self.past, &mut self.future)
        };
        let Some(next) = from.pop() else { return false };
        to.push(std::mem::replace(&mut self.doc, next));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transform_and_history() {
        let mut e = Editor::default();
        let mut d = Document::default();
        d.stroke(&[[4, 4], [25, 25]], 4, false, [80, 80], 3.)
            .unwrap();
        assert!(d.layers[0].contains(12, 12));
        assert!(!d.layers[0].contains(4, 23));
        e.commit(d.clone(), false);
        d.stroke(&[[10, 10]], 3, true, [80, 80], 3.).unwrap();
        assert!(!d.layers[0].contains(10, 10));
        e.commit(d.clone(), false);
        let a = d.layers[0].area;
        d.layers[0].transform(a.resized([1, 1], [60, 60], 80, 80));
        assert!(!d.layers[0].contains(20, 20));
        assert!(d.layers[0].contains(40, 40));
        e.commit(d.clone(), true);
        let moved = d.current().unwrap().area.moved(50, 50, 80, 80);
        d.layers[0].transform(moved);
        e.commit(d, false);
        assert!(e.history(false));
        assert_eq!(e.doc.layers[0].area.x, 0);
        assert!(e.history(true));
        assert_eq!(e.doc.layers[0].area.x, 20);
        e.history(false);
        let mut copy = e.doc.clone();
        copy.duplicate(80, 80);
        e.commit(copy, false);
        assert!(!e.can_redo());
        assert_eq!(e.doc.layers.len(), 2);
    }
    #[test]
    fn masked_repair_leaves_holes() {
        let mut d = Document::default();
        d.stroke(&[[0, 0], [33, 33]], 6, false, [64, 64], 3.)
            .unwrap();
        d.stroke(&[[12, 12]], 4, true, [64, 64], 3.).unwrap();
        let r = crate::repair::Repair::calibrate(d.layers.remove(0), 64, 64, &[]).unwrap();
        let mut f = vec![70; 64 * 64 * 3 / 2];
        for (x, y) in [(0, 0), (12, 12), (25, 8), (28, 28)] {
            f[y * 64 + x] = 195;
        }
        r.apply(&mut f, 64, 64, 1.);
        assert!(f[0] < 100 && f[28 * 64 + 28] < 100);
        assert_eq!(f[12 * 64 + 12], 195);
        assert_eq!(f[8 * 64 + 25], 195);
    }
    #[test]
    fn merge_frame_changes() {
        let mut e = Editor::default();
        let mut d = Document::default();
        d.add(Region::rect(
            Area {
                x: 0,
                y: 0,
                w: 10,
                h: 10,
            },
            5.,
            Mode::Fill,
        ));
        e.commit(d.clone(), false);
        for i in 1..10 {
            d.layers[0].start = i as f64 / 10.;
            e.commit(d.clone(), true);
        }
        e.finish_drag();
        e.history(false);
        assert_eq!(e.doc.layers[0].start, 0.);
        e.history(false);
        assert!(e.doc.layers.is_empty());
    }
}
