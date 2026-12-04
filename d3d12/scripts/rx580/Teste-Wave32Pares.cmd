@echo off
rem polaris-port: compute programs of several console waves of 32 (TAA2U's resolve, the water, ...) run two to a host wave
rem of 64, each keeping its wave operations to its own 32 lanes, as on the console (-Wave32Pairs). The first start
rem translates every shader again.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Pairs %*
pause
