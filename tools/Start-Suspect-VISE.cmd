@echo off
setlocal EnableExtensions DisableDelayedExpansion
chcp 65001 >nul
rem Use the same executable and play argument as the stock Suspect shortcut.
set "folder=%USERPROFILE%\Desktop"
set "launcher=%folder%\Suspect-Launcher.exe"
if not exist "%launcher%" goto missing
if not exist "%~dp0VISE\vise_core.dll" goto missing
if not exist "%~dp0VISE\plugins\carbon_vi.asi" goto missing
if not exist "%~dp0..\CarbonVI.asi" goto missing
rem Suspect Classic 3.1.0 optimizes the UI lock that VISE must verify.
rem Local to this process and its children. The normal shortcut is unchanged.
set "SUSPECT_TTAS_SPINFIX=0"
if /i "%~1"=="--check" (
    echo Launcher "%launcher%" --play
    echo SUSPECT_TTAS_SPINFIX=%SUSPECT_TTAS_SPINFIX%
    exit /b 0
)
if not "%~1"=="" exit /b 2
"%SystemRoot%\System32\tasklist.exe" /fo csv /nh | "%SystemRoot%\System32\findstr.exe" /i /l /c:"Suspect-Launcher.exe" /c:"suspect-classic.exe" /c:"suspect-native.exe" >nul
if not errorlevel 1 goto busy
start "" /D "%folder%" "%launcher%" --play
if errorlevel 1 goto missing
exit /b 0

:busy
echo Сначала закрой игру и Suspect Launcher, в том числе в трее.
echo Затем открой этот файл ещё раз.
pause
exit /b 1

:missing
echo Проверь установку Carbon VI в mods и наличие Suspect-Launcher.exe на рабочем столе.
if /i not "%~1"=="--check" pause
exit /b 1
