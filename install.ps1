# oturumcu installer for Windows.
#   irm https://raw.githubusercontent.com/EnsPzr/oturumcu/main/install.ps1 | iex
# Options (environment variables):
#   OTURUMCU_INSTALL_DIR  where to put oturumcu.exe (default: %LOCALAPPDATA%\Programs\oturumcu)
#   OTURUMCU_VERSION      release tag to install, e.g. v0.1.0 (default: latest)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$repo = 'EnsPzr/oturumcu'
$isArm = ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') -or ($env:PROCESSOR_ARCHITEW6432 -eq 'ARM64')
$arch = if ($isArm) { 'aarch64' } else { 'x86_64' }
$asset = "oturumcu-$arch-pc-windows-msvc.zip"
$version = if ($env:OTURUMCU_VERSION) { $env:OTURUMCU_VERSION } else { 'latest' }
$base = if ($version -eq 'latest') { "https://github.com/$repo/releases/latest/download" } else { "https://github.com/$repo/releases/download/$version" }
$dir = if ($env:OTURUMCU_INSTALL_DIR) { $env:OTURUMCU_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\oturumcu' }

$tmp = Join-Path ([IO.Path]::GetTempPath()) ('oturumcu-' + [Guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "  Downloading $asset..."
    $zip = Join-Path $tmp $asset
    Invoke-WebRequest -Uri "$base/$asset" -OutFile $zip -UseBasicParsing

    $sumFile = "$zip.sha256"
    $haveSum = $true
    try { Invoke-WebRequest -Uri "$base/$asset.sha256" -OutFile $sumFile -UseBasicParsing } catch { $haveSum = $false }
    if ($haveSum) {
        $expected = ((Get-Content $sumFile -Raw).Trim() -split '\s+')[0].ToLower()
        $actual = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
        if ($expected -ne $actual) { throw 'Checksum mismatch' }
        Write-Host '  Checksum OK.'
    }

    Expand-Archive -Path $zip -DestinationPath $tmp -Force
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    Copy-Item (Join-Path $tmp 'oturumcu.exe') (Join-Path $dir 'oturumcu.exe') -Force
    Write-Host "  Installed: $dir\oturumcu.exe"

    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not $userPath) { $userPath = '' }
    if (-not (($userPath -split ';') -contains $dir)) {
        $newPath = if ($userPath) { $userPath.TrimEnd(';') + ';' + $dir } else { $dir }
        [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
        $env:Path += ";$dir"
        Write-Host "  Added $dir to your PATH. Open a new terminal if 'oturumcu' is not found."
    }
    Write-Host '  Run: oturumcu'
}
finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
