@echo off
rem polaris-port: windows of title memory given to the card without copies (LEONIDA_INPLACE=1; experimental: less RAM).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -InPlace %*
pause
