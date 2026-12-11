@echo off
rem polaris-port: the same start with the RAM budget on (LEONIDA_RAM_MB=auto). On an RX 580 the GPU hung
rem twice right after it squeezed the game to 4 GB: compare with Jogar.cmd.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
rem Detail distance 50 m by default (the detail A/B of 7 Dec: about +35% fps against 1000 m); a -LodMetres
rem of your own wins, e.g. -LodMetres off.
set "POLARIS_LOD=-LodMetres 50"
echo.%* | findstr /i /c:"LodMetres" >nul && set "POLARIS_LOD="
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -ScratchFloor -Wave32Shared -Ram auto %POLARIS_LOD% %*
pause
