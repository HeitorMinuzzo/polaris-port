@echo off
rem polaris-port: the setup of Teste-Wave32.cmd, and where each frame's time goes (-Measure: timelines, the card's own
rem time and a profile of the runtime's threads). Stay in the world until the window says; slower than a usual run.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -Measure %*
pause
