@echo off
rem polaris-port: a distancia de detalhe mais curta. A cada 20 s ela troca entre 50 m (o padrao do Jogar) e 10 m
rem (-AbDetail lod10), e o log diz qual esta valendo ("detail A/B: now"). O custo da placa acompanha os desenhos
rem (11 dez). Fique parado uns 5 minutos olhando uma rua e repare no que fica mais feio a 10 m.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 -AbDetail lod10 %*
pause
