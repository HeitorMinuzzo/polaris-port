@echo off
rem polaris-port: a resolucao interna pode descer ate 360 linhas (saida 1280x720, -Lowest 360: metade da
rem altura). O Teste-OnyxLow mantinha o piso em 540 linhas, por isso nao mudou o fps: este mostra se os
rem pixels pesam na placa. Compare com o Jogar.cmd no mesmo lugar; a imagem fica mais borrada.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 %*
pause
