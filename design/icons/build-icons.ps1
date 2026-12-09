# Builds app.ico from the PNG frames in .\source.
#   source\icon_16.png ... icon_256.png  ->  ..\..\app.ico
# Re-run after editing any frame:  powershell -File build-icons.ps1
param(
    [string]$SourceDir = (Join-Path $PSScriptRoot 'source'),
    [string]$OutFile   = (Join-Path $PSScriptRoot '..\..\app.ico')
)

Add-Type -AssemblyName System.Drawing
$ErrorActionPreference = 'Stop'

$code = @'
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;

public static class IcoBuilder
{
    public static void Build(string[] pngs, string outPath)
    {
        var items = new List<KeyValuePair<int, byte[]>>();
        foreach (var p in pngs)
        {
            using (var src = new Bitmap(p))
            {
                int n = src.Width;
                if (src.Height != n) throw new Exception("Frame is not square: " + p);
                if (n > 256) throw new Exception("Frame is larger than 256: " + p);

                // 256 px is stored as PNG (standard since Vista); everything else
                // as a 32-bit BMP with an AND mask for older shell code.
                if (n == 256)
                    items.Add(new KeyValuePair<int, byte[]>(n, File.ReadAllBytes(p)));
                else
                    items.Add(new KeyValuePair<int, byte[]>(n, Dib(src)));
            }
        }
        items.Sort((a, b) => a.Key.CompareTo(b.Key));

        using (var fs = new FileStream(outPath, FileMode.Create))
        using (var bw = new BinaryWriter(fs))
        {
            bw.Write((ushort)0);
            bw.Write((ushort)1);
            bw.Write((ushort)items.Count);

            int offset = 6 + 16 * items.Count;
            foreach (var it in items)
            {
                int n = it.Key;
                bw.Write((byte)(n >= 256 ? 0 : n));
                bw.Write((byte)(n >= 256 ? 0 : n));
                bw.Write((byte)0);
                bw.Write((byte)0);
                bw.Write((ushort)1);
                bw.Write((ushort)32);
                bw.Write((uint)it.Value.Length);
                bw.Write((uint)offset);
                offset += it.Value.Length;
            }
            foreach (var it in items) bw.Write(it.Value);
        }
    }

    static byte[] Dib(Bitmap src)
    {
        int n = src.Width;
        using (var bmp = new Bitmap(n, n, PixelFormat.Format32bppArgb))
        {
            using (var g = Graphics.FromImage(bmp))
            {
                g.Clear(Color.Transparent);
                g.CompositingMode = CompositingMode.SourceCopy;
                g.DrawImage(src, 0, 0, n, n);
            }

            var data = bmp.LockBits(new Rectangle(0, 0, n, n), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            int stride = data.Stride;
            var xor = new byte[n * n * 4];
            var row = new byte[n * 4];
            for (int y = 0; y < n; y++)
            {
                // ICO stores DIB rows bottom-up.
                IntPtr p = IntPtr.Add(data.Scan0, (n - 1 - y) * stride);
                Marshal.Copy(p, row, 0, n * 4);
                Array.Copy(row, 0, xor, y * n * 4, n * 4);
            }
            bmp.UnlockBits(data);

            int maskStride = ((n + 31) / 32) * 4;
            var mask = new byte[maskStride * n];
            for (int y = 0; y < n; y++)
            {
                // xor row y is already bottom-up, so the mask row matches it.
                int srcRow = y * n * 4;
                for (int x = 0; x < n; x++)
                {
                    if (xor[srcRow + x * 4 + 3] < 128)
                        mask[y * maskStride + (x / 8)] |= (byte)(0x80 >> (x % 8));
                }
            }

            using (var ms = new MemoryStream())
            using (var bw = new BinaryWriter(ms))
            {
                bw.Write(40);
                bw.Write(n);
                bw.Write(n * 2);
                bw.Write((ushort)1);
                bw.Write((ushort)32);
                bw.Write(0);
                bw.Write(n * n * 4);
                bw.Write(0);
                bw.Write(0);
                bw.Write(0);
                bw.Write(0);
                bw.Write(xor);
                bw.Write(mask);
                return ms.ToArray();
            }
        }
    }
}
'@

Add-Type -TypeDefinition $code -ReferencedAssemblies System.Drawing

$frames = Get-ChildItem -Path $SourceDir -Filter 'icon_*.png' |
    Where-Object { $_.Name -match '^icon_(\d+)\.png$' } |
    Sort-Object { [int]([regex]::Match($_.Name, '\d+').Value) }

if ($frames.Count -eq 0) { throw "No icon_<size>.png frames in $SourceDir" }

$paths = $frames | ForEach-Object { $_.FullName }
[IcoBuilder]::Build([string[]]$paths, [string]$OutFile)

# Re-parse the result to make sure the container is sane.
$bytes = [System.IO.File]::ReadAllBytes($OutFile)
$count = [BitConverter]::ToUInt16($bytes, 4)
$sizes = @()
for ($i = 0; $i -lt $count; $i++) {
    $w = [int]$bytes[6 + 16 * $i]
    if ($w -eq 0) { $w = 256 }
    $sizes += $w
}
Write-Output "Wrote $OutFile"
Write-Output "Frames ($count): $($sizes -join ', ')"
