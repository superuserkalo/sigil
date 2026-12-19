<#
.SYNOPSIS
  Measures Deadlock mod managers the same way, one after another, on this Windows PC.

.DESCRIPTION
  For each app it finds (Sigil, Shiv, Deadlock Mod Manager, Grimoire, optionally Frogtech Mod
  Loader), it runs the same test several times:

    1. Start the app and time how long until its first visible window appears.
    2. Leave it in front for 20 seconds, then read the memory of the app and every process it
       started (Electron, Tauri and WebView2 apps run several processes).
    3. Minimise it, leave it alone for 60 seconds, read the memory again and the CPU time it
       used in those 60 seconds.
    4. Close it.

  Memory is read three ways for the whole process tree:
    - Private working set: what Task Manager's "Memory" column shows.
    - Working set (RSS): all memory pages currently in RAM, shared ones included.
    - Commit (private bytes): memory the app has reserved, in RAM or not.
  GPU memory (dedicated) comes from Windows' "GPU Process Memory" counters where they exist.

  The first run of each app warms its caches and is not counted; the median of the others is
  reported. Nothing is uploaded: results go to a folder next to this script (CSV, Markdown and
  the raw runs).

  Before you run it:
    - Close Deadlock and every mod manager, and leave the PC alone while it runs (about 2 minutes
      per run per app; 3 counted runs and 4 apps take about 35 minutes).
    - Mod managers can touch gameinfo.gi or the addons folder when they start. Only one runs at
      a time here, each is closed before the next starts, and none is asked to install or launch
      anything. Still, open your usual manager afterwards and check your mods are as you left them.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\windows-managers.ps1
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\windows-managers.ps1 -Runs 5 -ShivPath "C:\Tools\shiv.exe"
#>
[CmdletBinding()]
param(
  [int]$Runs = 3,
  [int]$ForegroundSeconds = 20,
  [int]$BackgroundSeconds = 60,
  [int]$StartTimeoutSeconds = 60,
  [string]$SigilPath = "",
  [string]$ShivPath = "",
  [string]$DmmPath = "",
  [string]$GrimoirePath = "",
  [string]$FrogtechPath = "",
  [switch]$IncludeFrogtech,
  [string]$OutDir = ""
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version 2

Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Win {
  public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT r);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
  [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr hWnd, uint cmd);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  // Visible, unowned top-level windows at least 200 x 150 px that belong to one of the pids.
  public static List<IntPtr> MainWindows(HashSet<uint> pids) {
    var found = new List<IntPtr>();
    EnumWindows((h, l) => {
      uint pid; GetWindowThreadProcessId(h, out pid);
      if (!pids.Contains(pid) || !IsWindowVisible(h)) return true;
      if (GetWindow(h, 4) != IntPtr.Zero) return true; // GW_OWNER: skip tool and popup windows
      RECT r; GetWindowRect(h, out r);
      if (r.Right - r.Left >= 200 && r.Bottom - r.Top >= 150) found.Add(h);
      return true;
    }, IntPtr.Zero);
    return found;
  }
}
"@

if (-not $OutDir) { $OutDir = Join-Path $PSScriptRoot ("results-" + (Get-Date -Format "yyyyMMdd-HHmmss")) }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

# ---------------------------------------------------------------------------- finding the apps

