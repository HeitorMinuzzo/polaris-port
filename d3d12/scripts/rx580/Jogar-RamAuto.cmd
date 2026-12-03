@echo off
rem polaris-port: the same start with the RAM budget on (LEONIDA_RAM_MB=auto). On an RX 580 the GPU hung
rem twice right after it squeezed the game to 4 GB: compare with Jogar.cmd.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Ram auto %*
pause
