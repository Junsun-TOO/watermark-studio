# Watermark Studio 0.3.0 · 净影

[简体中文](./README.md) · **English**

Watermark Studio is a Windows x64 video editor for fixed watermarks. Draw a rectangle or paint a mask, compare the result with the original, then export one video or a batch. All processing runs locally.

**[Download v0.3.0 for Windows x64](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.3.0/Watermark-Studio-v0.3.0-Windows-x64.zip)** · [Lite ZIP](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.3.0/Watermark-Studio-v0.3.0-Windows-x64-Lite.zip) · [SHA-256 checksums](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.3.0/SHA256SUMS.txt) · [Release notes](https://github.com/Junsun-TOO/watermark-studio/releases/tag/v0.3.0)

The **portable ZIP** includes FFmpeg and FFprobe. Extract the entire archive and run `净影.exe`. For **Lite**, place `ffmpeg.exe` and `ffprobe.exe` beside the app or add them to `PATH`. Both editions require [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). The GitHub source archives are for developers.

![Watermark Studio editor](./docs/images/editor.png)

## What's new in v0.3.0

- **Tauri 2 interface** with English and Simplified Chinese, light and dark modes, and custom accent colors.
- **Batch queue** with shared selections, one to three concurrent jobs, pause, retry, and recovery after restart.
- **Export controls** for MP4, MOV, MKV, and WebM. The app tests NVENC, Intel QSV, and AMD AMF, with CPU fallback.

## Appearance and language

Use **EN / 中文** in the top bar to switch languages without closing the video. Open the palette to choose Dark, Light, or System. Pick one of seven accent colors, use the color picker, or enter a six-digit HEX value. The app saves these preferences locally.

<details>
<summary>View appearance settings</summary>

![Light mode with a custom purple accent](./docs/images/appearance.png)

</details>

## Quick start

1. Extract the entire ZIP and run `净影.exe`. Keep the bundled media tools in the same folder. Drag a video into the window or press **Ctrl + O**.
2. For fixed white text, choose **Rectangle (矩形)** and leave a few pixels around the lettering. For a dark, solid, or irregular logo, paint over it with **Brush (画笔)**. Rectangles default to **Light text (浅色文字)**. New brush masks default to **Region fill (区域填补)**. You can change the method in the right panel.
3. Drag inside a selection to move it, or drag one of its eight handles to resize it. You can also enter coordinates, width, and height in the right panel. Rectangle positions and dimensions snap to even pixels for YUV 4:2:0. The minimum rectangle size is 6 × 6 pixels.
4. Use the brush to add to the selected mask or **Eraser (橡皮擦)** to cut holes in it. Click **New (新选区)** before painting another watermark that needs its own timing or repair method. The eye icon toggles a selection for both preview and export.
5. Scrub the timeline or step through frames with the arrow keys. Click **Use playhead (取当前帧)** beside **Start (开始)** and **End (结束)**. The end marks the first frame to leave untouched. The accent bar shows the active interval. The selection outline turns orange outside it.
6. Choose **Split (分屏)** for synchronized side-by-side playback, or **Wipe (滑动)** to drag a divider across the image. Double-click to center the divider. Hold **Space** to see the original. Preview playback is silent. Export retains audio by default.
7. Click **Export (导出视频)**, review the encoding, size, and audio settings, then choose **Save video as… (选择位置并导出)**. Save to a new file and keep the input available until the export finishes. You can cancel the export. Existing files are preserved.

## Batch queue

1. Mark the watermark in the editor and choose **Batch (批量处理)**. An empty queue includes the current video. Alternatively, drop multiple files or a folder, click **Edit selection (编辑选区)** on a task, draw a selection, and click **Apply to batch (应用到队列)**. Folder import reads the top level only and skips duplicate paths.
2. Waiting tasks share one template. Each video scales rectangles and brush masks to its own dimensions and runs its own analysis. Choose footage with similar relative watermark positions. **Use current (套用当前选区)** replaces the template. Timing scales with the video duration by default. You can also use absolute seconds. Selections ending at the source end extend to the target end.
3. Keep the source folders or select a shared output directory. Use `{name}` for the original stem and `{n}` for a three-digit sequence number, for example `{n}_{name}_clean`. The app adds the extension and numbers conflicting names.
4. Choose one to three simultaneous videos and click **Start batch (开始处理)**. Pause, resume, or cancel one task or the queue. A failed task leaves the others running. Hover over an error for details, correct the problem, then use **Requeue (重新排队)** or **Retry failed (重试失败)** and start again.
5. Queue records, paths, the template, and output preferences are stored in `%LOCALAPPDATA%\WatermarkStudio\queue.json`. Closing stops active tasks. On reopening, unfinished videos wait for a manual start and restart from the beginning. Clearing the queue removes its records and template while keeping the video files. Only one window can save the queue at a time.

## Export options

- MP4 and MKV support H.264, H.265, and AV1. MOV supports H.264 and H.265. WebM uses AV1. Keep source dimensions and frame rate or choose a short-edge size and frame rate.
- Short test encodes check NVIDIA NVENC, Intel QSV, and AMD AMF. Automatic mode prefers a working hardware encoder. The app falls back to CPU encoding if hardware is unavailable or fails during encoding. Hover over the expected encoder for diagnostics. Pixel repair runs on the CPU.
- Lower quality values give higher fidelity. Target bitrate mode shows an approximate size for a single export. Choose to keep, encode, or remove audio. Keep mode copies compatible tracks and otherwise uses AAC or Opus for WebM.
- A custom FFmpeg build needs libx264, libx265, and libsvtav1 for the respective CPU encoders, plus libopus for WebM audio encoding.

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
- **Preview and export.** Silent previews run at up to 18 fps. The default is constant-frame-rate H.264 in 8-bit YUV 4:2:0. Burned-in subtitles remain in the picture. Separate subtitle tracks, chapters, and attachments are omitted. Odd dimensions round up to even values. Rotated video is exported in its displayed orientation, and variable-frame-rate video is resampled. Use SDR footage for best results. The app is not tuned for HDR color grading.
- **Quality.** Standard (标准), HD (高清), and Fine (精细) use quality values of 23, 18, and 15 respectively. Results vary by encoder. Higher quality usually produces larger files.

## Build and test

Rust handles selections, repair, and queue scheduling. Tauri 2 embeds the files in `ui/` at build time. No separate frontend server is required.

You need Windows, the Rust MSVC toolchain, Visual Studio C++ Build Tools, FFmpeg, and FFprobe. The Windows SDK provides the resource compiler for the app icon. The app looks for both media tools beside its executable before checking `PATH`.

```powershell
cargo build --release --locked
cargo test --release --lib
cargo test --release --locked --test v03 -- --include-ignored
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

Use a 1440 × 1080 clip with fixed light text near (1080, 584). The WebView2 smoke test checks language, colors, compact layout, selection editing, playback, repair, and batch export. It uses an isolated task queue and writes output under `checks/`.

```powershell
$env:WATERMARK_UI_CHECK = "1"
cargo run --release --features ui-check -- "D:\Videos\sample.mp4"
```

Inspect `errors` in `checks/tauri-test.json` and the `checks/tauri-*.png` screenshots. Remove the environment variable after testing. The default build excludes the test hooks.

### Brush export test

This test generates a silent video and checks erased pixels, time boundaries, and disabled selections after encoding.

```powershell
cargo test --release --test video brush_hole_and_time_range_survive_encoding -- --ignored
```

## Third-party components

The full package includes unmodified `ffmpeg.exe` and `ffprobe.exe` binaries from the [yt-dlp/FFmpeg-Builds Windows x64 static GPL build](https://github.com/yt-dlp/FFmpeg-Builds/releases/tag/autobuild-2026-11-29-21-54). The corresponding [FFmpeg source](https://github.com/FFmpeg/FFmpeg/tree/bfce5ca571) and [build scripts](https://github.com/yt-dlp/FFmpeg-Builds/tree/autobuild-2026-11-29-21-54) are available separately. The full package includes the FFmpeg license and build information. Both packages include Rust dependency notices.

Only edit videos you have permission to modify.
