@echo off
rem polaris-port: a test of what the detail distance is worth. Every 20 s it swaps between 50 m and 1000 m
rem (-AbDetail lod), said in the log ("detail A/B: now"). Stand still looking at a street for 2 minutes or more:
rem the draws per frame on each side tell whether the distance cuts draws there. Like Teste-Wave32.cmd otherwise.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -AbDetail lod %*
pause
