@echo off
rem polaris-port: latencia. A cada 10 s, no maximo 2 frames nossos ficam na fila da placa, ou nenhum limite (o do
rem Windows, uns 3). Com a placa no limite, cada frame na fila e um frame inteiro de atraso (~135 ms, 11 dez).
rem Fique uns 5 minutos parado e depois andando; o log diz quanto fps o limite custa e quantos frames havia na fila.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 -AbPresents %*
pause
