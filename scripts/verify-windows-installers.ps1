# Read-only artifact inspection. Never launch setup or perform an MSI install.
# The reference directory contains the independently verified archive payload.
#requires -Version 7.0
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('x64','arm64')][string]$Architecture,
    [Parameter(Mandatory)][string]$BinaryDirectory,
    [Parameter(Mandatory)][string]$InstallerDirectory,
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version
)
$ErrorActionPreference = 'Stop'
$binary = (Resolve-Path -LiteralPath $BinaryDirectory).Path
$artifacts = (Resolve-Path -LiteralPath $InstallerDirectory).Path
$scratch = [IO.Directory]::CreateTempSubdirectory('tr300-installer-verify-').FullName
$expand = Join-Path ([Environment]::SystemDirectory) 'expand.exe'
$encoding = [Text.Encoding]::Latin1
$expectedFiles = @{exe0 = 'tr300.exe'; exeReport = 'report.exe'}
$digests = @{}
$productCodes = [Collections.Generic.HashSet[guid]]::new()
$corporateHelpers = [Collections.Generic.HashSet[string]]::new()
$arm = $Architecture -eq 'arm64'
$machine = if ($arm) { 0xaa64 } else { 0x8664 }
$target = if ($arm) { 'aarch64' } else { 'x86_64' }
$minimumInstaller = if ($arm) { 500 } else { 450 }

function Get-ImageOffset($Headers, [int]$Rva, [int]$Size, [int]$Length) {
    $offset = 0
    $entry = [Reflection.PortableExecutable.DirectoryEntry]::new($Rva,$Size)
    if ($Rva -le 0 -or -not $Headers.TryGetDirectoryOffset($entry,[ref]$offset) -or $offset -gt $Length-$Size) {
        throw 'Invalid PE export address'
    }
    return $offset
}

function Assert-ActionExport([byte[]]$Image, $Headers, [string]$Action) {
    $export = $Headers.PEHeader.ExportTableDirectory
    if (($Headers.CoffHeader.Characteristics -band 0x2000) -eq 0 -or $export.Size -lt 40) { throw "Expected an MSI action DLL exporting $Action" }
    $dir = Get-ImageOffset $Headers $export.RelativeVirtualAddress 40 $Image.Length
    # The helper has one named export and no other entry points for MSI to call.
    if ([BitConverter]::ToUInt32($Image,$dir+20) -ne 1 -or [BitConverter]::ToUInt32($Image,$dir+24) -ne 1) { throw "Expected one exported action ($Action)" }
    $functions = Get-ImageOffset $Headers ([BitConverter]::ToInt32($Image,$dir+28)) 4 $Image.Length
    $names = Get-ImageOffset $Headers ([BitConverter]::ToInt32($Image,$dir+32)) 4 $Image.Length
    $ordinals = Get-ImageOffset $Headers ([BitConverter]::ToInt32($Image,$dir+36)) 2 $Image.Length
    $nameOffset = Get-ImageOffset $Headers ([BitConverter]::ToInt32($Image,$names)) ($Action.Length+1) $Image.Length
    $entryRva = [BitConverter]::ToInt32($Image,$functions)
    $section = $Headers.GetContainingSectionIndex($entryRva)
    if ([Text.Encoding]::ASCII.GetString($Image,$nameOffset,$Action.Length) -cne $Action -or
        $Image[$nameOffset+$Action.Length] -ne 0 -or [BitConverter]::ToUInt16($Image,$ordinals) -ne 0 -or
        $section -lt 0 -or ($Headers.SectionHeaders[$section].SectionCharacteristics -band 0x20000000) -eq 0) {
        throw "The MSI action $Action does not resolve to exported executable code"
    }
}

