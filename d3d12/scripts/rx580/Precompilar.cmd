@echo off
rem polaris-port: translate the shaders and make the pipelines earlier runs used, then stop (no game).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -PrecompileOnly %*
pause
