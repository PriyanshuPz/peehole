#Requires -Version 7.0

param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("major", "minor", "patch", "custom")]
    [string]$Bump,

    [string]$Version,

    [switch]$Push
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

function Invoke-Checked {
    param(
        [string]$Command,
        [string[]]$Arguments
    )

    & $Command @Arguments

    if ($LASTEXITCODE -ne 0) {
        throw "$Command failed"
    }
}

function ConvertTo-SemVer {
    param(
        [string]$Value
    )

    $Pattern = '^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-((?:0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*))*))?$'

    if ($Value -cnotmatch $Pattern) {
        throw "Invalid release version: $Value"
    }

    try {
        return [System.Management.Automation.SemanticVersion]::new(
            $Value
        )
    }
    catch {
        throw "Invalid semantic version: $Value"
    }
}

# Require a clean Git working tree
$Status = git status --porcelain

if ($LASTEXITCODE -ne 0) {
    throw "Failed to read Git status"
}

if ($Status) {
    throw "Commit your changes before creating a release"
}

$Branch = git branch --show-current

if ($LASTEXITCODE -ne 0) {
    throw "Failed to read Git branch"
}

if ($Branch -ne "master") {
    throw "Releases must be created from the master branch"
}

$CargoPath = Join-Path $Root "Cargo.toml"
$Content = [System.IO.File]::ReadAllText($CargoPath)

# Match version inside [package] only
$Pattern = '(?ms)(^\[package\][^\[]*?^version\s*=\s*")([^"]+)(")'

$Regex = [regex]::new($Pattern)
$Match = $Regex.Match($Content)

if (-not $Match.Success) {
    throw "Package version not found in Cargo.toml"
}

$Current = $Match.Groups[2].Value
$CurrentSemVer = ConvertTo-SemVer $Current

if ($Bump -eq "custom") {
    if ([string]::IsNullOrWhiteSpace($Version)) {
        throw "Provide a valid version using -Version"
    }

    $Next = $Version
}
else {
    if ($CurrentSemVer.PreReleaseLabel) {
        throw "Use -Bump custom when releasing from a prerelease"
    }

    $Major = $CurrentSemVer.Major
    $Minor = $CurrentSemVer.Minor
    $Patch = $CurrentSemVer.Patch

    switch ($Bump) {
        "major" {
            $Major++
            $Minor = 0
            $Patch = 0
        }

        "minor" {
            $Minor++
            $Patch = 0
        }

        "patch" {
            $Patch++
        }
    }

    $Next = "$Major.$Minor.$Patch"
}

$NextSemVer = ConvertTo-SemVer $Next

# Stow releases start from v1
if ($NextSemVer.Major -lt 1) {
    throw "Stow releases must have a major version of at least 1"
}

# Windows resource version limits
if (
    $NextSemVer.Major -gt 65535 -or
    $NextSemVer.Minor -gt 65535 -or
    $NextSemVer.Patch -gt 65535
) {
    throw "Version exceeds Windows resource version limits"
}

if ($NextSemVer.CompareTo($CurrentSemVer) -le 0) {
    throw "New version must be greater than current version"
}

$Tag = "v$Next"

$ExistingTag = git tag --list $Tag

if ($LASTEXITCODE -ne 0) {
    throw "Failed to check existing tags"
}

if ($ExistingTag) {
    throw "Tag $Tag already exists"
}

Write-Host "$Current -> $Next" -ForegroundColor Cyan

if ($NextSemVer.PreReleaseLabel) {
    Write-Host "Release type: Prerelease" -ForegroundColor Yellow
}
else {
    Write-Host "Release type: Stable" -ForegroundColor Green
}

$Confirm = Read-Host "Create release $Tag? (y/N)"

if ($Confirm -ne "y") {
    Write-Host "Release cancelled"
    exit 0
}

# Update Cargo.toml
$Updated = $Regex.Replace(
    $Content,
    ('${1}' + $Next + '${3}'),
    1
)

$Utf8 = New-Object System.Text.UTF8Encoding($false)

[System.IO.File]::WriteAllText(
    $CargoPath,
    $Updated,
    $Utf8
)

# Update Cargo.lock and validate compilation
Invoke-Checked "cargo" @("check")
Invoke-Checked "cargo" @("check", "--locked")

# Commit version changes
Invoke-Checked "git" @(
    "add", "Cargo.toml", "Cargo.lock"
)

Invoke-Checked "git" @(
    "commit", "-m", "chore(release): $Tag"
)

# Create annotated release tag
Invoke-Checked "git" @(
    "tag", "-a", $Tag, "-m", "Stow $Tag"
)

if ($Push) {
    Invoke-Checked "git" @(
        "push", "--atomic", "origin", $Branch, $Tag
    )

    Write-Host "Release pushed to GitHub" -ForegroundColor Green
}
else {
    Write-Host "Release created locally" -ForegroundColor Green
    Write-Host "Push using:"
    Write-Host "git push --atomic origin $Branch $Tag"
}