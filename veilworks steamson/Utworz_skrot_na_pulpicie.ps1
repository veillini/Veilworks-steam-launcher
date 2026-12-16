$ErrorActionPreference = "Stop"
$exe = Join-Path $PSScriptRoot "target\release\veilworks-steam.exe"
if (-not (Test-Path $exe)) {
    Write-Host "Najpierw skompiluj: cargo build --release" -ForegroundColor Yellow
    exit 1
}
$desktop = [Environment]::GetFolderPath("Desktop")
$shortcutPath = Join-Path $desktop "Veilworks Steam.lnk"
$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut($shortcutPath)
$shortcut.TargetPath = $exe
$shortcut.WorkingDirectory = Split-Path $exe
$shortcut.IconLocation = "$exe,0"
$shortcut.Description = "Veilworks Steam - lubie femboyow"
$shortcut.Save()
Write-Host "Gotowe! Skrot Veilworks Steam z ikona kota jest na pulpicie."
