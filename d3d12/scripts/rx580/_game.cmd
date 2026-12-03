@echo off
rem polaris-port: the path of your copy's executable, kept in game-path.txt beside this file (never committed).
rem The first start asks for it.
set "POLARIS_GAME="
if exist "%~dp0game-path.txt" set /p POLARIS_GAME=<"%~dp0game-path.txt"
if defined POLARIS_GAME if exist "%POLARIS_GAME%" goto :eof
echo Caminho do executavel da sua copia do jogo (ex.: D:\Jogos\Jogo\game.exe):
set /p "POLARIS_GAME=> "
if defined POLARIS_GAME set POLARIS_GAME=%POLARIS_GAME:"=%
if defined POLARIS_GAME if exist "%POLARIS_GAME%" goto save
echo Nao encontrei esse arquivo.
set "POLARIS_GAME="
goto :eof
:save
>"%~dp0game-path.txt" echo %POLARIS_GAME%
