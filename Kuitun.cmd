@echo off
setlocal
set "shot=%~f1"
if not defined shot set "shot=crates\native\shots\kuitun-drive.json"
pushd "%~dp0" || exit /b 1
if not exist "%shot%" (
    echo Camera file not found: "%shot%"
    popd
    pause
    exit /b 1
)
cargo run --locked --release -p terrain-lab --features gui -- gui "crates\native\kuitun.json" "%shot%"
set "status=%errorlevel%"
popd
if not "%status%"=="0" pause
exit /b %status%
