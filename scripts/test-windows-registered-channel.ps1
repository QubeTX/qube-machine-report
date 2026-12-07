# Exercise the registered-product lookup on an actual installed payload. The
# isolated test does not consult delivery markers or contact a release API.
param(
    [Parameter(Mandatory)][string]$CommandPath,
    [Parameter(Mandatory)][ValidateSet('msi-corporate','exe-corporate')][string]$Channel
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$env:TR300_TEST_INSTALLED_COMMAND = (Resolve-Path -LiteralPath $CommandPath).Path
$env:TR300_TEST_INSTALLED_CHANNEL = $Channel
try {
    $output = @(cargo test --locked --lib update::tests::installed_corporate_package_recovers_its_registered_channel -- --ignored --exact)
    $exitCode = $LASTEXITCODE
    $output | Write-Host
    if ($exitCode -ne 0 -or -not ($output -match '^test result: ok\. 1 passed;')) {
        $entries = @(
            Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue
            Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue
        ) | Where-Object DisplayName -EQ 'tr300 (Corporate Edition)' |
            Select-Object PSPath,DisplayName,InstallLocation,WindowsInstaller,Comments
        throw "Could not recover $Channel for $CommandPath. Registered products $(ConvertTo-Json -InputObject @($entries) -Compress)"
    }
} finally {
    Remove-Item Env:TR300_TEST_INSTALLED_COMMAND,Env:TR300_TEST_INSTALLED_CHANNEL -ErrorAction SilentlyContinue
}
