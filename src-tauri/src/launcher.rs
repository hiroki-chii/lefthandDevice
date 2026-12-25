//! アプリ起動の安全性検証・引数分割・起動処理・ファイル選択ダイアログ
//! シェル（cmd.exe / PowerShell）を一切経由せず、許可拡張子（.exe / .lnk）のみを安全に起動する

use crate::config::MAX_APP_ARGS_LEN;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

/// 最大起動引数個数
const MAX_LAUNCH_ARGS: usize = 16;

/// 検証済みアプリ起動ターゲットの種別
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTargetKind {
    Executable,
    Shortcut,
}

/// 検証済みアプリ起動ターゲット
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedAppTarget {
    pub path: PathBuf,
    pub kind: AppTargetKind,
}

/// 前後空白と前後一致するダブルクォートを取り除く
fn strip_matching_quotes(raw: &str) -> &str {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].trim()
    } else {
        trimmed
    }
}

/// アプリパスを厳格に検証する（UNC・URLスキーム・パストラバーサル・危険拡張子を拒否）
pub fn validate_app_path(raw: &str) -> Result<ValidatedAppTarget, String> {
    if raw.chars().any(|c| matches!(c, '\0' | '\r' | '\n')) {
        return Err("アプリパスに使用できない制御文字が含まれています。".to_string());
    }

    let cleaned = strip_matching_quotes(raw);
    if cleaned.is_empty() {
        return Err("起動するアプリのパスを指定してください。".to_string());
    }

    // UNCパス・デバイスパスの拒否（SMB認証情報漏洩・リモート実行防止）
    if cleaned.starts_with("\\\\") || cleaned.starts_with("//") {
        return Err("ネットワークパスやデバイスパスはセキュリティ上指定できません。".to_string());
    }

    // Windows絶対ドライブパス（例: C:\... または C:/...）のみ許可し、URLスキーム等を拒否
    let bytes = cleaned.as_bytes();
    let has_drive_prefix = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/');
    if !has_drive_prefix {
        return Err(
            "ローカルの絶対パス（例: C:\\Windows\\System32\\notepad.exe）を指定してください。"
                .to_string(),
        );
    }
    if cleaned[2..].contains(':') {
        return Err("アプリパスに不正なコロンが含まれています。".to_string());
    }

    let path = PathBuf::from(cleaned);

    // パストラバーサル（..）を拒否
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("アプリパスに「..」を含めることはできません。".to_string());
    }

    // 拡張子ホワイトリスト（.exe / .lnk のみ許可）
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let kind = match ext.as_str() {
        "exe" => AppTargetKind::Executable,
        "lnk" => AppTargetKind::Shortcut,
        _ => {
            return Err(
                "起動できるファイルは実行ファイル（.exe）またはショートカット（.lnk）のみです。"
                    .to_string(),
            );
        }
    };

    Ok(ValidatedAppTarget { path, kind })
}

/// 起動引数をダブルクォート対応で安全にトークン分割する（シェル非経由で Command::args に渡す前提）
pub fn parse_launch_args(raw: &str) -> Result<Vec<String>, String> {
    if raw.chars().any(|c| matches!(c, '\0' | '\r' | '\n')) {
        return Err("起動引数に使用できない制御文字が含まれています。".to_string());
    }
    if raw.chars().count() > MAX_APP_ARGS_LEN {
        return Err(format!(
            "起動引数が長すぎます（{}文字以内にしてください）。",
            MAX_APP_ARGS_LEN
        ));
    }

    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut token_started = false;
    let mut chars = trimmed.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                token_started = true;
            }
            '\\' if in_quotes => {
                // クォート内の \" のみリテラルのダブルクォートとして扱う
                if matches!(chars.peek(), Some('"')) {
                    current.push('"');
                    let _ = chars.next();
                } else {
                    current.push('\\');
                }
                token_started = true;
            }
            c if c.is_whitespace() && !in_quotes => {
                if token_started {
                    args.push(std::mem::take(&mut current));
                    token_started = false;
                    if args.len() > MAX_LAUNCH_ARGS {
                        return Err(format!(
                            "起動引数は最大{}個まで指定できます。",
                            MAX_LAUNCH_ARGS
                        ));
                    }
                }
            }
            c => {
                current.push(c);
                token_started = true;
            }
        }
    }

    if in_quotes {
        return Err("起動引数のダブルクォートが閉じられていません。".to_string());
    }

    if token_started {
        args.push(current);
        if args.len() > MAX_LAUNCH_ARGS {
            return Err(format!(
                "起動引数は最大{}個まで指定できます。",
                MAX_LAUNCH_ARGS
            ));
        }
    }

    Ok(args)
}

