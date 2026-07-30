#![allow(dead_code)]

use deunicode::deunicode;

mod chat;
mod media;
mod mpv;
mod obs;
mod roboductor;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

pub(crate) fn clean_string(s: &str) -> String {
    deunicode(s)
        .to_lowercase()
        .replace(['/', ':', '-'], " ")
        .replace('&', "and")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
pub(crate) fn extract_title(s: &str) -> String {
    let s = s.trim();

    let s = s.strip_suffix(')').unwrap_or(s).trim_end();

    if let Some(last4) = s.get(s.len().saturating_sub(4)..) {
        if last4.chars().all(|c| c.is_ascii_digit()) {
            let year: u32 = last4.parse().unwrap_or(0);
            if (1900..=2099).contains(&year) {
                return clean_string(&s[..s.len() - 4].trim_end_matches('(').trim());
            }
        }
    }
    clean_string(&s)
}
