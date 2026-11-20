# w45 probe v2: title + MM screenshots at t+0.5/1.5/3s; several runs
param(
    [string]$Exe = 'D:\code\GameCode\war3rs-w45\target\release\menu_preview.exe',
    [string]$DataDir = 'D:\code\GameCode\war3rs-w45\testdata\WarcraftIIIFrozenThrone',
    [string]$OutDir = 'D:\Temp\w45-diag',
    [string]$Tag = 'r1'
)
$ErrorActionPreference = 'Continue'
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
using System.Collections.Generic;
public class WG2 {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr l);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int cx, int cy, uint f);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    public struct R { public int L, T, Rt, B; }
    public static List<IntPtr> Found = new List<IntPtr>();
    public static uint TargetPid;
}
"@
function Send-Key([IntPtr]$h, [uint32]$vk, [uint32]$scan) {
    $lpDown = [IntPtr]([int]([uint32]0x00000001 -bor ($scan -shl 16)))
    [void][WG2]::PostMessage($h, 0x100, [IntPtr]$vk, $lpDown)
    Start-Sleep -Milliseconds 80
    $lpUp = [IntPtr]([int]([uint32]0xC0000001 -bor ([uint32]$scan -shl 16)))
    [void][WG2]::PostMessage($h, 0x101, [IntPtr]$vk, $lpUp)
}
function ScreenShot([int]$x, [int]$y, [int]$w, [int]$ht, [string]$name) {
    $bmp = New-Object System.Drawing.Bitmap($w, $ht)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($x, $y, 0, 0, $bmp.Size)
    $g.Dispose()
    $path = Join-Path $OutDir $name
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
    Write-Output "SHOT $name"
}
$log = Join-Path $OutDir "probe2-$Tag-log.txt"
$p = Start-Process -FilePath $Exe -ArgumentList @('--datadir', $DataDir, '--prefs-store', 'memory') -RedirectStandardOutput $log -RedirectStandardError (Join-Path $OutDir "probe2-$Tag-err.txt") -PassThru
$null = $p.Handle
$procId = [uint32]$p.Id
$gfx = [IntPtr]::Zero
for ($round = 0; $round -lt 20; $round++) {
    Start-Sleep -Milliseconds 500
    if ($p.HasExited) { break }
    [WG2]::Found.Clear(); [WG2]::TargetPid = $procId
    $cb = [WG2+EnumProc]{
        param($h, $l)
        [uint32]$wp = 0
        [void][WG2]::GetWindowThreadProcessId($h, [ref]$wp)
        if ($wp -eq [WG2]::TargetPid -and [WG2]::IsWindowVisible($h)) { [void][WG2]::Found.Add($h) }
        return $true
    }
    $null = [WG2]::EnumWindows($cb, [IntPtr]::Zero)
    foreach ($h in [WG2]::Found) {
        $c = New-Object System.Text.StringBuilder 64; [void][WG2]::GetClassName($h, $c, 64)
        if ($c.ToString() -eq 'Window Class') { $gfx = $h }
    }
    if ($gfx -ne [IntPtr]::Zero) { break }
}
if ($gfx -eq [IntPtr]::Zero) { Write-Output 'FAIL no-window'; Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue; exit 1 }
Start-Sleep -Seconds 3
[void][WG2]::SetWindowPos($gfx, [IntPtr]::Zero, 10, 10, 0, 0, 0x0001 -bor 0x0004)
[void][WG2]::SetForegroundWindow($gfx)
[void][WG2]::PostMessage($gfx, 0x0006, [IntPtr]1, [IntPtr]::Zero)
Start-Sleep -Milliseconds 700
$r = New-Object WG2+R
[void][WG2]::GetWindowRect($gfx, [ref]$r)
$w = $r.Rt - $r.L; $ht = $r.B - $r.T
ScreenShot $r.L $r.T $w $ht "$Tag-title.png"
Send-Key $gfx 0x20 0x39
Start-Sleep -Milliseconds 500
ScreenShot $r.L $r.T $w $ht "$Tag-mm-early.png"
Start-Sleep -Milliseconds 1000
ScreenShot $r.L $r.T $w $ht "$Tag-mm-mid.png"
Start-Sleep -Milliseconds 1500
ScreenShot $r.L $r.T $w $ht "$Tag-mm-late.png"
Start-Sleep -Seconds 6
ScreenShot $r.L $r.T $w $ht "$Tag-mm-check.png"
Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
Write-Output "DONE $Tag adapter:"
Select-String -Path $log -Pattern 'WINDOW ok' | Select-Object -Last 1 | ForEach-Object { $_.Line }
