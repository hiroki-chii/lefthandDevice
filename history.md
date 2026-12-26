# 作業履歴 (history.md)

## 2026-12-24 19:53 — 構成・UIデザイン案の提案

### ユーザー要望
- Bluetoothテンキーを左手デバイス化するアプリを作成したい。
- 開発言語: Rust
- デザイン参考: GeminiのWebアプリ
- 必須機能: Mod-Tap（短押し/長押し切替）
- 今回の依頼: まずは構成案とUIデザイン案を複数提示すること。

### 確認事項
- ワークスペース（`c:\Users\hirok\dev\lefthand-device`）は空であることを確認。
- ローカル環境に以下が導入済みであることを確認。
  - `rustc`: `C:\Users\hirok\.cargo\bin\rustc.exe`
  - `cargo`: `C:\Users\hirok\.cargo\bin\cargo.exe`
  - `node`: `C:\Program Files\nodejs\node.exe`
  - `npm`: `C:\Program Files\nodejs\npm.ps1`
  - `pnpm`: 未導入

### 対応内容
- 実装前に以下を整理して提案。
  - **技術構成（アーキテクチャ）3案**:
    1. Tauri v2（Rustバックエンド + React / TypeScript / Tailwind CSS）【推奨】
    2. Tauri v2 + Leptos / Dioxus（100% フルスタックRust）
    3. Pure Rust ネイティブGUI（`iced` / `egui`）
  - **コア技術設計**:
    - Windowsでの特定Bluetoothテンキー分離方式（`Raw Input` + `WH_KEYBOARD_LL` ハイブリッド方式を推奨、`Interception` ドライバを代替案として比較）
    - Bluetoothテンキー特有の注意点（NumLock対策のスキャンコード識別、スリープ復帰/再接続時の `WM_INPUT_DEVICE_CHANGE` 追従、`00` キー連打仕様）
    - Mod-Tapエンジン設計（Tapping Term、Permissive Hold、Tap/Hold割当、アプリ別プロファイル自動切替）
    - セキュリティ・安全設計（完全オフライン・入力履歴非保存、パニックホットキー、トレイ一時停止、設定ファイル検証、エラーコード非露出）
  - **Gemini Webアプリ風UIデザイン3案**:
    - UI案A: Gemini ワークスペース型（左折りたたみサイドバー + 中央ビジュアルテンキー + 下部フローティング設定バー）【推奨】
    - UI案B: 3ペイン・スタジオ型（左ミニアイコンレール + 中央テンキー + 右詳細インスペクタ）
    - UI案C: ミニマル・クイックコマンド型（ステータスチップ + テンキー + プリセットカード）

### 次のアクション
- ユーザーによる技術構成案・UIデザイン案・想定テンキー配列/用途の選定を待ち、確定後に実装計画およびプロジェクト初期化へ進む。

## 2026-12-24 19:57 — 無限キャンバス形式のUIデザイン案ボード作成

### ユーザー要望
- デザイン案を無限キャンバスで作成してほしい。

