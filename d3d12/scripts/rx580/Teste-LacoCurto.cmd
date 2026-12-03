@echo off
rem polaris-port: shader loops cut at 4096 iterations (a test for GPU hangs: one that goes away came from loops run to the limit).
rem The first start translates every shader again: the loading takes longer.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -Dred light -LoopLimit 4096 %*
pause
