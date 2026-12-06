@echo off
rem polaris-port: pixel programs read a descriptor index that is the same in every lane as one value for the
rem wave (-HeapFirstLane, after larp-amd). Compare the frame rate with Teste-Wave32.cmd in the same place. The first
rem start translates every pixel shader again. Like Teste-Wave32.cmd otherwise.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -HeapFirstLane %*
pause
