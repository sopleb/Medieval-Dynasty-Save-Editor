<#
Reeve: Windows test.

Put this script next to reeve.exe (the `make windows-test` zip already does), then run:

    powershell -ExecutionPolicy Bypass -File .\test-windows.ps1

It checks this PC (Windows, WebView2, Steam, the save folder), runs `reeve.exe --self-test` and opens
the Reeve window for a few seconds. Everything goes into reeve-windows-test.txt next to this script.
Read it, then send it back.

Your saves are only read. The save/backup test works on a copy in %TEMP% and deletes it afterwards.

Options:
    -Exe <path>          reeve.exe to test (default: next to this script, or dist\reeve.exe)
    -LaunchSeconds <n>   how long to keep the window open (default 10)
    -NoLaunch            skip opening the window
#>
param(
    [string]$Exe,
    [int]$LaunchSeconds = 10,
    [switch]$NoLaunch
)

$ErrorActionPreference = 'Continue'
$here = $PSScriptRoot
$reportPath = Join-Path $here 'reeve-windows-test.txt'
$lines = New-Object System.Collections.Generic.List[string]
$script:passed = 0
$script:failed = 0

function Say([string]$s) {
    $lines.Add($s)
    Write-Host $s
}

function Check([string]$name, [scriptblock]$test) {
    try {
        $r = & $test
        if ($r.ok) {
            $script:passed++
            Say ("PASS  $name" + $(if ($r.detail) { ": " + $r.detail } else { '' }))
        } else {
            $script:failed++
            Say ("FAIL  $name" + $(if ($r.detail) { ": " + $r.detail } else { '' }))
        }
    } catch {
        $script:failed++
        Say "FAIL  ${name}: $($_.Exception.Message)"
    }
}

function Ok([string]$detail = '') { @{ ok = $true; detail = $detail } }
function Bad([string]$detail) { @{ ok = $false; detail = $detail } }

# ---------- which reeve.exe ----------
if (-not $Exe) {
    foreach ($c in @((Join-Path $here 'reeve.exe'), (Join-Path $here 'dist\reeve.exe'), (Join-Path $here 'src-tauri\target\release\reeve.exe'))) {
        if (Test-Path $c) { $Exe = $c; break }
    }
}

Say "Reeve Windows test - $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
Say ''
Say '== This PC =='

Check 'Windows version' {
    $os = Get-CimInstance Win32_OperatingSystem
    $build = [int]$os.BuildNumber
    $d = "$($os.Caption) $($os.Version) ($($os.OSArchitecture))"
    if ($build -ge 10240) { Ok $d } else { Bad "$d - Reeve needs Windows 10 or later" }
}

Check 'PowerShell' { Ok $PSVersionTable.PSVersion.ToString() }

Check 'WebView2 runtime' {
    $guid = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    $keys = @(
        "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$guid",
        "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$guid",
        "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$guid"
    )
    $v = $null
    foreach ($k in $keys) {
        $p = Get-ItemProperty -Path $k -Name pv -ErrorAction SilentlyContinue
        if ($p -and $p.pv -and $p.pv -ne '0.0.0.0') { $v = $p.pv; break }
    }
    if ($v) { Ok "version $v" } else { Bad 'not installed. Get it from https://developer.microsoft.com/microsoft-edge/webview2/' }
}

Check 'Steam (registry)' {
    $p = Get-ItemProperty -Path 'HKCU:\Software\Valve\Steam' -Name SteamPath -ErrorAction SilentlyContinue
    if ($p -and $p.SteamPath) {
        $vdf = Join-Path $p.SteamPath 'config\loginusers.vdf'
        $n = 0
        if (Test-Path $vdf) { $n = ([regex]::Matches((Get-Content $vdf -Raw), '"7656\d{13}"')).Count }
        Ok "$($p.SteamPath), $n account(s) in loginusers.vdf"
    } else { Bad 'SteamPath not in the registry (Steam not installed for this user?)' }
}

