//! Offline translation tracker. A fixed set of local contrast pairs resists
//! brightness changes and avoids accumulating drift from frame-to-frame updates.
use crate::{
    media::{self, Res, Stop, Video},
    motion::{Keyframe, MAX_KEYS},
    repair::{Area, Region},
};
use std::sync::atomic::Ordering;

const WEAK: &str = "选区特征不足，请框住清晰边缘并留出少量背景";
const LOST: &str = "未能跟上目标，请重新框选或手动添加关键帧";
const SHORT: &str = "请将播放头移到生效时段内，并留出至少两帧";

#[derive(Clone, Copy)]
struct Pair {
    bright: usize,
    dark: usize,
    contrast: f32,
}
struct Matcher {
    pairs: Vec<Pair>,
    width: usize,
    height: usize,
    last: [isize; 2],
    velocity: [isize; 2],
    stride: usize,
    search: isize,
}
impl Matcher {
    fn new(frame: &[u8], stride: usize, r: &Region, a: Area) -> Res<Self> {
        let mut pairs = vec![];
        // Pick spatially distributed edges. Sampling the strongest feature in
        // each cell avoids allocating a feature map for a large 4K selection.
        let cell = ((a.w * a.h) as f64 / 220.).sqrt().ceil().max(1.) as usize;
        let origin = a.y * stride + a.x;
        for y in (0..a.h).step_by(cell) {
            for x in (0..a.w).step_by(cell) {
                let mut best = Pair {
                    bright: 0,
                    dark: 0,
                    contrast: 0.,
                };
                for j in y..(y + cell).min(a.h) {
                    for i in x..(x + cell).min(a.w) {
                        let p = j * stride + i;
                        for (dx, dy) in [(3, 0), (0, 3), (1, 0), (0, 1)] {
                            if i + dx >= a.w || j + dy >= a.h {
                                continue;
                            }
                            if r.mask.as_ref().is_some_and(|m| {
                                m[j * a.w + i] == 0 && m[(j + dy) * a.w + i + dx] == 0
                            }) {
                                continue;
                            }
                            let q = p + dy * stride + dx;
                            let (s, t) = (frame[origin + p], frame[origin + q]);
                            let contrast = s.abs_diff(t) as f32;
                            if contrast > best.contrast {
                                let (bright, dark) = if s > t { (p, q) } else { (q, p) };
                                best = Pair {
                                    bright,
                                    dark,
                                    contrast,
                                };
                            }
                        }
                    }
                }
                if best.contrast >= 16. {
                    pairs.push(best);
                }
            }
        }
        if pairs.len() < 6 {
            return Err(WEAK.into());
        }
        pairs.sort_unstable_by(|a, b| b.contrast.total_cmp(&a.contrast));
        pairs.truncate(192);
        // Interleave strong and weak features for the coarse search.
        let len = pairs.len();
        let pairs = (0..4)
            .flat_map(|j| (j..len).step_by(4).map(|i| pairs[i]))
            .collect();
        Ok(Self {
            pairs,
            width: stride - a.w,
            height: frame.len() / stride - a.h,
            last: [a.x as isize, a.y as isize],
            velocity: [0, 0],
            stride,
            search: (stride.max(frame.len() / stride) / 44).clamp(12, 52) as isize,
        })
    }
    #[inline]
    fn score(&self, frame: &[u8], pos: [isize; 2], coarse: bool) -> f32 {
        let offset = pos[1] as usize * self.stride + pos[0] as usize;
        let n = if coarse {
            self.pairs.len().min(56)
        } else {
            self.pairs.len()
        };
        let (mut dot, mut expected, mut observed) = (0., 0., 0.);
        for p in &self.pairs[..n] {
            let delta = frame[offset + p.bright] as f32 - frame[offset + p.dark] as f32;
            // Normalize the edge pattern, not its absolute amplitude. A translucent
            // white mark has much less contrast when it passes over bright sky.
            let d = delta.clamp(-p.contrast * 1.5, p.contrast * 1.5);
            dot += p.contrast * d;
            expected += p.contrast * p.contrast;
            observed += d * d;
        }
        // An almost flat patch should not win by correlating with codec noise.
        dot / (expected * observed.max(n as f32 * 14. * 14.)).sqrt()
    }
    fn locate(&mut self, frame: &[u8]) -> Option<[usize; 2]> {
        let limit = [self.width as isize, self.height as isize];
        let predicted = std::array::from_fn::<_, 2, _>(|i| {
            (self.last[i] + self.velocity[i]).clamp(0, limit[i])
        });
        let mut pos = predicted;
        let mut confidence = 0.;
        // A two-pixel first pass covers the local motion envelope. Refine in
        // source pixels so odd translations do not accumulate rounding error.
        for (radius, step) in [(self.search, 2), (3, 1)] {
            let center = pos;
            let mut best = f32::NEG_INFINITY;
            let lo = |i: usize| (center[i] - radius).max(0);
            let hi = |i: usize| (center[i] + radius).min(limit[i]);
            for y in (lo(1)..=hi(1)).step_by(step) {
                for x in (lo(0)..=hi(0)).step_by(step) {
                    let raw = self.score(frame, [x, y], step != 1);
                    let distance = (x - predicted[0]).abs() + (y - predicted[1]).abs();
                    let cost = raw - 0.0015 * distance as f32;
                    if cost > best {
                        best = cost;
                        pos = [x, y];
                        confidence = raw;
                    }
                }
            }
        }
        if confidence < 0.45 {
            return None;
        }
        self.velocity = std::array::from_fn(|i| pos[i] - self.last[i]);
        self.last = pos;
        Some(pos.map(|p| (p as usize + 1) & !1))
    }
}

