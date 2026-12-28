param([switch]$Portable)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
if (Test-Path -LiteralPath '.tools\cargo\bin\cargo.exe') {
    $env:CARGO_HOME = "$PSScriptRoot\.tools\cargo"
    $env:RUSTUP_HOME = "$PSScriptRoot\.tools\rustup"
    $env:Path = "$env:CARGO_HOME\bin;$env:Path"
}
cargo build --release --locked
if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
cargo test --release --lib --locked
if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
$folder = Join-Path $PSScriptRoot 'dist\净影-0.2.0'
New-Item -ItemType Directory -Path $folder -Force | Out-Null
Copy-Item -LiteralPath 'target\release\watermark-studio.exe' -Destination "$folder\净影.exe" -Force
Copy-Item -LiteralPath 'README.md' -Destination "$folder\使用说明.txt" -Force
if ($Portable) {
    $ff = (Get-Command ffmpeg.exe).Source
    $probe = (Get-Command ffprobe.exe).Source
    Copy-Item -LiteralPath $ff,$probe -Destination $folder -Force
    $license = Join-Path (Get-Item -LiteralPath $ff).Directory.Parent.FullName 'LICENSE.txt'
    if (Test-Path -LiteralPath $license) {
        Copy-Item -LiteralPath $license -Destination "$folder\FFmpeg-LICENSE.txt" -Force
    }
    @('FFmpeg and FFprobe are separate, unmodified programs from the local FFmpeg distribution.',
      'Upstream project https://ffmpeg.org/',
      'Windows build https://github.com/yt-dlp/FFmpeg-Builds',
      'Source https://github.com/FFmpeg/FFmpeg',
      (& $ff -version), (& $ff -hide_banner -L)) | Set-Content -LiteralPath "$folder\FFmpeg-NOTICE.txt" -Encoding utf8
    Compress-Archive -LiteralPath $folder -DestinationPath "$PSScriptRoot\dist\净影-0.2.0-Windows-x64.zip" -CompressionLevel Fastest -Force
}
Get-ChildItem -LiteralPath $folder | Select-Object Name,Length
