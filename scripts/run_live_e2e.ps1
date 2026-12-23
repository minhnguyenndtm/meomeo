param(
    [string]$ExePath = "target\release\meomeo.exe",
    [switch]$KeepTempOnFail
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $ExePath)) {
    Write-Error "Executable not found: $ExePath"
    exit 1
}

$ResolvedExe = (Resolve-Path -LiteralPath $ExePath).Path

# Ensure no other MeoMeo instance holds the single-instance mutex.
$existingMutex = $null
try {
    if ([System.Threading.Mutex]::TryOpenExisting("Local\MeoMeo.SingleInstance", [ref]$existingMutex)) {
        $existingMutex.Dispose()
        Write-Error "Another MeoMeo instance is currently running (Local\MeoMeo.SingleInstance). Close it before running Live E2E."
        exit 1
    }
} catch {
    # Ignore if TryOpenExisting throws on access/not-found.
}

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class MeoE2EWin32 {
    public const uint WM_CLOSE = 0x0010;
    public const uint WM_COMMAND = 0x0111;
    public const uint SMTO_ABORTIFHUNG = 0x0002;
    public const uint GR_GDIOBJECTS = 0;

    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

    [StructLayout(LayoutKind.Sequential)]
    public struct E2ERect { public int left, top, right, bottom; }

    [StructLayout(LayoutKind.Sequential)]
    public struct E2EMonitorInfo {
        public int cbSize;
        public E2ERect rcMonitor;
        public E2ERect rcWork;
        public uint dwFlags;
    }

    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr value);

    [DllImport("user32.dll")]
    public static extern IntPtr MonitorFromPoint(long pt, uint dwFlags);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    public static extern bool GetMonitorInfoW(IntPtr hMonitor, ref E2EMonitorInfo lpmi);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern int GetClassNameW(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);

    [DllImport("user32.dll")]
    public static extern bool IsWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr hWnd);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool PostMessageW(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern IntPtr SendMessageTimeoutW(
        IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam,
        uint fuFlags, uint uTimeout, out IntPtr lpdwResult);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern uint RegisterWindowMessageW(string lpString);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern uint GetGuiResources(IntPtr hProcess, uint uiFlags);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool RegisterHotKey(IntPtr hWnd, int id, uint fsModifiers, uint vk);

    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool UnregisterHotKey(IntPtr hWnd, int id);

    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern bool BringWindowToTop(IntPtr hWnd);

    public static IntPtr FindWindowByClassForPid(uint targetPid, string className) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((hwnd, _) => {
            uint pid;
            GetWindowThreadProcessId(hwnd, out pid);
            if (pid == targetPid) {
                var sb = new StringBuilder(128);
                int len = GetClassNameW(hwnd, sb, sb.Capacity);
                if (len > 0 && sb.ToString() == className) {
                    found = hwnd;
                    return false;
                }
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
"@

try { [void][MeoE2EWin32]::SetProcessDpiAwarenessContext([IntPtr](-4)) } catch { }

$CMD_TOGGLE_LASER = [IntPtr]1004
$CMD_OPEN_SETTINGS = [IntPtr]1003
$CMD_SKIN_ORANGE = [IntPtr]1031
$CMD_SKIN_SIAMESE = [IntPtr]1035
$CMD_QUIT = [IntPtr]1099
$ID_NAV_POMODORO = [IntPtr]2013
$TASKBAR_CREATED_MSG = [MeoE2EWin32]::RegisterWindowMessageW("TaskbarCreated")

$TempDir = Join-Path $env:TEMP ("meomeo-live-e2e-" + (Get-Date -Format "yyyyMMdd-HHmmss"))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

function Wait-Until {
    param(
        [scriptblock]$Condition,
        [int]$TimeoutMs = 5000,
        [int]$PollMs = 50,
        [switch]$PumpEvents
    )
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    while ($sw.ElapsedMilliseconds -lt $TimeoutMs) {
        if ($PumpEvents) {
            [System.Windows.Forms.Application]::DoEvents()
        }
        $val = & $Condition
        if ($val) {
            return $val
        }
        Start-Sleep -Milliseconds $PollMs
    }
    return $null
}

function Start-PortableInstance {
    param([string]$TcName)
    $tcDir = Join-Path $TempDir $TcName
    New-Item -ItemType Directory -Path $tcDir -Force | Out-Null
    $exeCopy = Join-Path $tcDir "meomeo.exe"
    Copy-Item -LiteralPath $ResolvedExe -Destination $exeCopy -Force
    $proc = Start-Process -FilePath $exeCopy -ArgumentList "--portable" -WorkingDirectory $tcDir -PassThru
    $desk = Wait-Until -TimeoutMs 6000 -Condition {
        if ($proc.HasExited) { return $null }
        $h = [MeoE2EWin32]::FindWindowByClassForPid([uint32]$proc.Id, "MeoMeoDeskWindow")
        if ($h -ne [IntPtr]::Zero) { return $h }
        return $null
    }
    if (-not $desk) {
        throw "Timed out waiting for MeoMeoDeskWindow in $TcName"
    }
    return @{
        Dir = $tcDir
        Proc = $proc
        Desk = $desk
    }
}

function Stop-PortableInstance {
    param(
        $Inst,
        [switch]$UseWmClose
    )
    if ($null -eq $Inst -or $null -eq $Inst.Proc) { return }
    $proc = $Inst.Proc
    if (-not $proc.HasExited) {
        $desk = [MeoE2EWin32]::FindWindowByClassForPid([uint32]$proc.Id, "MeoMeoDeskWindow")
        if ($desk -ne [IntPtr]::Zero) {
            if ($UseWmClose) {
                [void][MeoE2EWin32]::PostMessageW($desk, [MeoE2EWin32]::WM_CLOSE, [IntPtr]::Zero, [IntPtr]::Zero)
            } else {
                [void][MeoE2EWin32]::PostMessageW($desk, [MeoE2EWin32]::WM_COMMAND, $CMD_QUIT, [IntPtr]::Zero)
            }
        }
        if (-not $proc.WaitForExit(8000)) {
            $proc.Kill()
            $proc.WaitForExit(3000) | Out-Null
            throw "Process $($proc.Id) did not exit cleanly within 8000ms"
        }
    }
    if ($proc.ExitCode -ne 0) {
        throw "Process exited with non-zero ExitCode=$($proc.ExitCode)"
    }
}

function Force-CleanupInstance {
    param($Inst)
    if ($null -ne $Inst -and $null -ne $Inst.Proc -and -not $Inst.Proc.HasExited) {
        try {
            $Inst.Proc.Kill()
            $Inst.Proc.WaitForExit(3000) | Out-Null
        } catch { }
    }
}

function Invoke-TestCase {
    param(
        [string]$Id,
        [string]$Name,
        [scriptblock]$Body
    )
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $status = "PASS"
    $detail = "OK"
    try {
        $res = & $Body
        if ($res) { $detail = [string]$res }
        if ($detail.StartsWith("SKIP:")) {
            $status = "SKIP"
            $detail = $detail.Substring(5).Trim()
        }
    } catch {
        $status = "FAIL"
        $detail = $_.Exception.Message
    }
    $sw.Stop()
    return [pscustomobject]@{
        TC = $Id
        Name = $Name
        Status = $status
        DurationMs = [int]$sw.ElapsedMilliseconds
        Detail = $detail
    }
}

$results = @()

try {
    # TC01: Quit & Save
    $results += Invoke-TestCase -Id "TC01" -Name "Quit & Save (CMD_QUIT)" -Body {
        $inst = Start-PortableInstance "TC01"
        try {
            [void][MeoE2EWin32]::PostMessageW($inst.Desk, [MeoE2EWin32]::WM_COMMAND, $CMD_SKIN_ORANGE, [IntPtr]::Zero)
            Start-Sleep -Milliseconds 150
            Stop-PortableInstance $inst
            $cfgPath = Join-Path $inst.Dir "config.toml"
            if (-not (Test-Path -LiteralPath $cfgPath)) { throw "config.toml not created" }
            $cfgText = Get-Content -LiteralPath $cfgPath -Raw
            if ($cfgText -notmatch 'skin\s*=\s*"orange"') { throw "skin = orange not saved in config.toml" }
            return "ExitCode=0, skin=orange saved"
        } finally {
            Force-CleanupInstance $inst
        }
    }

    # TC02: WM_CLOSE & Save
    $results += Invoke-TestCase -Id "TC02" -Name "WM_CLOSE & Save" -Body {
        $inst = Start-PortableInstance "TC02"
        try {
            [void][MeoE2EWin32]::PostMessageW($inst.Desk, [MeoE2EWin32]::WM_COMMAND, $CMD_SKIN_SIAMESE, [IntPtr]::Zero)
            Start-Sleep -Milliseconds 150
            Stop-PortableInstance $inst -UseWmClose
            $cfgPath = Join-Path $inst.Dir "config.toml"
            if (-not (Test-Path -LiteralPath $cfgPath)) { throw "config.toml not created" }
            $cfgText = Get-Content -LiteralPath $cfgPath -Raw
            if ($cfgText -notmatch 'skin\s*=\s*"siamese"') { throw "skin = siamese not saved after WM_CLOSE" }
            return "ExitCode=0, skin=siamese saved"
        } finally {
            Force-CleanupInstance $inst
        }
    }

    # TC04: TaskbarCreated + Settings/Pomodoro/Laser GDI Leak
    $results += Invoke-TestCase -Id "TC04" -Name "TaskbarCreated + Settings/Pomodoro/Laser 0 GDI Leak" -Body {
        $inst = Start-PortableInstance "TC04"
        try {
            $pidU32 = [uint32]$inst.Proc.Id
            $gdiBase = [MeoE2EWin32]::GetGuiResources($inst.Proc.Handle, [MeoE2EWin32]::GR_GDIOBJECTS)

            for ($i = 0; $i -lt 5; $i++) {
                $dummy = [IntPtr]::Zero
                [void][MeoE2EWin32]::SendMessageTimeoutW(
                    $inst.Desk, $TASKBAR_CREATED_MSG, [IntPtr]::Zero, [IntPtr]::Zero,
                    [MeoE2EWin32]::SMTO_ABORTIFHUNG, 1000, [ref]$dummy
                )
            }

            $runCycle = {
                [void][MeoE2EWin32]::PostMessageW($inst.Desk, [MeoE2EWin32]::WM_COMMAND, $CMD_OPEN_SETTINGS, [IntPtr]::Zero)
                $shwnd = Wait-Until -TimeoutMs 5000 -Condition {
                    $h = [MeoE2EWin32]::FindWindowByClassForPid($pidU32, "MeoMeoSettingsWindow")
                    if ($h -ne [IntPtr]::Zero -and [MeoE2EWin32]::IsWindowVisible($h)) { return $h }
                    return $null
                }
                if (-not $shwnd) { throw "MeoMeoSettingsWindow did not open" }

                [void][MeoE2EWin32]::PostMessageW($shwnd, [MeoE2EWin32]::WM_COMMAND, $ID_NAV_POMODORO, [IntPtr]::Zero)
                Start-Sleep -Milliseconds 180
                [void][MeoE2EWin32]::PostMessageW($shwnd, [MeoE2EWin32]::WM_CLOSE, [IntPtr]::Zero, [IntPtr]::Zero)
                $closed = Wait-Until -TimeoutMs 4000 -Condition {
                    $h = [MeoE2EWin32]::FindWindowByClassForPid($pidU32, "MeoMeoSettingsWindow")
                    return ($h -eq [IntPtr]::Zero)
                }
                if (-not $closed) { throw "MeoMeoSettingsWindow did not close" }

                [void][MeoE2EWin32]::PostMessageW($inst.Desk, [MeoE2EWin32]::WM_COMMAND, $CMD_TOGGLE_LASER, [IntPtr]::Zero)
                $lhwnd = Wait-Until -TimeoutMs 4000 -Condition {
                    $h = [MeoE2EWin32]::FindWindowByClassForPid($pidU32, "MeoMeoLaserWindow")
                    if ($h -ne [IntPtr]::Zero) { return $h }
                    return $null
                }
                if (-not $lhwnd) { throw "MeoMeoLaserWindow did not open" }

                [void][MeoE2EWin32]::PostMessageW($inst.Desk, [MeoE2EWin32]::WM_COMMAND, $CMD_TOGGLE_LASER, [IntPtr]::Zero)
                $lclosed = Wait-Until -TimeoutMs 4000 -Condition {
                    $h = [MeoE2EWin32]::FindWindowByClassForPid($pidU32, "MeoMeoLaserWindow")
                    return ($h -eq [IntPtr]::Zero)
                }
                if (-not $lclosed) { throw "MeoMeoLaserWindow did not destroy" }
            }

            # Warmup cycle (initializes comctl32/DWM/font caches & Roam LayeredSurface)
            & $runCycle
            Start-Sleep -Milliseconds 300
            $gdiWarm = [MeoE2EWin32]::GetGuiResources($inst.Proc.Handle, [MeoE2EWin32]::GR_GDIOBJECTS)

            for ($c = 0; $c -lt 5; $c++) {
                & $runCycle
            }
            Start-Sleep -Milliseconds 300
            $gdiEnd = [MeoE2EWin32]::GetGuiResources($inst.Proc.Handle, [MeoE2EWin32]::GR_GDIOBJECTS)

            Stop-PortableInstance $inst
            if ($gdiEnd -ne $gdiWarm) {
                throw "GDI leak detected: base=$gdiBase warm=$gdiWarm end=$gdiEnd (delta=$($gdiEnd - $gdiWarm))"
            }
            return "gdiBase=$gdiBase warm=$gdiWarm end=$gdiEnd (delta=0)"
        } finally {
            Force-CleanupInstance $inst
        }
    }

    # TC06: Fullscreen Auto-Hide + Laser
    $results += Invoke-TestCase -Id "TC06" -Name "Fullscreen Auto-Hide + Laser" -Body {
        $tcDir = Join-Path $TempDir "TC06"
        New-Item -ItemType Directory -Path $tcDir -Force | Out-Null
        Set-Content -LiteralPath (Join-Path $tcDir "config.toml") -Value @"
config_schema_version = 1
auto_hide_fullscreen = true
first_run_seen = true
"@ -Encoding UTF8
        $inst = Start-PortableInstance "TC06"
        $fsForm = $null
        try {
            $pidU32 = [uint32]$inst.Proc.Id
            [void][MeoE2EWin32]::PostMessageW($inst.Desk, [MeoE2EWin32]::WM_COMMAND, $CMD_TOGGLE_LASER, [IntPtr]::Zero)
            $laser = Wait-Until -TimeoutMs 4000 -Condition {
                $h = [MeoE2EWin32]::FindWindowByClassForPid($pidU32, "MeoMeoLaserWindow")
                if ($h -ne [IntPtr]::Zero -and [MeoE2EWin32]::IsWindowVisible($h)) { return $h }
                return $null
            }
            $roam = Wait-Until -TimeoutMs 4000 -Condition {
                $h = [MeoE2EWin32]::FindWindowByClassForPid($pidU32, "MeoMeoRoamWindow")
                if ($h -ne [IntPtr]::Zero -and [MeoE2EWin32]::IsWindowVisible($h)) { return $h }
                return $null
            }
            if (-not $laser -or -not $roam) { throw "Roam or Laser did not become visible" }

            $mi = New-Object MeoE2EWin32+E2EMonitorInfo
            $mi.cbSize = [System.Runtime.InteropServices.Marshal]::SizeOf($mi)
            $hmon = [MeoE2EWin32]::MonitorFromPoint(0, 2)
            [void][MeoE2EWin32]::GetMonitorInfoW($hmon, [ref]$mi)
            $bounds = [System.Drawing.Rectangle]::FromLTRB(
                $mi.rcMonitor.left, $mi.rcMonitor.top, $mi.rcMonitor.right, $mi.rcMonitor.bottom)
            $fsForm = New-Object System.Windows.Forms.Form
            $fsForm.FormBorderStyle = [System.Windows.Forms.FormBorderStyle]::None
            $fsForm.StartPosition = [System.Windows.Forms.FormStartPosition]::Manual
            $fsForm.Bounds = $bounds
            $fsForm.TopMost = $true
            $fsForm.BackColor = [System.Drawing.Color]::Black
            $fsForm.Show()

            # Take foreground before asserting auto-hide: on non-interactive
            # desktop sessions the fullscreen form may never own the
            # foreground, so retry up to 2 times then SKIP instead of FAIL.
            $fgOwned = $false
            for ($fgTry = 0; $fgTry -lt 2; $fgTry++) {
                [void]$fsForm.Activate()
                if ([MeoE2EWin32]::GetForegroundWindow() -eq $fsForm.Handle) {
                    $fgOwned = $true
                    break
                }
                [void][MeoE2EWin32]::BringWindowToTop($fsForm.Handle)
                [void][MeoE2EWin32]::SetForegroundWindow($fsForm.Handle)
                [System.Windows.Forms.Application]::DoEvents()
                Start-Sleep -Milliseconds 120
            }
            if (-not $fgOwned) {
                Stop-PortableInstance $inst
                return "SKIP: Foreground lock denied by non-interactive desktop session (GetForegroundWindow!=fsForm)"
            }

            $allHidden = Wait-Until -TimeoutMs 4000 -PumpEvents -Condition {
                $dVis = [MeoE2EWin32]::IsWindowVisible($inst.Desk)
                $rVis = [MeoE2EWin32]::IsWindowVisible($roam)
                $lVis = [MeoE2EWin32]::IsWindowVisible($laser)
                return (-not $dVis) -and (-not $rVis) -and (-not $lVis)
            }
            if (-not $allHidden) {
                throw ("Fullscreen hide failed: desk={0} roam={1} laser={2}" -f `
                    [MeoE2EWin32]::IsWindowVisible($inst.Desk),
                    [MeoE2EWin32]::IsWindowVisible($roam),
                    [MeoE2EWin32]::IsWindowVisible($laser))
            }

            $fsForm.Close()
            $fsForm.Dispose()
            $fsForm = $null
            [System.Windows.Forms.Application]::DoEvents()

            $restored = Wait-Until -TimeoutMs 4000 -PumpEvents -Condition {
                $rVis = [MeoE2EWin32]::IsWindowVisible($roam)
                $lVis = [MeoE2EWin32]::IsWindowVisible($laser)
                return $rVis -and $lVis
            }
            if (-not $restored) {
                throw ("Restore after fullscreen failed: roam={0} laser={1}" -f `
                    [MeoE2EWin32]::IsWindowVisible($roam),
                    [MeoE2EWin32]::IsWindowVisible($laser))
            }

            Stop-PortableInstance $inst
            return "Hidden & restored Desk/Roam/Laser cleanly"
        } finally {
            if ($null -ne $fsForm) {
                try { $fsForm.Close(); $fsForm.Dispose() } catch { }
            }
            Force-CleanupInstance $inst
        }
    }

    # TC14: config.toml.bak recovery
    $results += Invoke-TestCase -Id "TC14" -Name "Recover corrupt config.toml from .bak" -Body {
        $tcDir = Join-Path $TempDir "TC14"
        New-Item -ItemType Directory -Path $tcDir -Force | Out-Null
        $bakContent = @"
config_schema_version = 1
skin = "tuxedo"
pomodoro_focus_mins = 42
first_run_seen = true
"@
        Set-Content -LiteralPath (Join-Path $tcDir "config.toml.bak") -Value $bakContent -Encoding UTF8
        Set-Content -LiteralPath (Join-Path $tcDir "config.toml") -Value "<<<CORRUPT_TOML_DATA" -Encoding UTF8

        $inst = Start-PortableInstance "TC14"
        try {
            Start-Sleep -Milliseconds 250
            Stop-PortableInstance $inst
            $restoredText = Get-Content -LiteralPath (Join-Path $tcDir "config.toml") -Raw
            $bakAfterText = Get-Content -LiteralPath (Join-Path $tcDir "config.toml.bak") -Raw
            if ($restoredText -notmatch 'skin\s*=\s*"tuxedo"' -or $restoredText -notmatch 'pomodoro_focus_mins\s*=\s*42') {
                throw "config.toml was not restored from .bak"
            }
            if ($bakAfterText -notmatch 'skin\s*=\s*"tuxedo"' -or $bakAfterText -notmatch 'pomodoro_focus_mins\s*=\s*42') {
                throw "config.toml.bak was corrupted during recovery"
            }
            return "Restored skin=tuxedo & pomodoro_focus_mins=42; .bak intact"
        } finally {
            Force-CleanupInstance $inst
        }
    }

    # TC19: Startup Global Hotkey Conflict preserves config.toml
    $results += Invoke-TestCase -Id "TC19" -Name "Startup Global Hotkey Conflict" -Body {
        $tcDir = Join-Path $TempDir "TC19"
        New-Item -ItemType Directory -Path $tcDir -Force | Out-Null
        $cfgInit = @"
config_schema_version = 1
first_run_seen = true

[hotkeys.toggle_click_through]
modifiers = 7
vk = 75
"@
        Set-Content -LiteralPath (Join-Path $tcDir "config.toml") -Value $cfgInit -Encoding UTF8

        # Register Ctrl+Alt+Shift+K (0x0007, 0x4B = 75) to provoke startup conflict.
        $hkReg = [MeoE2EWin32]::RegisterHotKey([IntPtr]::Zero, 9901, 0x0007, 0x4B)
        if (-not $hkReg) {
            throw "Failed to pre-register conflicting hotkey Ctrl+Alt+Shift+K"
        }
        $inst = $null
        try {
            $inst = Start-PortableInstance "TC19"
            Start-Sleep -Milliseconds 250
            Stop-PortableInstance $inst
            $afterText = Get-Content -LiteralPath (Join-Path $tcDir "config.toml") -Raw
            if ($afterText -notmatch 'vk\s*=\s*75' -or $afterText -notmatch 'modifiers\s*=\s*7') {
                throw "Conflicting hotkey binding (modifiers=7, vk=75) was lost from config.toml"
            }
            return "No crash; binding modifiers=7, vk=75 preserved"
        } finally {
            Force-CleanupInstance $inst
            [void][MeoE2EWin32]::UnregisterHotKey([IntPtr]::Zero, 9901)
        }
    }

    $crashLogs = @(Get-ChildItem -Path $TempDir -Filter "crash.log" -Recurse -ErrorAction SilentlyContinue)
    $crashCount = $crashLogs.Count

    Write-Host ""
    Write-Host "=== MeoMeo Live Portable E2E Summary ===" -ForegroundColor Cyan
    $results | Format-Table TC, Name, Status, DurationMs, Detail -AutoSize | Out-String | Write-Host
    Write-Host "crash.log count: $crashCount"

    $failed = @($results | Where-Object { $_.Status -eq "FAIL" })
    $passed = @($results | Where-Object { $_.Status -eq "PASS" }).Count
    $skipped = @($results | Where-Object { $_.Status -eq "SKIP" }).Count
    if ($failed.Count -eq 0 -and $crashCount -eq 0) {
        Write-Host "RESULT: $passed passed, $skipped skipped, 0 crash.log" -ForegroundColor Green
        exit 0
    } else {
        Write-Host "RESULT: FAILED ($($failed.Count) failed, $skipped skipped, $crashCount crash.log)" -ForegroundColor Red
        exit 1
    }
} finally {
    $hasFail = ($results | Where-Object { $_.Status -eq "FAIL" }).Count -gt 0
    if ((-not $hasFail) -or (-not $KeepTempOnFail)) {
        if (Test-Path -LiteralPath $TempDir) {
            Remove-Item -LiteralPath $TempDir -Recurse -Force -ErrorAction SilentlyContinue
        }
    } else {
        Write-Host "Kept temp dir on failure: $TempDir" -ForegroundColor Yellow
    }
}
