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
python tools\package_release.py
if errorlevel 1 (
  echo 打包失败，请确认已安装 Python。
  pause
  exit /b 1
)
echo 发布包已生成：output\yierbubu-desktop-win64.zip
pause