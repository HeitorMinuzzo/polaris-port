@echo off
rem polaris-port: jogar com as sombras distantes sem os desenhos de mesh (-ShadowMesh far, do Vodka Legacy): as duas
rem cascatas mais perto ficam inteiras, as de longe so com o que nao e mesh. Para mais FPS, keep=1 (so a mais perto).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 -ShadowMesh far %*
pause
