@echo off
rem polaris-port: o custo da placa acompanha quantos objetos sao desenhados (3.500 desenhos: ~135 ms; 5.000: ~235 ms,
rem 11 dez), nao os pixels. Aqui, a cada 20 s, os objetos pequenos somem bem mais cedo (-AbDetail cull: limite 1,
rem o do jogo, e 16). Fique parado uns 5 minutos no mesmo lugar e repare no que some de perto.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 -AbDetail cull %*
pause
