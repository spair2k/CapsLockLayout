# Generates icon templates, guide overlays and the palette card.
# Edit the constants below and re-run to regenerate everything.
param(
    [string]$OutDir = (Join-Path $PSScriptRoot '')
)

Add-Type -AssemblyName System.Drawing

$Sizes = 16, 20, 24, 32, 40, 48, 64, 96, 128, 256

# --- palette ---------------------------------------------------------------
# Keep these in sync with palette.json and the icon design.
$Accent     = [System.Drawing.ColorTranslator]::FromHtml('#2563EB')  # plate
$AccentDark = [System.Drawing.ColorTranslator]::FromHtml('#1D4ED8')  # plate outline
$OnAccent   = [System.Drawing.ColorTranslator]::FromHtml('#FFFFFF')  # glyph
$GuideSafe  = [System.Drawing.ColorTranslator]::FromHtml('#FF3B30')
$GuideAxis  = [System.Drawing.ColorTranslator]::FromHtml('#22C55E')

function New-RoundedPath([double]$x, [double]$y, [double]$w, [double]$h, [double]$r) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $r * 2
    $p.AddArc([float]$x, [float]$y, [float]$d, [float]$d, 180, 90)
    $p.AddArc([float]($x + $w - $d), [float]$y, [float]$d, [float]$d, 270, 90)
    $p.AddArc([float]($x + $w - $d), [float]($y + $h - $d), [float]$d, [float]$d, 0, 90)
    $p.AddArc([float]$x, [float]($y + $h - $d), [float]$d, [float]$d, 90, 90)
    $p.CloseFigure()
    return $p
}

function Add-Plate($g, [int]$n, [int]$alpha) {
    $m = [Math]::Max(1, [Math]::Round($n * 0.045))
    $r = [Math]::Max(2, [Math]::Round($n * 0.22))
    $path = New-RoundedPath $m $m ($n - 2 * $m) ($n - 2 * $m) $r
    $brush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb($alpha, $Accent))
    $g.FillPath($brush, $path)
    $brush.Dispose()
    if ($n -ge 32) {
        $w = [float][Math]::Max(1, [Math]::Round($n * 0.015))
        $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb($alpha, $AccentDark)), $w
        $g.DrawPath($pen, $path)
        $pen.Dispose()
    }
    $path.Dispose()
}

function Add-Glyph($g, [int]$n, [int]$alpha) {
    # Two opposite arrows ("swap" metaphor). Coordinates are snapped to whole
    # pixels so the 16 px frame stays crisp.
    $t = [int][Math]::Max(2, [Math]::Round($n * 0.11))
    $head = [int][Math]::Max(2, [Math]::Round($t * 1.2))
    $y1 = [int][Math]::Round($n * 0.375)
    $y2 = [int][Math]::Round($n * 0.625)
    $tip1 = [int][Math]::Round($n * 0.755)
    $head1 = $tip1 - $head
    $start1 = [int][Math]::Round($n * 0.26)
    $tip2 = [int][Math]::Round($n * 0.245)
    $head2 = $tip2 + $head
    $start2 = [int][Math]::Round($n * 0.74)

    $brush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb($alpha, $OnAccent))
    $half = $t / 2.0

    $top = @(
        (New-Object System.Drawing.PointF($start1, ($y1 - $half))),
        (New-Object System.Drawing.PointF($head1, ($y1 - $half))),
        (New-Object System.Drawing.PointF($tip1, $y1)),
        (New-Object System.Drawing.PointF($head1, ($y1 + $half))),
        (New-Object System.Drawing.PointF($start1, ($y1 + $half)))
    )
    $bottom = @(
        (New-Object System.Drawing.PointF($start2, ($y2 - $half))),
        (New-Object System.Drawing.PointF($head2, ($y2 - $half))),
        (New-Object System.Drawing.PointF($tip2, $y2)),
        (New-Object System.Drawing.PointF($head2, ($y2 + $half))),
        (New-Object System.Drawing.PointF($start2, ($y2 + $half)))
    )
    $g.FillPolygon($brush, $top)
    $g.FillPolygon($brush, $bottom)
    $brush.Dispose()
}

