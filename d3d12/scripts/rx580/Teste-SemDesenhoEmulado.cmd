@echo off
rem polaris-port: mesh emulation computes but does not draw (a test for GPU hangs: one that stays is the compute side's).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -Dred light -NoEmuDraw %*
pause
