use watermark_studio::{
    media::{self, Stop},
    motion::Keyframe,
    repair::{Area, Mode, Region, Repair},
};

fn layer(mode: Mode) -> Region {
    Region::rect(
        Area {
            x: 0,
            y: 0,
            w: 20,
            h: 16,
        },
        2.,
        mode,
    )
}

#[test]
fn dark_text_reverses_luma_only_and_skips_missing_strokes() {
    let r = layer(Mode::Dark);
    let c = r.area.padded(64, 48);
    let mut samples = Vec::new();
    for background in [154, 210, 178, 192] {
        let mut pixels = vec![background; c.w * c.h];
        for y in 4..13 {
            pixels[y * c.w + 7..y * c.w + 11].fill(60);
        }
        samples.push(pixels);
    }
    let plan = Repair::calibrate(r.clone(), 64, 48, &samples).unwrap();
    let mut frame = vec![128; 64 * 48 * 3 / 2];
    frame[..64 * 48].fill(178);
    let empty = frame.clone();
    plan.apply(&mut frame, 64, 48, 0.);
    assert_eq!(frame, empty);
    for y in 4..13 {
        frame[y * 64 + 7..y * 64 + 11].fill(60);
    }
    plan.apply(&mut frame, 64, 48, 1.);
    assert_eq!(frame, empty);
    assert!(Repair::calibrate(r, 64, 48, &[vec![180; c.w * c.h]])
        .err()
        .unwrap()
        .contains("深色"));
}

#[test]
fn mosaic_means_ignore_holes_and_use_partial_edge_blocks() {
    let mut r = layer(Mode::Mosaic);
    r.block = 8;
    let mut mask = vec![1; 320];
    mask[0] = 0;
    r.mask = Some(mask.into());
    let plan = Repair::calibrate(r, 64, 48, &[]).unwrap();
    let mut f = vec![128; 64 * 48 * 3 / 2];
    for y in 0..16 {
        f[y * 64..y * 64 + 8].fill(90);
        f[y * 64 + 8..y * 64 + 12].fill(70);
        f[y * 64 + 12..y * 64 + 16].fill(110);
        f[y * 64 + 16..y * 64 + 18].fill(30);
        f[y * 64 + 18..y * 64 + 20].fill(50);
    }
    f[0] = 248;
    f[64 * 48] = 0;
    plan.apply(&mut f, 64, 48, 1.);
    assert_eq!(f[0], 248);
    assert!(f[1..16].iter().all(|&v| v == 90));
    assert_eq!(&f[16..21], &[40, 40, 40, 40, 128]);
    assert_eq!(&f[64 * 48..64 * 48 + 5], &[120, 120, 120, 120, 128]);
}
#[test]
fn blackout_follows_motion_and_preserves_holes_and_inactive_frames() {
    let mut r = layer(Mode::Black);
    r.start = 0.5;
    r.end = 1.5;
    r.keys = vec![
        Keyframe::at(0., r.area),
        Keyframe {
            time: 1.,
            x: 44,
            y: 32,
        },
    ];
    let mut mask = vec![1; 320];
    for i in [0, 1, 20, 21] {
        mask[i] = 0;
    }
    r.mask = Some(mask.into());
    let original = vec![75; 64 * 48 * 3 / 2];
    let plan = Repair::calibrate(r.clone(), 64, 48, &[]).unwrap();
    for t in [0., 0.5, 1., 1.5] {
        let mut frame = original.clone();
        plan.apply(&mut frame, 64, 48, t);
        let mut expected = original.clone();
        let a = r.area_at(t);
        if (0.5..1.5).contains(&t) {
            for y in 0..16 {
                for x in 0..20 {
                    if x < 2 && y < 2 {
                        continue;
                    }
                    expected[(a.y + y) * 64 + a.x + x] = 16;
                    for start in [3072, 3840] {
                        expected[start + (a.y + y) / 2 * 32 + (a.x + x) / 2] = 128;
                    }
                }
            }
        }
        assert_eq!(frame, expected, "time {t}");
    }
}
#[test]
fn moving_dark_strokes_align_at_both_frame_edges() {
    let mut r = layer(Mode::Dark);
    r.keys = vec![
        Keyframe::at(0., r.area),
        Keyframe {
            time: 1.,
            x: 44,
            y: 32,
        },
    ];
    // Moving calibration uses a centred reference with translated sampling.
    let crop = Area {
        x: 22,
        y: 16,
        ..r.area
    }
    .padded(64, 48);
    let mut sample = vec![184; crop.w * crop.h];
    for y in 4..12 {
        let i = (16 + y - crop.y) * crop.w + 22 - crop.x + 8;
        sample[i..i + 4].fill(50);
    }
    let plan = Repair::calibrate(r.clone(), 64, 48, &[sample]).unwrap();
    for time in [0., 0.5, 1.] {
        let a = r.area_at(time);
        let mut f = vec![128; 64 * 48 * 3 / 2];
        f[..64 * 48].fill(184);
        let clean = f.clone();
        for y in 4..12 {
            let i = (a.y + y) * 64 + a.x + 8;
            f[i..i + 4].fill(50);
        }
        plan.apply(&mut f, 64, 48, time);
        assert_eq!(f, clean, "moving dark stroke at {time}");
    }
}