function New-Canvas([int]$n) {
    $bmp = New-Object System.Drawing.Bitmap($n, $n, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $bmp.SetResolution(96, 96)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingMode = [System.Drawing.Drawing2D.CompositingMode]::SourceOver
    $g.Clear([System.Drawing.Color]::Transparent)
    return @($bmp, $g)
}

function Save-Frame([int]$n, [string]$path, [switch]$Guides) {
    $pair = New-Canvas $n
    $bmp = $pair[0]; $g = $pair[1]

    if ($Guides) {
        Add-Plate $g $n 45
        Add-Glyph $g $n 45
    }
    else {
        Add-Plate $g $n 255
        Add-Glyph $g $n 255
    }

    if ($Guides) {
        $inset = [Math]::Max(1, [Math]::Round($n * 0.08))
        $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(210, $GuideSafe)), ([float][Math]::Max(1, [Math]::Round($n / 32.0)))
        $pen.DashStyle = [System.Drawing.Drawing2D.DashStyle]::Dash
        $pen.Alignment = [System.Drawing.Drawing2D.PenAlignment]::Inset
        $g.DrawRectangle($pen, $inset, $inset, $n - 2 * $inset, $n - 2 * $inset)
        $pen.Dispose()

        $axis = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(180, $GuideAxis)), ([float][Math]::Max(1, [Math]::Round($n / 64.0)))
        $c = $n / 2.0
        $g.DrawLine($axis, [float]$c, 0, [float]$c, $n)
        $g.DrawLine($axis, 0, [float]$c, $n, [float]$c)
        $axis.Dispose()

        if ($n -ge 48) {
            $font = New-Object System.Drawing.Font('Segoe UI', [float]($n * 0.10), [System.Drawing.FontStyle]::Regular)
            $textBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(220, $GuideSafe))
            $g.DrawString("$n", $font, $textBrush, [float]($n * 0.02), [float]($n * 0.76))
            $font.Dispose()
            $textBrush.Dispose()
        }
    }

    $g.Dispose()
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
}

function New-PaletteCard([string]$path) {
    $w = 760; $h = 420
    $bmp = New-Object System.Drawing.Bitmap($w, $h, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $bmp.SetResolution(96, 96)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::ClearTypeGridFit
    $bg = New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml('#0F172A'))
    $g.FillRectangle($bg, 0, 0, $w, $h)
    $bg.Dispose()

    $title = New-Object System.Drawing.Font('Segoe UI', 20, [System.Drawing.FontStyle]::Bold)
    $white = New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml('#E2E8F0'))
    $g.DrawString('CapsLockLayout - icon palette', $title, $white, 24, 18)
    $sub = New-Object System.Drawing.Font('Segoe UI', 11)
    $muted = New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml('#94A3B8'))
    $g.DrawString('Flat plate + white swap glyph. Transparent background, 32-bit ARGB.', $sub, $muted, 26, 52)

    $swatches = @(
        @('Accent', '#2563EB', $Accent),
        @('Accent dark', '#1D4ED8', $AccentDark),
        @('Glyph', '#FFFFFF', $OnAccent),
        @('Muted', '#94A3B8', ([System.Drawing.ColorTranslator]::FromHtml('#94A3B8')))
    )
    $x = 24
    foreach ($s in $swatches) {
        $b = New-Object System.Drawing.SolidBrush $s[2]
        $g.FillRectangle($b, $x, 92, 160, 84)
        $b.Dispose()
        $p = New-Object System.Drawing.Pen ([System.Drawing.ColorTranslator]::FromHtml('#334155'))
        $g.DrawRectangle($p, $x, 92, 160, 84)
        $p.Dispose()
        $f1 = New-Object System.Drawing.Font('Segoe UI', 11, [System.Drawing.FontStyle]::Bold)
        $g.DrawString($s[0], $f1, $white, $x, 184)
        $f1.Dispose()
        $f2 = New-Object System.Drawing.Font('Consolas', 10)
        $g.DrawString($s[1], $f2, $muted, $x, 206)
        $f2.Dispose()
        $x += 184
    }

    $g.DrawString('Preview on dark and light background', $sub, $white, 24, 250)

    # checkerboard
    $cell = 10
    for ($yy = 0; $yy -lt 120; $yy += $cell) {
        for ($xx = 0; $xx -lt 712; $xx += $cell) {
            $c = if ((($xx / $cell) + ($yy / $cell)) % 2 -eq 0) { '#1E293B' } else { '#0F172A' }
            $cb = New-Object System.Drawing.SolidBrush ([System.Drawing.ColorTranslator]::FromHtml($c))
            $g.FillRectangle($cb, 24 + $xx, 276 + $yy, $cell, $cell)
            $cb.Dispose()
        }
    }

    $px = 40
    foreach ($n in 16, 20, 24, 32, 48, 64, 96) {
        $tmp = New-Canvas $n
        $tb = $tmp[0]; $tg = $tmp[1]
        Add-Plate $tg $n 255
        Add-Glyph $tg $n 255
        $tg.Dispose()
        $g.DrawImage($tb, $px, 316 - [int]($n / 2))
        $tb.Dispose()
        $px += $n + 28
    }

    $title.Dispose(); $sub.Dispose(); $white.Dispose(); $muted.Dispose()
    $g.Dispose()
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
}

$srcDir = Join-Path $OutDir 'source'
$guideDir = Join-Path $OutDir 'guides'
New-Item -ItemType Directory -Force -Path $srcDir | Out-Null
New-Item -ItemType Directory -Force -Path $guideDir | Out-Null

foreach ($n in $Sizes) {
    Save-Frame $n (Join-Path $srcDir "icon_$n.png")
    Save-Frame $n (Join-Path $guideDir "icon_$n.png") -Guides
}

New-PaletteCard (Join-Path $OutDir 'palette.png')
Write-Output "Generated $($Sizes.Count) frames in $srcDir"
Write-Output "Generated $($Sizes.Count) guide overlays in $guideDir"
Write-Output "Generated palette.png"
