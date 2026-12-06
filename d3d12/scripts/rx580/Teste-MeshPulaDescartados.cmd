@echo off
rem polaris-port: the vertex shader of the emulated mesh draws skips the reads of culled triangles
rem (-MeshVsSkip). Compare the frame rate with Teste-Wave32.cmd in the same place: a gain says the vertex shader
rem matters (docs\plan-mesh-emulation.md, step 2). Like Teste-Wave32.cmd otherwise.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -MeshVsSkip %*
pause
