// SPDX-License-Identifier: MPL-2.0

use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub events: Option<crate::notifications::Events>,
    pub game_icon: Option<std::path::PathBuf>,
    pub artwork: Option<std::path::PathBuf>,
    pub overview: Value,
    pub name: String,
    pub queue: Vec<(String, String)>,
}

impl Snapshot {
    pub fn active(&self) -> bool {
        self.overview["update_appid"].as_u64().unwrap_or(0) > 0
            && self.overview["update_is_upload"].as_bool() != Some(true)
    }

    pub fn number(&self, key: &str) -> u64 {
        self.overview[key].as_u64().unwrap_or(0)
    }

    pub fn percent(&self) -> u64 {
        self.number("overall_percent_complete").min(100)
    }

    pub fn progress(&self, index: usize) -> (u64, u64) {
        let p = &self.overview["progress"][index];

        (
            p["bytes_in_progress"].as_u64().unwrap_or(0),
            p["bytes_total"].as_u64().unwrap_or(0),
        )
    }

    pub fn status(&self) -> String {
        if self.overview["paused"].as_bool() == Some(true) {
            return "Paused".into();
        }

        if self.overview["update_is_shader"].as_bool() == Some(true) {
            return "Shader pre-caching".into();
        }

        self.overview["update_state"]
            .as_str()
            .unwrap_or("Updating")
            .to_string()
    }

    pub fn eta(&self) -> String {
        let seconds = self.overview["overall_estimated_time_remaining_sec"]
            .as_i64()
            .unwrap_or(-1);

        if seconds < 0 {
            "Calculating...".into()
        } else if seconds >= 3600 {
            format!("{}h {}m", seconds / 3600, seconds % 3600 / 60)
        } else {
            format!("{}m {:02}s", seconds / 60, seconds % 60)
        }
    }
}

pub fn read() -> Option<Snapshot> {
    let data = crate::steam_connection::overview()?;
    let overview = data.get("overview")?.clone();
    let appid = overview["update_appid"].as_u64()?;
    let name = crate::steam::app_name(appid);

    let mut queued = Vec::new();

    if let Some(groups) = data["items"].as_array() {
        for group in groups {
            if group["remote_client_id"].as_str() != Some("0") {
                continue;
            }

            if let Some(items) = group["item_data"].as_array() {
                for item in items {
                    let id = item["appid"].as_u64().unwrap_or(0);
                    let index = item["queue_index"].as_i64().unwrap_or(-1);
                    let paused = item["paused"].as_bool() == Some(true);

                    if id == 0
                        || id == appid
                        || item["completed"].as_bool() == Some(true)
                        || (index < 0 && !paused)
                    {
                        continue;
                    }

                    let status = if paused { "Paused" } else { "Queued" };

                    queued.push((
                        if index < 0 { i64::MAX } else { index },
                        crate::steam::app_name(id),
                        status.to_string(),
                    ));
                }
            }
        }
    }

    queued.sort_by_key(|q| q.0);

    Some(Snapshot {
        events: crate::notifications::events(&data),
        game_icon: crate::artwork::game_icon(appid),
        artwork: crate::artwork::find(appid),
        overview,
        name,
        queue: queued.into_iter().map(|(_, n, s)| (n, s)).collect(),
    })
}

pub fn set_downloads_enabled(enabled: bool) -> bool {
    crate::steam_connection::set_enabled(enabled)
}
