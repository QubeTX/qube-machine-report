# Download only published Windows qualification inputs. Never run their contents.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$')][string]$Tag,
    [Parameter(Mandatory)][string]$Directory,
    [switch]$ManagedOnly
)
$ErrorActionPreference = 'Stop'
$repo = 'QubeTX/qube-machine-report'
$baseline = gh api "repos/$repo/releases/tags/$Tag" | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or $baseline.tag_name -cne $Tag -or $baseline.draft -ne $false -or
    $baseline.prerelease -ne $false -or $baseline.target_commitish -cnotmatch '^[0-9a-f]{40}$') {
    throw "Invalid published release $Tag"
}
$sha = gh api "repos/$repo/commits/$Tag" --jq .sha
if ($LASTEXITCODE -ne 0 -or $sha -cne $baseline.target_commitish) { throw "Release and tag disagree for $Tag" }

# The canonical inventory pins every published asset's name, numeric ID, size and SHA-256.
# These two public releases establish the x64-only and native-ARM upgrade histories.
$pins = @{
    'v5.3.0' = @(464668851, '3f2799c0fb71b0f4fe30594356fc2c368f2e0665', '002155a5914177f2d1afd26f624f7cb4abbd127cf67080d99020183381d66c7e')
    'v5.4.1' = @(472274251, '8493402e860c44a9e57c115d98d76c12adf36549', '3ceb76e73031222d97e90540776887c2beac9c963da4b31b45b2fdcf5b6abd74')
}
if ($pins.ContainsKey($Tag)) {
    $ids = $pins[$Tag]
    $rows = [string[]]@($baseline.assets | ForEach-Object { "$($_.name)`t$($_.id)`t$($_.size)`t$($_.digest)`n" })
    [Array]::Sort($rows, [StringComparer]::Ordinal)
    $bytes = [Text.Encoding]::ASCII.GetBytes(($rows -join ''))
    $inventoryDigest = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
    if ($baseline.id -ne $ids[0] -or $sha -cne $ids[1] -or $inventoryDigest -cne $ids[2]) {
        throw "Published history no longer matches its recorded identity for $Tag"
    }
}

$nativeArm = [version]$Tag.Substring(1) -ge [version]'5.4.0'
$names = @('tr300-installer.ps1', 'tr300-dist-installer.ps1')
if (!$ManagedOnly -or !$nativeArm) { $names += 'tr300-x86_64-pc-windows-msvc.zip' }
if ($nativeArm) { $names += 'tr300-aarch64-pc-windows-msvc.zip' }
if (!$ManagedOnly) {
    $names += 'tr300-x86_64-pc-windows-msvc.msi', 'tr300-x86_64-pc-windows-msvc-corporate.msi'
    if ($nativeArm) {
        $names += 'tr300-aarch64-pc-windows-msvc.msi', 'tr300-aarch64-pc-windows-msvc-corporate.msi',
                  'tr300-aarch64-pc-windows-msvc-setup.exe', 'tr300-aarch64-pc-windows-msvc-corporate-setup.exe'
    }
}
$null = New-Item -ItemType Directory -Path $Directory
foreach ($name in $names) {
    $records = @($baseline.assets | Where-Object name -CEQ $name)
    if ($records.Count -ne 1 -or $records[0].size -le 0 -or $records[0].digest -cnotmatch '^sha256:[0-9a-f]{64}$') {
        throw "Invalid asset record for $Tag/$name"
    }
    gh release download $Tag --repo $repo --dir $Directory --pattern $name
    if ($LASTEXITCODE -ne 0) { throw "Download failed for $Tag/$name" }
    $item = Get-Item -LiteralPath (Join-Path $Directory $name)
    $digest = (Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($item.Length -ne $records[0].size -or "sha256:$digest" -cne $records[0].digest) {
        throw "Downloaded file disagrees with the published asset for $Tag/$name"
    }
}
Write-Host "Verified $($names.Count) Windows inputs from release $($baseline.id), $Tag at $sha."