### 対応内容
- スタンドアロンHTMLアーティファクト [design-canvas.html](file:///C:/Users/hirok/.gemini/antigravity/brain/f87aa232-21a5-4929-8ed9-3f69804297d3/design-canvas.html) を作成。
- **無限キャンバス機能**:
  - 空白ドラッグ／中ボタンドラッグ／Space＋ドラッグ／1本指タッチでパン移動。
  - ホイール／ピンチズーム（25%〜200%）、連動ドットグリッド背景。
  - 各アートボード上部のヘッダーバーをドラッグして自由配置。
  - 上部フローティングツールバーに各ボードへのジャンプボタン、モック内部の **ライト／ダーク／システム** テーマ切替、ズーム操作を配置。
  - 右下ミニマップ（クリック／ドラッグでカメラ移動）および左下操作ヒントバッジ（折りたたみ可）を搭載。
- **配置した5つのアートボード**:
  1. **UI案A — Gemini ワークスペース型【推奨】**: 折りたたみサイドバー、レイヤー切替、20キー配列、下部フローティング設定バー（Tap/Hold/判定時間/Permissive Holdをリアルタイム編集可能）。
  2. **UI案B — 3ペイン・スタジオ型**: 左ミニアイコンレール、20キー配列、右詳細インスペクタ＆ライブ判定モニター（直近msゲージ・ログ表示）。
  3. **UI案C — ミニマル・クイックコマンド型**: アプリ自動検出チップ、20キーマップ、4種のプリセットカード（クリックでキー配列切替）。
  4. **レスポンシブ（360px）＆分かりやすいエラー表示例**: 狭幅ドロワー・ボトムシート表示、エラーコード非露出の切断／設定読込エラー案内（再スキャン動作付き）。
  5. **Gemini風デザインシステム＆Mod-Tap状態仕様**: カラーパレット、角丸トークン、キーキャップ状態一覧（通常／選択中／Tap発火／Hold進行中／Hold成立／`00`キー注意バッジ）。
- 全アートボードのキーキャップで **長押しによるMod-Tap発火シミュレーション**（進捗バー・Tap/Hold切替）を実装。

### 検証結果
- `design-canvas.html` 内のJavaScript構文チェック（`new Function`）がエラーなし、HTML構造確認（5アートボード、`</body>` 閉じタグ1つ）、`getElementById` 参照55件中欠落0件であることを確認。

### 次のアクション
- ユーザーによるデザイン案・インタラクションの確認と、採用する技術構成・UI案・テンキー配列の選定待ち。

## 2026-12-24 20:16 — 案Aベース・サイバーパンク感排除のクリーン＆マットUIへ刷新

### ユーザー要望
- 案Aをベースに、サイバーパンク感をなくしたデザインにしてほしい。

### 対応内容
- [design-canvas.html](file:///C:/Users/hirok/.gemini/antigravity/brain/f87aa232-21a5-4929-8ed9-3f69804297d3/design-canvas.html) を全面刷新（初期表示テーマはクリーンな印象を確認しやすい「ライト」、ダーク／システムへ切替可）。
- **サイバーパンク感の排除**:
  - 紫〜ピンク系の多色グラデーション（見出し・アイコン・Hold発火・進捗バー・バッジ）を全廃。
  - 青・紫の色付きドロップシャドウによる発光（ネオングロー）を全廃し、面の明度差（Tonal Elevation）と1px境界線のみで階層を表現。
  - 物理テンキーらしいマットなキートップ（白／チャコール＋2px底面リップ）を採用。
  - Mod-Tapフィードバックを単色トナル変化（Tap成立）・3px単色ソリッド進捗バー（Hold進行中）・マットな単色反転（Hold成立）へ変更。
- **再構成した4つのアートボード**:
  1. **案A-1 — Pure Gemini クリーン型【推奨】**: `#FFFFFF` / `#F0F4F9` / `#0B57D0`（ダーク `#131314` / `#1E1F20` / `#A8C7FA`）。折りたたみサイドバー・レイヤー切替・20キー・下部フローティング編集バーがフル動作。
  2. **案A-2 — ウォームニュートラル（文具・紙テイスト）型**: `#FCFBF9` / `#F3F2EE` / `#2F3437`（ダーク `#181817` / `#21211F` / `#E2E4E8`）。青みを抑えた穏やかな紙とインクのトーン。案A-1と同一操作で比較可能。
  3. **レスポンシブ（360px）＆穏やかなエラー表示例（案A-1準拠）**: 狭幅ドロワー・ボトムシート、エラーコード非露出の切断・設定読込案内（再スキャン動作付き）。
  4. **ノン・サイバーパンク設計原則＆キー状態仕様**: Before / After比較、2トーンカラーパレット比較、発光ゼロのキーキャップ6状態仕様。

### 検証結果
- `design-canvas.html` 内のJS構文チェック（`new Function`）エラーなし、ボード数4、`getElementById` 参照17件中欠落0件、禁止した多色グラデーション／色コード（`#9B72CB`, `#D96570`, `rgba(155`, `linear-gradient`）の残存なしを確認。

### 次のアクション
- 案A-1／案A-2のトーン選定、および技術構成（Tauri v2 + React/TS/Tailwind 等）・想定テンキー配列の確定待ち。

## 2026-12-24 20:20 — 案A-2（ウォームニュートラル）＋Tauri v2 アプリ本実装・検証完了

### ユーザー要望
- デザイン案 **A-2（ウォームニュートラル型）** で実装を進める。

### 対応内容
- **技術構成**: Tauri v2（Rustバックエンド + Vite + React 18 + TypeScript + Tailwind CSS v3.4 + `lucide-react`）。
- **作成ファイル構成**:
  - プロジェクト設定・アイコン: `package.json`, `tsconfig.json`, `vite.config.ts`, `tailwind.config.js`, `postcss.config.js`, `index.html`, `.gitignore`, `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/icons/*`（ウォームニュートラル・テンキーデザインのPNG/ICO生成）
  - Rustバックエンド (`src-tauri/src/`):
    - `keycode.rs`: 20キーのスキャンコード＋拡張フラグ(`E0`)識別、アクション文字列パーサー（`None` / `MO(n)` / 修飾キー / ショートカット）
    - `config.rs`: `%APPDATA%\LeftHandNumpad\config.json` 読込・検証（1MB上限・プロファイル上限32・文字列長上限64・判定時間クランプ）・破損時自動バックアップ・アトミック保存。デフォルト4プロファイル×3レイヤー同梱
    - `mod_tap.rs`: Pure Rust Mod-Tapステートマシン（Tapping Term、Permissive Hold、`MO` 一時レイヤー、修飾キー全解放）
    - `win_input.rs`: `Raw Input`（`WM_INPUT` + `WM_INPUT_DEVICE_CHANGE`）＋ `WH_KEYBOARD_LL` ハイブリッド分離、先読みリングバッファ相関、自動検出モード、スリープ復帰追従、`SendInput` マジックタグによるループ防止、フォアグラウンドアプリ監視、緊急解除ホットキー（`Ctrl + Alt + Pause`）
    - `lib.rs` / `main.rs`: IPCコマンド11種、イベント配信、システムトレイ常駐、閉じるボタンでトレイ格納、終了時の修飾キー全解放
  - Reactフロントエンド (`src/`):
    - `index.css`: 案A-2ウォームニュートラルCSS変数（発光・多色グラデゼロ）、マットな物理キーキャップ（2px底面リップ）、3px単色進捗バー
    - `types/config.ts`, `lib/friendlyError.ts`, `lib/tauriApi.ts`, `hooks/useTheme.ts`
    - `components/`: `Sidebar.tsx`（折りたたみ＋モバイルドロワー、プロファイル追加/複製/削除、自動切替アプリ設定、ライト/ダーク/システム切替、一時停止）、`Header.tsx`（レイヤーL0〜L2切替、緊急解除チップ）、`NumpadGrid.tsx`（20キー配列、実機ライブ連動＋画面長押しテスト、`00`キー注意バッジ）、`FloatingEditorBar.tsx`（下部角丸28px編集バー、自動保存）、`DeviceModal.tsx`（自動検出＆デバイス一覧）、`ToastBanner.tsx`（エラーコード非露出の穏やかな案内）
    - `App.tsx`: 全体統合・イベント購読
- **修正事項**:
  - `src-tauri/src/win_input.rs` のフォアグラウンド自動切替箇所における借用エラー（E0502）1件および未使用インポート（`PWSTR`）を解消。

### 検証結果
- `npm install`: 139パッケージ導入完了、脆弱性0件。
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-DptCXRsp.css` 13.65 kB / `dist/assets/index-CHzlk7wX.js` 184.75 kB）。
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`（VS BuildTools 18 の `vcvars64.bat` 経由）: **10 passed / 0 failed**（`keycode` 2件、`config` 2件、`mod_tap` 6件、0.01秒）。
- `cargo build --offline --manifest-path src-tauri/Cargo.toml`: 警告0・エラー0でデバッグバイナリ生成完了（6.20秒）。

### 備考（環境メモ）
- ローカル環境の MSVC は VS BuildTools 18（`C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools`）配下に導入されているため、標準シェルからビルドする際は `vcvars64.bat` を読み込む必要がある。

### 次のアクション
- ユーザー側で実機Bluetoothテンキー接続・起動確認（`vcvars64.bat` 経由で `npm run tauri dev`）を実施してもらい、キー割り当て・配列差異（22キー追加等）・操作感の調整要望があれば対応する。

## 2026-12-24 20:35 — 起動時の `ENOENT package.json` エラー対応・起動バッチ作成

### ユーザー報告
- `npm run tauri dev` 実行時に `ENOENT: open 'C:\Users\hirok\package.json'` が発生。

### 原因と対応内容
- **原因**: カレントディレクトリが `C:\Users\hirok` のままで、プロジェクトフォルダ（`C:\Users\hirok\dev\lefthand-device`）へ移動せずに実行されていたため。
- **対応**: フォルダ移動・VS BuildTools（`vcvars64.bat`）読込・`npm run tauri dev` を自動で行う [start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) を作成。

### 次のアクション
- ユーザーによる `start-dev.bat` 起動および実機Bluetoothテンキーでの動作確認待ち。

## 2026-12-24 20:45 — 接続・稼働中の通常動作を完全停止する2スレッド同期＆全キー遮断対応

### ユーザー要望
- このアプリに接続中は、テンキーの通常の動作を完全に停止してほしい。

### 原因と対応内容
- **これまでの漏れ要因**:
  1. `WM_INPUT` と `WH_KEYBOARD_LL` を同一スレッドで処理していたため、到着順序ズレ時に送信元を特定できず素通しされていた。
  2. 20キー配列外キー（特殊NumLock、`=`、電卓、NumLock OFF時の拡張キー等）を対象テンキー由来でも素通ししていた。
  3. 長押しリピート・KeyUp時の押下中キー追跡および `VKey` フォールバック照合が不足していた。
- **改修内容**:
  - [keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs): `identify_numpad_key(scan_code, is_e0, vk)` を追加。スキャンコード優先に加え、テンキー標準VKおよび NumLock OFF 時のナビゲーションVKフォールバックに対応（単体テスト追加）。
  - [win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs):
    - **2スレッド分離構成**: Raw Input & デバイス着脱監視専用スレッド（スレッドA）と、`WH_KEYBOARD_LL` & タイマー監視専用スレッド（スレッドB）へ分離。
    - **`RawInputMatcher`（`Mutex` + `Condvar`）**: `WM_INPUT` 未着時に最大20ms待機して送信元を確定。照合優先順は `(scan_code, is_e0, is_break)` → `(vkey, is_break)` → `(scan_code, is_break)`。
    - **全キー完全遮断**: 対象テンキー由来と確定した入力（`blocked_keys` によるリピート・KeyUp追跡含む）は、20キー外や未割当キーであっても必ず `LRESULT(1)` を返して通常動作を完全停止。別デバイス（メインキーボード等）と確定した入力は遮断しない。
    - 一時停止（`Ctrl + Alt + Pause` またはUIボタン）・終了時は `blocked_keys` と `RawInputMatcher` をクリアし、修飾キーを全解放。
    - `RawInputMatcher` の単体テスト3件を追加。
  - [Sidebar.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Sidebar.tsx) / [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx) / [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx): 接続中・稼働中の案内を「接続中（通常入力を完全停止）」「接続中：テンキーの通常動作を停止し、Mod-Tap のみ有効です」へ明確化。

### 検証結果
- `npm run build`: エラー0件（`dist/` 更新完了、5.43秒）。
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **14 passed / 0 failed**（既存10件＋新規4件、0.01秒）。
- `cargo build --offline --manifest-path src-tauri/Cargo.toml`: コード警告0・エラー0で完了（9.12秒）。

### 次のアクション
- 起動中のアプリを一度終了し、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動して実機テンキーでの完全遮断を確認してもらう。

## 2026-12-24 20:56 — 接続確認（ライブ診断）機能＆外付けキーボード限定検出の追加

### ユーザー要望
- テンキーがつながっているかどうかを確認する機能を追加してほしい。
- PC本体のキーボードも検出しているが、外付けキーボードのみを検出することは可能か？

### 対応内容
- **外付けキーボードのみの検出・分類** ([win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs)):
  - `ConnectionKind`（`Bluetooth` / `UsbExternal` / `Internal` / `Virtual`）および `classify_and_format_device()` を追加。
  - `ACPI#` / `HID#ACPI` / `HID#MSFT` / `HID#ELAN` / `HID#SYN` / `HID#INT` / `HID#DLLK` / `HID#ITE`（PC本体内蔵）と `ROOT#` / `SWD#` / `RDP_KBD` / `TERMINAL_SERVER`（仮想・リモート）を自動判別・除外。
  - Bluetooth の `00001812`（BLE HID over GATT）/ `00001124`（BT Classic HID）および `VID&` / `PID&` 形式の VID/PID 抽出に対応。
  - 自動検出モードでも `is_external == false`（内蔵・仮想）の押下をスキップし、誤登録を防止。
  - 一覧画面にフィルタ切替（デフォルト：**外付けのみ** / **Bluetoothのみ** / **すべて表示**）と除外件数表示を追加。
- **テンキー接続確認（ライブ診断）機能** ([win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs), [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
  - IPCコマンド `check_device_connection` を追加。OS認識状態・入力監視フック状態・稼働モード・最終キー疎通（メモリ上のみ、ディスク非保存）を診断して分かりやすい日本語メッセージで返却。
  - 対象テンキー押下時に `device-activity` イベントを発行し、接続確認画面を開いたままキーを押すと即座に疎通確認が更新される仕組みを実装。
  - 約5秒間隔の定期自動接続チェックを追加し、`WM_INPUT_DEVICE_CHANGE` を取りこぼすBluetoothスリープ切断にも対応。
- **UI反映** ([DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx), [Sidebar.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Sidebar.tsx), [Header.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Header.tsx), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx)):
  - ヘッダーに接続状態チップ（クリックで接続確認モーダル）、サイドバーのデバイスカードに「接続を確認」ボタンと最終反応表示を追加。
  - モーダル内に4項目のライブ診断パネルとデバイス絞り込みタブを配置。

### 検証結果
- `npm run build`: エラー0件（`dist/` 更新完了、6.60秒）。
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **15 passed / 0 failed**（`test_classify_devices_external_vs_internal` 含む、0.02秒）。
- `cargo build --offline --manifest-path src-tauri/Cargo.toml`: コード警告0・エラー0で完了（5.40秒）。

### 次のアクション
- 起動中のアプリをトレイから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、実機Bluetoothテンキーでの接続確認・フィルタ表示を確認してもらう。

## 2026-12-24 21:15 — ショートカット発動時に元のキーが入力される問題の根本修正

### ユーザー報告
- ショートカットを発動しようとしても、もとのキーが入力されてしまう。

### 根本原因
- Windows 10/11 の `win32k` 仕様により、`WH_KEYBOARD_LL` は `WM_INPUT`（Raw Input）より**先に同期実行**され、フックが戻るまで `WM_INPUT` が配送されない。
- そのためフック内で `WM_INPUT` を20ms待機していた従来の `RawInputMatcher` 方式は常にタイムアウトして `matched_path == None` となり、元キーが素通し（`CallNextHookEx`）されていた。
- さらに `SendInput` 時に `wScan` が `0` のままだったため、一部アプリでショートカット反応が不安定だった。

### 対応内容
- [keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs): `match_numpad_key(scan_code, is_e0, vk, include_shared_keys)` を追加。
  - テンキー固有17キー（`Num`, `/`, `*`, `-`, `+`, `Numpad Enter(E0)`, `0`〜`9`, `.`）を待機0msで厳密判定（`Pause` キー `VK_PAUSE` の誤判定防止含む）。
  - メインキーボードの独立矢印・Home/End/Ins/Del（`is_e0 == true`）、通常Enter（`0x1C, false`）、英字を完全除外。
  - メインキーボードとコードが共通の `BS` / `Tab` はデフォルトOFFで保護（`include_shared_keys` オプションで任意有効化可）。
- [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs): `AppConfig` に `#[serde(default)] pub include_shared_keys: bool`（既定 `false`）を追加。
- [win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs):
  - `RawInputMatcher`（20ms待機）を廃止し、`ll_keyboard_proc` での **0ms 即時遮断 (`LRESULT(1)`) → ショートカット／Mod-Tap 発動** へ変更。
  - `send_vk` で `MapVirtualKeyW(vk, MAPVK_VK_TO_VSC)` により `wScan` を付与。
  - 自動検出（学習モード）を `raw_wnd_proc`（`WM_INPUT` 側）へ移動し、外付けキーボード押下で確実に一発登録されるように改修。
- [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts) / [DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx) / [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx): モーダル内に「`BS / Tab キーも対象に含める`」チェックボックスを追加。

### 検証結果
- `npm run build`: エラー0件（`dist/` 更新完了、5.87秒）。
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **13 passed / 0 failed**（`test_match_numpad_key_protects_main_keyboard` 含む、0.01秒）。
- `cargo build --offline --manifest-path src-tauri/Cargo.toml`: コード警告0・エラー0で完了（6.46秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、実機でのショートカット発動と元キー遮断を確認してもらう。

## 2026-12-24 21:23 — アクティブレイヤー表示の視認性強化

### ユーザー要望
- 設定画面で現在アクティブになっているレイヤーがわかるようにしてほしい。

### 対応内容
- 案A-2（ウォームニュートラル・発光ゼロ）のトーンを維持しつつ、以下の3箇所にアクティブレイヤー表示を追加・強化。
  - [Header.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Header.tsx): アクティブなレイヤータブをマットな単色反転（`--accent` / `--accent-fg`）＋ドット付きに変更。実機 `MO(n)` 長押しによる一時切替中は「一時」バッジを表示。
  - [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx): テンキー直上に `稼働中: Layer X: 〇〇（LX）` のピルバッジを追加（`MO` 一時切替中は `MO一時切替中` として `--accent` / `--accent-fg` で強調、`aria-live="polite"` 対応）。
  - [FloatingEditorBar.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/FloatingEditorBar.tsx): 左端「選択キー」横に `L0` / `L1` / `L2` チップを追加し、編集対象レイヤーを常時明示。
  - [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx): `baseLayer` と `activeLayer` を分離管理し、`isMomentaryLayer` を算出して3コンポーネントへ連携。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-DfrlTbSc.css` 14.28 kB / `dist/assets/index-YbPP22mV.js` 195.03 kB、3.75秒）。

### 次のアクション
- 開発モード起動中であればホットリロードで自動反映（未起動なら [start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) を実行）。実機 `MO(1)` / `MO(2)` 長押し時の表示連動を確認してもらう。

## 2026-12-24 21:36 — 実機テンキー限定のタップテスト＆押下キーのUI自動選択

### ユーザー要望
- タップテストはマウスではなくテンキー側で行うようにしてほしい。
- テンキー側で押したキーをUI側でも選択するようにしてほしい。

### 対応内容
- [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx):
  - マウス／タッチによる長押しテスト処理（`handlePointerDown` / `handlePointerUp` / `ui_` タイマー）を削除し、キーキャップ操作は純粋な `onClick={() => onSelectKey(meta.id)}`（編集キー選択のみ）へ変更。
  - Mod-Tap の進捗バー・Tap/Hold 成立表示・ステータス表示は実機テンキーからの `liveEvent` のみで更新されるように統一。
  - 補助案内文を実機テスト仕様へ更新。
- [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx):
  - `onKeyState` で `ev.phase === 'holding' || ev.phase === 'tap'` を受けた際に `setSelectedKeyId(ev.keyId)` を呼び、実機テンキーで押したキーをUI側でも自動選択（解放時は同時押し解除による意図しない移動防止のため維持）。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-DfrlTbSc.css` 14.28 kB / `dist/assets/index-GSfU7NZQ.js` 194.03 kB、5.50秒）。

### 次のアクション
- 開発モード起動中であればホットリロードで自動反映（未起動なら [start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) を実行）。

## 2026-12-24 21:42 — テンキー押下で選択されない問題への多角対策＆リアルタイム受信診断追加

### ユーザー報告
- テンキーを押してもUI上で選択されない。

### 対応内容
- **接続判定の堅牢化** ([win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs), [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
  - `is_target_device_connected()` を導入し、完全パス一致に加えて再接続・パス変動時の **同一 `VID/PID` 外付けデバイスフォールバック** を追加（単体テスト追加）。
- **薄型・Mac両用テンキー＆共有キー拡張** ([keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs), [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs)):
  - `include_top_row_digits` オプションを追加し、上段数字（`0x02..=0x0B` / `VK_0..9`）を送るテンキーにも対応。
  - `include_shared_keys` 有効時に `BS` / `Tab` に加え非拡張 `Enter`（`0x1C, false`）も対象化。
- **リアルタイム受信診断（ディスク非保存）**:
  - `ll_keyboard_proc` 押下時に `key-debug-event`（`scanCode` / `vkCode` / `isE0` / `active` / `paused` / `deviceConnected` / `hasDevice` / `matchedKeyId`）を発行し、なぜ選択されないか（未登録／一時停止／未接続／対象外コード）をUI上に即座に表示。
- **選択連動＆StrictModeリーク修正** ([App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx), [DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [index.css](file:///c:/Users/hirok/dev/lefthand-device/src/index.css)):
  - `DeviceActivityEvent` に `key_id` を追加し、`onKeyState` と `onDeviceActivity` の両方で `setSelectedKeyId` を更新。
  - React StrictMode における非同期リスナー登録の解除漏れ（リーク）を修正。
  - `.keycap.is-selected` を2pxマット枠＋右上の選択ドット表示へ強化。

### 検証結果
- `npm run build`: エラー0件（`dist/` 更新完了、5.70秒）。
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **14 passed / 0 failed**（`test_is_target_device_connected_vid_pid_fallback` 含む、0.01秒）。
- `cargo build --offline --manifest-path src-tauri/Cargo.toml`: コード警告0・エラー0で完了（5.84秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、テンキー押下時の自動選択または診断行の表示内容を確認してもらう。

## 2026-12-25 08:17 — フック完全ノンブロッキング化＆`Num`キーのレイヤー循環切替対応

### ユーザー報告
- テンキーを押しても選択されない（同じ症状）。
- `Num` を押してもレイヤーが切り替わらない。

### 根本原因と対応内容
1. **フックの同期呼び出しによる遅延・強制解除リスクの根絶** ([win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs)):
   - `WH_KEYBOARD_LL` コールバックと `WM_TIMER` 内で `SendInput` / `app.emit` を直接呼んでいたため、`LowLevelHooksTimeout` やロック競合による遅延・フック解除が起きうる構造だった。
   - 専用ワーカースレッド（`mpsc::channel<WorkerJob>`）を追加し、フック内ではイベント送信をキュー投入のみ（完全ノンブロッキング）へ分離。
   - `SetWindowsHookExW` 失敗時の日本語エラーメッセージを `hook_error` へ記録し、UIへ表示できるように改善。
2. **`Num` キーによるレイヤー切替の修正** ([keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs), [mod_tap.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/mod_tap.rs), [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs), [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
   - 旧デフォルトでは Layer 0 の `num` キーの `tap_action` が `"None"` だったため、単押ししてもレイヤーが切り替わらなかった。
   - `ParsedAction::LayerCycle`（`LAYER_NEXT`: `L0 → L1 → L2 → L0`）および `ParsedAction::LayerToggle`（`TO(0..2)`）を実装。
   - `EngineOutput` / `LayerChangedEvent` に `base_layer` を追加し、固定切替と一時切替 `MO` をUIで正確に区別。
   - `validate_and_sanitize` に旧初期値の `num` キーのみを `LAYER_NEXT` へ自動移行するマイグレーションを追加（ユーザーカスタム設定は保持）。
3. **常設1行ライブ受信インジケーター＆3重選択連動** ([NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx), [types/config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts), [tauriApi.ts](file:///c:/Users/hirok/dev/lefthand-device/src/lib/tauriApi.ts)):
   - スクロール不要なテンキー直上に、フック稼働／停止・`受信OK: [key]`・`scan/vk/E0`・理由・接続設定ボタンを常設表示。
   - `onKeyState` / `onDeviceActivity` / `onKeyDebug` の3経路で確実に `setSelectedKeyId` を更新。
   - `TAP_PRESETS` に `LAYER_NEXT`, `TO(0..2)`、`HOLD_PRESETS` に `TO(0)` を追加。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/` 更新完了、8.88秒）。
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **16 passed / 0 failed**（`test_layer_cycle_and_toggle`, `test_num_key_migration` 含む、0.01秒）。
- `cargo build --offline --manifest-path src-tauri/Cargo.toml`: コード警告0・エラー0で完了（2.10秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、テンキー直上の1行インジケーター表示・押下選択・`Num` レイヤー循環切替を確認してもらう。

## 2026-12-25 08:39 — エレコム TK-TBP020（Bluetooth 3.0）接続判定・WM_INPUTフォールバック・レイヤー同期の根本修正

### ユーザー報告
- テンキーを入力してもUI上でそのキーが選択されない。
- その時にアクティブになっているレイヤーが選択されない。
- テンキーのモデル: エレコム `TK-TBP020`（Bluetooth 3.0 / 20キー）。

### 根本原因と対応内容
1. **Bluetooth 3.0 接続判定・スリープ復帰との不整合解消** ([win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs), [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
   - `classify_and_format_device` で Bluetooth 判定（`00001124` / `00001812`）を内蔵判定より優先し、パス文字列による誤分類を防止。
   - `is_device_match` を導入し、完全一致 → `VID/PID` 一致 → Bluetooth 同士（接続1台時または `VID/PID` 欠落時のHIDクラス一致）のフォールバック照合を統一。
2. **`WM_INPUT` 常時軽量監視フォールバック** ([win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs), [keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs)):
   - 従来の自動検出専用 `handle_wm_input_for_detect` を常時監視 `handle_wm_input` へ発展させ、登録済み外付けテンキーの押下で切断状態を即座に自動回復・パス更新（非同期保存）し、共有キー（`BS`/`Tab`/`Enter`）や一時停止中で素通しされた押下もUI側へ自動反映。
   - 未登録時に外付けテンキーを押した場合は、1行インジケーターからワンクリックで登録できる候補通知を追加。
   - `match_numpad_key` に `VK_CLEAR`（`0x0C`：NumLock OFF 時のテンキー `5`）を追加し、`WM_INPUT` 専用の `identify_numpad_key_with_top_row` を追加。
3. **TK-TBP020 の `NumLock` 長押し仕様への対応** ([config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs)):
   - TK-TBP020 は `NumLock` 約3秒長押しでペアリングモードに入るため、`num` キーの全レイヤー初期値を `tap_action: "LAYER_NEXT"` / `hold_action: "None"`（押下0ms即時循環切替）に変更。
   - `validate_and_sanitize` の旧初期値マイグレーションを `layers[0..3]` すべてに拡張（ユーザーのカスタム割当は保持）。
4. **全経路でのアクティブレイヤー・キー選択同期と起動時レース解消** ([mod_tap.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/mod_tap.rs), [types/config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx)):
   - `EngineStatus` / `KeyStateEvent` / `DeviceActivityEvent` / `KeyDebugEvent` に `active_layer` / `base_layer` を付与し、`ll_keyboard_proc` では Mod-Tap 処理後の確定レイヤーを全イベントへ載せて巻き戻りを防止。
   - `set_active_layer` からも `layer-changed` イベントを配信。
   - `App.tsx` でイベントリスナー登録を完了させてから初期状態を取得する順序に変更し、起動直後の取りこぼしを解消。
   - 常設1行ライブ受信インジケーターに、未登録時の「このテンキーを登録」、共有キー素通し時の「BS/Tab/Enter を対象に含める」、上段数字素通し時の「上段数字を対象に含める」ワンクリックボタンを追加。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-Dc-Fqp0q.css` 14.37 kB / `dist/assets/index-DssCiJbK.js` 201.55 kB、5.51秒）。
- `cargo check --offline --tests --manifest-path src-tauri\Cargo.toml`: エラー0件。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`: **19 passed / 0 failed**（新規3件含む、0.01秒）。
- `cargo build --offline --manifest-path src-tauri\Cargo.toml`: 警告0・エラー0で完了（1.75秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、`TK-TBP020` の押下選択・レイヤー切替を確認してもらう。

## 2026-12-25 08:57 — `Tab` / `BS` 以外が反映されない問題の根本修正（`WM_INPUT` 実測判定＋フック専用スレッド純化＋自動再フック）

### ユーザー報告
- `Num` キーを押してもレイヤーは切り替わらない。
- `Tab` と `BS` キーしか反映されない。

### 根本原因と対応内容
- **原因**: `Tab` / `BS` は共有キー（デフォルトOFF）のため `WM_INPUT` フォールバック経由でUIへ届いた一方、`Num` や数字・演算子キーは `handle_wm_input` の推測スキップ（`ll_already_handled`）で破棄されていたため、`WH_KEYBOARD_LL` 側が未到達・停止した際に一切UI・レイヤーへ反映されなかった。
1. **推測スキップの廃止と実測判定＋レイヤーフォールバック** ([win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs)):
   - `SharedEngineState` に `ll_last_handled`（直近で `ll_keyboard_proc` が実際に処理した `(時刻, scan_code, vk_code)`）を追加し、純粋関数 `is_ll_recently_handled`（150ms以内）で重複抑止する実測判定へ変更。
   - テンキー固有キーが `WH_KEYBOARD_LL` で未処理だった場合、`WM_INPUT` 側で `hook_missed: true` を記録し、二重入力を防ぐため `SendInput` は送出せずに Mod-Tap エンジンでレイヤー切替（`Num` 循環・`MO` 解放含む）と UI キー選択のみを確実に反映。
   - 同時に最短3秒間隔デバウンス付きで `WM_APP_REHOOK` をスレッドBへポストし、自動再フックを実行。
2. **フック専用スレッドBの純化とロック短縮** ([win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs), [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
   - 5秒ごとのデバイス一覧取得と500msごとのフォアグラウンドアプリ監視を新設スレッドCへ完全移管し、スレッドBは `WH_KEYBOARD_LL` と10msタイマー専用化。
   - `install_ll_hook` で公式推奨の `hmod = NULL` を優先し、失敗時のみ `hmod` 指定で再試行。
   - `select_device`・`set_active_profile` のディスク保存をロック外へ出し、フックスレッドのブロック要因を除去。
   - `LL_CALL_COUNT`（ロックフリー `AtomicU64`）を追加。
3. **UI へのフック再接続ステータス表示** ([config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx)):
   - `KeyDebugEvent` に `hookMissed` を追加し、常設1行インジケーターおよび診断モーダルに「受信（L〇・入力遮断フックを再接続中）」の案内を表示。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-Dc-Fqp0q.css` 14.37 kB / `dist/assets/index-Bm0YRXKV.js` 201.75 kB、4.56秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`: **20 passed / 0 failed**（`test_is_ll_recently_handled` 含む、0.01秒）。
- `cargo build --offline --manifest-path src-tauri\Cargo.toml`: コード警告0・エラー0で完了（26.32秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、`Num` キーのレイヤー切替および各キーの反映を確認してもらう。

## 2026-12-25 09:07 — `00` キー削除・19キー配列化および `Num` キー未反応時のレイヤー切替導線強化

### ユーザー報告
- 「`Num`」と「`00`」以外は反映された。
- 「`00`」は UI から削除してほしい。

### 対応内容
1. **`00` キーの削除と19キー配列整形** ([keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs), [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs), [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx)):
   - `PhysicalKey` の `warn_double_zero` および `NUMPAD_KEYS` / デフォルト設定（`L0`〜`L2`）から `"00"` を削除。
   - `validate_and_sanitize` に `layer.keys.remove("00")` を追加し、既存 `config.json` に残る `"00"` も自動除去（単体テスト更新）。
   - UI の `0` キーに `colSpan: 2`（`col-span-2`）を適用し、4列×5行に19キーが隙間なく収まる配列へ整理。
2. **`Num` キー未反応時の代替レイヤー切替導線強化** ([config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx)):
   - `HOLD_PRESETS` に `LAYER_NEXT`（循環切替）、`TO(1)`（編集固定）、`TO(2)`（ツール固定）を追加し、反応する任意キー（`Tab`・`/`・`0` 等）へ簡単にレイヤー切替を割り当てられるように改善。
   - `Num` キーのツールチップおよび接続モーダルの案内文に、`TK-TBP020` などペアリング兼用の `NumLock` キーが本体内部処理で PC へ信号を送らない場合の代替案内を追記。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-Ckh1qps8.css` 14.41 kB / `dist/assets/index-CVd9I9bE.js` 201.98 kB、10.35秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`: **20 passed / 0 failed**（0.01秒）。
- `cargo build --offline --manifest-path src-tauri\Cargo.toml`: コード警告0・エラー0で完了（2.16秒）。

### 次のアクション
- 起動中のアプリをトレイから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、`00` キー削除後の19キーUIを確認してもらう。
- `Num` キー押下時に1行インジケーターの `scan` / `vk` が変化しない場合は、反応する `Tab` や `/` 等に `LAYER_NEXT` を割り当てて運用するか、必要であれば別キーへの再配置を行う。

## 2026-12-25 09:40 — `Num` キーの完全無効化およびレイヤー循環切替の `Tab` キー移管

### ユーザー要望
- 現在の `Num` の機能（レイヤー循環切替）を `Tab` キーへ渡し、`Num` を無効化する。

### 対応内容
1. **`Num` キーの完全無効化** ([keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs), [win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs), [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs), [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx)):
   - `scancode_to_key_id`・`match_numpad_key`・`identify_numpad_key` から `NumLock`（`scan 0x45` / `vk 0x90`）の識別を削除。
   - `ll_keyboard_proc` と `handle_wm_input` の両方に `is_numlock_key` チェックを追加し、`TK-TBP020` が裏で自動送信する同期用 `NumLock` 信号を完全無視（診断イベント非発行・素通し）。
   - `validate_and_sanitize` で全3レイヤーの `num` キーを強制的に無効（`"無効"` / `"None"` / `"None"`）に設定。
   - UI では `num` キーを物理位置のまま `disabled`（半透明マット・選択不可・「無効化済み / 同期信号無視」表示）に変更し、`App.tsx` でも選択イベントから除外。
2. **`Tab` キーへのレイヤー循環切替移管（共有キーOFFでも即時動作）** ([keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs), [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs), [win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx)):
   - 全3レイヤーのデフォルト `tab` キーを `tap_label: "レイヤー切替"`, `tap_action: "LAYER_NEXT"`, `hold_action: "None"` に変更し、旧初期値（`UI切替`/`Tab` + `Tab`/`Shift+Tab`）を自動マイグレーション（ユーザーカスタムは保持）。
   - `is_layer_action` ヘルパーを追加し、`include_shared_keys == false`（既定）のままでも `WM_INPUT` で登録済みテンキー由来の `Tab`（レイヤー系アクション割当済み）を検知したら、PC 本体キーボードの `Tab` に影響を与えずに即時レイヤー切替＋UI同期を実行。
   - 1行インジケーターおよび接続モーダルに `Tab` によるレイヤー切替・共有キーONで元入力も停止できる案内を反映。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-CFaEYzvs.css` 14.47 kB / `dist/assets/index-DQ0BIyW2.js` 202.27 kB、6.15秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`: **21 passed / 0 failed**（`test_is_layer_action` 追加・`test_num_key_migration` 更新、0.01秒）。
- `cargo build --offline --manifest-path src-tauri\Cargo.toml`: コード警告0・エラー0で完了（18.49秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、`Num` 無効化と `Tab` での即時レイヤー切替を確認してもらう。

## 2026-12-25 09:44 — `Num` キーの UI・設定からの削除と18キー配列化

### ユーザー要望
- `Num` キーを UI から削除する。

### 対応内容
- [keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs): `NUMPAD_KEYS` から `"num"` を削除（18キー化）。
- [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs): デフォルト設定（`L0`〜`L2`）から `"num"` を削除し、`validate_and_sanitize` で `layer.keys.remove("num")` により既存 `config.json` からも自動除去（`test_num_key_migration` 更新）。
- [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts): `PhysicalKeyMeta.disabled` と `NUMPAD_KEYS` の `num` を削除し、最上段の `BS` に `colSpan: 2` を設定（最上段 `/`・`*`・ワイド `BS`、最下段 ワイド `0`・`.`・`Tab` の4列×5行＝20マスに18キーが隙間なく収まる配列）。
- [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx): 不要になった `isDisabled` 分岐・`disabled` 属性・「無効化済み / 同期信号無視」表示を削除し、18キーグリッドに整理。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-Ckh1qps8.css` 14.41 kB / `dist/assets/index-B-RLIRLX.js` 201.80 kB、4.61秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`: **21 passed / 0 failed**（0.01秒）。
- `cargo build --offline --manifest-path src-tauri\Cargo.toml`: コード警告0・エラー0で完了（18.35秒）。

### 次のアクション
- 起動中のアプリをトレイから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、18キー配列の表示と `Tab` でのレイヤー切替を確認してもらう。

## 2026-12-25 09:47 — `Tab` キーの左上配置と縦2行 `Enter` 配列への調整

### ユーザー要望
- `Tab` キーを左上に移動する。

### 対応内容
- [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts): `PhysicalKeyMeta` に `rowSpan?: number` を追加し、`NUMPAD_KEYS` を `TK-TBP020` 準拠の 18キー配列（1段目: `Tab` / `/` / `*` / `BS`、4〜5段目: 縦2行 `Enter`、5段目: 横2列 `0` / `.`）に更新。
- [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx): `meta.rowSpan === 2` 時に `row-span-2 h-full` を適用。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-Dl1oEfpR.css` 14.45 kB / `dist/assets/index-CzDDmEmp.js` 201.83 kB、6.14秒）。

## 2026-12-25 10:09 — レイヤー循環切替を共有キー `Tab` からテンキー固有キー `/`（`div`）へ移管

### ユーザー要望・選定方針
- `Tab` でレイヤー切替すると元の `Tab` 機能も同時に発動してしまう。
- ユーザー選定: **レイヤー切替をテンキー固有キー（`/`）へ移し、PC本体の `Tab` に影響せず元の動作も完全停止する。**

### 対応内容
- [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs):
  - 全3レイヤー（`L0`〜`L2`）のデフォルト `div`（`/`）を `("レイヤー切替", "LAYER_NEXT", "None")` に変更。
  - `tab` を元の初期値（`L0`: `"UI切替"` / `"Tab"` / `"Shift+Tab"`、`L1`・`L2`: `"Tab"` / `"Tab"` / `"Shift+Tab"`）へ復元。
  - `validate_and_sanitize` で直前初期値 `tab`（`LAYER_NEXT`）の復帰と旧初期値 `div` の `LAYER_NEXT` 移行を自動化（カスタム設定は保持、`test_num_key_migration` 更新）。
- [win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs):
  - `handle_wm_input` から共有キー素通し時の `has_layer_binding` 特例実行ブロックと `is_layer_action` インポートを削除し、未遮断キーの二重発動を根絶。
- [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx) / [DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx):
  - 1行インジケーターの `tab` 特例文言を通常案内へ戻し、接続モーダルの案内文を `/` によるレイヤー循環切替仕様へ更新（18キー配列は維持）。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-Dl1oEfpR.css` 14.45 kB / `dist/assets/index-B17hHbwB.js` 201.68 kB、5.71秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`: **21 passed / 0 failed**（0.00秒）。
- `cargo build --offline --manifest-path src-tauri\Cargo.toml`: コード警告0・エラー0で完了（1.13秒）。

### 次のアクション
- 起動中のアプリをトレイから終了後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、`/` キーのみでレイヤー循環切替（元入力の `/` は完全停止）が動作することを確認してもらう。

## 2026-12-25 10:25 — 右下常駐ミニレイヤー表示オーバーレイ画面の追加

### ユーザー要望
- 現在のレイヤー状況を右下に表示するミニ画面機能を追加する。

### 対応内容
- **独立ミニウィンドウ（`mini_overlay`）の実装** ([lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs), [default.json](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/capabilities/default.json)):
  - Tauri v2 `WebviewWindowBuilder` によりフレームレス・最前面（`always_on_top`）・タスクバー非表示（`skip_taskbar`）・フォーカス非奪取（`focused(false)`・`set_focus()` 非呼び出し）の独立ミニウィンドウを生成。
  - `compute_bottom_right_position` でプライマリモニターの `work_area()`（タスクバー除外）と `scale_factor()` から物理座標を算出し、常に右下（論理マージン 16px）へ自動配置。
  - 最小権限の原則に従い `capabilities/default.json` の対象ウィンドウを `["main", "mini_overlay"]` に限定。
  - IPC コマンド `set_mini_overlay_visible` / `set_mini_overlay_expanded` / `open_main_window` を追加し、`save_config_cmd` / `set_active_profile` / トレイメニュー「ミニ画面を表示 / 非表示」/ ミニ画面の閉じるイベント（`CloseRequested`）で `config-updated` イベントを配信して両ウィンドウを同期。
  - `compute_bottom_right_position` の単体テスト（100% / 150% DPI・上タスクバー・小画面クランプ・不正スケール値）を追加。
- **設定スキーマ拡張（後方互換対応）** ([config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs), [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts)):
  - `showMiniOverlay`（既定 `true`）と `miniOverlayExpanded`（既定 `false`）を追加し、`config.json` に永続化。
  - 旧形式 JSON のデシリアライズ互換テスト（`test_mini_overlay_defaults_on_legacy_json`）を追加。
- **フロントエンド UI・リアルタイム同期** ([MiniOverlay.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/MiniOverlay.tsx), [main.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/main.tsx), [tauriApi.ts](file:///c:/Users/hirok/dev/lefthand-device/src/lib/tauriApi.ts), [Header.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Header.tsx), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx)):
  - `index.html?view=mini` で `MiniOverlay` を描画。ウォームニュートラルデザインとライト／ダーク／システムの3テーマに完全連動。
  - **コンパクト表示（256×112 論理px）**: 稼働状態ドット、プロファイル名、現在レイヤー（`L0`〜`L2`・レイヤー名・`MO一時`／`一時停止`／`切断` 表示）、`L0`〜`L2` クイック切替ピル、直近ライブ操作（Tap / Hold）。
  - **キーマップ展開表示（316×324 論理px）**: 上記に加えて現在レイヤーの 18 キーミニ一覧とリアルタイム押下ハイライト。
  - メイン画面ヘッダーに「ミニ表示」トグルボタンを追加し、`onConfigUpdated` でデバウンス保存中の編集内容を保護しつつ同期。
  - エラー表示は `toFriendlyError` を経由し、生のエラーコードは非露出。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-B7mOtqvX.css` 14.91 kB / `dist/assets/index-iwRdci6Q.js` 212.61 kB、5.40秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **23 passed / 0 failed**（`test_mini_overlay_defaults_on_legacy_json`, `test_compute_bottom_right_position` を含む、0.01秒）。
- `cargo build --offline --manifest-path src-tauri\Cargo.toml`: コンパイル成功・コード警告0（`lefthand-numpad.exe` の上書きのみ `os error 5` アクセス拒否。実行中アプリのロック等が原因と推定）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0で完了（8.01秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了した後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、右下のミニ画面表示・コンパクト／展開切替・ヘッダーおよびトレイからの表示 ON/OFF・レイヤー同期・テーマ連動を確認してもらう。

## 2026-12-25 10:31 — ミニ画面・中サイズ画面の透過表示とホバー離脱後5秒の自動閉じ

### ユーザー要望
- ミニ画面および中サイズ画面を透過表示にする。
- 中サイズ画面はホバーが外れたら5秒ほどで消える（ミニ画面へ戻る）ようにする。

### 対応内容
- **透過ウィンドウ化** ([lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
  - `ensure_mini_overlay_window` に `.transparent(true)` を追加し、Windows での矩形影アーティファクトを防ぐため `.shadow(false)` へ変更。
- **ルート透過＆テーマ連動半透明スタイル** ([main.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/main.tsx), [index.css](file:///c:/Users/hirok/dev/lefthand-device/src/index.css)):
  - `main.tsx` で React マウント前に `mini-overlay-mode` クラスを `<html>` へ付与し、初期描画の白フラッシュを防止。
  - `index.css` にライト／ダーク両対応の透過用 CSS 変数（`--mini-bg` 約72%／`--mini-bg-hover` 約86%・`--mini-header`・`--mini-grid-bg`・`--mini-key`・`--mini-surface`・`--mini-border`）を追加し、`html.mini-overlay-mode` 配下のルート背景を `transparent` に上書き。
  - 自動閉じカウントダウン用の `@keyframes mini-countdown` と `.mini-auto-collapse-bar` を追加。
- **中サイズ画面の5秒自動閉じ制御** ([MiniOverlay.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/MiniOverlay.tsx)):
  - `expanded === true`（中サイズ画面）の状態でホバーが外れると `5000ms` のタイマーを開始し、経過後に `setMiniOverlayExpanded(false)` でミニ画面へ自動復帰。
  - 再ホバー（`mouseenter` / `mousemove`）でタイマーをキャンセルして維持。`document` の `mouseleave` でも取りこぼしを防止。
  - 展開直後も `requestAnimationFrame` 後に `:hover` 状態を確認し、カーソルが既にウィンドウ外にある場合は即座に5秒タイマーを開始。
  - カウントダウン中は下端に 2px の単色プログレスバーを表示し、残り時間を視覚化。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-TOJM0BDW.css` 15.94 kB / `dist/assets/index-CaZy47Qa.js` 214.05 kB、8.38秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **23 passed / 0 failed**（0.01秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（3.45秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了した後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、ミニ画面・中サイズ画面の透過表示（ライト／ダーク両方）、ホバー時の視認性向上、および中サイズ画面からマウスを外して5秒後にミニ画面へ自動で戻る動作を確認してもらう。

## 2026-12-25 10:34 — 中画面プログレスバーの削除と自動閉じ時間の2秒化

### ユーザー要望
- 中画面下のプログレスバーを削除する。
- 自動でミニ画面へ戻るまでの時間を2秒に変更する。

### 対応内容
- [MiniOverlay.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/MiniOverlay.tsx):
  - `AUTO_COLLAPSE_MS` を `5000` から `2000` に変更。
  - `autoCloseKey` state および下端のカウントダウンバー要素を削除。
- [index.css](file:///c:/Users/hirok/dev/lefthand-device/src/index.css):
  - 未使用となった `@keyframes mini-countdown` と `.mini-auto-collapse-bar` を削除。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-DEiW1f6f.css` 15.63 kB / `dist/assets/index-DytuRW_P.js` 213.79 kB、3.42秒）。

## 2026-12-25 10:36 — ミニ画面・中サイズ画面の横幅最小化

### ユーザー要望
- 横幅を必要最小限にする。

### 対応内容
- [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs):
  - `MINI_COMPACT_WIDTH` を `256.0` → `176.0`、`MINI_COMPACT_HEIGHT` を `112.0` → `102.0` に縮小。
  - `MINI_EXPANDED_WIDTH` を `316.0` → `240.0`、`MINI_EXPANDED_HEIGHT` を `324.0` → `294.0` に縮小。
- [MiniOverlay.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/MiniOverlay.tsx):
  - 狭幅に合わせて上段バー・操作ボタン（`w-[18px] h-[18px]`）・レイヤーバッジ・L0〜L2 切替ピル・キーマップセル（`px-1 py-0.5`・ラベル `text-[9px]`）の余白とサイズを最適化。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-DYa3bgIf.css` 15.67 kB / `dist/assets/index-BuXHU13u.js` 213.80 kB、4.50秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **23 passed / 0 failed**（0.00秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（2.38秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了した後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、縮小後のミニ画面（176×102px）・中サイズ画面（240×294px）の表示バランスを確認してもらう。

## 2026-12-25 10:40 — メイン画面表示中はミニ画面を自動で閉じる制御

### ユーザー要望
- メイン画面を開いているときはミニ画面を閉じる。

### 対応内容
- **表示制御の自動同期** ([lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
  - 純粋関数 `should_display_mini_overlay(config_enabled, main_visible, main_minimized)` とヘルパー `is_main_window_open` / `sync_mini_overlay_for_main_state` を追加。
  - メイン画面が表示中かつ最小化されていない間は、設定 `show_mini_overlay` が ON でもミニ画面を自動で非表示にするよう `apply_mini_overlay_state` を拡張。
  - `show_main_window` で `unminimize` / `show` / `set_focus` 後にミニ画面を即非表示化。
  - `on_window_event` でメイン画面の `CloseRequested`（トレイ格納）および `Resized`（最小化・復元）に追従してミニ画面の表示・非表示を自動切替。
  - 起動時・設定保存時・トレイ切替時も `is_main_window_open` を参照するよう統一。
  - 単体テスト `test_should_display_mini_overlay`（表示中／最小化中／トレイ格納中／設定OFF）を追加。
- **案内文言の更新** ([Header.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Header.tsx), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx)):
  - ヘッダーの「ミニ表示」ボタンのツールチップと切替時トースト通知を「メイン画面を閉じるか最小化すると右下に表示されます」の仕様に合わせて更新。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-DYa3bgIf.css` 15.67 kB / `dist/assets/index-62alcfV9.js` 214.10 kB、6.79秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **24 passed / 0 failed**（`test_should_display_mini_overlay` を含む、0.00秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（3.63秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了した後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、メイン画面表示中はミニ画面が閉じ、閉じる／最小化すると右下にミニ画面が表示される動作を確認してもらう。

## 2026-12-25 11:01 — キー配置の初期化機能を追加

### ユーザー要望
- キーの配置を初期化する機能を追加する。

### 対応内容
- **バックエンド初期化ロジックと IPC** ([config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs), [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
  - `ResetKeysScope`（`CurrentLayer` / `AllLayers` / `ClearCurrentLayer`）と `default_layers_for_profile` / `empty_layer_keys` / `reset_profile_key_layout` を追加。
  - デバイス登録・テーマ・プロファイル名・自動切替アプリ設定を保持したまま、対象範囲のキー配置のみ安全に初期化。
  - IPC コマンド `reset_key_layout` を追加し、ロック外でのアトミック保存後に `config-updated` イベントを配信してミニ画面とも即座に同期。
  - 単体テスト `test_reset_profile_key_layout`（現在レイヤーのみ・全レイヤー・18キー未設定クリア・カスタムプロファイルのフォールバック・不正IDエラー）を追加。
- **初期化確認モーダル・ボタン・同期** ([ResetKeysModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/ResetKeysModal.tsx), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts), [tauriApi.ts](file:///c:/Users/hirok/dev/lefthand-device/src/lib/tauriApi.ts), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx)):
  - テンキー上部に「配置を初期化」ボタンを追加。クリックで確認モーダルを開き、3つの範囲から選択して確定（Escape / 背景クリック対応、既定は「現在のレイヤーを初期配置に戻す」）。
  - 初期化前にデバウンス保存タイマーをキャンセルし、直前編集による上書き競合を防止。
  - ライト／ダーク／システム3テーマ対応・エラー時は `toFriendlyError` を使用。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-15fjJeyU.css` 15.90 kB / `dist/assets/index-BCAdmgTI.js` 220.12 kB、8.81秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **25 passed / 0 failed**（`test_reset_profile_key_layout` を含む、0.01秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（5.62秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了した後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、テンキー上部の「配置を初期化」ボタンから3パターンの初期化動作とミニ画面同期を確認してもらう。

## 2026-12-25 13:41 — Hold後の修飾キー（Ctrl等）張り付き問題の根本修正（Permissiveは維持）

### ユーザー要望
- Permissive Hold 機能の削除は行わずに、Hold 後に Ctrl 等が押しっぱなしになる問題を根本修正する。

### 対応内容
- **エンジン押下確認ヘルパー** ([mod_tap.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/mod_tap.rs)):
  - `ModTapEngine::is_key_pressed` を追加（Permissive Hold ロジック・UI は維持）。
- **KeyUp 取りこぼし防止・VK 正規化・フォールバック修正** ([win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs)):
  - `extract_key_up_actions` を追加し、`WM_INPUT` フォールバック経路でも `OutputAction::KeyUp` を必ず `SendInput` へ送出（`KeyDown` / `TapCombo` は二重入力防止のため引き続き除外）。また、素通し側（一時停止直後・設定変更直後等）へ落ちた `is_break` でもエンジン内に押下中キーが残っていれば確実に解放。
  - `ll_last_handled` と `is_ll_recently_handled` に `is_up: bool` を追加し、`KeyDown` 直後の `KeyUp` が誤って重複スキップされるのを防止。
  - `ll_keyboard_proc` では `is_up == true` のとき `HOOK_CTX.lock()` を使用してロック競合による `KeyUp` 取りこぼしを根絶し、`!active` 分岐や `active_profile == None` 時でも押下中キーの `KeyUp` を必ず実行。
  - `normalize_send_vk` を追加し、`SendInput` 送出時に `VK_CONTROL` → `VK_LCONTROL (0xA2)`、`VK_SHIFT` → `VK_LSHIFT (0xA0)`、`VK_MENU` → `VK_LMENU (0xA4)` へ正規化（`MapVirtualKeyW` も正規化後の VK を使用）。
  - デバイス切断検知時（`WM_INPUT_DEVICE_CHANGE` および5秒定期チェック）にロック外で `release_all_keys()` を呼び出し。
  - 単体テスト `test_is_ll_recently_handled`（`is_up` 区別）の拡張および `test_normalize_send_vk` / `test_extract_key_up_actions` を追加。
- **状態遷移時の安全解放** ([lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
  - `select_device` および `start_device_detect` の先頭で `release_all_keys()` を実行。

### 検証結果
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **27 passed / 0 failed**（`test_is_ll_recently_handled`, `test_normalize_send_vk`, `test_extract_key_up_actions` を含む、0.01秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（6.09秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了した後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、Ctrl 等を Hold に割り当てたキーの長押し→解放後に押しっぱなしにならないことを確認してもらう。

## 2026-12-25 14:28 — すべての設定を初期化する機能を追加

### ユーザー要望
- すべての設定を初期化する機能を追加する。

### 対応内容
- **バックエンド一括初期化** ([config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs), [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs)):
  - `create_default_config()` と単体テスト `test_create_default_config_resets_all_fields` を追加。
  - IPC コマンド `reset_all_settings` を追加し、ロック外で `release_all_keys()`・`sync_base_layer(0)`・`save_config(&default_cfg)` を実行後、共有エンジン状態（`paused`, `detecting`, `device_connected`, `base_layer`, `active_layer`, `last_input_*`, `ll_last_handled`）を初期化。
  - `apply_mini_overlay_state` および `config-updated` / `engine-status-changed` / `layer-changed` イベントを配信し、メイン画面・ミニ画面を即時同期。
- **フロントエンド確認モーダル・サイドバー導線** ([ResetAllModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/ResetAllModal.tsx), [Sidebar.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Sidebar.tsx), [tauriApi.ts](file:///c:/Users/hirok/dev/lefthand-device/src/lib/tauriApi.ts), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx)):
  - サイドバー下部（一時停止ボタンの下）に「すべての設定を初期化」ボタンを追加（折りたたみ時はアイコン＋ツールチップ、モバイルドロワー対応）。
  - 誤操作防止のため、警告バナー（「この操作は取り消せません」）と初期化対象一覧を表示する確認モーダル `ResetAllModal` を新規作成（Escape / 背景クリック対応、ライト／ダーク／システム連動）。
  - 実行前にデバウンス保存タイマーをキャンセルして直前編集による上書き競合を防止し、エラー時は `toFriendlyError` を経由。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-BS76fJN-.css` 15.99 kB / `dist/assets/index-DxB-ATn_.js` 224.96 kB、6.16秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **28 passed / 0 failed**（`test_create_default_config_resets_all_fields` を含む、0.01秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（6.52秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了した後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、サイドバー下部の「すべての設定を初期化」から確認モーダルおよび初期化後の再登録フローを確認してもらう。

## 2026-12-25 14:36 — Tapアクションのプルダウンが一部キーで表示されない不具合を修正

### ユーザー報告
- Tapアクションのプルダウンが表示されるものと表示されないものがある。

### 原因
- [FloatingEditorBar.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/FloatingEditorBar.tsx) が HTML 標準の `<input list>` + `<datalist>` を使用していたため、WebView2（Chromium）の仕様により、現在の値に部分一致する候補が `TAP_PRESETS` に 0 件のキー（例: `Ctrl+0`, `G`, `M`, `R`, `C`, `None` など）ではプルダウン自体が表示されず、一致する場合も絞り込まれた候補しか見えなかった。

### 対応内容
- [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts):
  - `TAP_PRESETS` に `None`, `Ctrl+0`, `Ctrl+-`, `Ctrl++`, `Ctrl+Shift+Z`, `Ctrl+Shift+S`, `Ctrl+X`, `Ctrl+F`, `Ctrl+H`, 矢印キー・`Home`/`End`/`PageUp`/`PageDown`, `C`/`G`/`H`/`M`/`R` などを追加。
- [FloatingEditorBar.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/FloatingEditorBar.tsx):
  - `<datalist>` を廃止し、自由入力と常時開ける上方向プルダウン（`ChevronDown` ボタン付き）を備えたカスタムコンボボックスへ置き換え。
  - 入力欄クリック／フォーカスおよびプルダウンボタン押下時は現在値に関係なく常に全候補を表示し、文字入力時のみ絞り込む仕様へ変更（一致 0 件時は案内＋「全候補を表示」ボタンを表示）。
  - 現在値と一致する項目にチェックマーク＋ハイライトを付与し、外側クリック・`Escape` キー・選択キー／レイヤー切替時に自動で閉じる。
  - ライト／ダーク／システムの 3 テーマに対応。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-DdFAyn4L.css` 16.59 kB / `dist/assets/index-E6mz-rPA.js` 227.63 kB、5.62秒）。

## 2026-12-25 14:48 — 共有キー（Tab / BS）の Mod-Tap 設定を不可・通常入力固定化

### ユーザー要望・方針
- 本体キーボードと共有のキー（`Tab` / `BS`）には Mod-Tap を設定できないようにする。
- ユーザー選択:
  - 対象: `Tab` と `BS` のみ（`Enter` はテンキー固有コード対応機種が多いため設定可のまま維持）。
  - 制限方法: キー自体を「共有キー（通常入力固定）」として割り当て不可・素通し固定にする。

### 対応内容
- **バックエンド** ([keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs), [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs)):
  - `match_numpad_key` の `include_shared_keys` 分岐から `bs` / `tab` を除外し、非拡張 `Enter` のみオプション対象に限定。
  - `base_layer_0` / `base_layer_1` / `base_layer_2` / `empty_layer_keys` から `tab` / `bs` を除外（設定可能キーは 16 キー構成）。
  - `validate_and_sanitize` で全レイヤーから `tab` / `bs`（カスタム割当含む）を確実に除去するよう更新。
  - 既存単体テスト（`test_match_numpad_key_protects_main_keyboard`, `test_num_key_migration`, `test_reset_profile_key_layout`）を更新。
- **フロントエンド** ([config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [MiniOverlay.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/MiniOverlay.tsx), [DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx), [ResetKeysModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/ResetKeysModal.tsx), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx)):
  - `PhysicalKeyMeta.sharedLocked` と `isLockedSharedKey()` を追加し、`tab` / `bs` をロック対象として定義。
  - テンキーグリッド上の `Tab` / `BS` を無効化ボタン（破線枠・鍵アイコン・「通常入力固定」「共有キー（設定不可）」表示）に変更。
  - クリック選択および実機押下イベントからの自動選択でも `tab` / `bs` を除外。
  - ミニ画面展開キーマップの `Tab` / `BS` を「通常固定」（Hold ドットなし）で表示。
  - 1行ライブ受信インジケーター・接続モーダル・初期化モーダルの案内文を「Tab / BS は通常入力固定、オプションは通常 Enter のみ」へ更新。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-C-Wco7tj.css` 16.72 kB / `dist/assets/index-CA42Sq_y.js` 230.12 kB、4.22秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **28 passed / 0 failed**（0.00秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（3.06秒）。

### 次のアクション
- 起動中のアプリをトレイメニューから終了した後、[start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) で再起動し、`Tab` / `BS` が選択不可・通常入力固定になり、ミニ画面・接続モーダルにも反映されていることを確認してもらう。

## 2026-12-25 15:06 — プロファイル名の変更機能を追加

### ユーザー要望
- 新規・既存プロファイルの名前を変更できるようにする。

### 対応内容
- [Sidebar.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Sidebar.tsx):
  - アクティブプロファイル行の操作アイコンに鉛筆アイコン（`名前を変更`）を追加し、クリックでプロファイル名入力欄へフォーカス＆全選択。
  - 「自動切替アプリ」欄のすぐ上に「プロファイル名」入力欄（最大 64 文字）を追加。デスクトップ／モバイルドロワーそれぞれの入力欄へ `ref` を分離。
- [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx):
  - `handleRenameProfile` を追加。打ち直し中の空欄では保存を保留して「無題プロファイル」への途中書き戻しを防止し、フォーカス離脱時に空欄であれば「無題プロファイル」で保存。
  - 変更内容は自動保存および `config-updated` イベント経由でヘッダー・ミニ画面へ即時反映。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-C-Wco7tj.css` 16.72 kB / `dist/assets/index-BGCSfqtp.js` 231.71 kB、3.98秒）。

## 2026-12-25 15:13 — ウィンドウ縮小時に最上部までスクロールできない不具合を修正

### ユーザー報告
- ウィンドウサイズを小さくすると、最上部までスクロールできず「稼働中」「Tap 成立」「配置を初期化」の行がヘッダー裏に見切れる（スクリーンショット添付）。

### 原因
- [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx) の中央テンキー領域が `flex items-center justify-center overflow-y-auto` を使用していたため、子要素の高さがコンテナを超えた際に上側へ溢れた領域がスクロール不可になっていた。

### 対応内容
- [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx):
  - 中央テンキー領域を `flex-1 min-h-0 flex flex-col px-3 sm:px-6 py-4 overflow-y-auto subtle-scroll` に変更し、`NumpadGrid` を `w-full my-auto` のラッパーで囲むことで、広い画面では上下中央揃えを維持しつつ、狭高時でも上端を `0` に固定して最上部までスクロール可能に修正。
- [Header.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Header.tsx):
  - `<header>` に `shrink-0` を追加し、縦幅縮小時のヘッダー圧縮を防止。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-BLDBIxqM.css` 16.77 kB / `dist/assets/index-CvtAEte8.js` 231.76 kB、4.23秒）。

## 2026-12-25 15:20 — バックエンド／フロントエンドのコードリファクタリング

### ユーザー要望
- 現段階のコードをリファクタリングする（既存機能・UI・IPC 契約・既存テスト 28 件はすべて維持）。

### 対応内容
- **バックエンド (`src-tauri/src/`)**:
  - [mini_overlay.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/mini_overlay.rs)（新規）: `lib.rs` からミニ画面の定数・配置計算・ウィンドウ生成／表示／非表示・`show_main_window` および単体テスト 2 件を分離。
  - [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs): 関数途中の `use` 文を冒頭へ整頓。ロック外保存＋`config-updated` 配信を行う共通ヘルパー `mutate_and_save_config` を導入し、`set_active_profile` / `set_mini_overlay_visible` / `set_mini_overlay_expanded` / `reset_key_layout` / トレイ `toggle_mini_overlay` / ミニ画面 `CloseRequested` の重複を解消。
  - [win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs): 未使用の `LL_CALL_COUNT`（および `AtomicU64` / `Ordering`）を削除。関数途中の `use` を `imp` 冒頭へ整理。共通ヘルパー `dispatch_engine_output` を導入し、`handle_wm_input`・`ll_keyboard_proc`・`WM_TIMER` の計 5 箇所に重複していた状態反映＋イベント送出処理を統合。
  - [keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs): `numpad_vk_to_key_id` と `top_row_digit_to_key_id` を抽出し、`match_numpad_key` / `identify_numpad_key` / `identify_numpad_key_with_top_row` の重複マッピングを集約。
- **フロントエンド (`src/`)**:
  - [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts): `INITIAL_ENGINE_STATUS` と `hasHoldAction()` を共通化し、古い「20キー」コメントを最新仕様（18キー・うち16キー設定可）に修正。
  - [useEscapeClose.ts](file:///c:/Users/hirok/dev/lefthand-device/src/hooks/useEscapeClose.ts)（新規）: モーダルの Escape 閉じ処理を共通フック化し、[ResetKeysModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/ResetKeysModal.tsx)・[ResetAllModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/ResetAllModal.tsx) の重複を削除し、[DeviceModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/DeviceModal.tsx) にも適用。
  - [useAppEngine.ts](file:///c:/Users/hirok/dev/lefthand-device/src/hooks/useAppEngine.ts)（新規）: `App.tsx` から Tauri 9 イベント購読・初期データ取得・デバウンス自動保存（`scheduleSave`, `cancelScheduledSave`）を抽出。デバウンス保存完了時の `saveTimerRef.current = null` クリアも確実に実施。
  - [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx) / [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx) / [MiniOverlay.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/MiniOverlay.tsx): 抽出したフック・共通定数・ヘルパーへ統一し、古いコメントを整理。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-BLDBIxqM.css` 16.77 kB / `dist/assets/index-CYMjGRrl.js` 232.20 kB、6.40秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **28 passed / 0 failed**（`mini_overlay::tests::*` を含む、0.01秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（5.26秒）。

## 2026-12-25 15:33 — GitHub リポジトリとの連携

### ユーザー要望
- `https://github.com/hiroki-chii/lefthandDevice` と連携する。

### 対応内容
- `git init -b main` でローカルリポジトリを初期化。
- `git remote add origin https://github.com/hiroki-chii/lefthandDevice.git` でリモート `origin` を登録。
- コミットおよびプッシュは未実行（ユーザー指示待ち）。

### 検証結果
- `git remote -v`: `origin` が `https://github.com/hiroki-chii/lefthandDevice.git`（fetch / push）に設定されていることを確認。
- `git ls-remote origin`: exit code 0（疎通成功、リモートは空・既存ブランチなし）。
- `git check-ignore -v node_modules dist src-tauri/target src-tauri/gen .env`: すべて `.gitignore` により除外されていることを確認。

## 2026-12-25 15:35 — 初回コミット・プッシュ

### ユーザー要望
- コミットおよびプッシュを実行する。

### 対応内容
- `.gitignore` 除外（`node_modules/`, `dist/`, `src-tauri/target/`, `src-tauri/gen/`, `.env`）および機密情報・不要ファイル非混入を確認のうえ、`git add -A` → `git commit -m "初回コミット"` → `git push -u origin main` を実行。


## 2026-12-25 15:52 — 各レイヤー名称（ベース・編集・ツール）の削除

### ユーザー要望
- 各レイヤーの名称（ベース、編集、ツール）を削除する。

### 対応内容
- **バックエンド設定・マイグレーション** ([config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs)):
  - `make_layers()` および不足補完フォールバックのレイヤー名を `"Layer 0"` / `"Layer 1"` / `"Layer 2"` に変更（プロファイル名「動画編集」およびコードコメントは維持）。
  - `validate_and_sanitize()` に旧デフォルト名（`"Layer 0: ベース"` / `"Layer 1: 編集"` / `"Layer 2: ツール"`）および空文字を `"Layer X"` へ自動移行するマイグレーションを追加。
  - 単体テスト `test_layer_name_migration` を追加。
- **フロントエンド表示・プリセット** ([config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts), [Header.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/Header.tsx), [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx), [MiniOverlay.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/MiniOverlay.tsx), [ResetKeysModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/ResetKeysModal.tsx), [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx)):
  - `HOLD_PRESETS` のラベルを `TO(0) L0固定`〜`MO(2) L2一時` へ変更。
  - `Header.tsx` のタブ `key` を `idx` に変更し、空文字時は `Layer X` へフォールバック。
  - `NumpadGrid.tsx` / `ResetKeysModal.tsx` / `App.tsx` の重複する `（LX）` 表記を削除。
  - `MiniOverlay.tsx` の先頭削除用正規表現（`shortLayerName`）を廃止し、`layerLabel` によるシンプル表示へ整理。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-BLDBIxqM.css` 16.77 kB / `dist/assets/index-Bohr-HYi.js` 232.16 kB、10.13秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **29 passed / 0 failed**（`test_layer_name_migration` を含む、0.01秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（4.59秒）。
- 残存チェック: `src/`・`src-tauri/src/` でプロファイル名「動画編集」、マイグレーション／テスト、コードコメント以外にレイヤー名称の残存なし。

## 2026-12-25 16:17 — 各キーへのマクロ・アプリ起動機能の追加

### ユーザー要望
- 各キーにマクロとアプリ起動も設定できるようにしてほしい。

### 対応内容
- **バックエンド (`src-tauri/`)**:
  - [Cargo.toml](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/Cargo.toml): `windows` `0.58` の `features` に `Win32_UI_Controls_Dialogs`・`Win32_UI_Shell` を追加（オフラインキャッシュ済み・新規クレート不要）。
  - [config.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/config.rs): `ActionType`（`Shortcut` / `Macro` / `LaunchApp`）、`MacroStep`（`Key` / `Delay` / `Text`）、`AppLaunchConfig`（`path` / `args`）および上限・範囲定数を追加。`KeyBinding` に `#[serde(default)]` 付きで Tap / Hold 双方のフィールドを追加して既存 `config.json` と完全後方互換を維持。`validate_and_sanitize` にマクロ件数（32手順）・待機時間（10〜5000ms）・テキスト（制御文字除去・200文字）・アプリパス（512文字）・引数（256文字）のサニタイズを追加。
  - [launcher.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/launcher.rs)（新規）: シェル非経由（`cmd.exe` / `powershell.exe` 不使用）の安全なアプリ起動・パス検証・引数分割・ネイティブファイル選択ダイアログ（`GetOpenFileNameW`）を実装。
    - **セキュリティ対策**: 制御文字・UNC/デバイスパス（`\\`, `//`）・URLスキーム・`..` パストラバーサルを拒否し、拡張子は `.exe` / `.lnk` のホワイトリストのみ許可（`.bat`/`.cmd`/`.ps1`/`.vbs`/`.js`/`.msc` 等は拒否）。`.exe` はダブルクォート対応で安全に分割して `Command::args` へ直接渡し、`.lnk` は `ShellExecuteW`（`open`・引数なし）で起動。
  - [keycode.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/keycode.rs): `ParsedMacroStep`、`ParsedAction::Macro` / `LaunchApp`、`parse_binding_action()` を追加。
  - [mod_tap.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/mod_tap.rs): `OutputAction::RunMacro` / `LaunchApp` を追加し、Tap（0ms即時含む）・Hold 両方でマクロ／アプリ起動を発火可能化。空マクロ／空パスの Hold は 0ms 即時 Tap 扱いにフォールバック。
  - [win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs):
    - マクロは多重起動防止（`MACRO_RUNNING`）・世代番号キャンセル（`MACRO_GENERATION`）・別スレッド実行でフックおよびワーカースレッドを一切ブロックしない構成。
    - `Text` 手順は UTF-16 `KEYEVENTF_UNICODE` 送出により IME 状態に依存せず日本語も入力可能。`Delay` は20ms分割スリープで中断に即応。
    - 一時停止・緊急停止（`Ctrl + Alt + Pause`）・切断・終了時に `cancel_running_macro()` を呼び出し安全中断。
    - アプリ起動は同一パス300msクールダウン付きで別スレッド実行し、失敗時は `action-error` イベントで分かりやすい日本語メッセージを通知。
  - [lib.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/lib.rs): IPCコマンド `pick_app_file`（`spawn_blocking` でUIスレッド非ブロック）・`test_launch_app` を追加。
- **フロントエンド (`src/`)**:
  - [config.ts](file:///c:/Users/hirok/dev/lefthand-device/src/types/config.ts): `ActionType` / `MacroStep` / `AppLaunchConfig`、`KeyBinding` 拡張、`getActionType` / `extractAppDisplayName` / `hasHoldBinding` / `formatTapSummary` / `formatHoldSummary`、`MACRO_KEY_PRESETS`、`APP_QUICK_PRESETS`（メモ帳・電卓・エクスプローラー・ペイント）を追加。
  - [tauriApi.ts](file:///c:/Users/hirok/dev/lefthand-device/src/lib/tauriApi.ts) / [useAppEngine.ts](file:///c:/Users/hirok/dev/lefthand-device/src/hooks/useAppEngine.ts): `pickAppFile`・`testLaunchApp`・`onActionError`（`ToastBanner` で分かりやすく表示）を追加。
  - [ActionDetailModal.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/ActionDetailModal.tsx)（新規）: 案A-2（ウォームニュートラル・ライト/ダーク/システム・レスポンシブ）準拠のマクロ手順エディタ（追加・並替・削除・テンプレート3種・クイック待機時間）およびアプリ起動エディタ（ファイル選択・標準アプリ候補・引数・事前チェック・起動テスト）を実装。Escape閉じ対応。
  - [FloatingEditorBar.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/FloatingEditorBar.tsx): Tap / Hold それぞれに 3 択ピル（`キー` / `マクロ` / `アプリ`）を追加し、未設定時の自動モーダル表示・設定済み件数／アプリ名ボタンに対応。
  - [NumpadGrid.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/NumpadGrid.tsx) / [MiniOverlay.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/MiniOverlay.tsx) / [App.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/App.tsx): キーキャップ上のマクロ／アプリ起動アイコン表示、要約表示／ツールチップ共通化、`ActionDetailModal` 統合。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-DVJyFQ91.css` 17.08 kB / `dist/assets/index-CbxR6tfO.js` 256.63 kB、5.56秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **37 passed / 0 failed**（既存29件＋新規8件、0.01秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（14.74秒）。
- `cargo build --offline --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0で完了（1.36秒）。

## 2026-12-25 16:33 — ミニ画面への「強制停止（緊急停止／再開）」ボタン追加

### ユーザー要望
- ミニ画面に強制停止ボタンを追加してほしい（確認の結果、実行中マクロの即中断・修飾キー全解放・一時停止（素通し）と、同じ位置からの再開ができる緊急停止ボタンとして実装）。

### 対応内容
- **バックエンド (`src-tauri/src/`)**:
  - [win_input.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/win_input.rs): `release_all_keys()` 内の `ctx.engine.release_all()` 反映を共通ヘルパー `dispatch_engine_output` へ統一し、一時停止時に `MO(n)` 一時レイヤーが解除された際の `active_layer` / `base_layer` 同期と `layer-changed` イベント配信を確実化（実行中マクロ中断・修飾キー全解放・`release` UIイベント配信も継続）。
  - [mini_overlay.rs](file:///c:/Users/hirok/dev/lefthand-device/src-tauri/src/mini_overlay.rs): `MINI_COMPACT_WIDTH` を `176.0` から `204.0` へ微調整し、コンパクト表示でもレイヤー表示と「強制停止／再開」ボタンが余裕をもって収まるように調整。
- **フロントエンド (`src/components/`)**:
  - [MiniOverlay.tsx](file:///c:/Users/hirok/dev/lefthand-device/src/components/MiniOverlay.tsx): 中央行（コンパクト・展開どちらでも常時表示）に「強制停止」／「再開」ピルボタンを追加。連打防止ガード付きで `setPaused(!status.paused)` を呼び出し、停止時は押下表示を即クリアして「強制停止中」、再開時は「再開しました」と表示。案A-2 の既存テーマ変数（ライト／ダーク／システム）のみで配色し、失敗時は `toFriendlyError` による日本語表示へ変換。

### 検証結果
- `npm run build` (`tsc && vite build`): エラー0件（`dist/assets/index-DVJyFQ91.css` 17.08 kB / `dist/assets/index-Dc1CWLtI.js` 258.65 kB、4.60秒）。
- `cargo test --offline --lib --manifest-path src-tauri\Cargo.toml`（MSVC環境 `vcvars64.bat` 経由）: **37 passed / 0 failed**（0.01秒）。
- `cargo check --offline --all-targets --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0（3.32秒）。
- `cargo build --offline --manifest-path src-tauri\Cargo.toml`: エラー0・コード警告0で完了（2.32秒）。


## 2026-12-26 10:48 — `start-dev.bat` 起動不良の修正（CRLF化・`call`付与）

### ユーザー報告
- `start-dev.bat` を実行してもアプリが立ち上がらない。

### 原因
1. **改行コードが LF のみ（`\n`）だった**: Windows の `cmd.exe` は `chcp 65001`（UTF-8）下かつ日本語を含むバッチファイルで改行が LF のみの場合、`if (...)` ブロック内の `call` 復帰時などに読み込み位置がずれてパースエラー（`The system cannot find the path specified.`・`'.' is not recognized...`・`'ッセージを確認してください。' is not recognized...`）を起こし、`npm run tauri dev` が実行されないまま終了していた。
2. **`npm run tauri dev` に `call` が付いていなかった**: Windows では `npm` が `npm.cmd`（バッチファイル）であるため、`call` なしでは制御が `start-dev.bat` に戻らず、後続の `if errorlevel 1` と `pause` が実行されない構造だった。

### 対応内容
- [start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat):
  - UTF-8（BOMなし）・**CRLF** 改行で書き直し。
  - `setlocal` を追加し、`vcvars64.bat` のパス検索と `call "%VCVARS%" >nul` を `if (...)` ブロックの外へ分離。未検出時・読み込み失敗時の日本語エラーメッセージと `pause` / `exit /b 1` を追加。
  - `call npm run tauri dev` へ変更し、失敗時のエラー表示と `pause` / `exit /b 1` が確実に動作するよう修正。
- [.gitattributes](file:///c:/Users/hirok/dev/lefthand-device/.gitattributes)（新規）:
  - `*.bat` と `*.cmd` に `text eol=crlf` を指定し、以降の LF 混入を防止。

### 検証結果
- バイト列確認: `Length: 1252`, `Has BOM: False`, `Has CRLF: True`, `Has bare LF: False`。
- ドライラン起動検証: `cmd.exe /c` 経由で [start-dev.bat](file:///c:/Users/hirok/dev/lefthand-device/start-dev.bat) を実行し、バッチ構文エラー・文字化けゼロで `VITE v6.4.6 ready in 986 ms`（`http://localhost:1420/`）および `Finished dev profile [unoptimized + debuginfo] target(s) in 2.84s` → `Running target\debug\lefthand-numpad.exe` まで到達することを確認（ビルドスクリプトの hard link 警告1件のみ、エラー0）。
- 後処理確認: 検証用タスク停止後、`lefthand-numpad` / `tauri` / `vite` の残留プロセスなし、ポート 1420 のリッスンなしを確認。
