# Watermark Studio 1.0.0

[简体中文](./README.md) · **English**

Watermark Studio is a Windows x64 video editor for stationary and moving watermarks. Draw a rectangle or paint a mask, track its position, compare the result with the original, and export one video or a batch. All processing runs locally.

**[Download the Windows x64 installer](https://github.com/Junsun-TOO/watermark-studio/releases/download/v1.0.0/Watermark-Studio-v1.0.0-Windows-x64-Setup.exe)** · [Portable ZIP](https://github.com/Junsun-TOO/watermark-studio/releases/download/v1.0.0/Watermark-Studio-v1.0.0-Windows-x64.zip) · [Lite ZIP](https://github.com/Junsun-TOO/watermark-studio/releases/download/v1.0.0/Watermark-Studio-v1.0.0-Windows-x64-Lite.zip) · [SHA-256 checksums](https://github.com/Junsun-TOO/watermark-studio/releases/download/v1.0.0/SHA256SUMS.txt) · [Release notes](https://github.com/Junsun-TOO/watermark-studio/releases/tag/v1.0.0)

Run the installer or extract the entire ZIP and open `净影.exe`. Click **EN** in the upper-right corner to switch to English. The app remembers your choice.

![English editor showing a tracked watermark, its motion path, and position keyframes](./docs/images/editor.en.png)

Click **Try a project** on the start screen to open the six-second demo. Click a diamond on the timeline to jump between its three keyframes, then choose **Split** to compare the original and repaired views. All packages include the demo. Save your edits as a separate project.

## Which download should I choose?

| Windows x64 package | What you need |
| --- | --- |
| **Installer** | Includes FFmpeg and FFprobe. Installs for the current user with an optional desktop shortcut. The installer is unsigned. Uninstall through Windows Settings → Apps. Save personal projects outside the installation folder. |
| **Portable** | Includes FFmpeg and FFprobe. Keep both executables beside the app. |
| **Lite** | Supply `ffmpeg.exe` and `ffprobe.exe` in the app folder or on your `PATH`. |

All packages require [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Keep the `examples` folder beside the app to use the demo. The GitHub source archives are for developers.

## Recent projects

Open **Project → Recent projects** or press **Ctrl + Shift + P**. Search by file name or folder, then press Enter to open the first match. Pin frequently used projects, remove individual entries with × or choose **Clear unpinned**. Removing an entry leaves the project file and video on disk.

The app stores up to 30 entries locally, including the path, last opened or saved date and selection count. The bundled demo is excluded. If you move a project, open it in its new location and remove the old entry.

![Search and pin recent projects](./docs/images/projects.en.png)

## Choosing a repair or cover method

- **Dark text** targets black or translucent dark lettering on light backgrounds. Leave a few pixels around the strokes and choose **Split** to check the result. Try **Region fill** if the letters blend into the scene.
- **Mosaic** uses blocks of 4 to 96 pixels, with a default of 16. Switch methods or release the slider to refresh the current frame in Result, Split or Wipe. The grid moves with the selection. Batch jobs keep the same block size in pixels.
- **Blackout** covers the selection with solid black after other repairs. Use it for sensitive details such as account numbers. Mosaic may leave recognizable details. Review every exported frame, especially around lost tracks, time boundaries and holes in the mask.
- Choose separate defaults for rectangles and brushes. Each selection’s method and block size support undo, redo, project saving and batch export. Older projects still open. Use v0.5 or later to open projects with the new methods.

![Split comparison of a moving watermark and a 32-pixel mosaic](./docs/images/mosaic.en.png)

## Tracking and projects

- **Motion tracking** creates editable position keyframes. If tracking loses the mark, the app keeps later manual keys or stops the repair after the last reliable frame.
- **Project files** save your masks, paths, playhead position and export settings for a later session.
- **Zoom and pan** with the mouse wheel up to 8× the fitted view. Middle-drag or hold Shift while dragging to pan. Click the percentage or **Fit** to reset.

## Appearance and language

Click the palette icon to open **Appearance**. Under **Language**, choose **English** or **简体中文**. To switch back to Simplified Chinese, click **中文** in the top bar.

Choose **Dark**, **Light**, or **System** under **Theme**. For **Accent color**, select a swatch, open the color picker, or enter a six-digit HEX value such as `#7357D8`. Changes apply immediately without clearing your selections or queue.

![Appearance in English with Light and English selected and a purple accent](./docs/images/appearance.en.png)

## Quick start

1. Click **Open video**, press **Ctrl + O**, or drop a file onto the **Editor**.
2. For a white or translucent watermark, use **Rectangle** and select **Light text**. Leave a few pixels around the lettering. For a solid logo or irregular shape, choose **Brush** and **Region fill**. Use **Eraser** to remove parts of the mask.
3. Drag the selection to move it or use the eight handles to resize it. For precise placement, edit **X**, **Y**, **W**, and **H** under **Position & size**. Coordinates and dimensions snap to even pixels. The minimum selection is 6 × 6 pixels.
4. To repair only part of a clip, position the playhead and click **Use playhead** for **Start** and **End** under **Active interval**. The end marks the first frame to leave untouched. Use **New** for a separate selection with its own timing or repair method.
5. Click **Preview repair**. Choose **Split** to see both views side by side, or **Wipe** to drag a divider across the frame. Hold **Space** to see the original. The eye icon in **Selections** toggles a region for both preview and export.
6. Click **Export**, review the video and audio settings, and choose **Save video as…**. Choose a new filename. The original stays intact.

## Follow a moving watermark

1. Go to the first frame where the mark appears. Draw a tight rectangle around distinct lettering or edges, leaving a few pixels of background. Set the **Active interval** if the mark appears for only part of the clip.
2. Click **Track forward** above the timeline. Tracking runs from the current frame to the next existing keyframe or the end of the interval. Cancel to keep the original path. Undo reverses a whole tracking pass.
3. Scrub through the video or click a diamond on the timeline. Drag the selection to correct an existing position or record a new one. Choose **Linear** for straight motion between points or **Hold** for jumps. Tracking is available in **Linear** mode.
4. To draw the path yourself, press **K** at the starting position, move to another frame, and drag the selection. Size, brush strokes and eraser holes apply to the entire path. The first and last positions are held outside the keyed span. Only frames in the active interval are repaired.
5. If tracking loses the mark and there are no later active keys, the repair stops after the last reliable frame. Choose **Restore interval** to extend the repair again. If there are later keys, the app keeps them and the original interval. Check the path between them.

Use the path icon to hide the guide. Clearing the path freezes the selection at its current position. Preview, playback and export use the same path. Guides are never burned into the video.

## Save and reopen a project

Choose **Project → Save project** or press **Ctrl + S** to write a `.wmstudio` file. Resume with **Open project…**, drop a project into the app, or pass its path on the command line. If you have unsaved edits, the app prompts you before switching videos or closing the window.

The project references the original video. Queue jobs and undo history stay outside the file. Save beside the source to store just its filename and move both files together. Saving elsewhere stores the full source path. If the original is missing, the app looks for the same filename beside the project and then asks you to locate it. Choose the original clip. The app checks the frame size, rate and duration.

## Batch queue

1. Mark a watermark in **Editor** and click **Batch**. An empty queue automatically includes the current video. Use **Add videos** or **Add folder** for more files. Folder import reads the top level only and skips duplicate paths.
2. If you imported files first, click **Edit selection** on a waiting job, draw a selection, and click **Apply to batch**. **Use current** replaces the shared template with the current editor selections.
3. Choose **Proportional** under **Timing** to scale intervals with clip duration, or **Seconds** to preserve timestamps. Rectangles, brush masks and keyframe positions scale to each video's dimensions. Each job reuses the recorded motion path, so choose clips with similar movement. The app analyzes light and dark text separately for each clip. An interval ending at the source video's end extends to the end of each target clip.
4. Keep the source folders or click **Choose folder**. In **Filename**, use `{name}` for the original stem and `{n}` for a three-digit index. For example, `{n}_{name}_clean` produces `001_demo_clean.mp4` for the first MP4 export of `demo.mov`. The app numbers conflicting names automatically.
5. Set **Parallel jobs** to 1, 2, or 3 and click **Start batch**. You can pause, resume, or cancel individual jobs or the whole queue. If a job fails, hover over the error for details, correct the issue, and click **Requeue** or **Retry failed**.

**Queue recovery** — The app stores paths, the shared template, and export preferences in `%LOCALAPPDATA%\WatermarkStudio\queue.json`. When you reopen the app, unfinished jobs wait for you to click **Start batch** and then restart from the beginning. **Clear** removes queue records and the template while keeping your files. Only one window can save the queue at a time.

## Export options

- MP4 and MKV support H.264, H.265, and AV1. MOV supports H.264 and H.265. WebM uses AV1. Keep source dimensions and frame rate or choose a short-edge size and frame rate.
- Short test encodes check NVIDIA NVENC, Intel QSV, and AMD AMF. Automatic mode prefers a working hardware encoder. The app falls back to CPU encoding if hardware is unavailable or fails during encoding. Hover over the expected encoder for diagnostics. Pixel repair runs on the CPU.
- Lower quality values give higher fidelity. Target bitrate mode shows an approximate size for a single export. Choose to keep, encode, or remove audio. Keep mode copies compatible tracks and otherwise uses AAC or Opus for WebM.
- A custom FFmpeg build needs libx264, libx265, and libsvtav1 for the respective CPU encoders, plus libopus for WebM audio encoding.

## Keyboard shortcuts

| Action | Keys |
| --- | --- |
| Open video, open project | Ctrl + O, Ctrl + Shift + O |
| Recent projects | Ctrl + Shift + P |
| Save project, save project as | Ctrl + S, Ctrl + Shift + S |
| Add or remove a position keyframe | K |
| Previous or next keyframe | Alt + Left, Alt + Right |
| Rectangle, brush, eraser | R, B, E |
| Decrease or increase brush size | `[`, `]` |
| Edit, Result, Split, Wipe | 1, 2, 3, 4 |
| Show the original temporarily | Hold Space |
| Duplicate or delete a selection | Ctrl + D, Delete |
| Undo or redo | Ctrl + Z, Ctrl + Y or Ctrl + Shift + Z |
| Cancel a stroke or deselect | Esc |
| Previous or next frame | Left or right arrow |

The editor remembers the last 60 selection edits for the current video. Each drag or brush stroke counts as one edit. Opening another video or a project clears the undo history.

## What to expect

- **Tracking limits.** The tracker follows translation with a fixed mask size. Rotation, scale and perspective changes need separate selections. Poor contrast, occlusion, abrupt jumps or similar background patterns may lead to missed or incorrect matches. Review the result and add manual corrections.
- **Light text and Dark text.** Starting at each selection’s start time, the app samples up to 90 frames over at most 30 seconds to estimate the shape and opacity of the lettering. A changing background helps separate the watermark from the scene. For a static background or a faint or intermittent logo, adjust the time range or try Region fill.
- **Region fill.** Only masked pixels are filled. Unpainted areas and holes made with the eraser remain intact. Keep subtitles you want to preserve outside the mask. Fully hidden textures cannot be recovered exactly. Fine lines, fast motion, and high-contrast edges can show blur, ghosting, or breaks.
- **Preview and export.** Silent previews run at up to 18 fps. The default is constant-frame-rate H.264 in 8-bit YUV 4:2:0. Burned-in subtitles remain in the picture. Separate subtitle tracks, chapters, and attachments are omitted. Odd dimensions round up to even values. Rotated video is exported in its displayed orientation, and variable-frame-rate video is resampled. Use SDR footage for best results. The app is not tuned for HDR color grading.
- **Quality.** **Standard**, **High**, and **Fine** use quality values of 23, 18, and 15 respectively. Results vary by encoder. Higher quality usually produces larger files.

## Performance and stability

Region fill caches the sampling bounds and neighbor counts for each masked pixel. When the sampling area extends beyond a frame edge, the app recalculates it for that frame. Rectangular blackout writes complete rows. Decoding, encoding and disk speed also affect export time.

Run `cargo test --release --test performance -- --ignored --nocapture` to time a 480 × 160 selection on a 1080p frame. A separate regression test compares all pixels against the original implementation across 252 frames, including moving masks, holes and clipped edges.

## Build and test

Use Inno Setup 6.3 or newer and `build.ps1 -Installer` for the per-user installer. Supply the media tools with their license and place the dependency notices at `.tools/THIRD-PARTY-NOTICES-1.0.0-Tauri.txt`.

Rust handles selections, repair, and queue scheduling. Tauri 2 embeds the files in `ui/` at build time. No separate frontend server is required.

You need Windows, the Rust MSVC toolchain, Visual Studio C++ Build Tools, FFmpeg, and FFprobe. The Windows SDK provides the resource compiler for the app icon. The app looks for both media tools beside its executable before checking `PATH`.

```powershell
cargo build --release --locked
cargo test --release --lib
cargo test --release --locked --test v03 --test v04 --test v05 -- --include-ignored
cargo run --release -- "D:\Videos\sample.mp4"
```

The included `build.ps1` also supports a project-local Rust toolchain. Run `.\build.ps1 -WithMediaTools` for a local folder with FFmpeg and FFprobe. Use `.\build.ps1 -Portable` to also create a ZIP for personal use.

### Video export test

```powershell
$env:TEST_VIDEO = "D:\Videos\sample.mp4"
$env:TEST_AREA = "100,80,150,70"
$env:TEST_OUT = "D:\Videos\new-test-output.mp4"
cargo test --release --test video round_trip -- --ignored --nocapture
```

Set `TEST_AREA` to four even pixel values in the order left, top, width, height. The test uses Light text by default. Set `$env:FILL = "1"` to test Region fill. Choose an output path that does not already exist.

### Interface test

Run the command below without a video argument to check the start screen, language switch, appearance settings and bundled example. The motion test in the next section captures the editor with keyframes visible. For the full smoke test, use a 1440 × 1080 clip with fixed light text near (1080, 584). The WebView2 smoke test checks language, colors, compact layout, selection editing, playback, repair, and batch export. It uses an isolated task queue and writes output under `checks/`.

```powershell
$env:WATERMARK_UI_CHECK = "1"
cargo run --release --features ui-check -- "D:\Videos\sample.mp4"
```

Inspect `errors` in `checks/tauri-test.json` and the `checks/tauri-*.png` screenshots. Remove the environment variable after testing. The default build excludes the test hooks.

### Reproducible motion test

This Windows script generates original footage with FFmpeg and the system drawing library. It stops if the destination already contains the sample. The test checks tracking, cancellation, corrections, target loss, project reopening, the close prompt, and batch export. Check `errors` in `checks/tauri-test.json` after each run. Substitute `still-demo.mp4` for the stationary case.

```powershell
.\tests\motion-sample.ps1
$env:WATERMARK_UI_CHECK = "1"
cargo run --release --locked --features ui-check -- "$PWD\checks\motion\motion-demo.mp4"
Remove-Item Env:WATERMARK_UI_CHECK
```

### Brush export test

This test generates a silent video and checks erased pixels, time boundaries, and disabled selections after encoding.

```powershell
cargo test --release --test video brush_hole_and_time_range_survive_encoding -- --ignored
```

## Third-party components

The installer and full portable ZIP include unmodified `ffmpeg.exe` and `ffprobe.exe` binaries from the [yt-dlp/FFmpeg-Builds Windows x64 static GPL build](https://github.com/yt-dlp/FFmpeg-Builds/releases/tag/autobuild-2026-11-29-21-54). The corresponding [FFmpeg source](https://github.com/FFmpeg/FFmpeg/tree/bfce5ca571) and [build scripts](https://github.com/yt-dlp/FFmpeg-Builds/tree/autobuild-2026-11-29-21-54) are available separately. These two packages include the FFmpeg license and build information. All three include Rust dependency notices.

Only edit videos you have permission to modify.
