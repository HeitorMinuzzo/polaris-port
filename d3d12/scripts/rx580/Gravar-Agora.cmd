@echo off
rem polaris-port: manda o Gravar-Frame.cmd gravar o frame agora (cria o arquivo "go" da pasta de gravacao).
if not exist "%LOCALAPPDATA%\Leonida\captures" (echo Abra o jogo pelo Gravar-Frame.cmd primeiro. & pause & exit /b 1)
type nul > "%LOCALAPPDATA%\Leonida\captures\go"
echo Gravando. O jogo fica parado alguns segundos; quando voltar a andar, pode fechar.
timeout /t 5 >nul
