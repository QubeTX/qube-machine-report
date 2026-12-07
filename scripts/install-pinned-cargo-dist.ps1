[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# cargo-dist 0.31.0 predates a native Windows ARM64 distribution. Run its
# checksum-pinned Windows x64 tooling under emulation; Rust still builds the
# native target selected by the release matrix.
if ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq 'Arm64') {
    $archive = Join-Path $env:RUNNER_TEMP 'cargo-dist-v0.31.0-x64.zip'
    $location = Join-Path $env:RUNNER_TEMP 'tr300-dist-tool'
    Invoke-WebRequest -UseBasicParsing -Uri 'https://github.com/axodotdev/cargo-dist/releases/download/v0.31.0/cargo-dist-x86_64-pc-windows-msvc.zip' -OutFile $archive
    if ((Get-FileHash -LiteralPath $archive).Hash -ne 'A14E17557B269B101405E0CC6B647581D56313C954A51C7FDDD423BBA21E17B2') {
        throw 'cargo-dist Windows x64 archive checksum mismatch'
    }
    New-Item -ItemType Directory -Path $location -ErrorAction Stop | Out-Null
    Expand-Archive -LiteralPath $archive -DestinationPath $location
    $executable = Join-Path $location 'dist.exe'
    if ((& $executable --version) -cne 'cargo-dist 0.31.0' -or $LASTEXITCODE -ne 0) {
        throw 'cargo-dist Windows x64 binary failed its version check'
    }
    $location | Out-File -LiteralPath $env:GITHUB_PATH -Append -Encoding utf8
    return
}

$installer = Join-Path $env:RUNNER_TEMP 'cargo-dist-installer-v0.31.0.ps1'
Invoke-WebRequest -UseBasicParsing `
    -Uri 'https://github.com/axodotdev/cargo-dist/releases/download/v0.31.0/cargo-dist-installer.ps1' `
    -OutFile $installer

$actual = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -cne 'ffec5b52cfbe29465d831150b01f8a254668fc271e5102fab7aea7da5d51ec69') {
    throw "cargo-dist installer checksum mismatch: $actual"
}

$powerShellHost = (Get-Process -Id $PID).Path
if (-not (Test-Path -LiteralPath $powerShellHost -PathType Leaf)) {
    throw 'current PowerShell host executable is unavailable'
}

# The official installer reads its automatic $Args variable. Run it in a fresh
# process so this helper's StrictMode does not turn an empty $Args into an
# unbound-variable failure.
& $powerShellHost -NoLogo -NoProfile -NonInteractive -File $installer
if ($LASTEXITCODE) {
    exit $LASTEXITCODE
}

$distPath = Join-Path ([Environment]::GetFolderPath('UserProfile')) '.cargo\bin\dist.exe'
$distPath = [IO.Path]::GetFullPath($distPath)
if (-not (Test-Path -LiteralPath $distPath -PathType Leaf)) {
    throw 'cargo-dist executable is missing or not a regular file'
}

$distItem = Get-Item -LiteralPath $distPath -Force
$isReparsePoint = ($distItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0
if ($distItem.PSIsContainer -or $isReparsePoint) {
    throw 'cargo-dist executable is not a regular non-reparse-point file'
}

$distVersion = (& $distPath --version | Out-String).Trim()
if ($LASTEXITCODE -ne 0 -or $distVersion -cne 'cargo-dist 0.31.0') {
    throw "unexpected cargo-dist version: $distVersion"
}
