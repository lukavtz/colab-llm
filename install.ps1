#Requires -Version 5.1
<#
.SYNOPSIS
    Installer for colab-llm on Windows (AMD64 / ARM64).
.EXAMPLE
    irm https://raw.githubusercontent.com/lukavtz/colab-llm/main/install.ps1 | iex
.EXAMPLE
    & ([scriptblock]::Create((irm https://raw.githubusercontent.com/lukavtz/colab-llm/main/install.ps1))) -Version v0.2.2
#>
param(
    [string]$Version = "latest",
    [string]$InstallDir = "$env:LOCALAPPDATA\colab-llm\bin",
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"
$Repo = "lukavtz/colab-llm"
$BinName = "colab-llm.exe"

function Write-Banner {
    Write-Host ""
    Write-Host "   ______      __      __       __    __    __  ___" -ForegroundColor Cyan
    Write-Host "  / ____/___  / /___ _/ /_     / /   / /   /  |/  /" -ForegroundColor Cyan
    Write-Host " / /   / __ \/ / __ ``/ __ \   / /   / /   / /|_/ / " -ForegroundColor Magenta
    Write-Host "/ /___/ /_/ / / /_/ / /_/ /  / /___/ /___/ /  / /  " -ForegroundColor Magenta
    Write-Host "\____/\____/_/\__,_/_.___/  /_____/_____/_/  /_/   " -ForegroundColor Cyan
    Write-Host "  One-button LLM & Image Studio orchestrator for Google Colab" -ForegroundColor DarkGray
    Write-Host ""
}

function Write-Step($msg) { Write-Host "  > $msg" -ForegroundColor Cyan }
function Write-Ok($msg)   { Write-Host "  [OK] $msg" -ForegroundColor Green }
function Write-Warn($msg) { Write-Host "  [!] $msg" -ForegroundColor Yellow }

Write-Banner

if ($Uninstall) {
    $Target = Join-Path $InstallDir $BinName
    if (Test-Path $Target) {
        Remove-Item -Force $Target
        Write-Ok "Removed $Target"
    } else {
        Write-Warn "Not found at $Target"
    }
    exit 0
}

# Detect Windows architecture (AMD64 / ARM64)
try {
    $RawArch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
} catch {
    $RawArch = $env:PROCESSOR_ARCHITECTURE
}

switch -Regex ($RawArch) {
    "^(X64|AMD64)$" {
        $Arch = "x86_64"
        $ArchLabel = "amd64 (x86_64)"
    }
    "^(Arm64|ARM64)$" {
        $Arch = "arm64"
        $ArchLabel = "arm64 (aarch64)"
    }
    default {
        throw "Unsupported Windows architecture: $RawArch (supported: AMD64, ARM64)"
    }
}

$AssetName = "colab-llm-windows-$Arch.zip"

# Ensure TLS 1.2+ on Windows PowerShell 5.1
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

if ($Version -eq "latest") {
    Write-Step "Checking latest release on github.com/$Repo..."
    $Headers = @{
        "Accept"     = "application/vnd.github+json"
        "User-Agent" = "colab-llm-installer"
    }
    $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers $Headers
    $Tag = $Release.tag_name
    if (-not $Tag) {
        throw "Could not determine latest release tag from GitHub API."
    }
} else {
    $Tag = $Version
}

$DownloadUrl = "https://github.com/$Repo/releases/download/$Tag/$AssetName"
$TargetPath = Join-Path $InstallDir $BinName

Write-Host "  +------------------------------------------------------+" -ForegroundColor DarkGray
Write-Host ("  | System  : {0,-42} |" -f "Windows / $ArchLabel") -ForegroundColor DarkGray
Write-Host ("  | Version : {0,-42} |" -f $Tag) -ForegroundColor DarkGray
Write-Host ("  | Archive : {0,-42} |" -f $AssetName) -ForegroundColor DarkGray
Write-Host ("  | Target  : {0,-42} |" -f $TargetPath) -ForegroundColor DarkGray
Write-Host "  +------------------------------------------------------+" -ForegroundColor DarkGray
Write-Host ""

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("colab-llm-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TmpDir | Out-Null

try {
    $ZipPath = Join-Path $TmpDir $AssetName
    Write-Step "Downloading $Tag (windows-$Arch)..."
    Invoke-WebRequest -Uri $DownloadUrl -OutFile $ZipPath -UseBasicParsing

    Write-Step "Extracting archive..."
    Expand-Archive -Path $ZipPath -DestinationPath $TmpDir -Force

    $ExtractedBin = Join-Path $TmpDir $BinName
    if (-not (Test-Path $ExtractedBin)) {
        throw "Binary '$BinName' not found inside archive."
    }

    Write-Step "Installing to $TargetPath..."
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -Force $ExtractedBin $TargetPath

    # Add InstallDir to User PATH if missing
    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $PathParts = @()
    if ($UserPath) {
        $PathParts = $UserPath -split ";" | Where-Object { $_ -ne "" }
    }
    if ($PathParts -notcontains $InstallDir) {
        $NewPath = (@($PathParts) + $InstallDir) -join ";"
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        $env:Path = "$env:Path;$InstallDir"
        Write-Ok "Added $InstallDir to your User PATH"
    }

    $InstalledVer = & $TargetPath --version 2>$null
    if (-not $InstalledVer) { $InstalledVer = "colab-llm $Tag" }
    Write-Ok "Installed: $InstalledVer"

    Write-Host ""
    Write-Host "  Ready! Restart your terminal and run: colab-llm" -ForegroundColor Green
    Write-Host "  Note: google-colab-cli supports Linux & macOS. For full Colab deploy" -ForegroundColor DarkYellow
    Write-Host "        on Windows, run the Linux installer inside WSL2." -ForegroundColor DarkYellow
    Write-Host "  Update anytime with: colab-llm update" -ForegroundColor DarkGray
    Write-Host ""
} finally {
    if (Test-Path $TmpDir) {
        Remove-Item -Recurse -Force $TmpDir -ErrorAction SilentlyContinue
    }
}
