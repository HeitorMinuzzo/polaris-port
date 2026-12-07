@echo off
rem polaris-port: o quanto custam na placa as sombras de personagens nas luzes de lampada (grupo lampskin, uns
rem 70 ms no Teste-MedirPlaca, 47 so do f0c7efd2aceb2aaa) e o espelho (grupo mirror, uns 16 ms), numa rodada so:
rem a cada 10 s um, o outro, os dois ou nenhum ficam de fora (-AbSkip). Fique parado uns 10 minutos onde a luz
rem e o espelho aparecem. A imagem fica errada nos trechos sem eles: repare no que some.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -AbSkip lampskin,mirror %*
pause
