@echo off
rem polaris-port: the same start with a log file and breadcrumbs (which list and command the card stopped at).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -Dred light %*
pause