/// 検証済みのアプリを安全に起動する（シェル非経由）
pub fn launch_app(path: &str, args: &str) -> Result<(), String> {
    let target = validate_app_path(path)?;
    if !target.path.is_file() {
        return Err("指定されたアプリファイルが見つかりません。パスを確認してください。".to_string());
    }

    match target.kind {
        AppTargetKind::Executable => {
            let parsed_args = parse_launch_args(args)?;
            let mut cmd = Command::new(&target.path);
            cmd.args(&parsed_args);
            if let Some(parent) = target.path.parent() {
                if parent.is_dir() {
                    cmd.current_dir(parent);
                }
            }
            cmd.spawn()
                .map(|_| ())
                .map_err(|_| "アプリを起動できませんでした。ファイルや実行権限をご確認ください。".to_string())
        }
        AppTargetKind::Shortcut => launch_shortcut(&target.path),
    }
}

#[cfg(target_os = "windows")]
fn launch_shortcut(path: &Path) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let mut wide_path: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide_path.push(0);

    let wide_dir: Option<Vec<u16>> = path.parent().filter(|p| p.is_dir()).map(|p| {
        let mut buf: Vec<u16> = OsStr::new(p).encode_wide().collect();
        buf.push(0);
        buf
    });
    let dir_ptr = wide_dir
        .as_ref()
        .map(|b| PCWSTR(b.as_ptr()))
        .unwrap_or(PCWSTR::null());

    let ret = unsafe {
        ShellExecuteW(
            HWND::default(),
            w!("open"),
            PCWSTR(wide_path.as_ptr()),
            PCWSTR::null(),
            dir_ptr,
            SW_SHOWNORMAL,
        )
    };
    if (ret.0 as isize) > 32 {
        Ok(())
    } else {
        Err("ショートカットを起動できませんでした。リンク先が存在するかご確認ください。".to_string())
    }
}

#[cfg(not(target_os = "windows"))]
fn launch_shortcut(_path: &Path) -> Result<(), String> {
    Err("ショートカット起動は Windows 環境でのみ利用できます。".to_string())
}

/// Windows標準のファイル選択ダイアログで .exe / .lnk を選択する
#[cfg(target_os = "windows")]
pub fn pick_app_file_dialog(owner_hwnd: Option<isize>) -> Result<Option<String>, String> {
    use std::ffi::OsString;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStringExt;
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Controls::Dialogs::{
        CommDlgExtendedError, GetOpenFileNameW, OPENFILENAMEW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR,
        OFN_PATHMUSTEXIST,
    };

    let filter: Vec<u16> =
        "アプリケーション (*.exe;*.lnk)\0*.exe;*.lnk\0実行ファイル (*.exe)\0*.exe\0ショートカット (*.lnk)\0*.lnk\0\0"
            .encode_utf16()
            .collect();
    let title: Vec<u16> = "起動するアプリを選択\0".encode_utf16().collect();
    let mut file_buf = vec![0u16; 1024];

    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner_hwnd
            .map(|h| HWND(h as *mut _))
            .unwrap_or(HWND::default()),
        lpstrFilter: PCWSTR(filter.as_ptr()),
        nFilterIndex: 1,
        lpstrFile: PWSTR(file_buf.as_mut_ptr()),
        nMaxFile: file_buf.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };

    let ok = unsafe { GetOpenFileNameW(&mut ofn) }.as_bool();
    if !ok {
        let err = unsafe { CommDlgExtendedError() };
        if err.0 == 0 {
            // ユーザーキャンセル
            return Ok(None);
        }
        return Err("ファイル選択ダイアログを開けませんでした。パスを直接入力してください。".to_string());
    }

    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    let selected = OsString::from_wide(&file_buf[..end])
        .to_string_lossy()
        .into_owned();
    if selected.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(selected))
    }
}

