<#
.SYNOPSIS
    Builds the installer and the portable archive, then tests both
    installation modes.

.DESCRIPTION
    Shared by the CI and the release workflows. Requires a release build
    ("cargo build --release") and Inno Setup 6. The machine-wide test needs
    administrator rights (GitHub-hosted runners have them).

.PARAMETER Version
    Version embedded in the file names. Defaults to the version in Cargo.toml.
#>
[CmdletBinding()]
param(
    [string] $Version = (& "$PSScriptRoot/get-version.ps1")
)

$ErrorActionPreference = 'Stop'

& "$PSScriptRoot/build-installer.ps1" -Version $Version
& "$PSScriptRoot/package-portable.ps1" -Version $Version

$installer = Join-Path (Resolve-Path "$PSScriptRoot/..") "dist/DiscordPresenceStatus-$Version-setup-x64.exe"
foreach ($scope in 'CurrentUser', 'AllUsers') {
    & "$PSScriptRoot/test-installer.ps1" -Installer $installer -Scope $scope
}