/// Reduce linear runs while keeping all sampled positions within two pixels.
/// Chunking bounds worst-case work on noisy, long paths.
fn simplify(points: &[Keyframe]) -> Vec<Keyframe> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    let last = points.len() - 1;
    let mut jobs: Vec<_> = (0..last)
        .step_by(360)
        .map(|i| (i, (i + 360).min(last)))
        .collect();
    while let Some((i, j)) = jobs.pop() {
        keep[i] = true;
        keep[j] = true;
        let (a, b) = (points[i], points[j]);
        let mut error = 1.55;
        let mut split = None;
        for (idx, p) in points[i + 1..j].iter().enumerate() {
            let u = (p.time - a.time) / (b.time - a.time);
            let deviation = |lo: usize, hi: usize, n: usize| {
                (n as f64 - lo as f64 - (hi as f64 - lo as f64) * u).abs()
            };
            let d = deviation(a.x, b.x, p.x).max(deviation(a.y, b.y, p.y));
            if d > error {
                error = d;
                split = Some(i + 1 + idx);
            }
        }
        if let Some(k) = split {
            jobs.push((i, k));
            jobs.push((k, j));
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(&p, keep)| keep.then_some(p))
        .collect()
}

pub struct Track {
    pub keys: Vec<Keyframe>,
    pub lost: bool,
    pub until: f64,
}

impl Track {
    /// Preserve later manual work. If nothing follows a lost target, stop
    /// repairing after the last confident frame instead of filling an unrelated area.
    pub fn apply_to(&self, layer: &mut Region, v: &Video) -> Res<bool> {
        let tol = 0.45 / v.fps;
        let first = self.keys.first().ok_or(LOST)?;
        let next = layer
            .keys
            .iter()
            .find(|k| k.time > first.time + tol)
            .map(|k| k.time);
        for &key in &self.keys {
            if next.is_some_and(|t| key.time >= t - tol) {
                break;
            }
            layer.set_key(key, tol)?;
        }
        let trim = self.lost && next.is_none_or(|t| t >= layer.end);
        if trim {
            layer.end = layer.end.min(self.until + 1. / v.fps);
        }
        layer.validate(v.w, v.h, v.duration)?;
        Ok(trim)
    }
}