#[cfg(not(target_os = "windows"))]
pub fn pick_app_file_dialog(_owner_hwnd: Option<isize>) -> Result<Option<String>, String> {
    Err("ファイル選択ダイアログは Windows 環境でのみ利用できます。".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_app_path_accepts_exe_and_lnk() {
        let exe = validate_app_path(r"C:\Windows\System32\notepad.exe").unwrap();
        assert_eq!(exe.kind, AppTargetKind::Executable);

        let quoted = validate_app_path(r#"  "C:\Program Files\App\tool.EXE"  "#).unwrap();
        assert_eq!(quoted.kind, AppTargetKind::Executable);
        assert_eq!(quoted.path, PathBuf::from(r"C:\Program Files\App\tool.EXE"));

        let lnk = validate_app_path(r"C:\Users\demo\Desktop\MyApp.lnk").unwrap();
        assert_eq!(lnk.kind, AppTargetKind::Shortcut);
    }

    #[test]
    fn test_validate_app_path_rejects_unsafe_inputs() {
        // 空・制御文字
        assert!(validate_app_path("").is_err());
        assert!(validate_app_path("   ").is_err());
        assert!(validate_app_path("C:\\Windows\\notepad.exe\0").is_err());
        assert!(validate_app_path("C:\\Windows\\notepad.exe\n").is_err());

        // UNC・デバイスパス
        assert!(validate_app_path(r"\\server\share\app.exe").is_err());
        assert!(validate_app_path(r"//server/share/app.exe").is_err());
        assert!(validate_app_path(r"\\?\C:\Windows\notepad.exe").is_err());

        // URLスキーム・相対パス・余分なコロン
        assert!(validate_app_path("https://example.com/app.exe").is_err());
        assert!(validate_app_path("file:///C:/Windows/notepad.exe").is_err());
        assert!(validate_app_path("ms-settings:display").is_err());
        assert!(validate_app_path(r"notepad.exe").is_err());
        assert!(validate_app_path(r"C:\temp\a:b.exe").is_err());

        // パストラバーサル
        assert!(validate_app_path(r"C:\Windows\..\Windows\System32\notepad.exe").is_err());

        // 許可外拡張子（スクリプト・管理ツール）
        assert!(validate_app_path(r"C:\Scripts\run.bat").is_err());
        assert!(validate_app_path(r"C:\Scripts\run.cmd").is_err());
        assert!(validate_app_path(r"C:\Scripts\run.ps1").is_err());
        assert!(validate_app_path(r"C:\Scripts\run.vbs").is_err());
        assert!(validate_app_path(r"C:\Scripts\run.js").is_err());
        assert!(validate_app_path(r"C:\Windows\System32\services.msc").is_err());
    }

    #[test]
    fn test_parse_launch_args() {
        assert_eq!(parse_launch_args("").unwrap(), Vec::<String>::new());
        assert_eq!(parse_launch_args("   ").unwrap(), Vec::<String>::new());
        assert_eq!(
            parse_launch_args(r#"--profile "Work Profile" "C:\My Docs\a.txt""#).unwrap(),
            vec!["--profile", "Work Profile", r"C:\My Docs\a.txt"]
        );
        // シェルメタ文字は解釈されず単なるリテラル引数として渡される
        assert_eq!(
            parse_launch_args(r#"foo&calc |whoami;echo"#).unwrap(),
            vec!["foo&calc", "|whoami;echo"]
        );
        // クォート内のエスケープ引用符
        assert_eq!(
            parse_launch_args(r#""hello \"world\"""#).unwrap(),
            vec![r#"hello "world""#]
        );
        // 閉じクォート不足・制御文字は拒否
        assert!(parse_launch_args(r#""unclosed arg"#).is_err());
        assert!(parse_launch_args("a\nb").is_err());
        assert!(parse_launch_args("a\0b").is_err());
        // 引数個数上限超過
        let too_many = (0..17).map(|i| i.to_string()).collect::<Vec<_>>().join(" ");
        assert!(parse_launch_args(&too_many).is_err());
    }
}
