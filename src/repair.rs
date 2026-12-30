//! Local YUV repair. Uniformly sampled luma frames are used only for calibration.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}
impl Area {
    pub fn from_points(a: [usize; 2], b: [usize; 2], w: usize, h: usize) -> Option<Self> {
        let x = a[0].min(b[0]).min(w) & !1;
        let y = a[1].min(b[1]).min(h) & !1;
        let right = ((a[0].max(b[0]).min(w) + 1) & !1).min(w);
        let bottom = ((a[1].max(b[1]).min(h) + 1) & !1).min(h);
        (right >= x + 6 && bottom >= y + 6).then_some(Self {
            x,
            y,
            w: right - x,
            h: bottom - y,
        })
    }
    fn half(self) -> Self {
        Self {
            x: self.x / 2,
            y: self.y / 2,
            w: self.w / 2,
            h: self.h / 2,
        }
    }
    pub fn padded(self, w: usize, h: usize) -> Self {
        let pad = (self.w.min(self.h) / 2).clamp(16, 96) & !1;
        let x = self.x.saturating_sub(pad);
        let y = self.y.saturating_sub(pad);
        Self {
            x,
            y,
            w: (self.x + self.w + pad).min(w) - x,
            h: (self.y + self.h + pad).min(h) - y,
        }
    }
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Light,
    Dark,
    Fill,
    Mosaic,
    Black,
}
impl Mode {
    pub fn is_text(self) -> bool {
        matches!(self, Self::Light | Self::Dark)
    }
}
pub const fn default_block() -> usize {
    16
}

