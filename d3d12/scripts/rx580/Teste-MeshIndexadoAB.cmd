@echo off
rem polaris-port: o mesh indexado (-MeshIndexed) contra o normal numa rodada so: a cada 10 s os desenhos
rem emulados trocam entre indexado e normal (-AbIndexed), no mesmo lugar. Fique parado uns 10 minutos no mundo.
rem Se algo sumir ou esticar em metade do tempo, e o indexado.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -AbIndexed %*
pause
