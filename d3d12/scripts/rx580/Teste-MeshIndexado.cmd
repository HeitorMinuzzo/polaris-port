@echo off
rem polaris-port: the emulated mesh programs drawn indexed where the pixel shader allows it (-MeshIndexed): the
rem vertex shader runs once a vertex. Compare the frame rate with Teste-Wave32.cmd in the same place
rem (docs\plan-mesh-emulation.md, step 3). Like Teste-Wave32.cmd otherwise.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -MeshIndexed %*
pause
