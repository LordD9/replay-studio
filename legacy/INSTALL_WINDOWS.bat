@echo off
chcp 65001 >nul
title Installation — DoW4 Replay Studio
echo ============================================================
echo   DoW4 Replay Studio — Installation Windows (1-clic)
echo ============================================================
echo.

set "ROOT=%~dp0"
if "%ROOT:~-1%"=="\" set "ROOT=%ROOT:~0,-1%"

:: 1. Check Node.js
where node >nul 2>&1
if errorlevel 1 (
  if exist "C:\Program Files\nodejs\node.exe" (
    set "PATH=C:\Program Files\nodejs;%PATH%"
  ) else (
    echo [1/4] Node.js non detecte. Installation via winget...
    winget install --id OpenJS.NodeJS.LTS -e --accept-source-agreements --accept-package-agreements
    set "PATH=C:\Program Files\nodejs;%PATH%"
  )
)
echo [1/4] Node.js OK.

:: 2. Check FFmpeg
where ffmpeg >nul 2>&1
if errorlevel 1 (
  echo [2/4] FFmpeg non detecte. Installation via winget...
  winget install --id Gyan.FFmpeg -e --accept-source-agreements --accept-package-agreements
)
echo [2/4] FFmpeg OK.

:: 3. Install npm dependencies
echo [3/4] Installation des dependances serveur...
pushd "%ROOT%\server"
if not exist "node_modules" (
  call npm install --omit=dev
)
popd

:: 4. Create Desktop Shortcut for standalone window
echo [4/5] Creation du raccourci Bureau (fenetre dediee)...
powershell -NoProfile -ExecutionPolicy Bypass -Command "$ws = New-Object -ComObject WScript.Shell; $lnk = $ws.CreateShortcut([Environment]::GetFolderPath('Desktop') + '\DoW4 Replay Studio.lnk'); $lnk.TargetPath = 'wscript.exe'; $lnk.Arguments = '\"' + '%ROOT%\LANCER_STUDIO.vbs' + '\"'; $lnk.WorkingDirectory = '%ROOT%'; $lnk.IconLocation = 'shell32.dll,24'; $lnk.Description = 'DoW4 Replay Studio (Fenetre dediee)'; $lnk.Save()"

:: 5. Auto-install Antigravity plugin if Antigravity is detected
set "AGY_CFG=%USERPROFILE%\.gemini\config"
set "AGY_PLUG=%AGY_CFG%\plugins\dow4-replay-studio"
if exist "%AGY_CFG%" (
  if /i not "%ROOT%"=="%AGY_PLUG%" (
    echo [5/5] Antigravity detecte ! Installation automatique de l'extension...
    if not exist "%AGY_CFG%\plugins" mkdir "%AGY_CFG%\plugins"
    robocopy "%ROOT%" "%AGY_PLUG%" /E /NFL /NDL /NJH /NJS /NC /NS >nul
    echo       Extension installee dans %AGY_PLUG% (pont temps reel actif !).
  ) else (
    echo [5/5] Extension Antigravity deja en place !
  )
) else (
  echo [5/5] Antigravity non detecte (mode Fenetre Bureau + Gemini/ChatGPT pret !).
)

echo.
echo ============================================================
echo   INSTALLATION TERMINEE !
echo   - Double-clique sur "DoW4 Replay Studio" sur ton Bureau
echo     pour ouvrir la fenetre dediee (pont direct avec Antigravity
echo     des que le panneau DoW4 Studio est ouvert).
echo   - Optionnel (Auto-Record PvP NVIDIA) :
echo     lance recorder\install-autorecord.ps1
echo ============================================================
echo.
set /p RUNNOW="Lancer DoW4 Replay Studio maintenant ? (O/N) : "
if /i "%RUNNOW%"=="O" start "" wscript.exe "%ROOT%\LANCER_STUDIO.vbs"
if /i "%RUNNOW%"=="Y" start "" wscript.exe "%ROOT%\LANCER_STUDIO.vbs"
