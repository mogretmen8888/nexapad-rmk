@echo off
cd /d "%~dp0"
set "ISCC="
for %%D in ("%ProgramFiles%" "%ProgramFiles(x86)%" "%LocalAppData%\Programs") do (
  if exist "%%~D\Inno Setup 7\ISCC.exe" set "ISCC=%%~D\Inno Setup 7\ISCC.exe"
)
if not defined ISCC (
  echo Inno Setup 7 bulunamadi.
  echo NexapadRMK.iss dosyasini Inno Setup ile acip F9 tusuna bas.
  pause
  exit /b 1
)
if not exist "nexapad-rmk.exe" (
  echo Dosyalar eksik. Once zip dosyasini tamamen bir klasore cikar.
  pause
  exit /b 1
)
"%ISCC%" "NexapadRMK.iss"
if errorlevel 1 (
  echo.
  echo Olusturulamadi. Bu penceredeki yazinin ekran goruntusunu al.
  pause
  exit /b 1
)
echo.
echo Hazir: Cikti klasorundeki NexapadRMK-Kurulum-1.18.10.exe
explorer "%~dp0Cikti"
pause
