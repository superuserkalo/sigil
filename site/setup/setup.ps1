# Installs a config built on sigilmods.app/deadlock-config into Deadlock, or takes it out again.
# Install.bat and Uninstall.bat beside this folder run it. build.json holds what the config is.
# PowerShell names ignore case: $Game and $game are one variable.
#
# The mods (CompLock's) are in the zip's mods folder; one that is not is downloaded from
# deadlockconfig.com, their own site. Each is checked by SHA-256 before anything is written. Windows PowerShell 5.1 and later.
param(
    [switch]$Uninstall,
    [string]$Game = "",                                   # the Deadlock folder, when Steam does not know it
    [string]$Source = "https://deadlockconfig.com",       # tests use a local server
    [string]$Stock = "https://raw.githubusercontent.com/SteamTracking/GameTracking-Deadlock/master/game/citadel/gameinfo.gi",
    [string]$Steam = "",
    [switch]$NoPause
)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$utf8 = New-Object Text.UTF8Encoding $false
$MODS_FILE = "sigil-config-mods.json"
$SAVED = ".before-config"
$BEGIN = "// sigil config begin"
$END = "// sigil config end"

function Read-Text($path) { [IO.File]::ReadAllText($path) }
function Write-Text($path, $text) {
    $tmp = "$path.new"
    [IO.File]::WriteAllText($tmp, $text, $utf8)
    if (Test-Path -LiteralPath $path) { (Get-Item -LiteralPath $path).IsReadOnly = $false }
    Move-Item -LiteralPath $tmp -Destination $path -Force
}
function Get-Sha($path) {
    $sha = [Security.Cryptography.SHA256]::Create()
    $in = [IO.File]::OpenRead($path)
    try { return [BitConverter]::ToString($sha.ComputeHash($in)).Replace("-", "").ToLowerInvariant() } finally { $in.Dispose(); $sha.Dispose() }
}
function Step($name, $what) { Write-Host ("  {0,-34} {1}" -f $name, $what) }

