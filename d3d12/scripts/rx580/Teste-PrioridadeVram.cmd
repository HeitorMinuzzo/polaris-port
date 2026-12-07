@echo off
rem polaris-port: video memory residency priorities (-ResidencyPriority, after larp): with the card's memory full,
rem Windows evicts read-only textures before render targets. Compare the frame rate and the hitches with
rem Teste-Wave32.cmd in the same place. Like Teste-Wave32.cmd otherwise.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -ResidencyPriority %*
pause