function Assert-NativeImage([byte[]]$Image, [string]$Name, [switch]$Gui, [string]$MsiAction) {
    if ($Image.Length -lt 64 -or [BitConverter]::ToUInt16($Image,0) -ne 0x5a4d) { throw "Missing PE header in $Name" }
    $pe = [BitConverter]::ToInt32($Image,0x3c)
    if ($pe -lt 64 -or $pe -gt $Image.Length-94 -or [BitConverter]::ToUInt32($Image,$pe) -ne 0x4550 -or
        [BitConverter]::ToUInt16($Image,$pe+4) -ne $machine -or [BitConverter]::ToUInt16($Image,$pe+24) -ne 0x20b) {
        throw "Expected native $Architecture PE32+ in $Name"
    }
    if ($Gui -and [BitConverter]::ToUInt16($Image,$pe+92) -ne 2) { throw "Expected a GUI setup executable in $Name" }
    $reader = [Reflection.PortableExecutable.PEReader]::new([IO.MemoryStream]::new($Image,$false))
    try {
        $headers = $reader.PEHeaders
        if ($MsiAction) { Assert-ActionExport $Image $headers $MsiAction }
        foreach ($delay in $false,$true) {
            if ($delay) {
                $directory = $headers.PEHeader.DelayImportTableDirectory
                $stride = 32
                $nameField = 4
            } else {
                $directory = $headers.PEHeader.ImportTableDirectory
                $stride = 20
                $nameField = 12
            }
            if ($directory.RelativeVirtualAddress -eq 0 -and $directory.Size -eq 0) { continue }
            $start = 0
            if ($directory.Size -lt $stride -or -not $headers.TryGetDirectoryOffset($directory,[ref]$start) -or
                $start -gt $Image.Length-$directory.Size) { throw "Invalid import directory in $Name" }
            $terminated = $false
            for ($row=$start; $row -le $start+$directory.Size-$stride; $row+=$stride) {
                $rva = [BitConverter]::ToInt32($Image,$row+$nameField)
                if ($rva -eq 0) {
                    if ([Array]::FindIndex($Image,$row,$stride,[Predicate[byte]]{param($b) $b -ne 0}) -ne -1) {
                        throw "Invalid import descriptor in $Name"
                    }
                    $terminated = $true
                    break
                }
                if ($delay -and [BitConverter]::ToUInt32($Image,$row) -ne 1) { throw "Expected RVA-based delay imports in $Name" }
                $entry = [Reflection.PortableExecutable.DirectoryEntry]::new($rva,1)
                $offset = 0
                if (-not $headers.TryGetDirectoryOffset($entry,[ref]$offset)) { throw "Invalid import name RVA in $Name" }
                $end = [Array]::IndexOf($Image,[byte]0,$offset,[Math]::Min(512,$Image.Length-$offset))
                if ($end -le $offset) { throw "Unterminated or empty DLL name in $Name" }
                $dll = [Text.Encoding]::ASCII.GetString($Image,$offset,$end-$offset)
                if ($dll -match '^(vcruntime|msvcp|concrt).*\.dll$') { throw "$Name requires an external Visual C++ runtime: $dll" }
            }
            if (-not $terminated) { throw "Unterminated import directory in $Name" }
        }
    } finally { $reader.Dispose() }
}

function Get-Sha256([byte[]]$Data) {
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($Data)).ToLowerInvariant()
}

function Export-EmbeddedMsi([string]$Setup, [string]$Destination) {
    $bytes = [IO.File]::ReadAllBytes($Setup)
    Assert-NativeImage $bytes $Setup -Gui
    # Latin1 preserves every byte at its original offset. Look only for the
    # setup's versioned binding and a compound-file image with that exact hash.
    $image = $encoding.GetString($bytes)
    $bindings = [regex]::Matches($image, 'TR300:MSI:(\d{1,9}):([0-9a-f]{64}):END')
    if ($bindings.Count -ne 1) { throw "Expected one embedded MSI binding in $Setup" }
    $length = [int]$bindings[0].Groups[1].Value
    $digest = $bindings[0].Groups[2].Value
    if ($length -lt 512 -or $length -gt $bytes.Length) { throw "Invalid MSI length in $Setup" }
    $magic = $encoding.GetString([byte[]](0xd0,0xcf,0x11,0xe0,0xa1,0xb1,0x1a,0xe1))
    $offset = $image.IndexOf($magic,[StringComparison]::Ordinal)
    while ($offset -ge 0 -and $offset -le $bytes.Length-$length) {
        $candidate = [byte[]]::new($length)
        [Array]::Copy($bytes,$offset,$candidate,0,$length)
        if ((Get-Sha256 $candidate) -ceq $digest) {
            [IO.File]::WriteAllBytes($Destination,$candidate)
            return
        }
        $offset = $image.IndexOf($magic,$offset+1,[StringComparison]::Ordinal)
    }
    throw "The embedded MSI in $Setup does not match its recorded length and SHA-256"
}

function Get-MsiMap($Database, [string]$Sql) {
    $map = [Collections.Generic.Dictionary[string,string]]::new([StringComparer]::Ordinal)
    $view = $Database.OpenView($Sql)
    try {
        $null = $view.Execute()
        while ($record = $view.Fetch()) {
            try { $map.Add($record.StringData(1),$record.StringData(2)) }
            finally { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($record) }
        }
    } finally { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($view) }
    return $map
}

function Read-MsiStream($Database, [string]$Name, [switch]$Optional) {
    $sql = 'SELECT `Data` FROM `_Streams` WHERE `Name`=''{0}''' -f $Name
    $view = $Database.OpenView($sql)
    try {
        $null = $view.Execute()
        $record = $view.Fetch()
        if (-not $record -and $Optional) { return }
        if (-not $record) { throw "Missing MSI stream $Name" }
        try {
            $size = $record.DataSize(1)
            if ($size -lt 1 -or $size -gt 64MB) { throw "Unexpected size for MSI stream $Name" }
            # msiReadStreamBytes returns one byte per Unicode code point.
            $data = $encoding.GetBytes($record.ReadStream(1,$size,1))
            if ($data.Length -ne $size) { throw "Truncated MSI stream $Name" }
            return ,$data
        } finally { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($record) }
    } finally { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($view) }
}