function Resolve-Shortcut([string]$pattern) {
  $shell = New-Object -ComObject WScript.Shell
  $roots = @(
    (Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"),
    (Join-Path $env:ProgramData "Microsoft\Windows\Start Menu\Programs"),
    [Environment]::GetFolderPath("Desktop")
  )
  foreach ($root in $roots) {
    if (-not (Test-Path $root)) { continue }
    $lnk = Get-ChildItem -Path $root -Recurse -Filter *.lnk -ErrorAction SilentlyContinue |
      Where-Object { $_.BaseName -match $pattern } | Select-Object -First 1
    if ($lnk) {
      $target = $shell.CreateShortcut($lnk.FullName).TargetPath
      if ($target -and (Test-Path $target) -and $target -like "*.exe") { return $target }
    }
  }
  return ""
}

function Find-App([string]$given, [string[]]$candidates, [string]$shortcutPattern) {
  if ($given) { if (Test-Path $given) { return (Resolve-Path $given).Path } else { Write-Warning "Not found: $given"; return "" } }
  foreach ($c in $candidates) { if ($c -and (Test-Path $c)) { return $c } }
  return (Resolve-Shortcut $shortcutPattern)
}

$apps = @(
  [pscustomobject]@{ Name = "Sigil"; Param = "SigilPath"; Exe = (Find-App $SigilPath @((Join-Path $env:LOCALAPPDATA "Programs\Sigil\Sigil.exe")) "^Sigil$") },
  [pscustomobject]@{ Name = "Shiv"; Param = "ShivPath"; Exe = (Find-App $ShivPath @((Join-Path $env:LOCALAPPDATA "Programs\Shiv\shiv.exe"), (Join-Path $env:LOCALAPPDATA "Shiv\shiv.exe")) "^Shiv") },
  [pscustomobject]@{ Name = "Deadlock Mod Manager"; Param = "DmmPath"; Exe = (Find-App $DmmPath @((Join-Path $env:LOCALAPPDATA "Deadlock Mod Manager\deadlock-mod-manager.exe"), (Join-Path $env:ProgramFiles "Deadlock Mod Manager\deadlock-mod-manager.exe")) "Deadlock Mod Manager") },
  [pscustomobject]@{ Name = "Grimoire"; Param = "GrimoirePath"; Exe = (Find-App $GrimoirePath @((Join-Path $env:LOCALAPPDATA "Programs\grimoire\Grimoire.exe"), (Join-Path $env:LOCALAPPDATA "Programs\Grimoire\Grimoire.exe")) "^Grimoire") }
)
if ($IncludeFrogtech) {
  $apps += [pscustomobject]@{ Name = "Frogtech Mod Loader"; Param = "FrogtechPath"; Exe = (Find-App $FrogtechPath @() "Frogtech") }
}

Write-Host "Apps found:"
foreach ($a in $apps) {
  if ($a.Exe) { Write-Host ("  {0,-22} {1}" -f $a.Name, $a.Exe) } else { Write-Host ("  {0,-22} not found (pass its path with -{1} to include it)" -f $a.Name, $a.Param) }
}
$apps = @($apps | Where-Object { $_.Exe })
if ($apps.Count -eq 0) { throw "No mod manager found." }

# ---------------------------------------------------------------------------- measuring

function Get-Tree([int]$rootPid) {
  $all = @(Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId)
  $ids = New-Object System.Collections.Generic.HashSet[uint32]
  [void]$ids.Add([uint32]$rootPid)
  $grew = $true
  while ($grew) {
    $grew = $false
    foreach ($p in $all) {
      if ($ids.Contains([uint32]$p.ParentProcessId) -and -not $ids.Contains([uint32]$p.ProcessId)) { [void]$ids.Add([uint32]$p.ProcessId); $grew = $true }
    }
  }
  return ,$ids
}

# The process tree of an app: everything started by the process we launched, plus processes of
# the same executable that it handed over to (some apps restart themselves or use a launcher).
function Get-AppPids($proc, [string]$exe) {
  $ids = Get-Tree $proc.Id
  $name = [IO.Path]::GetFileNameWithoutExtension($exe)
  foreach ($p in @(Get-Process -Name $name -ErrorAction SilentlyContinue)) {
    foreach ($id in (Get-Tree $p.Id)) { [void]$ids.Add($id) }
  }
  return ,$ids
}

function Get-Snapshot($pids) {
  $procs = @(foreach ($id in $pids) { Get-Process -Id $id -ErrorAction SilentlyContinue })
  $perf = @{}
  foreach ($row in @(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Property IDProcess, WorkingSetPrivate)) { $perf[[int]$row.IDProcess] = [int64]$row.WorkingSetPrivate }
  $gpu = 0
  try {
    $counters = (Get-Counter '\GPU Process Memory(*)\Dedicated Usage' -ErrorAction Stop).CounterSamples
    foreach ($c in $counters) { if ($c.InstanceName -match '^pid_(\d+)_') { if ($pids.Contains([uint32]$Matches[1])) { $gpu += [int64]$c.CookedValue } } }
  } catch { $gpu = -1 }
  $private = 0; $ws = 0; $commit = 0; $cpu = 0.0; $threads = 0
  foreach ($p in $procs) {
    if ($perf.ContainsKey($p.Id)) { $private += $perf[$p.Id] }
    $ws += $p.WorkingSet64; $commit += $p.PrivateMemorySize64; $threads += $p.Threads.Count
    try { $cpu += $p.TotalProcessorTime.TotalSeconds } catch { }
  }
  return [pscustomobject]@{ Processes = $procs.Count; Threads = $threads; PrivateWS = $private; WorkingSet = $ws; Commit = $commit; Gpu = $gpu; Cpu = $cpu }
}

function Stop-App($pids) {
  foreach ($id in $pids) { $p = Get-Process -Id $id -ErrorAction SilentlyContinue; if ($p) { try { [void]$p.CloseMainWindow() } catch { } } }
  Start-Sleep -Seconds 3
  foreach ($id in $pids) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
  Start-Sleep -Seconds 3
}

function Measure-Once($app) {
  $name = [IO.Path]::GetFileNameWithoutExtension($app.Exe)
  if (Get-Process -Name $name -ErrorAction SilentlyContinue) { throw "$($app.Name) is already running. Close it first." }
  $watch = [Diagnostics.Stopwatch]::StartNew()
  $proc = Start-Process -FilePath $app.Exe -WorkingDirectory (Split-Path $app.Exe) -PassThru
  $window = [IntPtr]::Zero
  while ($watch.Elapsed.TotalSeconds -lt $StartTimeoutSeconds) {
    # Fast check while timing: the launched process and any process of the same executable (the
    # top-level window of Electron, Tauri and native apps belongs to that process).
    $pids = New-Object System.Collections.Generic.HashSet[uint32]
    [void]$pids.Add([uint32]$proc.Id)
    foreach ($p in @(Get-Process -Name $name -ErrorAction SilentlyContinue)) { [void]$pids.Add([uint32]$p.Id) }
    $found = [Win]::MainWindows($pids)
    if ($found.Count -gt 0) { $window = $found[0]; break }
    Start-Sleep -Milliseconds 10
  }
  $startMs = [math]::Round($watch.Elapsed.TotalMilliseconds)
  if ($window -eq [IntPtr]::Zero) { Stop-App (Get-AppPids $proc $app.Exe); throw "$($app.Name): no window after $StartTimeoutSeconds s" }

  Start-Sleep -Seconds $ForegroundSeconds
  $pids = Get-AppPids $proc $app.Exe
  $fg = Get-Snapshot $pids

  [void][Win]::ShowWindow($window, 6) # SW_MINIMIZE
  Start-Sleep -Seconds 2
  $before = Get-Snapshot (Get-AppPids $proc $app.Exe)
  Start-Sleep -Seconds $BackgroundSeconds
  $pids = Get-AppPids $proc $app.Exe
  $bg = Get-Snapshot $pids
  $cpuSeconds = [math]::Max(0, $bg.Cpu - $before.Cpu)

  Stop-App $pids
  return [pscustomobject]@{
    StartMs = $startMs
    FgPrivateMB = [math]::Round($fg.PrivateWS / 1MB, 1); FgWorkingSetMB = [math]::Round($fg.WorkingSet / 1MB, 1); FgCommitMB = [math]::Round($fg.Commit / 1MB, 1)
    BgPrivateMB = [math]::Round($bg.PrivateWS / 1MB, 1); BgWorkingSetMB = [math]::Round($bg.WorkingSet / 1MB, 1); BgCommitMB = [math]::Round($bg.Commit / 1MB, 1)
    BgCpuSeconds = [math]::Round($cpuSeconds, 3); BgCpuPercentOfCore = [math]::Round(100 * $cpuSeconds / $BackgroundSeconds, 3)
    GpuFgMB = $(if ($fg.Gpu -ge 0) { [math]::Round($fg.Gpu / 1MB, 1) } else { "n/a" })
    GpuBgMB = $(if ($bg.Gpu -ge 0) { [math]::Round($bg.Gpu / 1MB, 1) } else { "n/a" })
    Processes = $bg.Processes; Threads = $bg.Threads
  }
}

function Get-Median([double[]]$values) {
  $s = @($values | Sort-Object); $n = $s.Count
  if ($n -eq 0) { return $null }
  if ($n % 2 -eq 1) { return $s[[int](($n - 1) / 2)] }
  return ($s[$n / 2 - 1] + $s[$n / 2]) / 2
}

function Get-InstallMB($exe) {
  $dir = Split-Path $exe
  # A lone exe in a shared folder (Downloads, Desktop): count only the exe.
  $files = @(Get-ChildItem -Path $dir -File -ErrorAction SilentlyContinue)
  if ($files.Count -gt 40 -and -not (Test-Path (Join-Path $dir "resources"))) { return [math]::Round((Get-Item $exe).Length / 1MB, 1) }
  $sum = (Get-ChildItem -Path $dir -Recurse -File -ErrorAction SilentlyContinue | Measure-Object -Property Length -Sum).Sum
  return [math]::Round($sum / 1MB, 1)
}

# ---------------------------------------------------------------------------- run

$cpuName = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name.Trim()
$gpuName = (Get-CimInstance Win32_VideoController | Select-Object -First 1).Name
$ramGB = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB)
$os = Get-CimInstance Win32_OperatingSystem
$system = "{0} (build {1}), {2}, {3}, {4} GB RAM" -f $os.Caption, $os.BuildNumber, $cpuName, $gpuName, $ramGB
Write-Host "`nSystem: $system"
Write-Host ("Plan: {0} counted runs per app after 1 warm-up, {1} s in front, {2} s minimised.`n" -f $Runs, $ForegroundSeconds, $BackgroundSeconds)

