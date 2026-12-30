param([switch]$Portable, [switch]$WithMediaTools, [switch]$Installer)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
if (Test-Path -LiteralPath '.tools\cargo\bin\cargo.exe') {
    $env:CARGO_HOME = "$PSScriptRoot\.tools\cargo"
    $env:RUSTUP_HOME = "$PSScriptRoot\.tools\rustup"
    $env:Path = "$env:CARGO_HOME\bin;$env:Path"
}
$version = (Get-Content -LiteralPath 'tauri.conf.json' -Raw -Encoding UTF8 | ConvertFrom-Json).version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid version in tauri.conf.json' }
if (-not (Select-String -LiteralPath 'Cargo.toml' -Pattern ('^version = "' + [regex]::Escape($version) + '"$') -Quiet)) {
    throw 'Cargo.toml and tauri.conf.json versions differ'
}
cargo build --release --locked
if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
cargo test --release --locked --lib --test v03 --test v04 --test v05
if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
$folder = Join-Path $PSScriptRoot "dist\净影-$version-Tauri"
New-Item -ItemType Directory -Path $folder -Force | Out-Null
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
Copy-Item -LiteralPath (Join-Path $targetDir 'release\watermark-studio.exe') -Destination "$folder\净影.exe" -Force
$examples = Join-Path $folder 'examples'
New-Item -ItemType Directory -Path $examples -Force | Out-Null
Copy-Item -LiteralPath 'examples\motion-demo.mp4','examples\motion-demo.wmstudio' -Destination $examples -Force
$images = Join-Path $folder 'docs\images'
New-Item -ItemType Directory -Path $images -Force | Out-Null
Copy-Item -LiteralPath 'docs\images\editor.png','docs\images\appearance.png','docs\images\editor.en.png','docs\images\appearance.en.png','docs\images\mosaic.png','docs\images\mosaic.en.png','docs\images\projects.png','docs\images\projects.en.png' -Destination $images -Force
Copy-Item -LiteralPath 'README.md' -Destination "$folder\使用说明.txt" -Force
Copy-Item -LiteralPath 'README.md','README.en.md','CHANGELOG.md' -Destination $folder -Force
$notices = ".tools\THIRD-PARTY-NOTICES-$version-Tauri.txt"
if (Test-Path -LiteralPath $notices) {
    Copy-Item -LiteralPath $notices -Destination "$folder\THIRD-PARTY-NOTICES.txt" -Force
}
if ($Portable -or $WithMediaTools -or $Installer) {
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
      $(if ((& $ff -version | Select-Object -First 1) -match 'gbfce5ca571-20261129') {
          'Source revision https://github.com/FFmpeg/FFmpeg/tree/bfce5ca571'
          'Build scripts https://github.com/yt-dlp/FFmpeg-Builds/tree/autobuild-2026-11-29-21-54'
          'Original binaries https://github.com/yt-dlp/FFmpeg-Builds/releases/tag/autobuild-2026-11-29-21-54'
      }),
      (& $ff -version), (& $ff -hide_banner -L)) | Set-Content -LiteralPath "$folder\FFmpeg-NOTICE.txt" -Encoding utf8
}
if ($Installer) {
    $compiler = @(
        "$PSScriptRoot\.tools\inno6\ISCC.exe"
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
        (Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Inno Setup 6\ISCC.exe')
        (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
    ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
    if (!$compiler) { throw 'Install Inno Setup 6.3 or later to build the Windows installer.' }
    & $compiler "/DAppVersion=$version" "/DPayload=$folder" "$PSScriptRoot\installer\windows.iss"
    if ($LASTEXITCODE -ne 0) { throw 'Installer build failed' }
}
if ($Portable) {
    Compress-Archive -LiteralPath $folder -DestinationPath "$PSScriptRoot\dist\净影-$version-Tauri-Windows-x64.zip" -CompressionLevel Fastest -Force
}
Get-ChildItem -LiteralPath $folder | Select-Object Name,Length