$saveDir = Join-Path $env:LOCALAPPDATA 'Medieval_Dynasty\Saved\SaveGames'
Check 'Save folder' {
    if (Test-Path $saveDir) { Ok $saveDir } else { Bad "$saveDir doesn't exist (play the game once?)" }
}

if (Test-Path $saveDir) {
    Get-ChildItem $saveDir -Filter *.sav -File | Where-Object { $_.Name -notlike '*_Label.sav' } | Sort-Object LastWriteTime -Descending | ForEach-Object {
        Say ("      {0,-28} {1,10:N0} bytes  {2:yyyy-MM-dd HH:mm}" -f $_.Name, $_.Length, $_.LastWriteTime)
    }
}

Check 'Medieval Dynasty running' {
    $g = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like 'Medieval_Dynasty*' }
    if ($g) { Ok "yes ($($g.ProcessName -join ', ')) - fine, the tests only read saves" } else { Ok 'no' }
}

Say ''
Say '== reeve.exe =='

Check 'Found reeve.exe' {
    if ($Exe -and (Test-Path $Exe)) {
        $f = Get-Item $Exe
        $hash = (Get-FileHash $Exe -Algorithm SHA256).Hash.Substring(0, 16)
        Ok "$($f.FullName), $([math]::Round($f.Length / 1MB, 1)) MB, built $($f.LastWriteTime.ToString('yyyy-MM-dd HH:mm')), sha256 $hash..."
    } else { Bad 'reeve.exe not found. Put it next to this script or pass -Exe <path>' }
}

if ($Exe -and (Test-Path $Exe)) {
    Say ''
    Say '== Self-test (inside reeve.exe) =='
    $selfReport = Join-Path $env:TEMP "reeve-self-test-$PID.txt"
    $p = Start-Process -FilePath $Exe -ArgumentList @('--self-test', "`"$selfReport`"") -Wait -PassThru
    if (Test-Path $selfReport) {
        Get-Content $selfReport -Encoding UTF8 | ForEach-Object { Say "  $_" }
        Remove-Item $selfReport -ErrorAction SilentlyContinue
    }
    Check 'Self-test result' {
        if ($p.ExitCode -eq 0) { Ok 'all checks passed' } else { Bad "exit code $($p.ExitCode) - see the lines above" }
    }

    if (-not $NoLaunch) {
        Say ''
        Say "== Window (open for $LaunchSeconds s) =="
        $already = Get-Process -Name reeve -ErrorAction SilentlyContinue
        if ($already) {
            Say '  Reeve is already open; close it and rerun to include this part.'
        } else {
            $app = Start-Process -FilePath $Exe -PassThru
            Start-Sleep -Seconds $LaunchSeconds
            $app.Refresh()
            Check 'Window starts and stays open' {
                if ($app.HasExited) { Bad "exited with code $($app.ExitCode)" }
                elseif ($app.MainWindowTitle -eq 'Reeve') { Ok "title '$($app.MainWindowTitle)'" }
                else { Bad "running, but the main window title is '$($app.MainWindowTitle)'" }
            }
            Check 'WebView2 started for it' {
                $kids = Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.ParentProcessId -eq $app.Id }
                if ($kids) { Ok "$(@($kids).Count) webview process(es)" } else { Bad 'no msedgewebview2.exe under reeve.exe (blank window?)' }
            }
            if (-not $app.HasExited) {
                [void]$app.CloseMainWindow()
                if (-not $app.WaitForExit(5000)) { Stop-Process -Id $app.Id -Force }
            }
        }
    }
}

Say ''
Say "RESULT: $script:passed passed, $script:failed failed"
Say ''
Say 'Please also check by hand (these need eyes):'
Say '  1. Open Reeve: the Saves page lists your worlds with players and year.'
Say '  2. Open a world: Character, Inventory and Relationships show your data; your Steam name appears on Relationships.'
Say '  3. Save & backups -> Show in folder opens Explorer at the save.'
Say '  4. Change something small, Save, then load that save in the game.'

$lines | Set-Content -Path $reportPath -Encoding UTF8
Write-Host ''
Write-Host "Report written to $reportPath"
if ($script:failed -gt 0) { exit 1 } else { exit 0 }