$raw = @()
$summary = @()
foreach ($app in $apps) {
  $version = (Get-Item $app.Exe).VersionInfo.ProductVersion
  if (-not $version) { $version = (Get-Item $app.Exe).VersionInfo.FileVersion }
  Write-Host ("{0} {1}" -f $app.Name, $version)
  $results = @()
  for ($i = 0; $i -le $Runs; $i++) {
    $label = $(if ($i -eq 0) { "warm-up" } else { "run $i of $Runs" })
    Write-Host ("  {0}..." -f $label) -NoNewline
    try {
      $r = Measure-Once $app
      Write-Host (" start {0} ms, front {1} MB, minimised {2} MB, CPU {3} s" -f $r.StartMs, $r.FgPrivateMB, $r.BgPrivateMB, $r.BgCpuSeconds)
      $row = $r | Select-Object @{ n = "App"; e = { $app.Name } }, @{ n = "Version"; e = { $version } }, @{ n = "Run"; e = { $label } }, *
      $raw += $row
      if ($i -gt 0) { $results += $r }
    } catch {
      Write-Host (" failed: {0}" -f $_.Exception.Message)
    }
  }
  if ($results.Count -eq 0) { continue }
  $summary += [pscustomobject]@{
    App = $app.Name; Version = $version
    StartMs = Get-Median ($results | ForEach-Object { $_.StartMs })
    FgPrivateMB = Get-Median ($results | ForEach-Object { $_.FgPrivateMB })
    FgWorkingSetMB = Get-Median ($results | ForEach-Object { $_.FgWorkingSetMB })
    BgPrivateMB = Get-Median ($results | ForEach-Object { $_.BgPrivateMB })
    BgWorkingSetMB = Get-Median ($results | ForEach-Object { $_.BgWorkingSetMB })
    BgCommitMB = Get-Median ($results | ForEach-Object { $_.BgCommitMB })
    BgCpuSeconds = Get-Median ($results | ForEach-Object { $_.BgCpuSeconds })
    BgCpuPercentOfCore = Get-Median ($results | ForEach-Object { $_.BgCpuPercentOfCore })
    GpuFgMB = ($results | Select-Object -Last 1).GpuFgMB; GpuBgMB = ($results | Select-Object -Last 1).GpuBgMB
    Processes = ($results | Select-Object -Last 1).Processes; Threads = ($results | Select-Object -Last 1).Threads
    InstallMB = Get-InstallMB $app.Exe
    Runs = $results.Count
  }
}

