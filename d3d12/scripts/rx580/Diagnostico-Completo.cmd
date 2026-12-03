@echo off
rem polaris-port: full device-removed data (a text per command): slower and it uses much RAM, but the log
rem names the exact command the GPU stopped at.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -Dred full %*
pause
