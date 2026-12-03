@echo off
rem polaris-port: o quanto os passes de "resolve" dos raios custam na placa, numa rodada so: a cada 10 s eles saem ou
rem voltam (-AbRtResolve). Fique parado no mundo uns 10 minutos. Blocos magenta na metade do tempo sao esperados.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -AbRtResolve %*
pause
