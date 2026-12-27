@echo off
chcp 65001 >nul
cd /d "%~dp0"
if exist "E:\rust\toolchain\bin\cargo.exe" set "PATH=E:\rust\toolchain\bin;%PATH%"
cargo build --release
if errorlevel 1 (
  echo 编译失败，请检查 Rust 工具链是否已安装并在 PATH 中。
  pause
  exit /b 1
)
set "ISCC=%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" set "ISCC=C:\Program Files (x86)\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" set "ISCC=C:\Program Files\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" (
  echo 未找到 Inno Setup 6，请先安装：winget install JRSoftware.InnoSetup
  pause
  exit /b 1
)
"%ISCC%" "tools\installer\yierbubu.iss"
if errorlevel 1 (
  echo 安装包编译失败。
  pause
  exit /b 1
)
echo 安装包已生成：output\yierbubu-desktop-setup-v0.3.0.exe
pause