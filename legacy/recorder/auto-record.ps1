<#
DoW4 Auto-Record & Telemetry Archiver v2.0 (0 token IA, portable, multi-factions)
- Surveille Player.log automatiquement via %USERPROFILE%
- Filtre automatiquement : enregistre UNIQUEMENT le PvP multijoueur (ignore Campagne & IA pure!)
- Pilote NVIDIA Overlay via http://127.0.0.1:13508/mcp
- À la fin de chaque match PvP, extrait et sauvegarde automatiquement le bloc Player.log du match
  dans <TelemetryDir>\<timestamp>_<sessionId>.log avant que le jeu ne l'écrase au prochain boot !
#>
param(
    [string]$TelemetryDir = "$env:USERPROFILE\.dow4-replay-studio\telemetry",
    [string]$LogOut       = "$env:USERPROFILE\.dow4-replay-studio\auto-record.log",
    [string]$ArchiveDrive = ''
)

$ErrorActionPreference = 'Continue'
$LogPath = "$env:USERPROFILE\AppData\LocalLow\KingArt GmbH\DawnOfWar4\Player.log"
$McpUrl  = 'http://127.0.0.1:13508/mcp'

New-Item -ItemType Directory -Force -Path $TelemetryDir | Out-Null
New-Item -ItemType Directory -Force -Path (Split-Path $LogOut -Parent) | Out-Null

function Write-Log([string]$msg) {
    $line = "[{0}] {1}" -f (Get-Date -Format 'yyyy-MM-dd HH:mm:ss'), $msg
    Add-Content -Path $LogOut -Value $line -Encoding UTF8 -ErrorAction SilentlyContinue
}

function Invoke-NvRecord([bool]$Enable) {
    try {
        $hdr = @{ 'Accept' = 'application/json, text/event-stream'; 'Content-Type' = 'application/json' }
        $init = '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"dow4-autorecord","version":"2.0"}}}'
        $r1 = Invoke-WebRequest -Uri $McpUrl -Method Post -Headers $hdr -Body $init -UseBasicParsing -TimeoutSec 5
        $sid = $r1.Headers['Mcp-Session-Id']
        if ($sid) { $hdr['Mcp-Session-Id'] = $sid }
        $notif = '{"jsonrpc":"2.0","method":"notifications/initialized"}'
        try { Invoke-WebRequest -Uri $McpUrl -Method Post -Headers $hdr -Body $notif -UseBasicParsing -TimeoutSec 5 | Out-Null } catch {}
        $enStr = if ($Enable) { 'true' } else { 'false' }
        $call = '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"nvapp_overlay_capture","arguments":{"action":"toggle_recording","enable":' + $enStr + '}}}'
        $r2 = Invoke-WebRequest -Uri $McpUrl -Method Post -Headers $hdr -Body $call -UseBasicParsing -TimeoutSec 5
        Write-Log ("NV_RECORD enable={0} -> HTTP {1}" -f $enStr, $r2.StatusCode)
        return $true
    } catch {
        Write-Log ("NV_RECORD ERROR: {0}" -f $_.Exception.Message)
        return $false
    }
}

