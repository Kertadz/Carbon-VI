@echo off
setlocal EnableExtensions DisableDelayedExpansion
chcp 65001 >nul
rem Suspect strips inherited engine variables. Use its one-run CLI override.
set "launcher="
set "check="
if /i "%~1"=="--check" set "check=1"
if not "%~2"=="" exit /b 2
if not exist "%~dp0..\CarbonVI.asi" goto incomplete
if not exist "%~dp0VISE\vise_core.dll" goto incomplete
if not exist "%~dp0VISE\plugins\carbon_vi.asi" goto incomplete
if not exist "%~dp0VISE\plugins\vise-luau.asi" goto incomplete
if exist "%~dp0..\CarbonVI-Light.asi" goto conflict
if not defined check if not "%~1"=="" (
    if /i not "%~nx1"=="Suspect-Launcher.exe" goto missing
    set "launcher=%~f1"
)
if not defined launcher if exist "%USERPROFILE%\Desktop\Suspect-Launcher.exe" set "launcher=%USERPROFILE%\Desktop\Suspect-Launcher.exe"
if not defined launcher if defined OneDrive if exist "%OneDrive%\Desktop\Suspect-Launcher.exe" set "launcher=%OneDrive%\Desktop\Suspect-Launcher.exe"
if not defined launcher goto missing
if not exist "%launcher%" goto missing
if defined check (
    echo "%launcher%" --play --set SUSPECT_TTAS_SPINFIX=0
    exit /b 0
)
"%SystemRoot%\System32\tasklist.exe" /fo csv /nh | "%SystemRoot%\System32\findstr.exe" /i /l /c:"Suspect-Launcher.exe" /c:"suspect-classic.exe" /c:"suspect-native.exe" >nul
if not errorlevel 1 goto busy
echo Suspect Classic - Carbon VI. Режим совместимости на один запуск.
for %%I in ("%launcher%") do set "folder=%%~dpI."
start "" /D "%folder%" "%launcher%" --play --set SUSPECT_TTAS_SPINFIX=0
if errorlevel 1 goto missing
exit /b 0
:busy
echo Закрой игру и Suspect Launcher, включая значок в трее. Close the game and launcher.
goto failed
:missing
echo Перетащи Suspect-Launcher.exe на этот файл. Drag Suspect-Launcher.exe onto this file.
goto failed
:incomplete
echo Распакуй полный архив Portable в mods. Extract one complete Portable ZIP into mods.
goto failed
:conflict
echo Отключи CarbonVI-Light.asi перед запуском. Disable CarbonVI-Light.asi first.
:failed
if not defined check pause
exit /b 1
