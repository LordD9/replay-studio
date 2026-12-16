@echo off
title DoW4 Replay Studio (Mode Web)
cd /d "%~dp0"
if not exist "server\node_modules" (
  echo [DoW4 Studio] Premiere installation des dependances Node...
  pushd server
  call npm install
  popd
)
if not exist "ui\dist\studio.html" (
  echo [DoW4 Studio] Compilation de l'interface...
  node ui\build.mjs
)
echo [DoW4 Studio] Demarrage sur http://127.0.0.1:17420 ...
start "" "http://127.0.0.1:17420"
node server\index.mjs --web
pause
