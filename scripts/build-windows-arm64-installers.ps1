# Build all four Windows ARM64 downloads from the verified archive's binary pair.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$BinaryDirectory,
    [Parameter(Mandatory)][string]$OutputDirectory,
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$binary = (Resolve-Path -LiteralPath $BinaryDirectory).Path
$output = [IO.Path]::GetFullPath($OutputDirectory)
$target = 'aarch64-pc-windows-msvc'
$scratch = [IO.Directory]::CreateTempSubdirectory('tr300-arm64-build-').FullName
$savedRustFlags = $env:RUSTFLAGS
$savedEncodedFlags = $env:CARGO_ENCODED_RUSTFLAGS

function Assert-Arm64Pe([string]$Path) {
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($Path))
    try {
        if ($reader.ReadUInt16() -ne 0x5A4D) { throw "Invalid MZ signature in $Path" }
        $reader.BaseStream.Position = 0x3c
        $reader.BaseStream.Position = $reader.ReadUInt32()
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0xaa64) { throw "Expected ARM64 PE in $Path" }
    } finally { $reader.Dispose() }
}

function Invoke-BuildTool([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed with exit code $LASTEXITCODE" }
}

Push-Location -LiteralPath $repo
try {
    foreach ($name in 'tr300.exe','report.exe') { Assert-Arm64Pe (Join-Path $binary $name) }
    $zip = Join-Path $scratch 'wix.zip'
    $uri = 'https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip'
    Invoke-WebRequest -Uri $uri -OutFile $zip
    if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne '6ac824e1642d6f7277d0ed7ea09411a508f6116ba6fae0aa5f2c7daa2ff43d31') { throw 'WiX 3.14.1 checksum mismatch' }
    $wix = Join-Path $scratch 'wix'
    Expand-Archive -LiteralPath $zip -DestinationPath $wix
    # Build the same private-stage/verified-handle implementation as the updater.
    # Match cargo-dist's static CRT so setup itself runs on a clean ARM64 PC.
    $staticFlag = '-Ctarget-feature=+crt-static'
    if ($null -eq $savedEncodedFlags) {
        if (([string]$savedRustFlags -split '\s+') -notcontains $staticFlag) {
            $env:RUSTFLAGS = ("$savedRustFlags $staticFlag").Trim()
        }
    } elseif (($savedEncodedFlags -split [char]31) -notcontains $staticFlag) {
        $env:CARGO_ENCODED_RUSTFLAGS = (($savedEncodedFlags, $staticFlag | Where-Object { $_ }) -join [char]31)
    }
    $buildMessages = & cargo build --locked --release --lib --features windows-setup --target $target --message-format=json-render-diagnostics
    if ($LASTEXITCODE -ne 0) { throw 'ARM64 setup library build failed' }
    $nativeLibs = @($buildMessages | ForEach-Object { $_ | ConvertFrom-Json } |
        Where-Object reason -eq 'build-script-executed' | ForEach-Object linked_paths |
        Where-Object { $_ } | Sort-Object -Unique)
    $metadata = & cargo metadata --locked --no-deps --format-version=1
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
    $targetRoot = ($metadata | ConvertFrom-Json).target_directory
    $libdir = Join-Path $targetRoot "$target/release"
    $ready = Join-Path $scratch 'output'
    $null = New-Item -ItemType Directory -Path $ready
    $linkerArgs = @()
    if ($env:CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_LINKER) {
        $linkerArgs = @('-C',"linker=$env:CARGO_TARGET_AARCH64_PC_WINDOWS_MSVC_LINKER")
    }
    $helper = Join-Path $scratch 'corporate-root.dll'
    Invoke-BuildTool 'rustc' (@('--edition=2021','--crate-type=cdylib','--target',$target,'-C','opt-level=s','-C','strip=symbols','-Ctarget-feature=+crt-static') + $linkerArgs + @('wix-arm64/corporate_root.rs','-o',$helper))
    Assert-Arm64Pe $helper
    foreach ($corporate in $false,$true) {
        $base = if ($corporate) { "tr300-$target-corporate" } else { "tr300-$target" }
        $template = if ($corporate) { 'wix-corporate/corporate.wxs' } else { 'wix/main.wxs' }
        foreach ($setup in $false,$true) {
            $obj = Join-Path $scratch "$base-$setup.wixobj"
            $defines = @('-nologo','-arch','arm64',"-dVersion=$Version","-dCargoTargetBinDir=$binary")
            if ($corporate) { $defines += "-dCorporateRootHelper=$helper" }
            if ($setup) { $defines += '-dSetupExe=1' }
            Invoke-BuildTool (Join-Path $wix 'candle.exe') ($defines + @('-out',$obj,$template))
            $msi = if ($setup) { Join-Path $scratch "$base-embedded.msi" } else { Join-Path $ready "$base.msi" }
            Invoke-BuildTool (Join-Path $wix 'light.exe') @('-nologo','-ext','WixUIExtension','-sice:ICE38','-sice:ICE64','-sice:ICE91','-spdb','-out',$msi,$obj)
            if ($setup) {
                $env:TR300_SETUP_MSI = $msi
                $env:TR300_SETUP_SIZE = (Get-Item -LiteralPath $msi).Length.ToString([Globalization.CultureInfo]::InvariantCulture)
                $env:TR300_SETUP_SHA256 = (Get-FileHash -LiteralPath $msi -Algorithm SHA256).Hash.ToLowerInvariant()
                $exe = Join-Path $ready "$base-setup.exe"
                $rustArgs = @('--edition=2021','--target',$target,'-C','opt-level=s','-C','strip=symbols','-Ctarget-feature=+crt-static','-L',"dependency=$libdir/deps",'-L',"dependency=$targetRoot/release/deps",'--extern',"tr300=$libdir/libtr300.rlib")
                foreach ($path in $nativeLibs) { $rustArgs += @('-L',$path) }
                Invoke-BuildTool 'rustc' ($rustArgs + $linkerArgs + @('wix-arm64/setup.rs','-o',$exe))
                Assert-Arm64Pe $exe
                # MSVC may emit a companion PDB. Only publish the two named outputs.
            }
        }
    }
    $null = [IO.Directory]::CreateDirectory($output)
    foreach ($file in Get-ChildItem -LiteralPath $ready -File | Where-Object Extension -in '.msi','.exe') {
        Copy-Item -LiteralPath $file.FullName -Destination (Join-Path $output $file.Name)
    }
} finally {
    Pop-Location
    [Environment]::SetEnvironmentVariable('RUSTFLAGS', $savedRustFlags)
    [Environment]::SetEnvironmentVariable('CARGO_ENCODED_RUSTFLAGS', $savedEncodedFlags)
    Remove-Item Env:TR300_SETUP_MSI,Env:TR300_SETUP_SIZE,Env:TR300_SETUP_SHA256 -ErrorAction SilentlyContinue
    if ((Split-Path $scratch -Parent) -eq [IO.Path]::GetTempPath().TrimEnd('\','/') -and (Split-Path $scratch -Leaf) -like 'tr300-arm64-build-*') {
        Remove-Item -LiteralPath $scratch -Force -Recurse
    }
}
