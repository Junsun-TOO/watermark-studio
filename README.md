# 净影 1.0.0 · 视频去水印与局部遮盖

**简体中文** · [English](./README.en.md)

净影是一款 Windows x64 视频去水印工具。用矩形或画笔标出水印，固定位置可直接修复，移动位置可自动跟踪或手动设置关键帧。支持分屏预览、工程保存和批量导出，视频在本机处理。

**[下载 Windows x64 安装包](https://github.com/Junsun-TOO/watermark-studio/releases/download/v1.0.0/Watermark-Studio-v1.0.0-Windows-x64-Setup.exe)** · [完整便携包](https://github.com/Junsun-TOO/watermark-studio/releases/download/v1.0.0/Watermark-Studio-v1.0.0-Windows-x64.zip) · [精简便携包](https://github.com/Junsun-TOO/watermark-studio/releases/download/v1.0.0/Watermark-Studio-v1.0.0-Windows-x64-Lite.zip) · [SHA-256 校验文件](https://github.com/Junsun-TOO/watermark-studio/releases/download/v1.0.0/SHA256SUMS.txt) · [发行说明](https://github.com/Junsun-TOO/watermark-studio/releases/tag/v1.0.0)

- **安装包**含 FFmpeg 和 FFprobe，按当前用户安装，可选桌面快捷方式。通过 Windows「已安装的应用」卸载。请将个人工程保存在安装目录以外。安装包未做代码签名。
- **完整便携包**带相同的媒体工具，解压整个文件夹后双击 `净影.exe`。使用**精简便携包**时，请自备 `ffmpeg.exe` 和 `ffprobe.exe`，放在程序旁或加入 `PATH`。
- 三种版本均需 [Microsoft Edge WebView2 运行时](https://developer.microsoft.com/microsoft-edge/webview2/)。GitHub 的 Source code 压缩包供开发者使用。

![净影编辑器中的自动跟踪轨迹和位置关键帧](./docs/images/editor.png)

在首页点击「打开示例工程」，即可体验 6 秒移动水印样片。点击时间轴上的菱形标记，在 3 个关键帧之间跳转，再点「分屏」对比原画和修复结果。三种版本均附带示例，请保留程序旁的 `examples` 文件夹。编辑后可另存为自己的工程。

## 最近工程

点击「工程 → 最近工程」或按 **Ctrl + Shift + P**。按文件名或路径搜索，按回车打开首个结果。点图钉可将常用工程置顶，点 × 只移除记录。「清除未置顶记录」保留置顶项。

最近列表仅在本机保存最多 30 条记录，包含路径、上次打开或保存的日期及选区数量。示例工程不会进入列表。工程移动后，可从新位置重新打开，再移除旧记录。

![按名称或文件夹搜索最近工程，置顶常用工程](./docs/images/projects.png)

## 选择修复与遮盖方式

- **深色文字**适合浅色背景上的黑色或半透明深色水印。沿文字外缘多留几像素，选择「深色文字」后点「分屏」。如果笔画和背景对比度太低，可以换用「区域填补」。
- **马赛克**可按选区调整像素块大小，范围为 4 至 96 像素，默认 16。切换处理方式或松开滑块时，分屏、滑动和修复视图会刷新当前帧。像素块随选区移动，批处理沿用相同的像素值。
- **纯黑遮盖**会在其他修复完成后覆盖选区，适合遮住账号等敏感内容。马赛克可能保留可辨认的细节。请检查导出视频中的每一帧，尤其是跟踪丢失处、生效时段边界和画笔孔洞。
- 矩形和画笔可分别选择处理方式。每个选区的方式和像素块大小随工程保存，可撤销、重做，也可用于批量任务。旧工程仍可打开，使用新方式的工程需用 v0.5 或更新版本打开。

![马赛克随选区移动，分屏对比原画和 32 像素块效果](./docs/images/mosaic.png)

## 跟踪与工程

- **自动跟踪**会为移动水印生成可编辑的位置关键帧。目标丢失时保留后续手动关键帧，未设置后续位置时会在最后一次可靠匹配后停止修复。
- **工程文件**保存选区、画笔、轨迹、当前帧和导出设置，方便下次继续编辑。
- **画面缩放**支持滚轮放大到适应窗口尺寸的 8 倍，用鼠标中键或按住 Shift 拖动平移。点击缩放百分比或「适应窗口」复位。

## 外观与语言

点击右上角的 **EN** 切换到英文，点击 **中文** 切回简体中文。也可以点击调色板，在「外观设置」的「界面语言」中选择语言。切换时会保留当前视频、选区与队列。

在「界面模式」中选择深色、浅色或跟随系统。主题色可以从七种预设中选择，也可以用取色器或输入六位 HEX 色值。设置会自动保存在本机。

![浅色模式与自定义紫色主题](./docs/images/appearance.png)

## 快速上手

1. 将整个便携包解压到本地，双击「净影.exe」。保留同目录的 ffmpeg.exe 和 ffprobe.exe。拖入视频，或用 Ctrl + O 打开。
2. 白色或半透明水印，选「矩形」沿文字外缘多留几像素。浅底深字选「深色文字」。实心或不规则标志可用「画笔」涂抹。矩形默认用「浅色文字」，画笔新建的选区默认用「区域填补」，可在右侧切换。
3. 拖动选区内部移动，拖动八个控制点缩放。右侧可输入坐标和宽高。为适配 YUV 4:2:0，矩形位置和尺寸按偶数像素对齐。小于 6 × 6 的矩形会被忽略。
4. 在当前选区补画或用橡皮擦挖空。想独立设置另一处水印的时间或模式，先点「＋ 新选区」再落笔。按眼睛图标可停用或恢复一个选区。停用会同时影响预览和导出。
5. 拖动时间轴或用左右方向键定位，点「取当前帧」分别设置开始和结束。结束时间指第一帧无需处理的画面。主题色时间条显示当前选区的有效范围，超出范围的选框变为橙色。
6. 用「分屏」同步查看原画和修复结果，或在「滑动」模式拖动分割线，双击恢复居中。按住空格临时查看原画。播放为静音预览，导出默认保留音频。
7. 点击「导出视频」，确认编码、分辨率和音频设置，再点「选择位置并导出」。请另存为新文件。导出期间保留输入文件，可取消任务。已有文件不会被覆盖。

## 跟踪移动水印

1. 在水印出现的第一帧画选区，尽量框住有清晰边缘的文字或图案，周围留几像素。水印只在部分时间出现时，先设置「生效时段」。
2. 点击时间轴上方的「自动跟踪」。程序从当前帧开始，跟到下一个已有关键帧或生效时段结束处。取消不会改变原有选区。一次跟踪可整步撤销。
3. 拖动时间轴检查轨迹，或点击菱形标记跳转。在偏离处移动选区，会自动新增或修正该帧的位置。「平滑移动」在相邻位置间直线移动，「定点跳转」保持上一个位置直到下一关键帧。自动跟踪使用「平滑移动」。
4. 手动设置时，在起点按 **K**，再定位到下一处位置并移动选区。选区宽高、画笔轮廓和擦除孔洞由整条轨迹共用。首个关键帧之前和末个关键帧之后保持端点位置，修复范围仍受生效时段限制。
5. 目标丢失时，如果后面没有生效中的关键帧，修复会停在最后一次可靠匹配后。点击「恢复原时段」可继续手动校正。如果已设后续关键帧，程序保留原时段和这些位置，请检查中间轨迹。

点击轨迹图标可以隐藏辅助线。清除轨迹会把选区固定在当前位置。预览、播放和导出按同一条轨迹修复，辅助线不会写入视频。

## 保存和打开工程

点击「工程」→「保存工程」或按 **Ctrl + S** 写入 `.wmstudio` 文件。通过「打开工程」、拖入工程文件或把它作为启动参数，可以继续编辑。有未保存修改时，关闭窗口或更换视频前会提示保存。

工程文件不内嵌视频，不包含批量任务和撤销历史。保存在源视频旁边时只记录文件名，可将两个文件一起移动到新目录。保存在其他位置时会记录源视频的绝对路径。找不到源文件时，会先查找工程旁的同名视频，再提示重新定位。请选回同一份原片，程序会检查显示尺寸、帧率和时长。

## 批量处理与队列

1. 在编辑器中选好水印，再点「批量处理」。空队列会加入当前视频。也可先拖入多个视频或文件夹，再在一条任务上点「编辑选区」，框选后点「应用到队列」。添加文件夹只读取第一层，重复路径自动跳过。
2. 待处理视频共用一套选区。每个文件按画面宽高缩放矩形、画笔和关键帧位置，按时间规则适配轨迹并重新分析深浅文字笔画。队列复用已记录的轨迹，不会对每条视频重新跟踪，适合水印路径相近的素材。可用「套用当前选区」替换模板。时段默认按视频时长等比缩放，也可按秒数匹配。延伸到片尾的选区一直处理到目标片尾。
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
| 打开视频、打开工程 | Ctrl + O、Ctrl + Shift + O |
| 最近工程 | Ctrl + Shift + P |
| 保存工程、工程另存为 | Ctrl + S、Ctrl + Shift + S |
| 添加或移除当前位置关键帧 | K |
| 上一个、下一个关键帧 | Alt + ←、Alt + → |
| 矩形、画笔、橡皮擦 | R、B、E |
| 缩小、放大笔刷 | `[`、`]` |
| 编辑、修复、分屏、滑动 | 1、2、3、4 |
| 临时查看原画 | 按住空格 |
| 复制、删除选区 | Ctrl + D、Delete |
| 撤销、重做 | Ctrl + Z、Ctrl + Y 或 Ctrl + Shift + Z |
| 取消当前笔画或退出选中 | Esc |
| 上一帧、下一帧 | 左、右方向键 |

当前视频保留最近 60 次选区编辑记录。单次拖动或一笔涂抹可整步撤销。打开新视频或工程会清空撤销记录。

## 适用范围

- 自动跟踪识别平移，不估算旋转、透视和缩放。目标过淡、遮挡、突然换位或与背景图案混淆时可能丢失或误跟。请预览核对，必要时分时段绘制选区或手动补关键帧。
- 浅色和深色文字模式从各选区起点往后最多采样 30 秒、90 帧，估算笔画覆盖范围和透明度。背景变化越丰富，越容易区分水印和背景。若背景固定、标志间歇出现或非常淡，可调整时段或改用区域填补。
- 区域填补会替换选区覆盖的像素，画笔选区内未涂到或已擦除的位置会保留。请避开需要保留的字幕。完全被遮住的纹理无法精确还原，细线、快速运动和强反差边缘可能有局部模糊、残影或断线。
- 预览静音，最高 18 帧/秒。默认导出 H.264，使用 8 位 YUV 4:2:0 和恒定帧率。原画面中的硬字幕保留，独立字幕轨、章节和附件不会复制。奇数宽高会向上调整为偶数，旋转视频按显示方向输出。可变帧率素材会重采样。建议用普通 SDR 视频，未针对 HDR 调色。
- 标准、高清、精细分别使用画质值 23、18、15，不同编码器下的画质可能不同。画质越高，通常文件越大。

## 性能与稳定性

区域填补会复用选区内每个像素的采样范围和有效邻居数。选区移到画面边缘导致采样范围被裁剪时，改用逐帧计算。矩形纯黑遮盖直接按行写入。导出速度还受解码、编码和磁盘影响。

可运行 `cargo test --release --test performance -- --ignored --nocapture` 测量 1080p 画面内 480 × 160 选区的处理时间。对照测试逐像素检查了 252 帧，覆盖固定和移动矩形、画笔孔洞和边缘裁剪。

## 开发与验证

Rust 负责选区、修复与任务调度。Tauri 2 在构建时嵌入 `ui/` 中的网页资源，无需单独启动前端服务器。

需要 Windows、Rust MSVC 工具链、Visual Studio C++ 构建工具及可用的 FFmpeg 和 FFprobe。Windows SDK 用于写入程序资源。使用默认构建时，程序先查找同目录的两个媒体工具，再查找 PATH。

```powershell
cargo build --release --locked
cargo test --release --lib
cargo test --release --locked --test v03 --test v04 --test v05 -- --include-ignored
cargo run --release -- "D:\视频\示例.mp4"
```

使用 Inno Setup 6.3 或更新版本运行 `build.ps1 -Installer` 可生成安装包。需提供媒体工具及许可文件，并将当前版本的依赖许可清单放到 `.tools/THIRD-PARTY-NOTICES-1.0.0-Tauri.txt`。

本机项目目录含隔离工具链时，也可以直接运行 `build.ps1`。运行 `build.ps1 -WithMediaTools` 可生成含本机 FFmpeg 和 FFprobe 的本地程序目录，`build.ps1 -Portable` 还会生成自用 ZIP。

```powershell
$env:TEST_VIDEO = "D:\视频\示例.mp4"
$env:TEST_AREA = "100,80,150,70"
$env:TEST_OUT = "D:\视频\新的测试结果.mp4"
cargo test --release --test video round_trip -- --ignored --nocapture
```

测试选框的四个值按左、上、宽、高填写偶数像素。默认测试浅色文字。设置环境变量 FILL 为 1 可测试区域填补。测试输出必须是新路径。

在项目根目录设置 `$env:WATERMARK_UI_CHECK = "1"`。运行 `cargo run --release --features ui-check` 可检查中英文首页、外观设置和内置示例。下方的移动水印测试会截取带关键帧的编辑器画面。要测试完整流程，用 `cargo run --release --features ui-check -- "测试视频路径"` 运行 WebView2 集成测试。基准样片为 1440 × 1080，固定浅色水印位于 (1080, 584) 附近。测试会切换语言、配色和窗口尺寸，检查选区、播放、修复与队列导出。测试队列独立，报告、截图及视频写入 `checks/`，检查 `tauri-test.json` 的 `errors` 列表。测试后移除该环境变量。默认构建不包含测试入口。

使用 cargo test --release --test video brush_hole_and_time_range_survive_encoding -- --ignored 可运行独立的画笔导出测试。它自动生成无声测试片，校验擦除区域、时间边界与停用状态。

### 可复现的移动水印测试

运行以下命令可生成合成视频，测试跟踪、取消、校正、目标消失、工程重开、关闭提示与队列导出。样片脚本使用 Windows 自带的绘图组件和 FFmpeg，生成目录中已有同名视频时会停止。每次界面测试后检查 `checks/tauri-test.json` 的 `errors`。测试固定水印时，把视频参数换成 `still-demo.mp4`。

```powershell
.\tests\motion-sample.ps1
$env:WATERMARK_UI_CHECK = "1"
cargo run --release --locked --features ui-check -- "$PWD\checks\motion\motion-demo.mp4"
Remove-Item Env:WATERMARK_UI_CHECK
```

## 第三方组件

安装包和完整便携包包含 [yt-dlp/FFmpeg-Builds 的 Windows x64 GPL 静态构建](https://github.com/yt-dlp/FFmpeg-Builds/releases/tag/autobuild-2026-11-29-21-54) 中未经修改的 ffmpeg.exe 与 ffprobe.exe。对应 [FFmpeg 源码](https://github.com/FFmpeg/FFmpeg/tree/bfce5ca571) 和 [构建脚本](https://github.com/yt-dlp/FFmpeg-Builds/tree/autobuild-2026-11-29-21-54) 可单独查看。这两个包附有 FFmpeg 许可和构建信息，三种版本均附 Rust 依赖声明。

请只处理你有权编辑的视频。

## Code signing policy

Free code signing provided by SignPath.io, certificate by SignPath Foundation.

- Only binaries built from this repository's source code by the automated GitHub Actions workflow are submitted for signing.
- Every release signing request is manually approved by the project maintainer.
- Team members use multi-factor authentication on GitHub and SignPath.
- Bundled third-party programs (FFmpeg and FFprobe) are unmodified upstream builds and are not signed with this project's certificate.
