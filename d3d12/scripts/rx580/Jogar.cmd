@echo off
rem polaris-port: start the game with the RX 580 settings (play-polaris.ps1). Extra options go after the name,
rem e.g. Jogar.cmd -Log -NoBvhBuild
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
rem Detail distance 50 m by default (the detail A/B of 7 Dec: about +35% fps against 1000 m); a -LodMetres
rem of your own wins, e.g. -LodMetres off.
set "POLARIS_LOD=-LodMetres 50"
echo.%* | findstr /i /c:"LodMetres" >nul && set "POLARIS_LOD="
rem -ScratchFloor -Wave32Shared as every Teste-*.cmd: without them the picture stayed black on the RX 580 (10 Dec;
rem the frames ran, about 7 fps, with nothing shown).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -ScratchFloor -Wave32Shared %POLARIS_LOD% %*
pause
