<#
Installe le watcher PvP Auto-Record + Telemetry Archiver au demarrage de Windows (invisible, 0 token).
Portable : fonctionne sur n'importe quel PC Windows 10/11 !
#>
$ErrorActionPreference = 'Stop'
$vbs = Join-Path $PSScriptRoot 'launch-hidden.vbs'
$startup = [Environment]::GetFolderPath('Startup')
$lnkPath = Join-Path $startup 'DoW4-AutoRecord.lnk'

# Stop any older DoW4 auto-record powershell process
Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match 'auto-record\.ps1' } | ForEach-Object {
    Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue
    Write-Output "Stopped old auto-record PID $($_.ProcessId)"
}

# Create Startup shortcut
$wsh = New-Object -ComObject WScript.Shell
$sc = $wsh.CreateShortcut($lnkPath)
$sc.TargetPath = 'wscript.exe'
$sc.Arguments = "//B `"$vbs`""
$sc.WorkingDirectory = $PSScriptRoot
$sc.Description = 'DoW4 PvP Auto-Record & Telemetry Archiver v2.0'
$sc.Save()
Write-Output "Installed Startup shortcut -> $lnkPath"

# Launch detached via WMI so it survives shell exit
$cmd = "wscript.exe //B `"$vbs`""
$res = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cmd }
Write-Output "Started detached auto-record v2.0 (ReturnValue=$($res.ReturnValue))"
