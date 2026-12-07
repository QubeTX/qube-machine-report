# Runs on a disposable native Windows ARM64 hosted runner. The fixture carries
# an older binary version so upgrade success cannot be inferred from ARP alone.
[CmdletBinding(DefaultParameterSetName='candidate')]
param(
    [Parameter(Mandatory, ParameterSetName='source')][switch]$BuildFromSource,
    [Parameter(Mandatory, ParameterSetName='candidate')][string]$AssetDirectory,
    [Parameter(ParameterSetName='candidate')][ValidateSet('private','public')][string]$Mode,
    [Parameter(ParameterSetName='candidate')][string]$PreviousDirectory,
    [Parameter(ParameterSetName='candidate')][string]$PreviousVersion
)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ARCH -ne 'ARM64' -or
    [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'Arm64') {
    throw 'This installation test requires a disposable Windows ARM64 hosted runner'
}
# Only the updater queries GitHub's release API. Keep the read-only token
# out of the environment inherited by Cargo, installers and fixture scripts.
$updateToken = $env:TR300_VALIDATION_API_TOKEN
Remove-Item Env:TR300_VALIDATION_API_TOKEN -ErrorAction SilentlyContinue
$repo = Split-Path $PSScriptRoot -Parent
$target = 'aarch64-pc-windows-msvc'
$base = "tr300-$target"
$scratch = [IO.Directory]::CreateTempSubdirectory('tr300-native-acceptance-').FullName
$system = [Environment]::SystemDirectory
$msiexec = Join-Path $system 'msiexec.exe'
$metadata = cargo metadata --locked --no-deps --format-version=1 | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Cannot read locked package metadata' }
$version = $metadata.packages[0].version

function Invoke-Setup([string]$Program, [string[]]$Arguments) {
    $log = Join-Path $scratch ("installer-{0}.log" -f [guid]::NewGuid())
    if ($Program -eq $msiexec) { $Arguments += @('/l*v', ('"{0}"' -f $log)) }
    Write-Host "Running $Program $Arguments"
    $start = Get-Date
    $p = Start-Process -FilePath $Program -WorkingDirectory $system -WindowStyle Hidden -Wait -PassThru -ArgumentList $Arguments
    if ($p.ExitCode -notin 0,3010) {
        if (Test-Path -LiteralPath $log) {
            Select-String -LiteralPath $log -Pattern 'Return value 3|Error [0-9]{4}|TR-300' -Context 6,2 |
                Select-Object -Last 40 | ForEach-Object { Write-Host ($_.ToString()) }
            Get-Content -LiteralPath $log -Tail 20 | Write-Host
        }
        Get-WinEvent -FilterHashtable @{ LogName='Application'; ProviderName='MsiInstaller'; StartTime=$start } -ErrorAction SilentlyContinue |
            Select-Object -First 8 -ExpandProperty Message | Write-Host
        throw "$Program exited with $($p.ExitCode): $Arguments"
    }
}

function Assert-Machine([string]$Path, [int]$ExpectedMachine) {
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($Path))
    try {
        if ($reader.ReadUInt16() -ne 0x5a4d) { throw "Missing DOS header: $Path" }
        $reader.BaseStream.Position = 0x3c
        $reader.BaseStream.Position = $reader.ReadUInt32()
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne $ExpectedMachine) { throw "Unexpected PE machine: $Path" }
    } finally { $reader.Dispose() }
}

function Assert-Commands([string]$Bin, [string]$Version, [int]$Machine = 0xaa64) {
    foreach ($name in 'tr300.exe','report.exe') {
        $file = Join-Path $Bin $name
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
            $owners = @(Get-Owners | Select-Object DisplayName,DisplayVersion,InstallLocation,PSChildName,Comments)
            Write-Host "Registered TR-300 owners: $(ConvertTo-Json -InputObject $owners -Compress)"
            throw "Missing installed command at $file"
        }
        Assert-Machine $file $Machine
        if ((& $file --version) -cne "tr300 $Version" -or $LASTEXITCODE -ne 0) { throw "Wrong binary version: $file" }
    }
}