function Find-Steam {
    if ($Steam) { return $Steam }
    foreach ($key in @(@("HKCU:\Software\Valve\Steam", "SteamPath"), @("HKLM:\SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"), @("HKLM:\SOFTWARE\Valve\Steam", "InstallPath"))) {
        $item = Get-ItemProperty -Path $key[0] -Name $key[1] -ErrorAction SilentlyContinue
        if ($item) {
            $path = ([string]$item.($key[1])).Replace("/", "\")
            if (Test-Path -LiteralPath $path) { return $path }
        }
    }
    return ""
}
function Test-Game($path) { $path -and (Test-Path -LiteralPath (Join-Path $path "game\citadel")) }
function Find-Game($steamDir) {
    if ($Game) {
        if (Test-Game $Game) { return $Game }
        throw "No Deadlock in $Game"
    }
    $libraries = @()
    if ($steamDir) {
        $libraries += $steamDir
        $vdf = Join-Path $steamDir "steamapps\libraryfolders.vdf"
        if (Test-Path -LiteralPath $vdf) {
            foreach ($m in [regex]::Matches((Read-Text $vdf), '"path"\s+"([^"]+)"')) { $libraries += $m.Groups[1].Value.Replace("\\", "\") }
        }
    }
    foreach ($library in $libraries) {
        $path = Join-Path $library "steamapps\common\Deadlock"
        if (Test-Game $path) { return $path }
    }
    $typed = (Read-Host "Deadlock was not found. Paste the path of its folder").Trim().Trim('"')
    if (Test-Game $typed) { return $typed }
    throw "No Deadlock in $typed"
}

# ---------------------------------------------------------------- the mods

function Get-Url($url, $path) {
    $client = New-Object Net.WebClient
    $client.Headers.Add("User-Agent", "sigilmods-config-setup")
    try { $client.DownloadFile($url, $path) } finally { $client.Dispose() }
}
# One mod's files, downloaded, joined, inflated and checked. Returns @(@{ suffix; path; sha }).
function Get-Mod($list, $key, $dir) {
    $prop = $list.files.PSObject.Properties[$key]
    if (-not $prop) { throw "CompLock no longer has $key. Build the config again on sigilmods.app/deadlock-config" }
    $out = @()
    foreach ($part in @($prop.Value.parts)) {
        if ($part.name -notmatch '^pak\d\d(_(dir|\d{3})\.vpk)$') { throw "CompLock's list names a file this setup does not know: $($part.name)" }
        $suffix = $Matches[1]
        $packed = Join-Path $dir ([Guid]::NewGuid().ToString("N"))
        $joined = [IO.File]::Create($packed)
        try {
            foreach ($url in @($part.url)) {
                if ($url -notmatch '^/dl/pack/[A-Za-z0-9._-]+$') { throw "CompLock's list has an address this setup does not know: $url" }
                $piece = "$packed.piece"
                Get-Url ($Source + $url) $piece
                $in = [IO.File]::OpenRead($piece)
                try { $in.CopyTo($joined) } finally { $in.Dispose() }
                Remove-Item -LiteralPath $piece
            }
        } finally { $joined.Dispose() }
        $vpk = "$packed.vpk"
        $in = [IO.File]::OpenRead($packed)
        $file = [IO.File]::Create($vpk)
        try {
            $inflate = New-Object IO.Compression.DeflateStream($in, [IO.Compression.CompressionMode]::Decompress)
            $inflate.CopyTo($file)
        } finally { $file.Dispose(); $in.Dispose() }
        Remove-Item -LiteralPath $packed
        if ((Get-Item -LiteralPath $vpk).Length -ne [long]$part.size -or (Get-Sha $vpk) -ne $part.sha256) { throw "$($prop.Value.title) did not download correctly. Run this again." }
        $out += @{ suffix = $suffix; path = $vpk; sha = $part.sha256 }
    }
    return ,$out
}

# One mod's files out of the zip, checked. Returns the same as Get-Mod.
function Copy-Mod($mod, $dir) {
    $out = @()
    foreach ($f in @($mod.files)) {
        if ($f.file -notmatch '^mods/[^/\\]+\.vpk$' -or $f.suffix -notmatch '^_(dir|\d{3})\.vpk$') { throw "This zip names a file this setup does not know: $($f.file)" }
        $path = Join-Path (Split-Path -Parent $here) $f.file.Replace("/", "\")
        if (-not (Test-Path -LiteralPath $path) -or (Get-Item -LiteralPath $path).Length -ne [long]$f.size -or (Get-Sha $path) -ne $f.sha256) { throw "$($f.file) is missing or damaged. Extract the whole zip again." }
        $copy = Join-Path $dir ([Guid]::NewGuid().ToString("N"))
        Copy-Item -LiteralPath $path -Destination $copy
        $out += @{ suffix = $f.suffix; path = $copy; sha = $f.sha256 }
    }
    return ,$out
}

# Takes out the mods an earlier run put in. A file changed since stays.
function Remove-Mods($addons) {
    $record = Join-Path $addons $MODS_FILE
    if (-not (Test-Path -LiteralPath $record)) { return 0 }
    $gone = 0
    foreach ($mod in @((Read-Text $record | ConvertFrom-Json).mods)) {
        if ($mod.file -notmatch '^pak\d\d_(dir|\d{3})\.vpk$') { continue }
        foreach ($name in @($mod.file, "$($mod.file).disabled")) {
            $path = Join-Path $addons $name
            if ((Test-Path -LiteralPath $path) -and (Get-Sha $path) -eq $mod.sha256) { Remove-Item -LiteralPath $path -Force; $gone++ }
        }
    }
    Remove-Item -LiteralPath $record -Force
    return $gone
}

# ---------------------------------------------------------------- the text files

# Folders other mod managers mounted in the player's gameinfo.gi go into the new one.
function Add-Mounts($text, $old) {
    $pattern = '(?im)^[ \t]*Game[ \t]+"?(citadel[/\\][^\s"]+)"?'
    $have = @([regex]::Matches($text, $pattern) | ForEach-Object { $_.Groups[1].Value.Replace("\", "/").ToLowerInvariant() })
    $extra = @([regex]::Matches($old, $pattern) | ForEach-Object { $_.Groups[1].Value } | Where-Object { $have -notcontains $_.Replace("\", "/").ToLowerInvariant() } | Select-Object -Unique)
    if (-not $extra.Count) { return $text }
    $at = [regex]::Match($text, '(?im)^([ \t]*)Game[ \t]+citadel/addons[ \t]*(\r?\n)')
    if (-not $at.Success) { return $text }
    $lines = ($extra | ForEach-Object { $at.Groups[1].Value + "Game`t`t" + $_ + $at.Groups[2].Value }) -join ""
    return $text.Insert($at.Index + $at.Length, $lines)
}
# The player keeps their own gameinfo.gi: only the settings they picked go into it, each marked, with
# the value it had, so they can be taken out again.
$OWN = "// sigil-own"
# Where the ConVars section's settings start and end, or nothing.
function Find-Convars($text) {
    $head = [regex]::Match($text, '(?im)^[ \t]*"?ConVars"?[ \t]*(?://.*)?\r?\n\s*\{[^\n]*\n')
    if (-not $head.Success) { return $null }
    $depth = 1
    $at = $head.Index + $head.Length
    foreach ($line in [regex]::Matches($text.Substring($at), '[^\n]*\n|[^\n]+$')) {
        $bare = [regex]::Replace($line.Value, '"[^"]*"|//.*', "")
        $depth += ($bare.Split("{").Count - 1) - ($bare.Split("}").Count - 1)
        if ($depth -le 0) { return @(($head.Index + $head.Length), $at) }
        $at += $line.Length
    }
    return $null
}
function Remove-Own($text) {
    $out = New-Object Text.StringBuilder
    foreach ($m in [regex]::Matches($text, '[^\n]*\n|[^\n]+$')) {
        $line = $m.Value
        if ($line.Contains($OWN)) {
            $was = [regex]::Match($line, [regex]::Escape($OWN) + ' was (.*?)(\r?\n?)$')
            if (-not $was.Success) { continue }
            $line = $was.Groups[1].Value + $was.Groups[2].Value
        }
        [void]$out.Append($line)
    }
    return $out.ToString()
}
function Add-Own($text, $settings, $mount) {
    $eol = "`n"
    if ($text.Contains("`r`n")) { $eol = "`r`n" }
    if ($mount -and -not [regex]::IsMatch($text, '(?im)^[ \t]*Game[ \t]+"?citadel[/\\]addons"?[ \t]*(?://.*)?\r?$')) {
        $line = [regex]::Match($text, '(?im)^([ \t]*)Game[ \t]+"?citadel"?[ \t]*(?://.*)?\r?$')
        if (-not $line.Success) { throw "gameinfo.gi has no line for the game's own files. Verify the game files in Steam, then run this again." }
        $text = $text.Insert($line.Index, $line.Groups[1].Value + "Game citadel/addons $OWN$eol")
    }
    foreach ($pair in @($settings)) {
        $key = [string]$pair[0]; $value = [string]$pair[1]
        if ($key -notmatch '^[A-Za-z0-9_.]+$' -or $value -notmatch '^[A-Za-z0-9_. -]*$') { continue }
        $at = Find-Convars $text
        if (-not $at) { throw "gameinfo.gi has no ConVars section. Verify the game files in Steam, then run this again." }
        $pattern = New-Object regex ('(?im)^([ \t]*)"?' + [regex]::Escape($key) + '"?[ \t]+"?[^"\s{]*"?[ \t]*(?://[^\r\n]*)?(?=\r?$)')
        $have = $pattern.Match($text, $at[0], $at[1] - $at[0])
        if ($have.Success) {
            $new = $have.Groups[1].Value + "`"$key`" `"$value`" $OWN was " + $have.Value.TrimEnd()
            $text = $text.Remove($have.Index, $have.Length).Insert($have.Index, $new)
        } else { $text = $text.Insert($at[0], "`t`t`"$key`" `"$value`" $OWN$eol") }
    }
    return $text
}
function Remove-Block($text) {
    $a = $text.IndexOf($BEGIN)
    if ($a -lt 0) { return $text }
    $b = $text.IndexOf($END, $a)
    if ($b -lt 0) { return $text }
    return $text.Remove($a, $b + $END.Length - $a).TrimEnd("`r", "`n", " ")
}
function Save-Before($path) {
    if (Test-Path -LiteralPath $path) { Copy-Item -LiteralPath $path -Destination ($path + $SAVED) -Force }
}
function Test-Ours($path) { (Test-Path -LiteralPath $path) -and (Read-Text $path).Contains("sigil-perf") }

function Find-Video($steamDir, $citadel) {
    $found = @()
    if ($steamDir) { $found = @(Get-ChildItem -Path (Join-Path $steamDir "userdata\*\1422450\local\cfg\video.txt") -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending) }
    if ($found.Count) { return $found[0].FullName }
    $path = Join-Path $citadel "cfg\video.txt"
    if (Test-Path -LiteralPath $path) { return $path }
    return ""
}
function Set-Video($text, $settings) {
    foreach ($pair in $settings) {
        $key = [string]$pair[0]; $value = [string]$pair[1]
        if ($key -notmatch '^[A-Za-z0-9_.]+$' -or $value -notmatch '^[A-Za-z0-9_.-]*$') { continue }
        $pattern = '("setting\.' + [regex]::Escape($key) + '"\s+")[^"]*"'
        if ([regex]::IsMatch($text, $pattern)) { $text = [regex]::Replace($text, $pattern, { param($m) $m.Groups[1].Value + $value + '"' }.GetNewClosure()) }
        else {
            $close = $text.LastIndexOf("}")
            if ($close -ge 0) { $text = $text.Insert($close, "`t`"setting.$key`"`t`t`"$value`"`r`n") }
        }
    }
    return $text
}

# ---------------------------------------------------------------- the two jobs

function Install-Config($citadel, $steamDir) {
    $build = Read-Text (Join-Path $here "build.json") | ConvertFrom-Json
    $new = Join-Path $here "files"
    $addons = Join-Path $citadel "addons"
    $gi = Join-Path $citadel "gameinfo.gi"
    $dir = Join-Path ([IO.Path]::GetTempPath()) ("sigil-config-" + [Guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $dir | Out-Null
    try {
        # Everything is downloaded and checked first: a failure here leaves the game as it was.
        if ($build.stock) {
            $now = Join-Path $dir "stock.gi"
            $same = $true
            try { Get-Url $Stock $now } catch { $now = "" }   # offline or gone: go on
            if ($now) { $same = (Get-Sha $now) -eq $build.stock }
            if (-not $same) { throw "Deadlock was updated after this config was made. Download it again:`n$($build.link)" }
        }
        $mods = @()
        foreach ($mod in @($build.mods)) {
            if ($mod.files) { $mods += @{ title = $mod.title; num = [int]$mod.num; files = (Copy-Mod $mod $dir) } }
        }
        $missing = @(@($build.mods) | Where-Object { $_ -and -not $_.files })
        if ($missing.Count) {
            $file = Join-Path $dir "list.json"
            Get-Url "$Source/docs/pack/pack-data.json" $file
            $list = Read-Text $file | ConvertFrom-Json
            foreach ($mod in $missing) {
                Write-Host ("  {0,-34} downloading" -f $mod.title)
                $mods += @{ title = $mod.title; num = [int]$list.files.PSObject.Properties[$mod.pak].Value.num; files = (Get-Mod $list $mod.pak $dir) }
            }
        }
        Write-Host ""

        New-Item -ItemType Directory -Path $addons -Force | Out-Null
        Remove-Mods $addons | Out-Null
        $used = @(Get-ChildItem -LiteralPath $addons | ForEach-Object { if ($_.Name -match '^pak(\d\d)_') { [int]$Matches[1] } })
        $record = @()
        foreach ($mod in @($mods | Sort-Object { $_.num })) {
            $slot = [Math]::Max(1, $mod.num)
            while ($used -contains $slot) { $slot++ }
            if ($slot -gt 99) { throw "No free mod slot is left in $addons" }
            $used += $slot
            foreach ($f in $mod.files) {
                $name = "pak{0:d2}{1}" -f $slot, $f.suffix
                $record += @{ file = $name; sha256 = $f.sha }
                # Written before the file, so a run that stops half way can still be taken out.
                Write-Text (Join-Path $addons $MODS_FILE) (@{ mods = $record } | ConvertTo-Json -Depth 4)
                Move-Item -LiteralPath $f.path -Destination (Join-Path $addons $name)
            }
            Step $mod.title ("addons\pak{0:d2}_dir.vpk" -f $slot)
        }

        if ($build.own) {
            $settings = @($build.set)
            if ($settings.Count -or @($build.mods).Count) {
                Write-Text $gi (Add-Own (Remove-Own (Read-Text $gi)) $settings ([bool]@($build.mods).Count))
                Step "gameinfo.gi" "yours, $($settings.Count) settings added"
            }
        } else {
            $text = Read-Text (Join-Path $new "gameinfo.gi")
            if (Test-Path -LiteralPath $gi) {
                $before = Remove-Own (Read-Text $gi)
                $text = Add-Mounts $text $before
                if (-not (Test-Ours $gi)) { Write-Text ($gi + $SAVED) $before }
            }
            Write-Text $gi $text
            Step "gameinfo.gi" "$($build.lines) settings"
        }

        $auto = Join-Path $new "autoexec.cfg"
        if (Test-Path -LiteralPath $auto) {
            $to = Join-Path $citadel "cfg\autoexec.cfg"
            New-Item -ItemType Directory -Path (Split-Path -Parent $to) -Force | Out-Null
            $ours = "$BEGIN`r`n" + (Read-Text $auto).Trim() + "`r`n$END`r`n"
            $old = ""
            if (Test-Path -LiteralPath $to) {
                $had = Read-Text $to
                if (-not $had.Contains($BEGIN)) { Save-Before $to }
                if (-not $build.wholeAutoexec) { $old = Remove-Block $had }
            }
            if ($old.Trim()) { $ours = $old.TrimEnd() + "`r`n`r`n" + $ours }
            Write-Text $to $ours
            Step "autoexec.cfg" "written"
        }

        if (@($build.video).Count) {
            $video = Find-Video $steamDir $citadel
            if ($video) {
                if (-not (Test-Path -LiteralPath ($video + $SAVED))) { Save-Before $video }
                Write-Text $video (Set-Video (Read-Text $video) $build.video)
                Step "video.txt" "$(@($build.video).Count) settings"
            } else { Step "video.txt" "not found: start Deadlock once, then run this again" }
        }
        if ($build.launch) {
            try { Set-Clipboard -Value $build.launch; $where = "copied. Paste in Steam > Deadlock > Properties" } catch { $where = $build.launch }
            Step "Launch options" $where
        }
    } finally { Remove-Item -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue }
    Write-Host "`nInstalled. Start Deadlock."
}

function Uninstall-Config($citadel, $steamDir) {
    $addons = Join-Path $citadel "addons"
    Step "Mods" "$(Remove-Mods $addons) removed"
    $gi = Join-Path $citadel "gameinfo.gi"
    if (Test-Ours $gi) {
        if (Test-Path -LiteralPath ($gi + $SAVED)) { Write-Text $gi (Read-Text ($gi + $SAVED)); Step "gameinfo.gi" "put back" }
        else { Step "gameinfo.gi" "Steam > Deadlock > Properties > Installed Files > Verify puts it back" }
    } elseif ((Test-Path -LiteralPath $gi) -and (Read-Text $gi).Contains($OWN)) {
        Write-Text $gi (Remove-Own (Read-Text $gi))
        Step "gameinfo.gi" "put back"
    } else { Step "gameinfo.gi" "has no config in it" }
    Remove-Item -LiteralPath ($gi + $SAVED) -Force -ErrorAction SilentlyContinue
    $auto = Join-Path $citadel "cfg\autoexec.cfg"
    if ((Test-Path -LiteralPath $auto) -and (Read-Text $auto).Contains($BEGIN)) {
        $rest = Remove-Block (Read-Text $auto)
        if ($rest.Trim()) { Write-Text $auto ($rest + "`r`n") }
        elseif (Test-Path -LiteralPath ($auto + $SAVED)) { Write-Text $auto (Read-Text ($auto + $SAVED)) }
        else { Remove-Item -LiteralPath $auto -Force }
        Remove-Item -LiteralPath ($auto + $SAVED) -Force -ErrorAction SilentlyContinue
        Step "autoexec.cfg" "put back"
    }
    $video = Find-Video $steamDir $citadel
    if ($video -and (Test-Path -LiteralPath ($video + $SAVED))) {
        Write-Text $video (Read-Text ($video + $SAVED))
        Remove-Item -LiteralPath ($video + $SAVED) -Force
        Step "video.txt" "put back"
    }
    Write-Host "`nRemoved."
}

$code = 0
try {
    Write-Host "`nDeadlock config, sigilmods.app`n"
    if (Get-Process -Name "deadlock", "project8" -ErrorAction SilentlyContinue) { throw "Deadlock is running. Close it, then run this again." }
    $steamDir = Find-Steam
    $root = Find-Game $steamDir
    Write-Host "  $root`n"
    $citadel = Join-Path $root "game\citadel"
    if ($Uninstall) { Uninstall-Config $citadel $steamDir } else { Install-Config $citadel $steamDir }
} catch {
    Write-Host "`n$($_.Exception.Message)" -ForegroundColor Red
    $code = 1
}
if (-not $NoPause) { Read-Host "`nPress Enter to close" | Out-Null }
exit $code
