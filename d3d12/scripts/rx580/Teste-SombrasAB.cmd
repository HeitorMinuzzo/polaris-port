@echo off
rem polaris-port: as sombras distantes sem os desenhos de mesh (-ShadowMesh far, do Vodka Legacy) contra com eles,
rem numa rodada so: a cada 10 s troca (-AbShadowMesh). Fique parado uns 5 minutos num lugar aberto, de dia.
rem O log tem uma linha "A/B phase" por fase: compare os ms por frame das duas. Se sombras ao longe somem e voltam, e isso.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 -AbShadowMesh %*
pause
