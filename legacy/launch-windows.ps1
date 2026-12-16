$ErrorActionPreference = 'SilentlyContinue'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$port = 17420
$url = "http://127.0.0.1:$port"

# 1. Start local Studio server silently if not already listening
$up = $false
try {
  $null = Invoke-RestMethod "$url/api/replays" -TimeoutSec 1
  $up = $true
} catch {}

if (-not $up) {
  $node = (Get-Command node -ErrorAction SilentlyContinue).Source
  if (-not $node -and (Test-Path 'C:\Program Files\nodejs\node.exe')) { $node = 'C:\Program Files\nodejs\node.exe' }
  if (-not $node) {
    Add-Type -AssemblyName PresentationFramework
    [System.Windows.MessageBox]::Show("Node.js introuvable. Lance d'abord INSTALL_WINDOWS.bat !", "DoW4 Replay Studio")
    exit 1
  }
  Start-Process -FilePath $node -ArgumentList "`"$root\server\index.mjs`"","--web","--port=$port" -WindowStyle Hidden
  for ($i = 0; $i -lt 25; $i++) {
    Start-Sleep -Milliseconds 250
    try {
      $null = Invoke-RestMethod "$url/api/replays" -TimeoutSec 1
      $up = $true
      break
    } catch {}
  }
}

# 2. Open dedicated standalone app window (zero browser tabs / zero address bar)
$browsers = @(
  "$env:ProgramFiles (x86)\Microsoft\Edge\Application\msedge.exe",
  "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe",
  "$env:ProgramFiles\Google\Chrome\Application\chrome.exe",
  "$env:ProgramFiles (x86)\Google\Chrome\Application\chrome.exe",
  "$env:LOCALAPPDATA\Google\Chrome\Application\chrome.exe",
  "$env:ProgramFiles\BraveSoftware\Brave-Browser\Application\brave.exe"
)
$appBrowser = $browsers | Where-Object { Test-Path $_ } | Select-Object -First 1

if ($appBrowser) {
  Start-Process -FilePath $appBrowser -ArgumentList "--app=$url","--window-size=1280,840"
} else {
  Start-Process $url
}
