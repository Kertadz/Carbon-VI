@echo off
setlocal EnableExtensions DisableDelayedExpansion
chcp 65001 >nul
set "log=%~dp0VISE\vise.log"
if not exist "%~dp0Check-Carbon-VI.exe" goto missing
if exist "%log%" for %%F in ("%log%") do echo Лог VISE / VISE log   %%~tF
"%~dp0Check-Carbon-VI.exe" --phone
goto done
:missing
echo [MISSING] Распакуйте Check-Carbon-VI.exe из архива Carbon VI.
:done
if /i not "%~1"=="--check" pause
exit /b 0
