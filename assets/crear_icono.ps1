# Genera assets\arbolito.png y assets\arbolito.ico (256x256, PNG dentro del ICO)
Add-Type -AssemblyName System.Drawing
$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$S = 256
$bmp = New-Object System.Drawing.Bitmap $S, $S, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'
$g.Clear([System.Drawing.Color]::Transparent)

function P([float]$x, [float]$y) { New-Object System.Drawing.PointF $x, $y }
function C($a, $r, $gg, $b) { [System.Drawing.Color]::FromArgb($a, $r, $gg, $b) }

# Tronco
$g.FillRectangle((New-Object System.Drawing.SolidBrush (C 255 110 66 32)), 112, 206, 32, 36)
$g.FillRectangle((New-Object System.Drawing.SolidBrush (C 255 80 45 20)), 112, 206, 12, 36)

# Pisos del árbol (de abajo hacia arriba) con degradado y contorno
$pisos = @(@(70, 214, 108), @(48, 160, 84), @(26, 108, 58))
foreach ($p in $pisos) {
    $top = $p[0]; $bot = $p[1]; $hw = $p[2]
    $pts = [System.Drawing.PointF[]]@((P 128 $top), (P (128 + $hw) $bot), (P (128 - $hw) $bot))
    $rect = New-Object System.Drawing.RectangleF (128 - $hw), $top, (2 * $hw), ($bot - $top)
    $br = New-Object System.Drawing.Drawing2D.LinearGradientBrush $rect, (C 255 70 175 85), (C 255 20 100 45), 20.0
    $g.FillPolygon($br, $pts)
    $sombra = [System.Drawing.PointF[]]@((P 128 $top), (P 128 $bot), (P (128 - $hw) $bot))
    $g.FillPolygon((New-Object System.Drawing.SolidBrush (C 70 0 40 10)), $sombra)
    $g.DrawPolygon((New-Object System.Drawing.Pen (C 255 12 60 28), 4), $pts)
}

# Guirnaldas doradas
$pen = New-Object System.Drawing.Pen (C 255 245 200 60), 6
$pen.StartCap = 'Round'; $pen.EndCap = 'Round'
$g.DrawBezier($pen, (P 92 92), (P 115 106), (P 140 104), (P 160 88))
$g.DrawBezier($pen, (P 74 140), (P 105 158), (P 150 156), (P 184 134))
$g.DrawBezier($pen, (P 52 196), (P 95 214), (P 165 212), (P 206 188))

# Esferas
$bolas = @(@(104, 120, 220, 40, 50), @(150, 118, 40, 110, 230), @(96, 178, 250, 190, 40), @(160, 176, 200, 40, 200), @(128, 196, 230, 50, 60), @(138, 72, 250, 150, 30))
foreach ($b in $bolas) {
    $g.FillEllipse((New-Object System.Drawing.SolidBrush (C 255 $b[2] $b[3] $b[4])), $b[0] - 11, $b[1] - 11, 22, 22)
    $g.DrawEllipse((New-Object System.Drawing.Pen (C 255 30 30 35), 2.5), $b[0] - 11, $b[1] - 11, 22, 22)
    $g.FillEllipse((New-Object System.Drawing.SolidBrush (C 220 255 255 255)), $b[0] - 6, $b[1] - 6, 6, 6)
}

# Estrella
$star = New-Object 'System.Collections.Generic.List[System.Drawing.PointF]'
for ($k = 0; $k -lt 10; $k++) {
    $ang = -[math]::PI / 2 + $k * [math]::PI / 5
    $r = if ($k % 2 -eq 0) { 34 } else { 14 }
    $star.Add((P (128 + $r * [math]::Cos($ang)) (34 + $r * [math]::Sin($ang))))
}
$g.FillEllipse((New-Object System.Drawing.SolidBrush (C 70 255 220 90)), 84, -10, 88, 88)
$g.FillPolygon((New-Object System.Drawing.SolidBrush (C 255 255 210 40)), $star.ToArray())
$g.DrawPolygon((New-Object System.Drawing.Pen (C 255 170 110 0), 3), $star.ToArray())
$g.Dispose()

$png = Join-Path $dir 'arbolito.png'
$bmp.Save($png, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()

# ICO con la imagen PNG incrustada (válido desde Windows Vista)
$data = [System.IO.File]::ReadAllBytes($png)
$ms = New-Object System.IO.MemoryStream
$w = New-Object System.IO.BinaryWriter $ms
$w.Write([UInt16]0); $w.Write([UInt16]1); $w.Write([UInt16]1)          # cabecera
$w.Write([byte]0); $w.Write([byte]0); $w.Write([byte]0); $w.Write([byte]0) # 256x256
$w.Write([UInt16]1); $w.Write([UInt16]32)
$w.Write([UInt32]$data.Length); $w.Write([UInt32]22)
$w.Write($data); $w.Flush()
[System.IO.File]::WriteAllBytes((Join-Path $dir 'arbolito.ico'), $ms.ToArray())
"Icono creado"