function Assert-Cabinet([byte[]]$Cabinet, [string]$Work) {
    # MS-CAB CFHEADER and CFFILE. Check the entire name inventory before
    # letting the OS decompressor write files into the private scratch folder.
    if ($Cabinet.Length -lt 36 -or [Text.Encoding]::ASCII.GetString($Cabinet,0,4) -ne 'MSCF' -or
        [BitConverter]::ToUInt32($Cabinet,8) -ne $Cabinet.Length -or [BitConverter]::ToUInt16($Cabinet,28) -ne 2 -or
        [BitConverter]::ToUInt16($Cabinet,30) -ne 0) { throw 'Expected a single, two-file, self-contained cabinet' }
    $pos = [int][BitConverter]::ToUInt32($Cabinet,16)
    $ids = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    for ($i=0; $i -lt 2; $i++) {
        $pos += 16
        $end = [Array]::IndexOf($Cabinet,[byte]0,$pos)
        if ($end -lt $pos -or $end-$pos -gt 16) { throw 'Unexpected cabinet member name' }
        $id = [Text.Encoding]::ASCII.GetString($Cabinet,$pos,$end-$pos)
        if ($id -cnotin $expectedFiles.Keys -or -not $ids.Add($id)) { throw "Unexpected cabinet member $id" }
        $pos = $end + 1
    }
    $cab = Join-Path $Work 'media.cab'
    [IO.File]::WriteAllBytes($cab,$Cabinet)
    & $expand '-F:*' $cab $Work | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "expand.exe failed for $cab" }
    foreach ($id in $ids) {
        $actual = (Get-FileHash -LiteralPath (Join-Path $Work $id) -Algorithm SHA256).Hash
        if ($actual -ne $digests[$expectedFiles[$id]]) { throw "Packaged $($expectedFiles[$id]) differs from the release archive" }
    }
}

function Assert-CorporateFolderAction($Database, [bool]$Corporate) {
    $action = 'ResolveCorporateRoot'
    $helper = Read-MsiStream $Database 'Binary.CorporateRootHelper' -Optional
    $links = Get-MsiMap $Database 'SELECT `Action`,`Source` FROM `CustomAction` WHERE `Source`=''CorporateRootHelper'''
    $binding = Get-MsiMap $Database 'SELECT `Type`,`Target` FROM `CustomAction` WHERE `Action`=''ResolveCorporateRoot'''
    if ($Corporate) {
        if (!$helper -or $links.Count -ne 1 -or $links[$action] -cne 'CorporateRootHelper' -or $binding['1'] -cne $action) {
            throw "Corporate MSI requires a checked immediate DLL action for $action"
        }
        Assert-NativeImage $helper 'Corporate folder action' -MsiAction $action
        [void]$corporateHelpers.Add((Get-Sha256 $helper))
        if ($corporateHelpers.Count -ne 1) { throw 'Corporate MSI and EXE contain different folder action DLLs' }
    } elseif ($helper -or $links.Count -or $binding.Count) {
        throw 'Unexpected Corporate folder action in Global MSI'
    }
    foreach ($table in 'InstallUISequence','InstallExecuteSequence') {
        $schedule = Get-MsiMap $Database ('SELECT `Action`,`Sequence` FROM `{0}`' -f $table)
        if ($Corporate) {
            $conditions = Get-MsiMap $Database ('SELECT `Action`,`Condition` FROM `{0}` WHERE `Action`=''ResolveCorporateRoot''' -f $table)
            if ($conditions[$action] -cne 'WIX_UPGRADE_DETECTED AND NOT APPLICATIONFOLDER' -or
                -not $schedule.ContainsKey('FindRelatedProducts') -or -not $schedule.ContainsKey('CostFinalize') -or
                [int]$schedule[$action] -le [int]$schedule['FindRelatedProducts'] -or [int]$schedule[$action] -ge [int]$schedule['CostFinalize']) {
                throw "Unexpected Corporate folder action sequence or condition in $table"
            }
        } elseif ($schedule.ContainsKey($action)) {
            throw "Unexpected Global folder action sequence in $table"
        }
    }
}

