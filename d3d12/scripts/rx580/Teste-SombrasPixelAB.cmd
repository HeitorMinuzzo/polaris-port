@echo off
rem polaris-port: o que as sombras de personagens nas luzes de lampada (grupo lampskin) custam nos vertices
rem (o esqueleto calculado de novo para cada luz) e nos pixels: a cada 10 s elas saem ou ficam, e todos os
rem desenhos de mesh desenham um pixel so ou a tela toda (-AbSkip lampskin -AbOnePixel; as 4 combinacoes).
rem Fique parado uns 10 minutos no mesmo lugar do Teste-SombrasEspelhoAB. A imagem fica errada em metade do tempo.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -AbSkip lampskin -AbOnePixel %*
pause