$raw | Export-Csv -NoTypeInformation -Path (Join-Path $OutDir "runs.csv")
$summary | Export-Csv -NoTypeInformation -Path (Join-Path $OutDir "summary.csv")

$md = New-Object System.Text.StringBuilder
[void]$md.AppendLine("# Deadlock mod managers measured on one Windows PC")
[void]$md.AppendLine("")
[void]$md.AppendLine("System: $system. Date: $(Get-Date -Format 'yyyy-MM-dd').")
[void]$md.AppendLine("Method: each app started cold from its own install, one at a time; medians of $Runs runs after 1 warm-up. Memory is the whole process tree (the app plus every process it starts). Front: $ForegroundSeconds s after the window appeared. Minimised: after $BackgroundSeconds s minimised. CPU: time used while minimised.")
[void]$md.AppendLine("")
[void]$md.AppendLine("| | " + (($summary | ForEach-Object { "$($_.App) $($_.Version)" }) -join " | ") + " |")
[void]$md.AppendLine("|---|" + (($summary | ForEach-Object { "---" }) -join "|") + "|")
$rowsOut = @(
  @("Start to visible window", "StartMs", " ms"),
  @("Memory in front (Task Manager)", "FgPrivateMB", " MB"),
  @("Memory in front (working set)", "FgWorkingSetMB", " MB"),
  @("Memory minimised (Task Manager)", "BgPrivateMB", " MB"),
  @("Memory minimised (working set)", "BgWorkingSetMB", " MB"),
  @("Committed memory minimised", "BgCommitMB", " MB"),
  @("CPU while minimised, 60 s", "BgCpuSeconds", " s"),
  @("CPU while minimised, % of one core", "BgCpuPercentOfCore", " %"),
  @("GPU memory in front / minimised", "Gpu", " MB"),
  @("Processes / threads minimised", "Procs", ""),
  @("Install size", "InstallMB", " MB")
)
foreach ($r in $rowsOut) {
  $cells = foreach ($s in $summary) {
    if ($r[1] -eq "Gpu") { "$($s.GpuFgMB) / $($s.GpuBgMB) MB" }
    elseif ($r[1] -eq "Procs") { "$($s.Processes) / $($s.Threads)" }
    else { "$($s.($r[1]))$($r[2])" }
  }
  [void]$md.AppendLine("| $($r[0]) | " + ($cells -join " | ") + " |")
}
$mdPath = Join-Path $OutDir "results.md"
$md.ToString() | Set-Content -Encoding UTF8 -Path $mdPath

Write-Host "`nDone. Results:"
Write-Host $md.ToString()
Write-Host "Saved to $OutDir (results.md, summary.csv, runs.csv)."