function Assert-Package([string]$Path, [string]$Edition, [string]$Format, [string]$Work) {
    $db = $installer.OpenDatabase($Path,0)
    try {
        $summary = $db.SummaryInformation(0)
        try {
            if ($summary.Property(7) -ine "$Architecture;1033" -or $summary.Property(14) -ne $minimumInstaller) { throw "Wrong MSI architecture or installer version: $Path" }
        } finally { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($summary) }
        $props = Get-MsiMap $db 'SELECT `Property`,`Value` FROM `Property`'
        $corp = $Edition -eq 'Corporate'
        if ($arm) { Assert-CorporateFolderAction $db $corp }
        $name = if ($corp) { 'tr300 (Corporate Edition)' } else { 'tr300' }
        $upgrade = if ($corp) { '{93F465CB-7F66-4930-A773-FDA017E8FD64}' } else { '{5CD540A8-AD16-4B0F-8CE4-51FF641DE181}' }
        if ($props['ProductName'] -cne $name -or $props['ProductVersion'] -cne $Version -or $props['UpgradeCode'] -ine $upgrade) { throw "Wrong MSI product identity: $Path" }
        if (($corp -and $props['ALLUSERS']) -or (-not $corp -and $props['ALLUSERS'] -ne '1')) { throw "Wrong MSI install scope: $Path" }
        if (($Format -eq 'exe') -ne ($props['ARPCOMMENTS'] -ceq 'TR-300 native ARM64 setup')) { throw "Wrong setup delivery identity: $Path" }
        if (-not $productCodes.Add([guid]::ParseExact($props['ProductCode'],'B'))) { throw "Repeated MSI ProductCode: $Path" }
        $markers = Get-MsiMap $db 'SELECT `Name`,`Value` FROM `Registry` WHERE `Root`=1 AND `Key`=''Software\TR300'''
        $channel = "$Format-$($Edition.ToLowerInvariant())"
        if ($markers['InstallSource'] -cne $channel -or $markers["InstallSource$Edition"] -cne $channel) { throw "Wrong scoped installer marker: $Path" }
        $files = Get-MsiMap $db 'SELECT `File`,`FileName` FROM `File`'
        if ($files.Count -ne 2 -or $files['exe0'] -cne 'tr300.exe' -or $files['exeReport'] -cne 'report.exe') { throw "Unexpected MSI payload: $Path" }
        if ((Get-Sha256 (Read-MsiStream $db 'Binary.MigrationProbe')) -ne $digests['tr300.exe']) { throw "Embedded migration probe differs from the release archive: $Path" }
        Assert-Cabinet (Read-MsiStream $db 'media1.cab') $Work
        Write-Host "Verified $Architecture $Edition $Format $Version $($props['ProductCode']) including both commands and the embedded migration probe"
    } finally { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($db) }
}

$installer = $null
try {
    foreach ($name in $expectedFiles.Values) {
        $bytes = [IO.File]::ReadAllBytes((Join-Path $binary $name))
        Assert-NativeImage $bytes $name
        $digests[$name] = Get-Sha256 $bytes
    }
    $installer = New-Object -ComObject WindowsInstaller.Installer
    foreach ($edition in 'Global','Corporate') {
        $base = "tr300-$target-pc-windows-msvc"
        if ($edition -eq 'Corporate') { $base += '-corporate' }
        foreach ($format in 'msi','exe') {
            $work = [IO.Directory]::CreateDirectory((Join-Path $scratch "$edition-$format")).FullName
            if ($format -eq 'msi') {
                $msi = Join-Path $artifacts "$base.msi"
            } elseif ($arm) {
                $msi = Join-Path $work 'embedded.msi'
                Export-EmbeddedMsi (Join-Path $artifacts "$base-setup.exe") $msi
            } else {
                # Inno Setup has a separate GUI bootstrapper. The disposable
                # x64 install jobs verify the commands it places on disk.
                $setup = Get-Item -LiteralPath (Join-Path $artifacts "$base-setup.exe")
                $expectedName = if ($edition -eq 'Corporate') { 'tr300 (Corporate Edition)' } else { 'tr300' }
                $reader = [Reflection.PortableExecutable.PEReader]::new($setup.OpenRead())
                try {
                    if ($reader.PEHeaders.CoffHeader.Machine -ne 'I386' -or
                        $reader.PEHeaders.PEHeader.Subsystem -ne 'WindowsGui' -or
                        $setup.VersionInfo.ProductName.TrimEnd(' ') -cne $expectedName -or
                        $setup.VersionInfo.ProductVersion.TrimEnd(' ') -cne $Version) { throw "Unexpected Inno Setup identity: $setup" }
                } finally { $reader.Dispose() }
                Write-Host "Verified $Architecture $edition Inno Setup version $Version"
                continue
            }
            Assert-Package $msi $edition $format $work
        }
    }
} finally {
    if ($installer) { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($installer) }
    if ((Split-Path $scratch -Parent) -eq [IO.Path]::GetTempPath().TrimEnd('\','/') -and
        (Split-Path $scratch -Leaf) -like 'tr300-installer-verify-*') { Remove-Item -LiteralPath $scratch -Force -Recurse }
}
