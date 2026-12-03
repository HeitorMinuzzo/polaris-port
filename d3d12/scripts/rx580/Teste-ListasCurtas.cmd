@echo off
rem polaris-port: command allocators taken anew every 5 s instead of 30 (less of the memory shared with the card).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -TrimS 5 %*
pause
