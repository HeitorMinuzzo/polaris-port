@echo off
rem polaris-port: detailed models drawn only to 50 m (-LodMetres 50; -Patches low alone gives 97 m), held for the
rem whole run. Lower-detail models and their pop come nearer; fewer draws for the CPU to prepare. Like Teste-Wave32.cmd
rem otherwise (-Wave32Shared).
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -LodMetres 50 %*
pause
