@echo off
rem polaris-port: as quatro opcoes trazidas do OnyxLow juntas: saida 1280x720, metade dos pedestres, transito
rem some alem de 30 m, todos os reflexos de espelho cortados e texturas de no maximo 1024. Compare o fps com o
rem Jogar.cmd no mesmo lugar. Cada uma tambem vale sozinha (Jogar.cmd -Output 1280x720, -Peds 50, ...).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Peds 50 -TrafficMetres 30 -NoReflections -TextureMax 1024 %*
pause
