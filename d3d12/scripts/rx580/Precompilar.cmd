@echo off
rem polaris-port: translate the shaders and make the pipelines earlier runs used, then stop (no game).
rem With -Wave32Shared, as the Teste-* launchers run: run it after each update, before playing, and the first
rem minutes of play no longer stall on the driver compiling (some pipelines take seconds each).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Wave32Shared -PrecompileOnly %*
pause
