param([string]$OutputFolder = (Join-Path $PSScriptRoot '..\checks\motion'))
# Reproducible, original footage for the native WebView test. No user media is needed.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
New-Item -ItemType Directory -Path $OutputFolder -Force | Out-Null
$scene = Join-Path $OutputFolder 'ridges.png'
$logo = Join-Path $OutputFolder 'mark.png'
$clip = Join-Path $OutputFolder 'motion-demo.mp4'
if (Test-Path -LiteralPath $clip) { throw "Choose a new output folder. $clip exists." }
function Get-DemoColor([string]$hex) { [System.Drawing.ColorTranslator]::FromHtml("#$hex") }
function New-DemoBrush([string]$hex) { [System.Drawing.SolidBrush]::new((Get-DemoColor $hex)) }
function New-DemoGradient([int]$y,[int]$height,[string]$from,[string]$to) {
    [System.Drawing.Drawing2D.LinearGradientBrush]::new(
        [System.Drawing.Rectangle]::new(0,$y,960,$height),(Get-DemoColor $from),(Get-DemoColor $to),[single]90)
}
$bitmap = [System.Drawing.Bitmap]::new(960,540)
$g = [System.Drawing.Graphics]::FromImage($bitmap)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.FillRectangle((New-DemoGradient 0 265 '29658B' 'F2B695'),0,0,960,265)
$g.FillEllipse((New-DemoBrush 'FFE2AF'),660,93,92,92)
$random = [Random]::new(41)
for ($layer=0; $layer -lt 4; $layer++) {
    $colors = @('A58B95','716E87','455D76','244760')
    $path = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $path.AddLine(0,283,0,250)
    $noise = 0.0
    for ($x=0;$x -le 960;$x+=4) {
        $noise = $noise*0.87+($random.NextDouble()-0.5)*7
        $y = 151+29*$layer + 28*[Math]::Sin($x/97.0+$layer*1.7)+16*[Math]::Sin($x/43.0+1.3*$layer)+$noise
        $path.AddLine([int]$x,[int]$y,[int]$x,[int]$y)
    }
    $path.AddLine(960,260,960,283)
    $path.CloseFigure()
    $g.FillPath((New-DemoBrush $colors[$layer]),$path)
    $path.Dispose()
}
$g.FillRectangle((New-DemoGradient 263 277 '7A98AA' '12334D'),0,264,960,276)
for ($i=0;$i -lt 540;$i++) {
    $x=$random.Next(960)
    $y=$random.Next(266,540)
    $width=$random.Next(3,47)
    $c=if ([Math]::Abs($x-692) -lt $random.Next(12,98)) { 'FFD2AC' } else { 'C8DFE5' }
    $pen=[System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb($random.Next(8,65),(Get-DemoColor $c)),1)
    $g.DrawLine($pen,$x,$y,($x+$width),$y)
    $pen.Dispose()
}
foreach ($pt in @(@(110,85),@(147,95),@(167,72),@(556,129),@(588,143))) {
    $x=$pt[0];$y=$pt[1]
    $bird=[System.Drawing.Pen]::new((Get-DemoColor '334D65'),[single]2)
    $g.DrawBezier($bird,($x-10),($y-4),$x,($y-4),$x,($y+3),$x,($y+3))
    $g.DrawBezier($bird,$x,($y+3),($x+4),($y-4),($x+6),($y-4),($x+12),($y-5))
    $bird.Dispose()
}
$g.Dispose()
$bitmap.Save($scene,[System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()
$bitmap=[System.Drawing.Bitmap]::new(172,58)
$g=[System.Drawing.Graphics]::FromImage($bitmap)
$g.TextRenderingHint=[System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
$g.SmoothingMode=[System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$white=[System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(215,255,255,255))
$font=[System.Drawing.Font]::new('Segoe UI',27,[System.Drawing.FontStyle]::Bold,[System.Drawing.GraphicsUnit]::Pixel)
$g.DrawString('STUDIO',$font,$white,[single]49,[single]9)
foreach ($i in 0..4) {
    $h=@(12,24,34,21,11)[$i]
    $g.FillRectangle($white,(12+7*$i),(29-[int]($h/2)),4,$h)
}
$font.Dispose()
$white.Dispose()
$g.Dispose()
$bitmap.Save($logo,[System.Drawing.Imaging.ImageFormat]::Png)
$bitmap.Dispose()
$vf = "[0:v][1:v]overlay=x='82+3.5*(n-1)':y='270+1.4*min(n-1,181-n)':format=auto,format=yuv420p"
& ffmpeg -hide_banner -loglevel error -n -loop 1 -framerate 30 -i $scene -i $logo -f lavfi -i 'anullsrc=r=48000:cl=stereo:d=6' -filter_complex $vf -c:v libx264 -crf 15 -c:a aac -t 6 $clip
if ($LASTEXITCODE -ne 0) { throw 'FFmpeg sample creation failed' }
$cut = Join-Path $OutputFolder 'motion-cut.mp4'
$cutFilter = $vf.Replace(':format=auto', ":enable='lt(t,3)':format=auto")
& ffmpeg -hide_banner -loglevel error -n -loop 1 -framerate 30 -i $scene -i $logo -filter_complex $cutFilter -c:v libx264 -crf 15 -t 6 $cut
if ($LASTEXITCODE -ne 0) { throw 'FFmpeg cut sample creation failed' }
$still = Join-Path $OutputFolder 'still-demo.mp4'
& ffmpeg -hide_banner -loglevel error -n -loop 1 -framerate 30 -i $scene -i $logo -f lavfi -i 'anullsrc=r=48000:cl=stereo:d=4' -filter_complex '[0:v]scale=1440:1080,setsar=1[bg];[bg][1:v]overlay=x=1086:y=601,format=yuv420p' -c:v libx264 -crf 16 -c:a aac -t 4 $still
if ($LASTEXITCODE -ne 0) { throw 'FFmpeg still sample creation failed' }
Get-Item -LiteralPath $clip,$cut,$still | Select-Object FullName,Length
