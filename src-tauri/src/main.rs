// リリースビルド時に背面のコンソールウィンドウを非表示にする
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    lefthand_numpad_lib::run()
}
