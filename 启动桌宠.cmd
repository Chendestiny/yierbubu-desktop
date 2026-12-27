@echo off
chcp 65001 >nul
cd /d "%~dp0"
if not exist "target\release\yierbubu-desktop.exe" (
  echo 未找到可执行文件，请先运行 构建.cmd 进行编译。
  pause
  exit /b 1
)
start "" "target\release\yierbubu-desktop.exe"