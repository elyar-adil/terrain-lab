@echo off
cd /d "%~dp0"
cargo build --locked --release -p terrain-lab --features gui
if errorlevel 1 (
    pause
    exit /b 1
)
target\release\terrain-lab.exe gui %*
if errorlevel 1 pause
