@echo off
rem polaris-port: start the game with the RX 580 settings (play-polaris.ps1). Extra options go after the name,
rem e.g. Jogar.cmd -Log -ScratchFloor -NoBvhBuild
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" %*
pause