function Save-MatchTelemetry([long]$startByte, [string]$sessionId) {
    try {
        if (-not (Test-Path $LogPath)) { return }
        $fs = [IO.File]::Open($LogPath, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
        $safeStart = [Math]::Max(0L, $startByte)
        $fs.Seek($safeStart, [IO.SeekOrigin]::Begin) | Out-Null
        $sr = New-Object IO.StreamReader($fs)
        $slice = $sr.ReadToEnd()
        $sr.Close(); $fs.Close()

        # Keep only telemetry lines (keeps archived match logs tiny ~30-80 KB!)
        $lines = $slice -split "`r?`n"
        $outLines = New-Object System.Collections.Generic.List[string]
        for ($i = 0; $i -lt $lines.Count; $i++) {
            if ($lines[$i] -match 'Telemetry Event sent:') {
                $outLines.Add($lines[$i])
                if ($i + 1 -lt $lines.Count) { $outLines.Add($lines[$i + 1]) }
            }
        }
        if ($outLines.Count -gt 0) {
            $stamp = Get-Date -Format 'yyyy-MM-dd_HH-mm-ss'
            $sidTag = if ($sessionId) { $sessionId } else { 'match' }
            $dst = Join-Path $TelemetryDir ("${stamp}_${sidTag}.log")
            Set-Content -Path $dst -Value ($outLines -join "`r`n") -Encoding UTF8
            Write-Log ("TELEMETRY_SAVED: {0} ({1} lines)" -f $dst, $outLines.Count)
        }
    } catch {
        Write-Log ("TELEMETRY_SAVE_ERR: {0}" -f $_.Exception.Message)
    }
}

Write-Log "=== Auto-record v2.0 (PvP-only + Telemetry Archiver) demarre (PID=$PID) ==="
$pos = if (Test-Path $LogPath) { (Get-Item $LogPath).Length } else { 0 }
$recording = $false
$isPvpMatch = $false
$currentSessionId = ''
$matchStartByte = $pos
$expectGameStartedJson = $false

while ($true) {
    Start-Sleep -Seconds 1
    if (-not (Test-Path $LogPath)) { continue }
    $len = (Get-Item $LogPath).Length
    if ($len -lt $pos) {
        $pos = 0; $recording = $false; $isPvpMatch = $false; $currentSessionId = ''
        Write-Log "Player.log recree (jeu relance)"
    }
    if ($len -eq $pos) { continue }

    $chunkStart = $pos
    try {
        $fs = [IO.File]::Open($LogPath, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
        $fs.Seek($pos, [IO.SeekOrigin]::Begin) | Out-Null
        $sr = New-Object IO.StreamReader($fs)
        $chunk = $sr.ReadToEnd()
        $pos = $fs.Position
        $sr.Close(); $fs.Close()
    } catch { continue }

    foreach ($line in ($chunk -split "`r?`n")) {
        if ($expectGameStartedJson) {
            $expectGameStartedJson = $false
            try {
                $obj = $line.Trim() | ConvertFrom-Json
                $currentSessionId = [string]$obj.GameSessionId
                $players = if ($obj.Players -is [string]) { $obj.Players | ConvertFrom-Json } else { $obj.Players }
                $humans = @($players | Where-Object { -not $_.IsAi }).Count
                if ($humans -ge 2) {
                    $isPvpMatch = $true
                    $matchStartByte = [Math]::Max(0L, $chunkStart - 4096)
                    Write-Log ("PVP_DETECTED: {0} | {1} | {2} humans | sid={3}" -f $obj.MatchConfig, $obj.ScenarioId, $humans, $currentSessionId)
                } else {
                    $isPvpMatch = $false
                    Write-Log ("SKIP_AI_MATCH: only {0} human(s) in {1}" -f $humans, $obj.ScenarioId)
                }
            } catch {
                $isPvpMatch = $true
            }
            continue
        }

        if ($line -match 'Telemetry Event sent:\s*multiplayer_game_started') {
            $expectGameStartedJson = $true
            continue
        }

        if ($line -match 'IsCampaignGame True' -or $line -match 'IsMultiplayer False') {
            $isPvpMatch = $false
            Write-Log ("SKIP_NON_PVP: {0}" -f $line.Trim().Substring(0, [Math]::Min(120, $line.Trim().Length)))
            continue
        }

        if (-not $recording -and $isPvpMatch -and ($line -match 'Entering state:\s*LaunchSequence' -or $line -match 'State Changed to:\s*Ingame\b')) {
            Write-Log ("MATCH_START (PvP): {0}" -f $line.Trim())
            if (Invoke-NvRecord $true) { $recording = $true }
        }
        elseif ($recording -and ($line -match 'Exiting state:\s*MatchResult' -or $line -match 'State Changed to:\s*MainMenu')) {
            Write-Log ("MATCH_END: {0}" -f $line.Trim())
            Invoke-NvRecord $false | Out-Null
            $recording = $false
            Save-MatchTelemetry $matchStartByte $currentSessionId
            $isPvpMatch = $false
            $currentSessionId = ''
        }
    }
}
