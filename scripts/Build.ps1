# Windows distribution. Runs locally, with no repository/network operations.
[CmdletBinding()]
param(
    [string] $Destination,
    [switch] $Test,
    [switch] $EmbeddedOnly
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
if (-not $Destination) {
    $Destination = Join-Path $root 'out\Afor RogueLike'
}
$dist = [System.IO.Path]::GetFullPath($Destination)
$name = 'AFOR RogueLike'
$exe = Join-Path $dist "$name.exe"
$work = Join-Path $root 'out'
$originalPath = $env:PATH
$rustupHome = $env:RUSTUP_HOME
$cargoHome = $env:CARGO_HOME
$stack = $env:RUST_MIN_STACK
Push-Location -LiteralPath $root
try {
    # A workstation can keep an offline Rust installation outside the repo.
    $hint = Join-Path $root '.susuki-toolchain'
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path -LiteralPath $hint -PathType Leaf)) {
        $tools = [IO.File]::ReadAllText($hint).Trim()
        $bin = Join-Path $tools 'rustup\toolchains\stable-x86_64-pc-windows-msvc\bin'
        if (-not (Test-Path -LiteralPath (Join-Path $bin 'cargo.exe') -PathType Leaf)) {
            throw 'Cannot find cargo.exe under the directory in .susuki-toolchain.'
        }
        $env:RUSTUP_HOME = Join-Path $tools 'rustup'
        $env:CARGO_HOME = Join-Path $tools 'cargo'
        $env:PATH = "$bin;$env:CARGO_HOME\bin;$env:PATH"
    }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw 'Install Rust MSVC and run cargo fetch --locked before building.'
    }
    if ($Test) {
        $env:RUST_MIN_STACK = '16777216'
        cargo test --release --locked --offline --bin field rogue:: -- --include-ignored --test-threads=2
        if ($LASTEXITCODE -ne 0) { throw 'Campaign checks failed.' }
    }
    cargo build --release --locked --offline --bin field
    if ($LASTEXITCODE -ne 0) { throw 'Build failed.' }
    $target = (cargo metadata --offline --no-deps --format-version 1 | ConvertFrom-Json).target_directory
    if ($LASTEXITCODE -ne 0) { throw 'Could not locate build output.' }
    $game = Join-Path $target 'release\field.exe'
    [void][IO.Directory]::CreateDirectory($work)
    [void][IO.Directory]::CreateDirectory($dist)
    $cache = Join-Path $dist "$name.susuki"
    if ($EmbeddedOnly -and (Test-Path -LiteralPath $cache)) {
        throw 'Choose a clean output folder for a portable single-file build. Existing prepared files are preserved.'
    }
    if (-not $EmbeddedOnly) {
        # Create a fresh cache beside the game. A release must never silently
        # pick up an earlier atlas after changing art or pack order.
        $staging = Join-Path $work ('bake-' + [guid]::NewGuid().ToString('N'))
        $bake = Start-Process -FilePath $game -WorkingDirectory $root -WindowStyle Hidden -ArgumentList ('--bake "'+$staging+'"') -Wait -PassThru -RedirectStandardOutput (Join-Path $work 'release-bake.log') -RedirectStandardError (Join-Path $work 'release-bake.err')
        if ($bake.ExitCode -ne 0) { throw 'Susuki bake failed. See out/release-bake.err.' }
        $parts = @('slices.bin','sprites.bin','files.pack','index.bin')
        foreach ($part in $parts) {
            if ((Get-Item -LiteralPath (Join-Path $staging $part)).Length -le 0) { throw "Invalid asset file $part" }
        }
        [void][IO.Directory]::CreateDirectory($cache)
        foreach ($part in $parts) {
            $inputFile = Get-Item -LiteralPath (Join-Path $staging $part)
            $outputFile = [IO.Path]::GetFullPath((Join-Path $cache $part))
            if ($inputFile.Directory.FullName -ne $staging -or [IO.Path]::GetDirectoryName($outputFile) -ne $cache) { throw 'Unexpected cache path.' }
            [IO.File]::Copy($inputFile.FullName,$outputFile,$true)
            Remove-Item -LiteralPath $inputFile.FullName
        }
        [IO.Directory]::Delete($staging,$false)
    }
    Copy-Item -LiteralPath $game -Destination $exe
    Copy-Item -LiteralPath (Join-Path $root 'docs\PLAY.txt') -Destination $dist
    $smoke = Start-Process -FilePath $exe -WorkingDirectory $dist -WindowStyle Hidden -ArgumentList '--hidden --frames 60' -Wait -PassThru -RedirectStandardOutput (Join-Path $work 'release-smoke.log') -RedirectStandardError (Join-Path $work 'release-smoke.err')
    if ($smoke.ExitCode -ne 0) { throw 'Window startup failed. See out/release-smoke.err.' }

    # Recreate the local shortcuts in place so each uses the matching
    # executable and prepared volumes. The existing Room 02 entry stays valid.
    $shell = New-Object -ComObject WScript.Shell
    $launchers = @(
        @{ Name='Play The Weeping Grove'; Scene='echo-first-whistle'; Log='release-grove'
           Description='Enter The Weeping Grove. Select any of the ten rooms and press Enter to play.' }
        @{ Name='Explore Original Themes'; Scene='echo-archive'; Log='release-archive'
           Description='Explore the ten original environments. Press 1 to 9 or 0 to change rooms.' }
        @{ Name='Play The Old Road'; Scene='echo-first-whistle'; Log='release-road'
           Description='Start at Room 01 of The Weeping Grove. Choose a room with 1 to 9 or 0, then press Enter.' }
        @{ Name='Play The Final Ascent'; Scene='echo-violet-shadow'; Log='release-ascent'
           Description='Start at the Lantern Pools in Room 06. Press 0 to preview Knell or Esc to choose a hero.' }
        @{ Name='Play Crimson Stitch'; Scene='echo-crimson-stitch'; Log='release-room'
           Description='Enter Room 02 with Varek. Press F for the full map.' }
    )
    foreach ($entry in $launchers) {
        $roomPath = Join-Path $dist ($entry.Name + '.lnk')
        $room = $shell.CreateShortcut($roomPath)
        $room.TargetPath = $exe
        $room.WorkingDirectory = $dist
        $room.Arguments = '--scene ' + $entry.Scene
        $room.IconLocation = "$exe,0"
        $room.Description = $entry.Description
        $room.Save()
        $room = $shell.CreateShortcut($roomPath)
        $stdout = Join-Path $work ($entry.Log + '.log')
        $stderr = Join-Path $work ($entry.Log + '.err')
        $launch = Start-Process -FilePath $room.TargetPath -WorkingDirectory $room.WorkingDirectory -WindowStyle Hidden -ArgumentList ($room.Arguments + ' --hidden --mute --frames 90') -Wait -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr
        if ($launch.ExitCode -ne 0) { throw "Startup failed for $roomPath. See $stderr." }
        Write-Output $roomPath
    }
    Write-Output "Ready: $exe"
} finally {
    Pop-Location
    $env:PATH = $originalPath
    $env:RUSTUP_HOME = $rustupHome
    $env:CARGO_HOME = $cargoHome
    $env:RUST_MIN_STACK = $stack
}
