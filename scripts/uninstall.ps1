$ErrorActionPreference = 'Continue'
Get-Process slant -ErrorAction SilentlyContinue | Stop-Process -Force
$autoStartRemoved = $true
if (Get-ScheduledTask -TaskName 'Slant' -ErrorAction SilentlyContinue) {
    try {
        Unregister-ScheduledTask -TaskName 'Slant' -Confirm:$false -ErrorAction Stop
        Write-Host "[OK] Removed sign-in task: Slant" -ForegroundColor Green
    } catch {
        $autoStartRemoved = $false
        Write-Host "[WARN] Could not remove the sign-in task 'Slant': $_" -ForegroundColor Yellow
    }
}
$lnk = Join-Path ([Environment]::GetFolderPath('Startup')) 'slant-hotkey.lnk'
if (Test-Path $lnk) {
    Remove-Item $lnk -Force
    Write-Host "[OK] Removed startup shortcut: $lnk" -ForegroundColor Green
}
if ($autoStartRemoved) {
    Write-Host "[DONE] slant stopped and auto-start removed. You can now delete this folder safely." -ForegroundColor Green
}