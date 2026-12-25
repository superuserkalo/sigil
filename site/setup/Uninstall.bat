@echo off
if not exist "%~dp0setup\setup.ps1" (
  echo Extract the whole zip first, then run this again.
  pause
  exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup\setup.ps1" -Uninstall %*