// Mirror studio-range luma (16..235) for dark text. Chroma stays neutral.
fn mirror(y: u8) -> u8 {
    251u8.saturating_sub(y)
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Region {
    pub area: Area,
    /// Source-resolution brush coverage inside area. None means a full rectangle.
    pub mask: Option<std::sync::Arc<[u8]>>,
    pub enabled: bool,
    pub mode: Mode,
    #[serde(default = "default_block")]
    pub block: usize,
    pub start: f64,
    pub end: f64,
    /// Translation is independent of the active interval and shared brush geometry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<crate::motion::Keyframe>,
    #[serde(default)]
    pub hold: bool,
}
impl Region {
    /// Calibrate a moving mask in a frame of reference with equal padding on
    /// each side, even when its first position touches an edge.
    pub(crate) fn reference(&self, w: usize, h: usize) -> Area {
        if self.keys.is_empty() {
            return self.area;
        }
        let a = self.area;
        Area {
            x: ((w - a.w) / 2) & !1,
            y: ((h - a.h) / 2) & !1,
            ..a
        }
    }
}

/// Extract a translated neighbourhood. At an edge extend the nearest pixel
/// for local filters, but never count synthetic pixels as background samples.
pub(crate) fn sample(plane: &[u8], stride: usize, crop: Area, delta: [isize; 2]) -> Vec<u8> {
    let x = crop.x as isize + delta[0];
    let y = crop.y as isize + delta[1];
    let height = plane.len() / stride;
    let mut raw = Vec::with_capacity(crop.w * crop.h);
    let left = (-x).max(0) as usize;
    let x0 = x.max(0) as usize;
    let x1 = (x + crop.w as isize).min(stride as isize) as usize;
    for j in 0..crop.h {
        let row = (y + j as isize).clamp(0, height as isize - 1) as usize * stride;
        let line = &plane[row + x0..row + x1];
        raw.extend(std::iter::repeat_n(line[0], left));
        raw.extend_from_slice(line);
        raw.extend(std::iter::repeat_n(
            line[line.len() - 1],
            crop.w - left - line.len(),
        ));
    }
    raw
}

struct Plane {
    crop: Area,
    mask: Vec<u8>,
    opacity: Vec<f32>,
    radius: usize,
    pixels: Vec<usize>,
    fill: Option<Vec<Window>>,
}
pub struct Repair {
    pub region: Region,
    planes: Option<(Plane, Plane)>,
}

// The adaptive search depends on mask geometry only. Cache its bounds and
// sample count once. At a clipped edge the available neighbours change, so
// that frame takes the original masked-statistics path instead.
struct Window {
    left: u32,
    right: u32,
    rows: u32,
    count: u32,
}
impl Window {
    fn prepare(crop: Area, mask: &[u8], pixels: &[usize], radius: usize) -> Vec<Self> {
        let Area { w, h, .. } = crop;
        let stride = w + 1;
        let counts = Self::integral(mask, w, |i| (mask[i] == 0) as u32);
        pixels
            .iter()
            .map(|&i| {
                let (x, y) = (i % w, i / w);
                let mut r = radius;
                loop {
                    let top = y.saturating_sub(r);
                    let rows = ((y + r + 1).min(h) - top) * stride;
                    let left = top * stride + x.saturating_sub(r);
                    let right = top * stride + (x + r + 1).min(w);
                    let count = (counts[right + rows] - counts[right])
                        - (counts[left + rows] - counts[left]);
                    if count >= r.max(6) as u32 || r >= w.max(h) {
                        break Self {
                            left: left as u32,
                            right: right as u32,
                            rows: rows as u32,
                            count,
                        };
                    }
                    r = r * 3 / 2 + 1;
                }
            })
            .collect()
    }

    fn integral(mask: &[u8], w: usize, value: impl Fn(usize) -> u32) -> Vec<u32> {
        let stride = w + 1;
        let mut data = vec![0; stride * (1 + mask.len() / w)];
        for y in 0..mask.len() / w {
            let mut row = 0;
            for x in 0..w {
                row += value(y * w + x);
                let j = y * stride + x + 1;
                data[j + stride] = data[j] + row;
            }
        }
        data
    }

    fn mean(&self, sums: &[u32]) -> Option<u8> {
        if self.count == 0 {
            return None;
        }
        let (l, r, h) = (self.left as usize, self.right as usize, self.rows as usize);
        let total = (sums[r + h] - sums[r]) - (sums[l + h] - sums[l]);
        Some((total as f32 / self.count as f32).round() as u8)
    }
}

// Summed areas allow us to omit all marked samples from a neighbourhood in constant time.
struct Stats {
    stride: usize,
    h: usize,
    data: Vec<[i64; 3]>,
}
impl Stats {
    fn new(p: &[u8], w: usize, mask: &[u8]) -> Self {
        let h = p.len() / w;
        let stride = w + 1;
        let mut data = vec![[0i64; 3]; stride * (h + 1)];
        for y in 0..h {
            let mut row = [0; 3];
            for x in 0..w {
                let i = y * w + x;
                if mask[i] == 0 {
                    let v = p[i] as i64;
                    row[0] += 1;
                    row[1] += v;
                    row[2] += v * v;
                }
                let j = y * stride + x + 1;
                for k in 0..3 {
                    data[j + stride][k] = row[k] + data[j][k];
                }
            }
        }
        Self { stride, h, data }
    }
    fn at(&self, x: usize, y: usize, r: usize) -> (f32, f32, usize) {
        let s = self.stride;
        let (x0, x1) = (x.saturating_sub(r), (x + r + 1).min(s - 1));
        let (y0, y1) = (y.saturating_sub(r) * s, (y + r + 1).min(self.h) * s);
        let get = |k: usize| {
            self.data[y1 + x1][k] + self.data[y0 + x0][k]
                - self.data[y0 + x1][k]
                - self.data[y1 + x0][k]
        };
        let n = get(0);
        if n <= 0 {
            return (0., 0., 0);
        }
        let mean = get(1) as f32 / n as f32;
        (
            mean,
            (get(2) as f32 / n as f32 - mean * mean).max(0.),
            n as usize,
        )
    }
}
fn dilate(src: &[u8], w: usize, r: usize) -> Vec<u8> {
    let h = src.len() / w;
    let mut out = vec![0; src.len()];
    for (i, &v) in src.iter().enumerate() {
        if v > 0 {
            let (x, y) = (i % w, i / w);
            for b in y.saturating_sub(r)..=(y + r).min(h - 1) {
                out[b * w + x.saturating_sub(r)..b * w + (x + r + 1).min(w)].fill(1);
            }
        }
    }
    out
}
impl Repair {
    pub fn calibrate(
        region: Region,
        w: usize,
        h: usize,
        frames: &[Vec<u8>],
    ) -> Result<Self, String> {
        region.validate(
            w,
            h,
            region.end.max(region.keys.last().map_or(0., |k| k.time)),
        )?;
        if matches!(region.mode, Mode::Mosaic | Mode::Black) {
            return Ok(Self {
                region,
                planes: None,
            });
        }
        let a = region.reference(w, h);
        let c = a.padded(w, h);
        let n = c.w * c.h;
        let mut core = vec![0u8; n];
        let mut alpha = vec![0f32; n];
        let text_mode = region.mode.is_text();
        if region.mask.as_ref().is_some_and(|m| m.len() != a.w * a.h) {
            return Err("画笔选区尺寸无效".into());
        }
        let reference = Region {
            area: a,
            ..region.clone()
        };
        let inside = |i: usize| reference.contains(c.x + i % c.w, c.y + i / c.w);
        if text_mode {
            if frames.is_empty() || frames.iter().any(|v| v.len() != n) {
                return Err("无法获取采样帧".into());
            }
            // A fixed white overlay raises the lower envelope even when the scene changes.
            let mut floor = vec![255u8; n];
            let mut second = floor.clone();
            for f in frames {
                for i in 0..n {
                    let value = if region.mode == Mode::Dark {
                        mirror(f[i])
                    } else {
                        f[i]
                    };
                    if value < floor[i] {
                        second[i] = floor[i];
                        floor[i] = value;
                    } else {
                        second[i] = second[i].min(value);
                    }
                }
            }
            if frames.len() > 12 {
                floor = second;
            }
            let base = Stats::new(&floor, c.w, &core);
            let r = (a.w.min(a.h) / 4).clamp(6, 35);
            for i in 0..n {
                if inside(i) {
                    let (v, _, _) = base.at(i % c.w, i / c.w, r);
                    core[i] = ((floor[i] as f32 - v) > (0.11 * (235. - v)).clamp(8., 23.)) as u8;
                }
            }
            // Include wide, even strokes from the same logo.
            let refined = Stats::new(&floor, c.w, &dilate(&core, c.w, 2));
            for i in 0..n {
                if inside(i) {
                    let (v, _, count) = refined.at(i % c.w, i / c.w, r + 4);
                    if count > 8 {
                        let opacity = ((floor[i] as f32 - v) / (235. - v).max(18.)).clamp(0., 0.94);
                        if opacity > 0.14 && floor[i] as f32 - v > 7. {
                            core[i] = 1;
                        }
                        if core[i] > 0 {
                            alpha[i] = opacity;
                        }
                    }
                }
            }
            if core.iter().filter(|&&x| x != 0).count() < 6 {
                return Err(if region.mode == Mode::Dark {
                    "未识别到深色文字，请缩小选框或切换到区域填补"
                } else {
                    "未识别到固定浅色文字，请缩小选框或切换到区域填补"
                }
                .into());
            }
        } else {
            for (i, v) in core.iter_mut().enumerate() {
                *v = inside(i) as u8;
            }
        }
        let mut mask = if text_mode {
            dilate(&core, c.w, 3)
        } else {
            core
        };
        // Do not let stroke expansion undo holes explicitly cut with the eraser.
        if region.mask.is_some() && text_mode {
            for (i, value) in mask.iter_mut().enumerate() {
                if !inside(i) {
                    *value = 0;
                }
            }
        }
        let cc = c.half();
        let mut cm = vec![0; cc.w * cc.h];
        let mut ca = vec![0.; cc.w * cc.h];
        for i in 0..n {
            let k = (i / c.w / 2) * cc.w + (i % c.w) / 2;
            cm[k] |= mask[i];
            ca[k] += alpha[i] * 0.25;
        }
        let make = |crop: Area, mask: Vec<u8>, opacity: Vec<f32>, radius: usize| {
            let pixels: Vec<_> = mask
                .iter()
                .enumerate()
                .filter_map(|(i, &m)| (m > 0).then_some(i))
                .collect();
            // Bound memory for many large selections and keep 8-bit sums in u32.
            let fill = (!text_mode && mask.len() <= 1_000_000)
                .then(|| Window::prepare(crop, &mask, &pixels, radius));
            Plane {
                fill,
                crop,
                mask,
                opacity,
                radius,
                pixels,
            }
        };
        let radius = if text_mode {
            (a.h.min(a.w) / 10).clamp(5, 14)
        } else {
            4
        };
        Ok(Self {
            region,
            planes: Some((
                make(c, mask, alpha, radius),
                make(cc, cm, ca, (radius / 2).max(3)),
            )),
        })
    }
    pub fn apply(&self, frame: &mut [u8], w: usize, h: usize, time: f64) {
        if !self.region.enabled || time < self.region.start || time >= self.region.end {
            return;
        }
        let n = w * h;
        let a = self.region.area_at(time);
        let Some((luma, chroma)) = &self.planes else {
            let (y, uv) = frame.split_at_mut(n);
            let (u, v) = uv.split_at_mut(n / 4);
            self.region.cover_plane(y, w, a, false);
            self.region.cover_plane(u, w / 2, a.half(), true);
            self.region.cover_plane(v, w / 2, a.half(), true);
            return;
        };
        let mode = self.region.mode;
        let anchor = self.region.reference(w, h);
        let delta = [
            a.x as isize - anchor.x as isize,
            a.y as isize - anchor.y as isize,
        ];
        if !luma.apply(&mut frame[..n], w, mode, 235., delta) {
            return;
        }
        let half = delta.map(|d| d / 2);
        chroma.apply(&mut frame[n..n + n / 4], w / 2, mode, 128., half);
        chroma.apply(&mut frame[n + n / 4..], w / 2, mode, 128., half);
    }
}
impl Region {
    // Anchor the grid to the moving selection. Mask holes never contribute
    // to averages. A chroma sample spans a 2x2 group of luma pixels.
    fn cover_plane(&self, plane: &mut [u8], stride: usize, a: Area, chroma: bool) {
        let block = if chroma { self.block / 2 } else { self.block };
        if self.mode == Mode::Black && self.mask.is_none() {
            let value = if chroma { 128 } else { 16 };
            for y in a.y..a.y + a.h {
                let start = y * stride + a.x;
                plane[start..start + a.w].fill(value);
            }
            return;
        }
        let selected = |x: usize, y: usize| {
            self.mask.as_ref().is_none_or(|m| {
                if !chroma {
                    return m[y * a.w + x] != 0;
                }
                let pitch = a.w * 2;
                let i = y * 2 * pitch + x * 2;
                (m[i] | m[i + 1] | m[i + pitch] | m[i + pitch + 1]) != 0
            })
        };
        let index = |x: usize, y: usize| (a.y + y) * stride + a.x + x;
        for top in (0..a.h).step_by(block) {
            let bottom = (top + block).min(a.h);
            for left in (0..a.w).step_by(block) {
                let right = (left + block).min(a.w);
                let value = if self.mode == Mode::Black {
                    if chroma {
                        128
                    } else {
                        16
                    }
                } else {
                    let (mut sum, mut count) = (0u32, 0u32);
                    for y in top..bottom {
                        for x in left..right {
                            if selected(x, y) {
                                sum += plane[index(x, y)] as u32;
                                count += 1;
                            }
                        }
                    }
                    if count == 0 {
                        continue;
                    }
                    ((sum + count / 2) / count) as u8
                };
                for y in top..bottom {
                    if self.mask.is_none() {
                        plane[index(left, y)..index(right, y)].fill(value);
                    } else {
                        for x in left..right {
                            if selected(x, y) {
                                plane[index(x, y)] = value;
                            }
                        }
                    }
                }
            }
        }
    }
}
impl Plane {
    // Reject frames where the calibrated stroke boundaries have disappeared.
    fn visible(&self, frame: &[u8]) -> bool {
        let Area { w, h, .. } = self.crop;
        let mut signal = 0.;
        let mut weights = 0.;
        let mut possible = 0.;
        let mut supported = 0.;
        for &i in &self.pixels {
            if self.opacity[i] < 0.20 {
                continue;
            }
            let (a, b) = (i % w, i / w);
            if a < 2 || b < 2 || a + 2 >= w || b + 2 >= h {
                continue;
            }
            for k in [i - 2, i + 2, i - 2 * w, i + 2 * w] {
                let d = self.opacity[i] - self.opacity[k];
                if d > 0.18 {
                    signal += d * (frame[i] as f32 - frame[k] as f32);
                    weights += d;
                    let gap = (235. - frame[k] as f32).max(0.);
                    possible += d * gap;
                    if frame[i] as f32 - frame[k] as f32 > (gap * 0.085).max(1.) {
                        supported += d * gap;
                    }
                }
            }
        }
        weights < 3.
            || (signal > weights * 0.35
                && (possible < weights * 24. || supported > possible * 0.18))
    }
    fn apply(
        &self,
        plane: &mut [u8],
        stride: usize,
        mode: Mode,
        white: f32,
        delta: [isize; 2],
    ) -> bool {
        let Area { w, h, .. } = self.crop;
        let text_mode = mode.is_text();
        let dark = mode == Mode::Dark && white == 235.;
        let mut raw = sample(plane, stride, self.crop, delta);
        if dark {
            raw.iter_mut().for_each(|v| *v = mirror(*v));
        }
        if text_mode && white == 235. && !self.visible(&raw) {
            return false;
        }
        let x = self.crop.x as isize + delta[0];
        let y = self.crop.y as isize + delta[1];
        let height = (plane.len() / stride) as isize;
        let inside = |px: usize, py: usize| {
            (0..stride as isize).contains(&(x + px as isize))
                && (0..height).contains(&(y + py as isize))
        };
        let in_bounds = inside(0, 0) && inside(w - 1, h - 1);
        if let Some(windows) = self.fill.as_ref().filter(|_| in_bounds) {
            let sums = Window::integral(&self.mask, w, |i| {
                if self.mask[i] == 0 {
                    raw[i] as u32
                } else {
                    0
                }
            });
            let base = y as usize * stride + x as usize;
            for (&i, window) in self.pixels.iter().zip(windows) {
                if let Some(value) = window.mean(&sums) {
                    plane[base + i / w * stride + i % w] = value;
                }
            }
            return true;
        }
        let clipped;
        let mask = if in_bounds {
            &self.mask
        } else {
            clipped = self
                .mask
                .iter()
                .enumerate()
                .map(|(i, &m)| m | u8::from(!inside(i % w, i / w)))
                .collect();
            &clipped
        };
        let stats = Stats::new(&raw, w, mask);
        let mut inverse = raw;
        if text_mode {
            for &i in &self.pixels {
                let a = self.opacity[i].min(0.78);
                inverse[i] = ((inverse[i] as f32 - a * white) / (1. - a))
                    .round()
                    .clamp(0., 255.) as u8;
            }
        }
        for &i in &self.pixels {
            let (px, py) = (i % w, i / w);
            if !inside(px, py) {
                continue;
            }
            let mut r = self.radius;
            let (mut mean, mut var, mut count) = stats.at(px, py, r);
            while count < r.max(6) && r < w.max(h) {
                r = r * 3 / 2 + 1;
                (mean, var, count) = stats.at(px, py, r);
            }
            if count == 0 {
                continue;
            }
            if text_mode {
                let mut values = [0u8; 25];
                for (k, v) in values.iter_mut().enumerate() {
                    *v = inverse[(py + k / 5).saturating_sub(2).min(h - 1) * w
                        + (px + k % 5).saturating_sub(2).min(w - 1)];
                }
                let mid = *values.select_nth_unstable(12).1 as f32;
                let detail = var / (var + if white == 235. { 240. } else { 150. });
                let preserve = if self.opacity[i] > 0.90 { 0.12 } else { 1. };
                mean += (mid - mean) * detail * preserve;
                // A narrow dark contour may pass through the entire mask. Follow
                // its direction in the recovered signal instead of averaging it away.
                if white == 235.
                    && px >= 4
                    && py >= 4
                    && px + 4 < w
                    && py + 4 < h
                    && inverse[i] as f32 + 30. < mean
                {
                    let mut best = 255.;
                    for off in [1, w, w - 1, w + 1] {
                        let mut line = [
                            inverse[i - 2 * off],
                            inverse[i - off],
                            inverse[i],
                            inverse[i + off],
                            inverse[i + 2 * off],
                        ];
                        line.sort_unstable();
                        let support = (line[2] as f32 + line[3] as f32) * 0.5;
                        if support < best {
                            best = support;
                        }
                    }
                    if best + 24. < mean
                        && (self.opacity[i] < 0.12 || (self.opacity[i] - 0.5).abs() < 0.125)
                    {
                        let weight = ((mean - best - 24.) / 45.).clamp(0., 1.);
                        mean += (best - mean) * weight * 0.9;
                    }
                }
            }
            let value = mean.round().clamp(0., 255.) as u8;
            plane[(py as isize + y) as usize * stride + (px as isize + x) as usize] =
                if dark { mirror(value) } else { value };
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rectangle_clamps_and_aligns() {
        assert_eq!(
            Area::from_points([123, 75], [3, 7], 100, 60),
            Some(Area {
                x: 2,
                y: 6,
                w: 98,
                h: 54
            })
        );
        assert!(Area::from_points([0, 0], [2, 2], 100, 60).is_none());
    }
    #[test]
    fn cached_fill_matches_reference_on_masks_and_moving_edges() {
        use crate::motion::Keyframe;
        let (w, h) = (320, 180);
        for seed in 0..12 {
            let mut r = Region::rect(
                Area {
                    x: 0,
                    y: 0,
                    w: 80 + seed * 2,
                    h: 44,
                },
                3.,
                Mode::Fill,
            );
            if seed % 2 == 0 {
                r.mask = Some(
                    (0..r.area.w * r.area.h)
                        .map(|i| u8::from((i * 17 + seed) % 29 > 5))
                        .collect::<Vec<_>>()
                        .into(),
                );
            }
            if seed % 3 != 0 {
                r.keys = vec![
                    Keyframe::at(0., r.area),
                    Keyframe {
                        time: 2.,
                        x: w - r.area.w,
                        y: h - r.area.h,
                    },
                ];
            }
            let fast = Repair::calibrate(r.clone(), w, h, &[]).unwrap();
            let mut reference = Repair::calibrate(r, w, h, &[]).unwrap();
            let (y, uv) = reference.planes.as_mut().unwrap();
            y.fill = None;
            uv.fill = None;
            for frame in 0..=20 {
                let t = frame as f64 / 10.;
                let mut a: Vec<u8> = (0..w * h * 3 / 2)
                    .map(|i| ((i * 13 + i / 39 + seed * 7 + frame * 19) % 256) as u8)
                    .collect();
                let mut b = a.clone();
                fast.apply(&mut a, w, h, t);
                reference.apply(&mut b, w, h, t);
                assert!(a == b, "mask {seed}, frame {frame}");
            }
        }
    }
    #[test]
    fn repairs_only_during_range() {
        for mode in [Mode::Light, Mode::Fill] {
            let a = Area {
                x: 0,
                y: 0,
                w: 20,
                h: 20,
            };
            let mut f = vec![128; 64 * 48 * 3 / 2];
            f[..64 * 48].fill(54);
            for y in 5..13 {
                f[64 * y + 7..64 * y + 12].fill(146);
            }
            let c = a.padded(64, 48);
            let crop = (0..c.h)
                .flat_map(|y| f[y * 64..y * 64 + c.w].iter().copied())
                .collect();
            let r = Repair::calibrate(
                Region {
                    area: a,
                    mask: None,
                    enabled: true,
                    mode,
                    block: default_block(),
                    start: 1.,
                    end: 2.,
                    keys: vec![],
                    hold: false,
                },
                64,
                48,
                &[crop],
            )
            .unwrap();
            let original = f.clone();
            r.apply(&mut f, 64, 48, 0.);
            r.apply(&mut f, 64, 48, 2.);
            assert_eq!(f, original);
            r.apply(&mut f, 64, 48, 1.);
            assert_eq!(f[64 * 6 + 8], 54);
            assert_eq!(f[40 * 64 + 1], 54);
        }
    }
}
