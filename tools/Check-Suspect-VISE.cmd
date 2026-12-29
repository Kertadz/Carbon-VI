@echo off
setlocal EnableExtensions DisableDelayedExpansion
chcp 65001 >nul
set "log=%~dp0VISE\vise.log"
set "find=%SystemRoot%\System32\findstr.exe"
if not exist "%log%" goto missing
for %%F in ("%log%") do echo Лог VISE от %%~tF
"%find%" /l /c:"signature mismatch phone.lock" "%log%" >nul && goto conflict
"%find%" /l /c:"game ui phone: ready" "%log%" >nul || goto unavailable
"%find%" /l /c:"Carbon VI: phone app registered, id=" "%log%" >nul || goto pending
echo [READY] VISE зарегистрировал Carbon VI. Открой телефон в игре.
goto done
:conflict
echo [LOCK] VISE отклонил phone.lock. Сетка телефона отключена.
echo Если это новый запуск через Start-Suspect-VISE.cmd, пришли лог VISE.
goto done
:unavailable
echo [UNAVAILABLE] VISE пока не подтвердил готовность телефона.
goto done
:pending
echo [PENDING] Телефон VISE готов, регистрация Carbon VI пока не подтверждена.
"%find%" /l /c:"Carbon VI: phone app registration failed" "%log%"
goto done
:missing
echo [MISSING] Лог VISE ещё не создан.
:done
if /i not "%~1"=="--check" pause
exit /b 0
