@echo off
rem polaris-port: grava UM frame do jogo para eu medir a placa sem o jogo (leonida replay, docs\replay.md).
rem 1. Abra por aqui e entre no mundo. Espere ficar liso e pare num lugar tipico (rua, carros, pessoas).
rem 2. Sem mexer em nada, rode Gravar-Agora.cmd (Alt+Tab ou outro monitor). O jogo congela alguns segundos.
rem 3. Quando voltar a andar, pode fechar. A gravacao (uns 9 GB) fica em E:\Leonida\captures.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 -Record %*
pause
