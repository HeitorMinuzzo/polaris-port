@echo off
rem polaris-port: os passes de sombra e profundidade feitos de mesh gravam e leem so a posicao (-MeshDepthOnly, ideia
rem do Vodka Legacy). Rode depois do Teste-Base.cmd, no mesmo lugar, parado uns 3 minutos, e compare os ms por frame.
rem Se sombras somem ou piscam, e isso. A primeira partida traduz os shaders de novo.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 -Output 1280x720 -Lowest 360 -MeshDepthOnly %*
pause
