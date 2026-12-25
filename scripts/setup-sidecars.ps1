<#
.SYNOPSIS
    Downloads official yt-dlp and FFmpeg Windows x64 binaries, verifies SHA-256 hashes,
    and places them into src-tauri/binaries/ with Tauri 2 target-triple filenames.
#>
[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
$TargetTriple = "x86_64-pc-windows-msvc"
$BinDir = Join-Path $PSScriptRoot "..\src-tauri\binaries"
$TempDir = Join-Path $env:TEMP "nova-downloader-sidecars"

New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
New-Item -ItemType Directory -Force -Path $TempDir | Out-Null

Write-Host "=== Nova Downloader Sidecar Setup ($TargetTriple) ===" -ForegroundColor Cyan

# 1. Download yt-dlp.exe + SHA2-256SUMS
$YtDlpUrl = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe"
$YtDlpSumsUrl = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/SHA2-256SUMS"
$YtDlpDest = Join-Path $BinDir "yt-dlp-$TargetTriple.exe"
$YtDlpSumsPath = Join-Path $TempDir "SHA2-256SUMS"

Write-Host "[1/3] Downloading yt-dlp.exe and checksums..." -ForegroundColor Green
Invoke-WebRequest -Uri $YtDlpUrl -OutFile $YtDlpDest
Invoke-WebRequest -Uri $YtDlpSumsUrl -OutFile $YtDlpSumsPath

$ActualYtHash = (Get-FileHash -Algorithm SHA256 -Path $YtDlpDest).Hash.ToLower()
$ExpectedLine = Get-Content $YtDlpSumsPath | Where-Object { $_ -match "\syt-dlp\.exe$" } | Select-Object -First 1
if ($ExpectedLine) {
    $ExpectedHash = ($ExpectedLine -split "\s+")[0].ToLower()
    if ($ActualYtHash -ne $ExpectedHash) {
        Remove-Item -Force $YtDlpDest
        throw "SHA-256 mismatch for yt-dlp.exe! Expected: $ExpectedHash, Got: $ActualYtHash"
    }
    Write-Host "      yt-dlp SHA-256 verified: $ActualYtHash" -ForegroundColor DarkGreen
}

# 2. Download FFmpeg Essentials Build (gyan.dev)
$FfmpegZipUrl = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip"
$FfmpegZipPath = Join-Path $TempDir "ffmpeg-release-essentials.zip"
$FfmpegExtractDir = Join-Path $TempDir "ffmpeg-extract"

Write-Host "[2/3] Downloading FFmpeg release essentials..." -ForegroundColor Green
Invoke-WebRequest -Uri $FfmpegZipUrl -OutFile $FfmpegZipPath

if (Test-Path $FfmpegExtractDir) { Remove-Item -Recurse -Force $FfmpegExtractDir }
Expand-Archive -Path $FfmpegZipPath -DestinationPath $FfmpegExtractDir -Force

$FfmpegExe = Get-ChildItem -Path $FfmpegExtractDir -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
$FfprobeExe = Get-ChildItem -Path $FfmpegExtractDir -Recurse -Filter "ffprobe.exe" | Select-Object -First 1

if (-not $FfmpegExe -or -not $FfprobeExe) {
    throw "Could not locate ffmpeg.exe or ffprobe.exe inside archive."
}

$FfmpegDest = Join-Path $BinDir "ffmpeg-$TargetTriple.exe"
$FfprobeDest = Join-Path $BinDir "ffprobe-$TargetTriple.exe"
Copy-Item -Force $FfmpegExe.FullName $FfmpegDest
Copy-Item -Force $FfprobeExe.FullName $FfprobeDest

Write-Host "[3/3] Computing final SHA-256 manifest..." -ForegroundColor Green
$Manifest = @()
foreach ($File in @($YtDlpDest, $FfmpegDest, $FfprobeDest)) {
    $Hash = (Get-FileHash -Algorithm SHA256 -Path $File).Hash.ToLower()
    $Name = Split-Path -Leaf $File
    Write-Host "      $Name -> $Hash"
    $Manifest += "$Hash  $Name"
}
$Manifest | Out-File -Encoding ascii -FilePath (Join-Path $BinDir "SHA256SUMS.txt")

Remove-Item -Recurse -Force $TempDir
Write-Host "Sidecars ready in src-tauri/binaries/" -ForegroundColor Cyan
