@echo off
rem polaris-port: each run of emulated mesh executions has its converters as one dispatch and one by one, in turns
rem of 10 s (-AbJoin, LEONIDA_MESH_EMU_JOIN; after victory-rx580's indirect window). Stand still in one place for a
rem few minutes: the log's "A/B phase" lines give each phase's frame time and the card's busy time. The cable
rem shadows go out and back in turns too (-AbSkip cableshadow). Like Teste-Wave32.cmd otherwise.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -AbSkip cableshadow -AbJoin %*
pause