#[test]
fn legacy_default_and_invalid_block_sizes() {
    let mut json = serde_json::to_value(layer(Mode::Fill)).unwrap();
    json.as_object_mut().unwrap().remove("block");
    let mut r: Region = serde_json::from_value(json).unwrap();
    assert_eq!(r.block, 16);
    r.mode = Mode::Mosaic;
    for b in [0, 2, 5, 97, usize::MAX] {
        r.block = b;
        assert!(Repair::calibrate(r.clone(), 64, 48, &[]).is_err());
    }
    for b in [4, 96] {
        r.block = b;
        assert_eq!(
            r,
            serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap()
        );
        assert!(Repair::calibrate(r.clone(), 64, 48, &[]).is_ok());
    }
}

#[test]
#[ignore = "Requires local FFmpeg with lavfi, FFprobe and libx264"]
fn combined_preview_and_encoded_pixels() {
    let folder = std::env::temp_dir().join(format!(
        "wmstudio-v05-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&folder).unwrap();
    let input = folder.join("dark.mp4");
    let output = folder.join("processed.mp4");
    let status=std::process::Command::new("ffmpeg").args(["-v","error","-f","lavfi","-i",
        "color=c=white:s=160x96:r=24:d=2,drawbox=x=8:y=4:w=4:h=9:c=black:t=fill,drawbox=x=48:y=20:w=8:h=16:c=black:t=fill",
        "-an","-c:v","libx264","-crf","12"]).arg(&input).status().unwrap();
    assert!(status.success());
    let v = media::inspect(input.clone()).unwrap();
    let dark = layer(Mode::Dark);
    let mut mosaic = layer(Mode::Mosaic);
    mosaic.area = Area {
        x: 48,
        y: 20,
        w: 16,
        h: 16,
    };
    let mut black = layer(Mode::Black);
    black.area = Area {
        x: 100,
        y: 20,
        w: 20,
        h: 16,
    };
    black.start = 0.5;
    black.end = 1.5;
    let stop = Stop::default();
    // Draw fill last, on top of blackout. The overlap must remain black.
    let mut overlap = black.clone();
    overlap.mode = Mode::Fill;
    let plans = media::prepare(&v, &[dark, mosaic, black, overlap], &stop).unwrap();
    let mut preview = media::frame(&v, 1.).unwrap();
    assert!(preview[8 * 160 + 10] < 40);
    media::apply(&v, 1., &mut preview, &plans);
    let check = |data: &[u8]| {
        assert!(data[8 * 160 + 10] > 210);
        for x in [51, 60] {
            assert!(data[28 * 160 + x].abs_diff(126) < 10);
        }
        assert!(data[28 * 160 + 110] < 26);
        assert!(data[28 * 160 + 130] > 220);
    };
    check(&preview);
    assert_eq!(
        media::export(&v, &plans, &output, 14, &stop, |_| {}).unwrap(),
        48
    );
    let result = media::inspect(output.clone()).unwrap();
    check(&media::frame(&result, 1.).unwrap());
    for t in [0.25, 1.75] {
        assert!(media::frame(&result, t).unwrap()[28 * 160 + 110] > 220);
    }
    for path in [input, output] {
        std::fs::remove_file(path).unwrap();
    }
    std::fs::remove_dir(folder).unwrap();
}
