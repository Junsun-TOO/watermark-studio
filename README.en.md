# Watermark Studio 0.2.0 · 净影

[简体中文](./README.md) · **English**

Watermark Studio removes fixed watermarks from videos on Windows x64. All processing runs locally. Rust handles the interface, masks, multi-frame analysis, and pixel repair. FFmpeg and FFprobe handle media inspection, decoding, and export.

The app interface is in Simplified Chinese. This guide includes the Chinese control labels so you can find them in the app.

## Download

[Windows x64 portable ZIP](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.2.0/Watermark-Studio-v0.2.0-Windows-x64.zip) · [Lite ZIP](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.2.0/Watermark-Studio-v0.2.0-Windows-x64-Lite.zip) · [Release notes and SHA-256 checksums](https://github.com/Junsun-TOO/watermark-studio/releases/tag/v0.2.0)

**Choose the portable ZIP for your first installation.** It includes FFmpeg and FFprobe. The Lite build requires FFmpeg with libx264 support. Place `ffmpeg.exe` and `ffprobe.exe` next to the app or add them to your `PATH`. GitHub’s **Source code** archives are for building the app yourself.

## Quick start

1. Extract the entire ZIP and run `净影.exe`. Keep the bundled media tools in the same folder. Drag a video into the window or press **Ctrl + O**.
2. For fixed white text, choose **Rectangle (矩形)** and leave a few pixels around the lettering. For a dark, solid, or irregular logo, paint over it with **Brush (画笔)**. Rectangles default to **Light text (浅色文字)**. New brush masks default to **Region fill (区域填补)**. You can change the method in the right panel.
3. Drag inside a selection to move it, or drag one of its eight handles to resize it. You can also enter coordinates, width, and height in the right panel. Rectangle positions and dimensions snap to even pixels for YUV 4:2:0. The minimum rectangle size is 6 × 6 pixels.
4. Use the brush to add to the selected mask or **Eraser (橡皮擦)** to cut holes in it. Click **New selection (＋ 新选区)** before painting another watermark that needs its own timing or repair method. The eye icon toggles a selection for both preview and export.
5. Scrub the timeline or step through frames with the arrow keys. Click **Use current frame (取当前帧)** beside **Start (开始)** and **End (结束)**. The end marks the first frame to leave untouched. The green bar shows the active interval. The selection outline turns orange outside it.
6. Choose **Split (分屏)** for synchronized side-by-side playback, or **Wipe (滑动)** to drag a divider across the image. Double-click to center the divider. Hold **Space** to see the original. Preview playback is silent. Export retains audio.
7. Select a quality preset and click **Export video (导出视频)**. Choose a new MP4 filename. Keep the input file available until the export finishes. You can cancel the export, and existing files are never overwritten.

## Keyboard shortcuts

| Action | Keys |
| --- | --- |
| Rectangle, brush, eraser | R, B, E |
| Decrease or increase brush size | `[`, `]` |
| Edit, repaired view, split, wipe | 1, 2, 3, 4 |
| Show the original temporarily | Hold Space |
| Duplicate or delete a selection | Ctrl + D, Delete |
| Undo or redo | Ctrl + Z, Ctrl + Y or Ctrl + Shift + Z |
| Cancel a stroke or deselect | Esc |
| Previous or next frame | Left or right arrow |

The editor remembers the last 60 selection edits for the current video. Each drag or brush stroke counts as one edit. Opening another video clears the history. Export your work before switching videos or closing the app.

## What to expect

- **Fixed watermarks.** If a watermark jumps between positions, create a selection and time range for each position. The app does not automatically track a continuously moving watermark.
- **Light text.** Starting at each selection’s start time, the app samples up to 90 frames over at most 30 seconds to estimate the shape and opacity of light strokes. A changing background helps separate the watermark from the scene. For a static background or a faint or intermittent logo, adjust the time range or try Region fill.
- **Region fill.** Only masked pixels are filled. Unpainted areas and holes made with the eraser remain intact. Keep subtitles you want to preserve outside the mask. Fully hidden textures cannot be recovered exactly. Fine lines, fast motion, and high-contrast edges can show blur, ghosting, or breaks.
- **Preview and export.** Silent previews run at up to 18 fps. The app exports constant-frame-rate H.264 video in 8-bit YUV 4:2:0. Compatible audio tracks are copied directly. Others are encoded as AAC. Burned-in subtitles remain in the picture. Separate subtitle tracks, chapters, and attachments are omitted. Odd dimensions round up to even values. Rotated video is exported in its displayed orientation, and variable-frame-rate video is resampled. Use SDR footage for best results. The app is not tuned for HDR color grading.
- **Quality.** Standard (标准), HD (高清), and Fine (精细) use CRF 23, 18, and 15 respectively. Higher quality usually produces larger files.

## Build and test

You need Windows, the Rust MSVC toolchain, Visual Studio C++ Build Tools, FFmpeg, and FFprobe. The Windows SDK provides the resource compiler for the app icon. The app looks for both media tools beside its executable before checking `PATH`.

```powershell
cargo build --release --locked
cargo test --release --lib
cargo run --release -- "D:\Videos\sample.mp4"
```

The included `build.ps1` also supports a project-local Rust toolchain. Run `.\build.ps1 -Portable` to bundle your local FFmpeg and FFprobe binaries for personal use.

### Video export test

```powershell
$env:TEST_VIDEO = "D:\Videos\sample.mp4"
$env:TEST_AREA = "100,80,150,70"
$env:TEST_OUT = "D:\Videos\new-test-output.mp4"
cargo test --release --test video round_trip -- --ignored --nocapture
```

Set `TEST_AREA` to four even pixel values in the order left, top, width, height. The test uses Light text by default. Set `$env:FILL = "1"` to test Region fill. Choose an output path that does not already exist.

### Interface test

Run the following from the project root with a 1440 × 1080 (4:3) test clip. The test simulates drawing, moving, resizing, undoing, redoing, duplicating, deleting, comparing views, painting, erasing, and playing video.

```powershell
$env:WATERMARK_UI_CHECK = "1"
cargo run --release --features ui-check -- "D:\Videos\sample.mp4"
```

Inspect the `failures` list in `checks/ui02.txt` and the rendered frames in `checks/v02-*.ppm`. Set `$env:WATERMARK_COMPACT_CHECK = "1"` to test a 1000 × 650 window. Release packages exclude the interface test hooks.

### Brush export test

This test generates a silent video and checks erased pixels, time boundaries, and disabled selections after encoding.

```powershell
cargo test --release --test video brush_hole_and_time_range_survive_encoding -- --ignored
```

## Third-party components

The full package includes unmodified `ffmpeg.exe` and `ffprobe.exe` binaries from the [yt-dlp/FFmpeg-Builds Windows x64 static GPL build](https://github.com/yt-dlp/FFmpeg-Builds/releases/tag/autobuild-2026-11-29-21-54). The corresponding [FFmpeg source](https://github.com/FFmpeg/FFmpeg/tree/bfce5ca571) and [build scripts](https://github.com/yt-dlp/FFmpeg-Builds/tree/autobuild-2026-11-29-21-54) are available separately. The full package includes the FFmpeg license and build information. Both packages include Rust dependency notices.

Only edit videos you have permission to modify.
