# 净影 0.2.0 · 视频去水印

**简体中文** · [English](./README.en.md)

Windows x64 本地桌面工具。Rust 负责图形界面、选区、多帧分析和像素修复。FFmpeg 与 FFprobe 负责读取媒体、解码和导出。视频在本机处理。软件界面为简体中文。

## 下载

[Windows x64 完整便携包](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.2.0/Watermark-Studio-v0.2.0-Windows-x64.zip) · [精简包](https://github.com/Junsun-TOO/watermark-studio/releases/download/v0.2.0/Watermark-Studio-v0.2.0-Windows-x64-Lite.zip) · [发行说明与 SHA-256](https://github.com/Junsun-TOO/watermark-studio/releases/tag/v0.2.0)

建议首次使用直接下载完整包。精简包需要自行安装支持 libx264 的 FFmpeg，并将 ffmpeg.exe 和 ffprobe.exe 放在程序旁或加入 PATH。GitHub 自动生成的 Source code 压缩包供开发者构建使用。

## 快速上手

1. 将整个便携包解压到本地，双击「净影.exe」。保留同目录的 ffmpeg.exe 和 ffprobe.exe。拖入视频，或用 Ctrl + O 打开。
2. 位置固定的白色水印，选「矩形」沿文字外缘多留几像素。深色、实心或不规则标志，选「画笔」直接涂抹。矩形默认用「浅色文字」，画笔新建的选区默认用「区域填补」，可在右侧切换。
3. 拖动选区内部移动，拖动八个控制点缩放。右侧可输入坐标和宽高。为适配 YUV 4:2:0，矩形位置和尺寸按偶数像素对齐。小于 6 × 6 的矩形会被忽略。
4. 在当前选区补画或用橡皮擦挖空。想独立设置另一处水印的时间或模式，先点「＋ 新选区」再落笔。按眼睛图标可停用或恢复一个选区。停用会同时影响预览和导出。
5. 拖动时间轴或用左右方向键定位，点「取当前帧」分别设置开始和结束。结束时间指第一帧无需处理的画面。绿色时间条显示当前选区的有效范围，超出范围的选框变为橙色。
6. 用「分屏」同步查看原画和修复结果，或在「滑动」模式拖动分割线，双击恢复居中。按住空格临时查看原画。播放为静音预览，导出保留音频。
7. 选择画质并点击「导出视频」。请另存为新 MP4。导出期间保留输入文件，可取消任务。已有文件不会被覆盖。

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
- 预览静音，最高 18 帧/秒。导出为 H.264、8 位 YUV 4:2:0、恒定帧率，兼容音轨直接复制，其他音轨转换为 AAC。原画面中的硬字幕保留，独立字幕轨、章节和附件不会复制。奇数宽高会向上调整为偶数，旋转视频按显示方向输出。可变帧率素材会重采样。建议用普通 SDR 视频，未针对 HDR 调色。
- 标准、高清、精细分别使用 CRF 23、18、15。画质越高，通常文件越大。

## 开发与验证

需要 Windows、Rust MSVC 工具链、Visual Studio C++ 构建工具及可用的 FFmpeg 和 FFprobe。Windows SDK 用于生成程序图标。使用默认构建时，程序先查找同目录的两个媒体工具，再查找 PATH。

```powershell
cargo build --release --locked
cargo test --release --lib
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

在项目根目录设置 WATERMARK_UI_CHECK=1 并用 cargo run --release --features ui-check -- "测试视频路径" 运行应用内测试。该测试以 1440 × 1080 的 4:3 样片为基准，模拟画框、移动、缩放、撤销和重做、复制删除、两种对比模式、画笔、橡皮擦及播放。检查 checks/ui02.txt 中的 failures 列表与 checks/v02-*.ppm 渲染结果。设置 WATERMARK_COMPACT_CHECK=1 可检查 1000 × 650 窗口。正式包不包含这些测试入口。

使用 cargo test --release --test video brush_hole_and_time_range_survive_encoding -- --ignored 可运行独立的画笔导出测试。它自动生成无声测试片，校验擦除区域、时间边界与停用状态。

## 第三方组件

完整包包含 [yt-dlp/FFmpeg-Builds 的 Windows x64 GPL 静态构建](https://github.com/yt-dlp/FFmpeg-Builds/releases/tag/autobuild-2026-11-29-21-54) 中未经修改的 ffmpeg.exe 与 ffprobe.exe。对应 [FFmpeg 源码](https://github.com/FFmpeg/FFmpeg/tree/bfce5ca571) 和 [构建脚本](https://github.com/yt-dlp/FFmpeg-Builds/tree/autobuild-2026-11-29-21-54) 可单独查看。完整包中附有 FFmpeg 许可和构建信息，两个发行包均含 Rust 依赖声明。

请只处理你有权编辑的视频。
