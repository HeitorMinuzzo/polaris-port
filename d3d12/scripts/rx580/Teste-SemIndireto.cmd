@echo off
rem polaris-port: mesh emulation on, its indirect executions off (a test for GPU hangs).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -Dred light -NoEmuIndirect %*
pause
