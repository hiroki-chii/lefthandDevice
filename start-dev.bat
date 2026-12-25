@echo off
chcp 65001 >nul
rem プロジェクトのルートディレクトリへ移動
cd /d "%~dp0"

rem MSVC（BuildTools）環境を読み込み
if exist "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat" (
    call "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul
) else if exist "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" (
    call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul
)

rem Tauri 開発モードを起動
npm run tauri dev
if errorlevel 1 (
    echo.
    echo 起動中にエラーが発生しました。上記のメッセージを確認してください。
    pause
)
