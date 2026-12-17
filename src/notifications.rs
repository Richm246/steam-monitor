// SPDX-License-Identifier: MPL-2.0

use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct DownloadEvent {
    pub completed: bool,
    pub error: String,
}

pub type Events = HashMap<u64, DownloadEvent>;

pub fn events(data: &Value) -> Option<Events> {
    let mut result = HashMap::new();
    let mut local_found = false;

    for group in data["items"].as_array()? {
        if group["remote_client_id"].as_str() != Some("0") {
            continue;
        }

        let Some(items) = group["item_data"].as_array() else {
            continue;
        };

        local_found = true;

        for item in items {
            let id = item["appid"].as_u64().unwrap_or(0);

            if id == 0 {
                continue;
            }

            result.insert(
                id,
                DownloadEvent {
                    completed: item["completed"].as_bool().unwrap_or(false),
                    error: item["update_error"].as_str().unwrap_or("").to_string(),
                },
            );
        }
    }

    local_found.then_some(result)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn send(title: &str, body: String, appid: u64) {
    let title = title.to_owned();

    std::thread::spawn(move || {
        let icon = crate::artwork::game_icon(appid)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "folder-download-symbolic".into());

        let result = std::process::Command::new("notify-send")
            .arg("--app-name=Steam Monitor")
            .arg(format!("--icon={icon}"))
            .arg("--hint=string:desktop-entry:io.github.rich.SteamDownloads")
            .arg("--")
            .arg(title)
            .arg(escape(&body))
            .status();

        if !result.is_ok_and(|s| s.success()) {
            eprintln!("Steam Monitor: notification failed");
        }
    });
}
