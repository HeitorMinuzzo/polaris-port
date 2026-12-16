@echo off
rem polaris-port: a medida de comparacao do Teste-SemEfeitos. As mesmas opcoes, sem cortar nada. Rode este
rem primeiro: a primeira partida depois de uma atualizacao traduz os shaders de novo (demora para carregar).
rem Espere o jogo ficar liso, fique parado uns 3 minutos num lugar que voce consiga repetir, e feche.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 %*
pause
