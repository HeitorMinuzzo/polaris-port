@echo off
rem polaris-port: compute programs of several console waves of 32 run two to a host wave of 64 (a test for the black world:
rem TAA2U's resolve is one of them). The picture may be wrong in places. The first start translates every shader again.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared %*
pause
