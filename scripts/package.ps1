param(
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$Root = Split-Path -Parent $PSScriptRoot
$Target = "x86_64-pc-windows-msvc"

Set-Location $Root

# Read package metadata
$Metadata = cargo metadata --locked --no-deps --format-version 1

if ($LASTEXITCODE -ne 0) {
    throw "Failed to read Cargo metadata"
}

$Metadata = $Metadata | ConvertFrom-Json

$Package = $Metadata.packages |
    Where-Object { $_.name -eq "peehole" } |
    Select-Object -First 1

if (-not $Package) {
    throw "PeeHole package not found"
}

$Version = $Package.version
$ReleaseName = "PeeHole-v$Version-windows-x64"

# Distribution paths
$Dist = Join-Path $Root "dist"
$Portable = Join-Path $Dist "portable"

$ZipPath = Join-Path $Dist "$ReleaseName-portable.zip"
$InstallerPath = Join-Path $Dist "$ReleaseName-setup.exe"
$ChecksumPath = Join-Path $Dist "SHA256SUMS.txt"

$InstallerScript = Join-Path $Root "installer\peehole.iss"

Write-Host ""
Write-Host "Packaging PeeHole v$Version" -ForegroundColor Cyan
Write-Host "Target: $Target"
Write-Host ""

# Validate installer script
if (-not (Test-Path $InstallerScript -PathType Leaf)) {
    throw "Installer script not found: $InstallerScript"
}

# Find Inno Setup
$ISCC = Get-Command ISCC.exe -ErrorAction SilentlyContinue

$Candidates = @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
    "${env:ProgramFiles}\Inno Setup 6\ISCC.exe"
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)

if ($ISCC) {
    $Candidates = @($ISCC.Source) + $Candidates
}

$ISCCPath = $Candidates |
    Where-Object {
        $_ -and (Test-Path $_ -PathType Leaf)
    } |
    Select-Object -First 1

if (-not $ISCCPath) {
    throw "Inno Setup not found. Install using: winget install JRSoftware.InnoSetup"
}

Write-Host "Using Inno Setup: $ISCCPath"

# Build production executable
if (-not $SkipBuild) {
    Write-Host "`nBuilding PeeHole..." -ForegroundColor Cyan

    cargo build --release --locked --target $Target

    if ($LASTEXITCODE -ne 0) {
        throw "Cargo build failed"
    }
} else {
    Write-Host "`nSkipping Cargo build" -ForegroundColor Yellow
}

# Locate executable using Cargo's target directory
$Exe = Join-Path `
    $Metadata.target_directory `
    "$Target\release\peehole.exe"

if (-not (Test-Path $Exe -PathType Leaf)) {
    throw "Executable not found: $Exe"
}

if ((Get-Item $Exe).Length -eq 0) {
    throw "Executable is empty: $Exe"
}

# Prepare distribution directory
Write-Host "`nPreparing distribution..." -ForegroundColor Cyan

if (Test-Path $Dist) {
    Remove-Item $Dist -Recurse -Force
}

New-Item `
    -ItemType Directory `
    -Path $Portable `
    -Force |
    Out-Null

# Stage executable
Copy-Item $Exe (Join-Path $Portable "PeeHole.exe")

# Include documentation and licenses
$Documentation = @(
    "README.md"
    "LICENSE"
    "LICENSE.txt"
    "THIRD_PARTY_LICENSES.txt"
    "NOTICE"
    "NOTICE.txt"
)

foreach ($File in $Documentation) {
    $Source = Join-Path $Root $File

    if (Test-Path $Source -PathType Leaf) {
        Copy-Item $Source $Portable
        Write-Host "Included $File"
    }
}

# Include third-party license directory if available
$Licenses = Join-Path $Root "licenses"

if (Test-Path $Licenses -PathType Container) {
    Copy-Item $Licenses $Portable -Recurse
}

# Create portable ZIP
Write-Host "`nCreating portable archive..." -ForegroundColor Cyan

Compress-Archive `
    -Path "$Portable\*" `
    -DestinationPath $ZipPath `
    -CompressionLevel Optimal

# Build installer
Write-Host "`nCompiling installer..." -ForegroundColor Cyan

& $ISCCPath `
    "/DAppVersion=$Version" `
    $InstallerScript

if ($LASTEXITCODE -ne 0) {
    throw "Installer compilation failed"
}

# Validate distribution artifacts
$Artifacts = @(
    $InstallerPath
    $ZipPath
)

foreach ($Artifact in $Artifacts) {
    if (-not (Test-Path $Artifact -PathType Leaf)) {
        throw "Missing artifact: $Artifact"
    }

    if ((Get-Item $Artifact).Length -eq 0) {
        throw "Empty artifact: $Artifact"
    }
}

# Generate SHA256 checksums
Write-Host "`nGenerating checksums..." -ForegroundColor Cyan

$Checksums = foreach ($Artifact in $Artifacts) {
    $File = Get-Item $Artifact

    $Hash = (
        Get-FileHash $File.FullName -Algorithm SHA256
    ).Hash.ToLowerInvariant()

    "$Hash  $($File.Name)"
}

$Checksums |
    Set-Content $ChecksumPath -Encoding ascii

# Verify generated checksums
foreach ($Artifact in $Artifacts) {
    $File = Get-Item $Artifact

    $Hash = (
        Get-FileHash $File.FullName -Algorithm SHA256
    ).Hash.ToLowerInvariant()

    $Expected = "$Hash  $($File.Name)"

    if ($Expected -notin (Get-Content $ChecksumPath)) {
        throw "Checksum verification failed: $($File.Name)"
    }
}

# Print distribution summary
Write-Host ""
Write-Host "Packaging completed successfully" -ForegroundColor Green
Write-Host ""

Get-ChildItem $Dist -File |
    Select-Object Name, @{
        Name = "Size (MB)"
        Expression = {
            [math]::Round($_.Length / 1MB, 2)
        }
    } |
    Format-Table -AutoSize

Write-Host "Distribution directory: $Dist"