function Get-Owners {
    @(Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue
      Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue) |
        Where-Object { $_.DisplayName -in 'tr300','tr300 (Corporate Edition)' }
}

function Assert-Owner([string]$Edition, [string]$Format, [string]$Version) {
    $owners = @(Get-Owners)
    $display = if ($Edition -eq 'Global') { 'tr300' } else { 'tr300 (Corporate Edition)' }
    $origin = (Get-ItemProperty 'HKCU:\Software\TR300')."InstallSource$Edition"
    $expected = "$Format-$($Edition.ToLowerInvariant())"
    if ($owners.Count -ne 1 -or $owners[0].DisplayName -ne $display -or $owners[0].DisplayVersion -ne $Version -or
        $owners[0].WindowsInstaller -ne 1 -or $origin -ne $expected) { throw "Wrong ownership for $expected $Version" }
    $scope = if ($Edition -eq 'Global') { 'Machine' } else { 'User' }
    $bin = Join-Path $owners[0].InstallLocation 'bin'
    $entries = [Environment]::GetEnvironmentVariable('Path', $scope) -split ';' | ForEach-Object { $_.Trim().TrimEnd('\') }
    if ($entries -notcontains $bin.TrimEnd('\')) { throw "Missing scoped $scope PATH for $expected" }
    return $owners[0]
}

function Install-Package([string]$Path, [string]$Destination) {
    if ($Path.EndsWith('.msi')) {
        $flags = @('/i', ('"{0}"' -f $Path), '/qn', '/norestart')
        if ($Destination) { $flags += ('APPLICATIONFOLDER="{0}"' -f $Destination) }
        Invoke-Setup $msiexec $flags
    } else {
        Assert-Machine $Path 0xaa64
        $flags = @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART')
        if ($Destination) { $flags += ('/DIR="{0}"' -f $Destination) }
        Invoke-Setup $Path $flags
    }
}

function Get-Packages([string]$Directory, [string]$Edition, [string]$Format, [string]$Prefix = $base) {
    $suffix = if ($Edition -eq 'Corporate') { '-corporate' } else { '' }
    $extension = if ($Format -eq 'msi') { '.msi' } else { '-setup.exe' }
    Join-Path $Directory "$Prefix$suffix$extension"
}

function Assert-Update([string]$File, [string]$Channel, [bool]$Available) {
    $stdout = Join-Path $scratch 'updater.stdout'
    $stderr = Join-Path $scratch 'updater.stderr'
    $options = @{}
    # A positive upgrade can invoke a historical installer that inherits the
    # caller's environment. Only already-current checks receive the API token.
    if (!$Available -and $updateToken) { $options.Environment = @{ GH_TOKEN = $updateToken } }
    $process = Start-Process -FilePath $File -ArgumentList 'update','--json' -Wait -PassThru -WindowStyle Hidden `
        -RedirectStandardOutput $stdout -RedirectStandardError $stderr @options
    $lines = @(Get-Content -LiteralPath $stdout)
    if ($process.ExitCode -ne 0 -or $lines.Count -ne 1) {
        $details = Get-Content -LiteralPath $stderr -Raw
        throw "Updater failed for $Channel with exit $($process.ExitCode). Stdout $lines. Stderr $details"
    }
    $result = $lines[0] | ConvertFrom-Json
    $expectedLatest = if ($Mode -eq 'public') { $version } else { $PreviousVersion }
    if ($result.install_channel -ne $Channel -or $result.success -ne $true -or $result.latest_version -ne $expectedLatest -or
        $result.requires_user_action -ne $false -or $result.update_available -ne $Available) {
        throw "Unexpected updater result for $Channel ($Available, latest $expectedLatest): $($lines[0])"
    }
}

function Build-Packages([string]$Bin, [string]$Destination, [string]$PackageVersion) {
    & "$PSScriptRoot/build-windows-arm64-installers.ps1" -BinaryDirectory $Bin -OutputDirectory $Destination -Version $PackageVersion
}

if (@(Get-Owners).Count) { throw 'Test requires a clean Windows installer inventory' }
if ($BuildFromSource) {
    $AssetDirectory = Join-Path $scratch 'candidate'
    $bin = Join-Path $metadata.target_directory 'release'
    Assert-Commands $bin $version
    Build-Packages $bin $AssetDirectory $version
    & "$PSScriptRoot/verify-windows-installers.ps1" -Architecture arm64 -BinaryDirectory $bin -InstallerDirectory $AssetDirectory -Version $version
} else {
    $AssetDirectory = (Resolve-Path -LiteralPath $AssetDirectory).Path
    if ($PreviousDirectory) { $PreviousDirectory = (Resolve-Path -LiteralPath $PreviousDirectory).Path }
    $zip = Join-Path $AssetDirectory "$base.zip"
    $expanded = Join-Path $scratch 'portable'
    Expand-Archive -LiteralPath $zip -DestinationPath $expanded
    $commands = @(Get-ChildItem $expanded -Filter tr300.exe -Recurse -File)
    if ($commands.Count -ne 1) { throw 'Missing or ambiguous portable command' }
    Assert-Commands $commands[0].DirectoryName $version
}

if ($PreviousDirectory -and (Test-Path (Join-Path $PreviousDirectory "$base.msi"))) {
    $older = (Resolve-Path -LiteralPath $PreviousDirectory).Path
    $olderVersion = $PreviousVersion
} else {
    # 5.3.0 predates ARM64. Build a labeled lower-version native fixture from
    # this exact source; never present it as a historical published ARM build.
    $olderVersion = '0.0.1'
    $older = Join-Path $scratch 'lower-version-installers'
    $fixture = Join-Path $scratch 'source'
    $null = New-Item -ItemType Directory $fixture
    foreach ($file in 'Cargo.toml','Cargo.lock','rust-toolchain.toml','build.rs','src','README.md','LICENSE') {
        Copy-Item -LiteralPath (Join-Path $repo $file) -Destination $fixture -Recurse
    }
    $toml = Join-Path $fixture 'Cargo.toml'
    $lock = Join-Path $fixture 'Cargo.lock'
    $search = 'version = "{0}"' -f $version
    $replace = 'version = "{0}"' -f $olderVersion
    $manifest = [IO.File]::ReadAllText($toml)
    $versionPattern = "(?m)^" + [regex]::Escape($search) + "(?=\r?$)"
    if (([regex]::Matches($manifest,$versionPattern)).Count -ne 1) { throw 'Cannot bind fixture manifest version' }
    [IO.File]::WriteAllText($toml, [regex]::Replace($manifest,$versionPattern,$replace))
    $lockfile = [IO.File]::ReadAllText($lock)
    $lockPattern = '(?m)(^name = "tr300"\r?\n)' + [regex]::Escape($search)
    if (([regex]::Matches($lockfile,$lockPattern)).Count -ne 1) { throw 'Cannot bind fixture lockfile version' }
    [IO.File]::WriteAllText($lock,[regex]::Replace($lockfile,$lockPattern,('$1'+$replace)))
    $env:RUSTFLAGS = '-D warnings -Ctarget-feature=+crt-static'
    $buildDir = $metadata.target_directory
    cargo build --locked --release --bins --target $target --target-dir $buildDir --manifest-path $toml
    if ($LASTEXITCODE -ne 0) { throw 'Native lower-version fixture build failed' }
    Build-Packages (Join-Path $buildDir "$target/release") $older $olderVersion
}

foreach ($edition in 'Global','Corporate') {
    $root = if ($edition -eq 'Global') { Join-Path $env:ProgramFiles 'tr300' } else { Join-Path $env:LOCALAPPDATA 'Programs/tr300' }
    foreach ($format in 'msi','exe') {
        Write-Host "Testing $edition $format $olderVersion -> $version ($Mode)"
        $candidate = Get-Packages $AssetDirectory $edition $format
        $custom = if ($edition -eq 'Corporate' -and $format -eq 'exe') { Join-Path $env:LOCALAPPDATA 'Programs/TR300 Custom ARM64' }
        $location = if ($custom) { $custom } else { $root }
        $bin = Join-Path $location 'bin'
        $exe = Join-Path $bin 'tr300.exe'
        Install-Package (Get-Packages $older $edition $format) $custom
        Assert-Commands $bin $olderVersion
        $null = Assert-Owner $edition $format $olderVersion
        $channel = "$format-$($edition.ToLowerInvariant())"
        if ($Mode -eq 'public') { Assert-Update $exe $channel $true } else { Install-Package $candidate }
        Assert-Commands $bin $version
        $owner = Assert-Owner $edition $format $version
        if ($BuildFromSource -and $edition -eq 'Corporate') {
            & "$PSScriptRoot/test-windows-registered-channel.ps1" -CommandPath $exe -Channel $channel
        }
        if ($Mode) { Assert-Update $exe $channel $false }
        $data = & $exe gpu --json | ConvertFrom-Json
        if ($LASTEXITCODE -ne 0 -or $null -eq $data.gpus) { throw 'Native GPU JSON failed' }
        $report = Join-Path $bin 'report.exe'
        Remove-Item -LiteralPath $report
        if ($format -eq 'msi') {
            Invoke-Setup $msiexec @('/fa',('"{0}"' -f $candidate),'/qn','/norestart')
        } else {
            Invoke-Setup $candidate @('/repair','/quiet','/norestart')
        }
        Assert-Commands $bin $version
        if ($format -eq 'exe') {
            # The unique EXE bootstrapper staging directory has already been
            # removed. Repair by ProductCode must locate the installed MSI cache.
            $cached = Join-Path $location 'InstallerSource/installer.msi'
            if (-not (Test-Path -LiteralPath $cached -PathType Leaf)) { throw 'Registered offline MSI source is missing' }
            Remove-Item -LiteralPath $report
            Invoke-Setup $msiexec @('/fa',$owner.PSChildName,'/qn','/norestart')
            Assert-Commands $bin $version
        }
        $other = if ($format -eq 'msi') { 'exe' } else { 'msi' }
        Install-Package (Get-Packages $AssetDirectory $edition $other)
        $owner = Assert-Owner $edition $other $version
        Assert-Commands $bin $version
        if ($owner.PSChildName -notmatch '^\{[0-9A-Fa-f-]{36}\}$') { throw 'Missing MSI ProductCode' }
        Invoke-Setup $msiexec @('/x', $owner.PSChildName, '/qn','/norestart')
        if (@(Get-Owners).Count -or (Test-Path $exe) -or (Test-Path $report) -or (Test-Path (Join-Path $location 'InstallerSource'))) { throw 'Native uninstall left registered commands' }
    }
    if ($PreviousDirectory -and (Test-Path (Get-Packages $PreviousDirectory $edition 'msi' 'tr300-x86_64-pc-windows-msvc'))) {
        $bin = Join-Path $root 'bin'
        $baseline = Get-Packages $PreviousDirectory $edition 'msi' 'tr300-x86_64-pc-windows-msvc'
        $p = Start-Process -FilePath $msiexec -WorkingDirectory $system -WindowStyle Hidden -Wait -PassThru -ArgumentList @('/i', ('"{0}"' -f $baseline), '/qn', '/norestart')
        if ($p.ExitCode -eq 1633) {
            if (@(Get-Owners).Count -or (Test-Path (Join-Path $bin 'tr300.exe'))) { throw 'Rejected x64 MSI modified ARM64 installation' }
            Write-Host "Windows Installer rejected the x64 $edition baseline with ERROR_INSTALL_PLATFORM_UNSUPPORTED (1633)"
            continue
        }
        if ($p.ExitCode -notin 0,3010) { throw "Unexpected x64 installer exit $($p.ExitCode)" }
        Assert-Commands $bin $PreviousVersion 0x8664
        if ($Mode -eq 'public') {
            $channel = "msi-$($edition.ToLowerInvariant())"
            Assert-Update (Join-Path $bin 'tr300.exe') $channel $true
            if ([version]$PreviousVersion -lt [version]'5.4.0') {
                # Old clients select the x64 asset. The upgraded 5.4 client
                # then chooses ARM64, even though both packages are 5.4.
                Assert-Commands $bin $version 0x8664
                Assert-Update (Join-Path $bin 'tr300.exe') $channel $true
            }
        } else {
            Install-Package (Get-Packages $AssetDirectory $edition 'msi')
        }
        $owner = Assert-Owner $edition 'msi' $version
        Assert-Commands $bin $version
        Invoke-Setup $msiexec @('/x',$owner.PSChildName,'/qn','/norestart')
        if ($Mode -eq 'public') {
            $sameVersion = Get-Packages $AssetDirectory $edition 'msi' 'tr300-x86_64-pc-windows-msvc'
            Install-Package $sameVersion
            Assert-Commands $bin $version 0x8664
            $command = if ($edition -eq 'Global') { 'tr300.exe' } else { 'report.exe' }
            $channel = "msi-$($edition.ToLowerInvariant())"
            Assert-Update (Join-Path $bin $command) $channel $true
            $owner = Assert-Owner $edition 'msi' $version
            Assert-Commands $bin $version
            Assert-Update (Join-Path $bin $command) $channel $false
            Invoke-Setup $msiexec @('/x',$owner.PSChildName,'/qn','/norestart')
        }
    }
}

# A selected custom Corporate location with an unrelated report.exe belongs
# to its existing owner. Exercise the exact installer preflight on a fresh path.
$foreignRoot = Join-Path $scratch 'foreign-command'
$foreignBin = Join-Path $foreignRoot 'bin'
$null = New-Item -ItemType Directory $foreignBin -Force
$foreignAlias = Join-Path $foreignBin 'report.exe'
[IO.File]::WriteAllText($foreignAlias, 'unrelated report executable fixture')
$original = (Get-FileHash -LiteralPath $foreignAlias).Hash
$package = Get-Packages $AssetDirectory 'Corporate' 'msi'
$p = Start-Process -FilePath $msiexec -WorkingDirectory $system -WindowStyle Hidden -Wait -PassThru -ArgumentList @('/i', ('"{0}"' -f $package), ('APPLICATIONFOLDER="{0}"' -f $foreignRoot), '/qn','/norestart')
if ($p.ExitCode -ne 1603 -or @(Get-Owners).Count -or (Test-Path (Join-Path $foreignBin 'tr300.exe')) -or (Get-FileHash -LiteralPath $foreignAlias).Hash -ne $original) {
    throw 'ARM64 installer failed to preserve an unrelated report.exe at the custom destination'
}

if ($PreviousDirectory) {
    $emulated = Join-Path $scratch 'portable-x64'
    Expand-Archive -LiteralPath (Join-Path $PreviousDirectory 'tr300-x86_64-pc-windows-msvc.zip') -DestinationPath $emulated
    $commands = @(Get-ChildItem $emulated -File -Recurse -Filter 'tr300.exe')
    if ($commands.Count -ne 1) { throw 'Missing published x64 portable command pair' }
    Assert-Commands $commands[0].DirectoryName $PreviousVersion 0x8664
}

function Invoke-FrozenManaged([string]$Directory, [switch]$LegacyHost) {
    $directory = (Resolve-Path -LiteralPath $Directory).Path
    $env:TR300_DIST_INSTALLER_PATH = Join-Path $directory 'tr300-dist-installer.ps1'
    $env:TR300_DOWNLOAD_URL = ([uri]($directory + [IO.Path]::DirectorySeparatorChar)).AbsoluteUri.TrimEnd('/')
    try {
        $installer = Join-Path $directory 'tr300-installer.ps1'
        if ($LegacyHost) {
            # Windows on ARM ships the emulated x86 Windows PowerShell 5 host.
            $hostPath = Join-Path $env:SystemRoot 'SysWOW64/WindowsPowerShell/v1.0/powershell.exe'
            $hostKind = & $hostPath -NoLogo -NoProfile -NonInteractive -Command '"$($PSVersionTable.PSVersion.Major):$([IntPtr]::Size)"'
            if ($LASTEXITCODE -ne 0 -or $hostKind -ne '5:4') { throw 'Missing emulated 32-bit Windows PowerShell 5 host' }
            & $hostPath -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $installer
        } else {
            & $installer
        }
        if (-not $? -or $LASTEXITCODE -ne 0) { throw 'Frozen managed installer failed' }
    } finally {
        Remove-Item Env:TR300_DIST_INSTALLER_PATH,Env:TR300_DOWNLOAD_URL -ErrorAction SilentlyContinue
    }
}

function Assert-ManagedReceipt([string]$Version, [string]$Bin) {
    $config = if ($env:XDG_CONFIG_HOME) { $env:XDG_CONFIG_HOME } else { $env:LOCALAPPDATA }
    $receipt = Get-Content -LiteralPath (Join-Path $config 'tr300/tr300-receipt.json') -Raw | ConvertFrom-Json
    if ($receipt.version -ne $Version -or $receipt.provider.source -ne 'cargo-dist' -or
        $receipt.source.app_name -ne 'tr300' -or $receipt.source.owner -ne 'QubeTX' -or
        $receipt.binaries -notcontains 'tr300.exe' -or $receipt.binaries -notcontains 'report.exe' -or
        (Join-Path ([IO.Path]::GetFullPath($receipt.install_prefix)) 'bin') -ne $Bin -or @(Get-Owners).Count) { throw 'Wrong managed receipt or competing native owner' }
}

if ($BuildFromSource) {
    # Exercise the actual pinned cargo-dist PowerShell script and both native
    # and emulated host selection before the tag exists. Only the ARM64 ZIP is
    # available: an x64 selection cannot succeed by falling back to emulation.
    if ((dist --version).Trim() -cne 'cargo-dist 0.31.0') { throw 'Wrong cargo-dist bootstrap version' }
    dist build --artifacts=global --output-format=json "--tag=v$version" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Could not build the global installer template' }
    $raw = Join-Path $AssetDirectory 'tr300-dist-installer.ps1'
    Copy-Item -LiteralPath (Join-Path $metadata.target_directory 'distrib/tr300-installer.ps1') -Destination $raw
    $zip = Join-Path $AssetDirectory "$base.zip"
    $sourceBin = Join-Path $metadata.target_directory 'release'
    Compress-Archive -LiteralPath (Join-Path $sourceBin 'tr300.exe'),(Join-Path $sourceBin 'report.exe') -DestinationPath $zip
    $template = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'managed-installers/tr300-installer.ps1'))
    $template = $template.Replace('@TR300_TAG@',"v$version").Replace('@TR300_VERSION@',$version)
    $template = $template.Replace('@TR300_DIST_INSTALLER_SHA256@',(Get-FileHash $raw).Hash.ToLowerInvariant())
    $template = $template.Replace('@TR300_WINDOWS_ARCHIVE_SHA256@',('0'*64)).Replace('@TR300_WINDOWS_ARM64_ARCHIVE_SHA256@',(Get-FileHash $zip).Hash.ToLowerInvariant())
    if ($template.Contains('@TR300_')) { throw 'Unrendered managed installer input' }
    [IO.File]::WriteAllText((Join-Path $AssetDirectory 'tr300-installer.ps1'),$template)
    $cargoPrefix = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $managedBin = Join-Path $cargoPrefix 'bin'
    foreach ($legacy in $false,$true) {
        Invoke-FrozenManaged $AssetDirectory -LegacyHost:$legacy
        Assert-Commands $managedBin $version
        Assert-ManagedReceipt $version $managedBin
    }
    Install-Package (Get-Packages $AssetDirectory 'Corporate' 'msi')
    $owner = Assert-Owner 'Corporate' 'msi' $version
    if (Test-Path (Join-Path $managedBin 'tr300.exe')) { throw 'Managed command still shadows native setup' }
    Invoke-Setup $msiexec @('/x',$owner.PSChildName,'/qn','/norestart')
}

if (-not $BuildFromSource) {
    $cargoPrefix = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    $managedBin = Join-Path $cargoPrefix 'bin'
    $managed = Join-Path $managedBin 'tr300.exe'
    Invoke-FrozenManaged $PreviousDirectory
    $baselineMachine = if ([version]$PreviousVersion -lt [version]'5.4.0') { 0x8664 } else { 0xaa64 }
    Assert-Commands $managedBin $PreviousVersion $baselineMachine
    Assert-ManagedReceipt $PreviousVersion $managedBin
    if ($baselineMachine -eq 0x8664) {
        foreach ($name in 'tr300.exe','report.exe') {
            if ((Get-FileHash (Join-Path $managedBin $name)).Hash -ne (Get-FileHash (Join-Path $commands[0].DirectoryName $name)).Hash) { throw 'Legacy managed binary differs from published x64 ZIP' }
        }
    }
    if ($Mode -eq 'public') {
        Assert-Update $managed 'powershell-installer' $true
    } else {
        Invoke-FrozenManaged $AssetDirectory -LegacyHost
    }
    Assert-Commands $managedBin $version
    Assert-ManagedReceipt $version $managedBin

    if ($Mode -eq 'public') {
        # The cargo-dist receipt identifies the installed version and command
        # pair independent of CPU. Recreate a same-version emulated managed
        # installation using the frozen public x64 pair and genuine receipt.
        $x64 = Join-Path $scratch 'candidate-x64'
        Expand-Archive -LiteralPath (Join-Path $AssetDirectory 'tr300-x86_64-pc-windows-msvc.zip') -DestinationPath $x64
        $images = @(Get-ChildItem $x64 -Recurse -File -Filter tr300.exe)
        if ($images.Count -ne 1) { throw 'Missing or ambiguous x64 candidate' }
        Assert-Commands $images[0].DirectoryName $version 0x8664
        foreach ($entryPoint in 'tr300.exe','report.exe') {
            foreach ($name in 'tr300.exe','report.exe') {
                Copy-Item -LiteralPath (Join-Path $images[0].DirectoryName $name) -Destination (Join-Path $managedBin $name) -Force
            }
            Assert-Commands $managedBin $version 0x8664
            Assert-Update (Join-Path $managedBin $entryPoint) 'powershell-installer' $true
            Assert-Commands $managedBin $version
            Assert-ManagedReceipt $version $managedBin
            Assert-Update (Join-Path $managedBin $entryPoint) 'powershell-installer' $false
        }
    }
    Install-Package (Get-Packages $AssetDirectory 'Corporate' 'exe')
    $null = Assert-Owner 'Corporate' 'exe' $version
    if (Test-Path $managed) { throw 'Managed command still shadows native setup' }
    Invoke-FrozenManaged $AssetDirectory -LegacyHost
    Assert-Commands $managedBin $version
    Assert-ManagedReceipt $version $managedBin
    Assert-Update $managed 'powershell-installer' $false
    Install-Package (Get-Packages $AssetDirectory 'Corporate' 'msi')
    $owner = Assert-Owner 'Corporate' 'msi' $version
    if (Test-Path $managed) { throw 'Managed command still shadows native setup' }
    Invoke-Setup $msiexec @('/x',$owner.PSChildName,'/qn','/norestart')
}
