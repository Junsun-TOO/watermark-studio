# 净影 0.3.0 · 视频去水印

**简体中文** · [English](./README.en.md)

净影是一款 Windows x64 视频去水印工具。用矩形或画笔标出固定水印，对比修复前后的画面，再导出单个视频或批量处理。整个过程在本机完成。

**[下载 v0.3.0 完整便携包](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.3.0/Watermark-Studio-v0.3.0-Windows-x64.zip)** · [精简包](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.3.0/Watermark-Studio-v0.3.0-Windows-x64-Lite.zip) · [SHA-256 校验文件](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.3.0/SHA256SUMS.txt) · [发行说明](https://github.com/Junsun-TOO/watermark-studio/releases/tag/v0.3.0)

首次使用建议下载**完整便携包**，解压整个文件夹后双击 `净影.exe`。完整包已含 FFmpeg 和 FFprobe。使用**精简包**时，请将 `ffmpeg.exe` 与 `ffprobe.exe` 放在程序旁或加入 `PATH`。两个版本都需要 [Microsoft Edge WebView2 运行时](https://developer.microsoft.com/microsoft-edge/webview2/)。GitHub 的 Source code 压缩包供开发者使用。

![净影视频编辑器](./docs/images/editor.png)

## v0.3.0 新功能

- **Tauri 2 界面**支持中英文即时切换、深浅模式和自定义主题色。
- **批量队列**可复用选区，同时处理 1–3 个视频，支持暂停、重试和重启后恢复队列。
- **导出设置**支持 MP4、MOV、MKV、WebM，自动检测 NVENC、Intel QSV 和 AMD AMF，硬件编码失败时回退到 CPU。

## 外观与语言

点击右上角的 **EN** 切换到英文，点击 **中文** 切回简体中文。也可以点击调色板，在「外观设置」的「界面语言」中选择语言。切换时会保留当前视频、选区与队列。

在「界面模式」中选择深色、浅色或跟随系统。主题色可以从七种预设中选择，也可以用取色器或输入六位 HEX 色值。设置会自动保存在本机。

![浅色模式与自定义紫色主题](./docs/images/appearance.png)

## 快速上手

1. 将整个便携包解压到本地，双击「净影.exe」。保留同目录的 ffmpeg.exe 和 ffprobe.exe。拖入视频，或用 Ctrl + O 打开。
2. 位置固定的白色水印，选「矩形」沿文字外缘多留几像素。深色、实心或不规则标志，选「画笔」直接涂抹。矩形默认用「浅色文字」，画笔新建的选区默认用「区域填补」，可在右侧切换。
3. 拖动选区内部移动，拖动八个控制点缩放。右侧可输入坐标和宽高。为适配 YUV 4:2:0，矩形位置和尺寸按偶数像素对齐。小于 6 × 6 的矩形会被忽略。
4. 在当前选区补画或用橡皮擦挖空。想独立设置另一处水印的时间或模式，先点「＋ 新选区」再落笔。按眼睛图标可停用或恢复一个选区。停用会同时影响预览和导出。
5. 拖动时间轴或用左右方向键定位，点「取当前帧」分别设置开始和结束。结束时间指第一帧无需处理的画面。主题色时间条显示当前选区的有效范围，超出范围的选框变为橙色。
6. 用「分屏」同步查看原画和修复结果，或在「滑动」模式拖动分割线，双击恢复居中。按住空格临时查看原画。播放为静音预览，导出默认保留音频。
7. 点击「导出视频」，确认编码、分辨率和音频设置，再点「选择位置并导出」。请另存为新文件。导出期间保留输入文件，可取消任务。已有文件不会被覆盖。

## 批量处理与队列

1. 在编辑器中选好水印，再点「批量处理」。空队列会加入当前视频。也可先拖入多个视频或文件夹，再在一条任务上点「编辑选区」，框选后点「应用到队列」。添加文件夹只读取第一层，重复路径自动跳过。
2. 待处理视频共用一套选区。每个文件按画面宽高分别缩放矩形与画笔，并独立分析水印。适合水印相对位置相近的素材。可用「套用当前选区」替换模板。时段默认按视频时长等比缩放，也可按秒数匹配。延伸到片尾的选区一直处理到目标片尾。
3. 默认输出到各自的源目录，也可选择统一目录。命名支持 `{name}` 原文件名和 `{n}` 三位序号，如 `{n}_{name}_修复`。扩展名按格式添加，同名文件自动编号。
4. 选择同时处理 1–3 个视频，点「开始处理」。可暂停、继续、取消单条或全部任务。单条失败不会中断其他视频。鼠标停在错误上可读详情，修复问题后点「重新排队」或「重试失败」，再点「开始处理」。
5. 队列、选区模板、文件路径和输出偏好保存在 `%LOCALAPPDATA%\WatermarkStudio\queue.json`。关闭时会停止任务，重开后等待手动启动，未完成的视频从头处理。清空只移除队列记录与模板，保留源文件和成片。同一时间只有一个窗口可保存队列。

## 导出设置

- MP4、MKV 支持 H.264、H.265 和 AV1，MOV 支持 H.264 和 H.265，WebM 使用 AV1。可保留原始尺寸和帧率，也可按短边等比缩放并指定帧率。
- 程序启动后通过短片试编码检测 NVIDIA NVENC、Intel QSV、AMD AMF。自动模式优先选择可用的硬件编码器，硬件不可用或编码失败时改用 CPU。鼠标停在预计编码器上可查看检测结果。硬件加速仅用于编码，像素修复仍由 CPU 执行。
- 按画质导出时数值越小越清晰。目标码率模式下单视频页面显示预计大小，实际大小会随内容变化。音频可保留、转码或移除。保留模式会复制兼容音轨，其余转为 AAC 或 WebM 的 Opus。
- 若使用自备的 FFmpeg，CPU 编码分别需要 libx264、libx265、libsvtav1，WebM 音频转码需要 libopus。

## 快捷键

| 操作 | 按键 |
| --- | --- |
| 矩形、画笔、橡皮擦 | R、B、E |
| 缩小、放大笔刷 | `[`、`]` |
| 编辑、修复、分屏、滑动 | 1、2、3、4 |
| 临时查看原画 | 按住空格 |
| 复制、删除选区 | Ctrl + D、Delete |
| 撤销、重做 | Ctrl + Z、Ctrl + Y 或 Ctrl + Shift + Z |
| 取消当前笔画或退出选中 | Esc |
| 上一帧、下一帧 | 左、右方向键 |

当前视频保留最近 60 次选区编辑记录。单次拖动或一笔涂抹可整步撤销。打开新视频会清空旧记录，关闭应用前请先导出。

## 适用范围

- 适合位置固定的水印。位置分段变化时，可分别框选并设置不同生效时段。没有自动跟踪连续移动水印的功能。
- 浅色文字模式从各选区起点往后最多采样 30 秒、90 帧，估算浅色笔画覆盖范围和透明度。背景变化越丰富，越容易区分水印和背景。若背景固定、标志间歇出现或非常淡，可调整时段或改用区域填补。
- 区域填补会替换选区覆盖的像素，画笔选区内未涂到或已擦除的位置会保留。请避开需要保留的字幕。完全被遮住的纹理无法精确还原，细线、快速运动和强反差边缘可能有局部模糊、残影或断线。
- 预览静音，最高 18 帧/秒。默认导出 H.264，使用 8 位 YUV 4:2:0 和恒定帧率。原画面中的硬字幕保留，独立字幕轨、章节和附件不会复制。奇数宽高会向上调整为偶数，旋转视频按显示方向输出。可变帧率素材会重采样。建议用普通 SDR 视频，未针对 HDR 调色。
- 标准、高清、精细分别使用画质值 23、18、15，不同编码器下的画质可能不同。画质越高，通常文件越大。

## 开发与验证

Rust 负责选区、修复与任务调度。Tauri 2 在构建时嵌入 `ui/` 中的网页资源，无需单独启动前端服务器。

需要 Windows、Rust MSVC 工具链、Visual Studio C++ 构建工具及可用的 FFmpeg 和 FFprobe。Windows SDK 用于写入程序资源。使用默认构建时，程序先查找同目录的两个媒体工具，再查找 PATH。

```powershell
cargo build --release --locked
cargo test --release --lib
cargo test --release --locked --test v03 -- --include-ignored
cargo run --release -- "D:\视频\示例.mp4"
```

本机项目目录含隔离工具链时，也可以直接运行 `build.ps1`。运行 `build.ps1 -Portable` 可生成含本机 FFmpeg 的自用便携包。

```powershell
$env:TEST_VIDEO = "D:\视频\示例.mp4"
$env:TEST_AREA = "100,80,150,70"
$env:TEST_OUT = "D:\视频\新的测试结果.mp4"
cargo test --release --test video round_trip -- --ignored --nocapture
```

测试选框的四个值按左、上、宽、高填写偶数像素。默认测试浅色文字。设置环境变量 FILL 为 1 可测试区域填补。测试输出必须是新路径。

在项目根目录设置 `$env:WATERMARK_UI_CHECK = "1"`。运行 `cargo run --release --features ui-check` 可截取中英文编辑器和外观设置页。要测试完整流程，用 `cargo run --release --features ui-check -- "测试视频路径"` 运行 WebView2 集成测试。基准样片为 1440 × 1080，固定浅色水印位于 (1080, 584) 附近。测试会切换语言、配色和窗口尺寸，检查选区、播放、修复与队列导出。测试队列独立，报告、截图及视频写入 `checks/`，检查 `tauri-test.json` 的 `errors` 列表。测试后移除该环境变量。默认构建不包含测试入口。

使用 cargo test --release --test video brush_hole_and_time_range_survive_encoding -- --ignored 可运行独立的画笔导出测试。它自动生成无声测试片，校验擦除区域、时间边界与停用状态。

## 第三方组件

完整包包含 [yt-dlp/FFmpeg-Builds 的 Windows x64 GPL 静态构建](https://github.com/yt-dlp/FFmpeg-Builds/releases/tag/autobuild-2026-11-29-21-54) 中未经修改的 ffmpeg.exe 与 ffprobe.exe。对应 [FFmpeg 源码](https://github.com/FFmpeg/FFmpeg/tree/bfce5ca571) 和 [构建脚本](https://github.com/yt-dlp/FFmpeg-Builds/tree/autobuild-2026-11-29-21-54) 可单独查看。完整包中附有 FFmpeg 许可和构建信息，两个版本均附 Rust 依赖声明。

请只处理你有权编辑的视频。
