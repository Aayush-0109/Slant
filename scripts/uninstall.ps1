$ErrorActionPreference = 'Continue'
Get-Process slant -ErrorAction SilentlyContinue | Stop-Process -Force
$lnk = Join-Path ([Environment]::GetFolderPath('Startup')) 'slant-hotkey.lnk'
if (Test-Path $lnk) {
    Remove-Item $lnk -Force
    Write-Host "[OK] Removed startup shortcut: $lnk" -ForegroundColor Green
} else {
    Write-Host "[INFO] No startup shortcut found." -ForegroundColor DarkGray
}
Write-Host "[DONE] slant stopped and auto-start removed. You can now delete this folder safely." -ForegroundColor Green