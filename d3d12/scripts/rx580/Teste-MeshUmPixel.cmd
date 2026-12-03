@echo off
rem polaris-port: mesh draws run their shaders but rasterise one pixel (a test for GPU hangs: one that goes away came from their pixels).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -Dred light -MeshOnePixel %*
pause
