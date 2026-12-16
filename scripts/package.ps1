param(
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$Target = "x86_64-pc-windows-msvc"

# Read package metadata
$Metadata = cargo metadata --no-deps --format-version 1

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

$Dist = Join-Path $Root "dist"
$Portable = Join-Path $Dist "portable"

Write-Host "Packaging PeeHole v$Version" -ForegroundColor Cyan

# Build
if (-not $SkipBuild) {
    cargo build --release --locked --target $Target

    if ($LASTEXITCODE -ne 0) {
        throw "Cargo build failed"
    }
}

$Exe = Join-Path $Root "target\$Target\release\peehole.exe"

if (-not (Test-Path $Exe)) {
    throw "Executable not found: $Exe"
}

# Prepare distribution directory
if (Test-Path $Dist) {
    Remove-Item $Dist -Recurse -Force
}

New-Item -ItemType Directory -Path $Portable -Force |
    Out-Null

Copy-Item $Exe "$Portable\PeeHole.exe"
Copy-Item $Exe "$Dist\PeeHole.exe"

# Include documentation if available
foreach ($File in @("README.md", "LICENSE", "LICENSE.txt")) {
    if (Test-Path "$Root\$File") {
        Copy-Item "$Root\$File" $Portable
    }
}

# Include runtime assets if required
# Copy-Item "$Root\assets" "$Portable\assets" -Recurse

# Create portable ZIP
$ZipPath = Join-Path $Dist "$ReleaseName.zip"

Compress-Archive `
    -Path "$Portable\*" `
    -DestinationPath $ZipPath `
    -CompressionLevel Optimal

# Find Inno Setup
$ISCC = Get-Command ISCC.exe -ErrorAction SilentlyContinue

$Candidates = @(
    $ISCC.Source
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
    "${env:ProgramFiles}\Inno Setup 6\ISCC.exe"
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)

$ISCCPath = $Candidates |
    Where-Object { $_ -and (Test-Path $_ -PathType Leaf) } |
    Select-Object -First 1

if (-not $ISCCPath) {
    throw "Inno Setup compiler not found. Install using: winget install JRSoftware.InnoSetup"
}

Write-Host "Using Inno Setup: $ISCCPath" -ForegroundColor Cyan

# Build installer
& $ISCCPath `
    "/DAppVersion=$Version" `
    "$Root\installer\peehole.iss"

if ($LASTEXITCODE -ne 0) {
    throw "Installer compilation failed"
}

# Generate SHA256 checksums
Get-ChildItem $Dist -File |
    Where-Object { $_.Extension -in @(".exe", ".zip") } |
    ForEach-Object {
        $Hash = (Get-FileHash $_.FullName -Algorithm SHA256).Hash
        "$($Hash.ToLower())  $($_.Name)"
    } |
    Set-Content "$Dist\SHA256SUMS.txt" -Encoding ascii

Write-Host "`nPackaging completed" -ForegroundColor Green

Get-ChildItem $Dist -File |
    Select-Object Name, @{
        Name = "Size (MB)"
        Expression = {
            [math]::Round($_.Length / 1MB, 2)
        }
    }