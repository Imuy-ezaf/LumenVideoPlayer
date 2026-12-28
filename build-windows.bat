@echo off
cd /d "%~dp0"
where cargo >nul 2>nul || (echo Rust is not installed. Get it from https://rustup.rs then run this again. & pause & exit /b 1)
cargo build --release || (echo. & echo Build failed. Copy the errors above and send them back. & pause & exit /b 1)
if not exist dist mkdir dist
copy /y target\release\lumen.exe dist\ >nul
if exist libmpv-2.dll copy /y libmpv-2.dll dist\ >nul
if not exist dist\libmpv-2.dll echo Now put libmpv-2.dll into the dist folder. See README.md.
echo Done: dist\lumen.exe
pause
