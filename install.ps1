$ErrorActionPreference = "Stop"

$Repo = "haverfalat/tracksy"
$Asset = "tracksy-windows-x86_64.zip"
$Url = "https://github.com/$Repo/releases/latest/download/$Asset"
$InstallDir = if ($env:TRACKSY_INSTALL_DIR) { $env:TRACKSY_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "tracksy\bin" }

$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("tracksy-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $Tmp | Out-Null

try {
    $ZipPath = Join-Path $Tmp $Asset
    Write-Host "Downloading $Asset..."
    Invoke-WebRequest -Uri $Url -OutFile $ZipPath
    Expand-Archive -Path $ZipPath -DestinationPath $Tmp -Force

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Move-Item -Path (Join-Path $Tmp "tracksy.exe") -Destination (Join-Path $InstallDir "tracksy.exe") -Force
    Write-Host "Installed tracksy to $(Join-Path $InstallDir 'tracksy.exe')"

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $Entries = if ($UserPath) { $UserPath -split ";" } else { @() }
    if ($Entries -notcontains $InstallDir) {
        $NewPath = if ($UserPath) { "$UserPath;$InstallDir" } else { $InstallDir }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        $env:Path = "$env:Path;$InstallDir"
        Write-Host "Added $InstallDir to your user PATH. Restart your terminal to use 'tracksy'."
    }
} finally {
    Remove-Item -Recurse -Force $Tmp -ErrorAction SilentlyContinue
}
