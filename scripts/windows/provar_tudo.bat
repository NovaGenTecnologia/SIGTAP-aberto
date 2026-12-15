@echo off
rem Roteiro unico de prova com dados reais. Veja provar_tudo.ps1. Opcoes: -Ufs MS -Pular rede,janela -Somente compilar,testes -SemPausa
setlocal
chcp 65001 >nul
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0provar_tudo.ps1" %*
exit /b %errorlevel%
