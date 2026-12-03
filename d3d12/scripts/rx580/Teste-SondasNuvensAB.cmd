@echo off
rem polaris-port: o quanto custam na placa o preparo dos raios das sondas de tela (39f0e9aeb156a61c, 19 ms no
rem Teste-MedirPlaca) e as nuvens e a neblina (grupo fog, uns 18 ms), numa rodada so: a cada 10 s um, o outro, os dois
rem ou nenhum ficam de fora (-AbSkip). Fique parado no mundo uns 10 minutos. A imagem fica errada nos trechos sem eles.
call "%~dp0_game.cmd"
if not defined POLARIS_GAME (pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\play-polaris.ps1" -Exe "%POLARIS_GAME%" -Log -ScratchFloor -Wave32Shared -Skip bvhskin,killfx -AbSkip 39f0e9aeb156a61c,fog %*
pause
