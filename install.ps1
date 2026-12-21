# Default GitHub repository and binary name (override via params or env vars if needed).
param(
    [string]$Repo = $(if ($env:SCREENWASH_REPO) { $env:SCREENWASH_REPO } else { "ehs22n/screenwash" }),
    [string]$BinName = $(if ($env:SCREENWASH_BIN_NAME) { $env:SCREENWASH_BIN_NAME } else { "screenwash" }),
    [string]$Version = $(if ($env:SCREENWASH_VERSION) { $env:SCREENWASH_VERSION } else { "latest" }),
    [string]$InstallDir = $(if ($env:SCREENWASH_INSTALL_DIR) { $env:SCREENWASH_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\$BinName" })
)

$ErrorActionPreference = "Stop"

if (-not $Repo) {
    throw "Repo cannot be empty."
}

$arch = if ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq [System.Runtime.InteropServices.Architecture]::Arm64) {
    "aarch64-pc-windows-msvc"
} else {
    "x86_64-pc-windows-msvc"
}

if ($Version -eq "latest") {
    $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "$BinName-installer" }
    $tag = $release.tag_name
} else {
    $tag = $Version
}

if (-not $tag) {
    throw "Could not determine release tag for $Repo."
}

$archive = "$BinName-$tag-$arch.zip"
$baseUrl = "https://github.com/$Repo/releases/download/$tag"
$tempDir = Join-Path ([System.IO.Path]::GetTempPath()) ([System.Guid]::NewGuid().ToString())
New-Item -ItemType Directory -Force -Path $tempDir | Out-Null

try {
    $zipPath = Join-Path $tempDir $archive
    Write-Host "Downloading $BinName $tag for $arch..."
    Invoke-WebRequest -Uri "$baseUrl/$archive" -OutFile $zipPath -UseBasicParsing

    try {
        $checksumsPath = Join-Path $tempDir "checksums.txt"
        Invoke-WebRequest -Uri "$baseUrl/checksums.txt" -OutFile $checksumsPath -UseBasicParsing
        $line = Get-Content $checksumsPath | Where-Object { $_ -match "\s+$([regex]::Escape($archive))$" } | Select-Object -First 1
        if ($line) {
            $expected = ($line -split '\s+')[0].ToLower()
            $actual = (Get-FileHash -Algorithm SHA256 $zipPath).Hash.ToLower()
            if ($actual -ne $expected) {
                throw "Checksum mismatch for $archive (expected $expected, got $actual)."
            }
            Write-Host "Checksum verified."
        }
    } catch [System.Net.WebException] {
        Write-Warning "checksums.txt not found; skipping checksum verification."
    }

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Expand-Archive -Path $zipPath -DestinationPath $InstallDir -Force

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $segments = @()
    if ($userPath) { $segments = $userPath -split ';' | Where-Object { $_ } }
    if ($segments -notcontains $InstallDir) {
        $newPath = (@($segments) + $InstallDir) -join ';'
        [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
        $env:Path = "$env:Path;$InstallDir"
        Write-Host "Added $InstallDir to your User PATH (restart terminal if needed)."
    }

    Write-Host "Installed $BinName $tag to $InstallDir\$BinName.exe"
    Write-Host "Run: $BinName --party"
} finally {
    Remove-Item -Recurse -Force $tempDir -ErrorAction SilentlyContinue
}
