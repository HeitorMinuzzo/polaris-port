@echo off
rem polaris-port: the setup of Teste-Wave32.cmd, with every command of the card timed (-CardTiming): the log lists what the
rem card's time goes to. Much slower than a usual run, and it takes more memory.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -CardTiming %*
pause
