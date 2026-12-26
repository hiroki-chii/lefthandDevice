@echo off
setlocal
chcp 65001 >nul

rem プロジェクトのルートディレクトリへ移動
cd /d "%~dp0"

rem MSVC（BuildTools）環境のパスを検索
set "VCVARS="
if exist "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat" set "VCVARS=C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
if not defined VCVARS if exist "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" set "VCVARS=C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"

if not defined VCVARS (
    echo Visual Studio Build Tools（vcvars64.bat）が見つかりません。
    echo インストール先を確認してください。
    pause
    exit /b 1
)

call "%VCVARS%" >nul
if errorlevel 1 (
    echo MSVC 環境の読み込みに失敗しました。
    pause
    exit /b 1
)

rem Tauri 開発モードを起動（npm.cmd から制御を戻すため call を使用）
call npm run tauri dev
if errorlevel 1 (
    echo.
    echo 起動中にエラーが発生しました。上記のメッセージを確認してください。
    pause
    exit /b 1
)