/// Only analyze the segment up to the next existing key. No changes reach
/// the document until this returns successfully and the caller commits.
pub fn track(
    v: &Video,
    r: &Region,
    from: f64,
    stop: &Stop,
    mut progress: impl FnMut(f64),
) -> Res<Track> {
    let cancelled = || {
        if stop.load(Ordering::Acquire) {
            Err("已取消".to_string())
        } else {
            Ok(())
        }
    };
    cancelled()?;
    r.validate(v.w, v.h, v.duration)?;
    if r.hold {
        return Err("请切换到平滑移动后再跟踪".into());
    }
    let tol = 0.45 / v.fps;
    let start = (from * v.fps).round() / v.fps;
    let end = r
        .keys
        .iter()
        .find(|k| k.time > start + tol)
        .map_or(r.end, |k| r.end.min(k.time));
    if !r.enabled || start + 1e-7 < r.start || end - start <= 1. / v.fps + 1e-7 {
        return Err(SHORT.into());
    }
    let area = r.area_at(start);
    let step = (((v.fps / 30.).ceil() as usize).max(1))
        .min(((end - start) * v.fps / 2.).floor().max(1.) as usize);
    let mut matcher = None;
    let mut points = vec![];
    let mut lost = false;
    media::sample_luma(v, start, end, step, |time, frame| {
        cancelled()?;
        if points.len() >= MAX_KEYS {
            return Err("关键帧过多，请分段处理".into());
        }
        if let Some(m) = &mut matcher {
            let Some([x, y]) = Matcher::locate(m, frame) else {
                lost = true;
                return Ok(false);
            };
            points.push(Keyframe { time, x, y });
        } else {
            matcher = Some(Matcher::new(frame, v.w, r, area)?);
            points.push(Keyframe::at(time, area));
        }
        progress(((time - start + step as f64 / v.fps) / (end - start)).min(1.));
        Ok(true)
    })?;
    cancelled()?;
    if points.len() < 2 {
        return Err(LOST.into());
    }
    Ok(Track {
        until: points.last().unwrap().time,
        keys: simplify(&points),
        lost,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repair::Mode;
    #[test]
    fn tracks_a_direction_change_and_stops_on_a_cut() {
        let a = Area {
            x: 4,
            y: 8,
            w: 30,
            h: 26,
        };
        let r = Region::rect(a, 1., Mode::Fill);
        let make = |x: usize, y: usize, bg: u8| {
            let mut f = vec![bg; 128 * 72];
            for j in 4..22 {
                for i in 3..27 {
                    if i < 9 || j <= 8 || (i > 18 && j > 14) {
                        f[(y + j) * 128 + x + i] = 209;
                    }
                }
            }
            f
        };
        let mut m = Matcher::new(&make(4, 8, 48), 128, &r, a).unwrap();
        for (x, y) in [
            (8, 10),
            (12, 12),
            (16, 14),
            (22, 12),
            (22, 8),
            (20, 4),
            (18, 0),
        ] {
            let p = m.locate(&make(x, y, 65)).unwrap();
            assert!(
                p[0].abs_diff(x) <= 2 && p[1].abs_diff(y) <= 2,
                "{p:?} {x} {y}"
            );
        }
        assert!(m.locate(&vec![72; 128 * 72]).is_none());
        assert!(Matcher::new(&vec![72; 128 * 72], 128, &r, a).is_err());
    }
    #[test]
    fn translucent_mark_crosses_a_bright_textured_background() {
        let a = Area {
            x: 6,
            y: 10,
            w: 44,
            h: 26,
        };
        let r = Region::rect(a, 3., Mode::Light);
        let make = |n: usize| {
            let mut f = vec![0u8; 208 * 80];
            for (i, v) in f.iter_mut().enumerate() {
                let (x, y) = (i % 208, i / 208);
                let mut level = 20 + n * 4 + (x * 3 + y * 5 + n * 2) % 19;
                if (6 + 3 * n..50 + 3 * n).contains(&x) && (10 + n..36 + n).contains(&y) {
                    let (i, j) = (x - 6 - 3 * n, y - 10 - n);
                    if (4..22).contains(&j)
                        && ((5..10).contains(&i)
                            || (16..21).contains(&i)
                            || (j < 9 && (5..39).contains(&i))
                            || (i > 30 && i < 36 && j > 13))
                    {
                        level = (level + 235 * 2) / 3;
                    }
                }
                *v = level as u8;
            }
            f
        };
        let mut m = Matcher::new(&make(0), 208, &r, a).unwrap();
        for n in 1..=40 {
            let pos = m.locate(&make(n)).expect("varying opacity");
            assert!(
                pos[0].abs_diff(6 + 3 * n) <= 2 && pos[1].abs_diff(10 + n) <= 2,
                "{n}, {pos:?}"
            );
        }
        assert!(m.locate(&vec![170; 208 * 80]).is_none());
    }
    #[test]
    fn keeps_turns_and_removes_redundant_keys() {
        let k = |i: usize| Keyframe {
            time: i as f64 / 24.,
            x: 48 - i.abs_diff(24) * 2,
            y: 2,
        };
        let p: Vec<_> = (0..=48).map(k).collect();
        assert_eq!(simplify(&p), vec![k(0), k(24), k(48)]);
    }
}
