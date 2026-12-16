@echo off
rem polaris-port: os cortes trazidos do VODKA (16 dez): sem distorcao de calor (-NoHeatHaze), sem profundidade de
rem campo (-NoDepthOfField) e texturas um nivel menores (-MipBias 1). Rode depois do Teste-Base.cmd, no mesmo
rem lugar, parado uns 3 minutos. O log diz quantos shaders e samplers mudaram.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 -NoHeatHaze -NoDepthOfField -MipBias 1 %*
pause
