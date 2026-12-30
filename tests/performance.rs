//! Run with cargo test --release --test performance -- --ignored --nocapture
use std::{hint::black_box, time::Instant};
use watermark_studio::repair::{Area, Mode, Region, Repair};

#[test]
#[ignore = "Local timing comparison, not a machine-specific CI threshold"]
fn steady_state() {
    let (w, h) = (1920, 1080);
    let original: Vec<u8> = (0..w * h * 3 / 2)
        .map(|i| ((i * 113 + i / 197) % 220 + 16) as u8)
        .collect();
    for mode in [Mode::Fill, Mode::Mosaic, Mode::Black] {
        let r = Region::rect(
            Area {
                x: 700,
                y: 380,
                w: 480,
                h: 160,
            },
            5.,
            mode,
        );
        let plan = Repair::calibrate(r, w, h, &[]).unwrap();
        let mut frame = original.clone();
        let mut timings = vec![];
        for _ in 0..7 {
            frame.copy_from_slice(&original);
            let start = Instant::now();
            for _ in 0..36 {
                plan.apply(black_box(&mut frame), w, h, 1.);
            }
            timings.push(start.elapsed().as_secs_f64() * 1e6 / 36.);
        }
        timings.sort_by(f64::total_cmp);
        let hash = frame
            .iter()
            .fold(0u64, |h, &v| h.wrapping_mul(31).wrapping_add(v as u64));
        println!(
            "{mode:?} median {:.1} us/frame, checksum {hash:016x}",
            timings[3]
        );
        assert_ne!(frame, original);
    }
}
