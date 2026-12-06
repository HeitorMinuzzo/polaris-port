@echo off
rem polaris-port: a frame waits at most 8 ms for shaders being made (-ShaderWaitMs 8, after larp-amd) instead of
rem 10 s: fewer hitches when new things come into view; they then show up a moment later. Like Teste-Wave32.cmd
rem otherwise.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -ShaderWaitMs 8 %*
pause
