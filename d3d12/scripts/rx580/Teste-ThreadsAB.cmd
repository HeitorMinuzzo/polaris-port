@echo off
rem polaris-port: a CPU do PC (6 nucleos) estava no limite e a placa esperava pelo jogo uns 35 ms por frame
rem (10 dez). Aqui, a cada 10 s, 3 das 6 threads que traduzem os comandos do jogo dormem (-AbThreads 3), para
rem ver se sobra nucleo para o jogo. Fique parado uns 5 minutos no mesmo lugar; a imagem nao muda.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 -AbThreads 3 %*
pause
