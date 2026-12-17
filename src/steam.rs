// SPDX-License-Identifier: MPL-2.0

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Download {
    pub name: String,
    pub total: u64,
    pub downloaded: u64,
    pub stage_total: u64,
    pub staged: u64,
    pub flags: u64,
}

impl Download {
    pub fn status(&self) -> &'static str {
        if self.flags & 512 != 0 {
            "Paused"
        } else if self.flags & 4194304 != 0 {
            "Finalising"
        } else if self.flags & 2097152 != 0 {
            "Patching files"
        } else if self.flags & 524288 != 0 {
            "Allocating space"
        } else if self.flags & 1048576 != 0 {
            "Downloading"
        } else if self.total > 0 && self.downloaded >= self.total {
            "Awaiting completion"
        } else {
            "Update pending"
        }
    }

    pub fn progress(&self) -> f32 {
        if self.stage_total > 0 && self.total <= self.downloaded {
            (self.staged as f64 / self.stage_total as f64).clamp(0.0, 1.0) as f32
        } else if self.total > 0 {
            (self.downloaded as f64 / self.total as f64).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }
}

fn pairs(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines().filter_map(|line| {
        let mut parts = line.trim().split('"');
        parts.next()?;
        let key = parts.next()?;
        parts.next()?;
        let value = parts.next()?;
        Some((key, value))
    })
}

pub fn scan() -> Vec<Download> {
    let Some(home) = std::env::var_os("HOME") else {
        return Vec::new();
    };

    let steam = PathBuf::from(home).join(".local/share/Steam");
    let mut libraries = HashSet::new();
    libraries.insert(steam.clone());

    if let Ok(text) = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
        for (key, value) in pairs(&text) {
            if key == "path" {
                libraries.insert(PathBuf::from(value));
            }
        }
    }

    let mut downloads = Vec::new();
    let mut seen = HashSet::new();

    for library in libraries {
        let Ok(entries) = fs::read_dir(library.join("steamapps")) else {
            continue;
        };

        for entry in entries.flatten() {
            let filename = entry.file_name();
            let filename = filename.to_string_lossy();

            if !filename.starts_with("appmanifest_") || !filename.ends_with(".acf") {
                continue;
            }

            let Ok(text) = fs::read_to_string(entry.path()) else {
                continue;
            };

            let mut fields = HashMap::new();

            for (key, value) in pairs(&text) {
                fields.entry(key).or_insert(value);
            }

            let number =
                |key: &str| -> u64 { fields.get(key).and_then(|v| v.parse().ok()).unwrap_or(0) };

            let flags = number("StateFlags");

            if flags & (256 | 512 | 1024 | 524288 | 1048576 | 2097152 | 4194304) == 0 {
                continue;
            }

            if !seen.insert(filename.to_string()) {
                continue;
            }

            downloads.push(Download {
                name: fields.get("name").unwrap_or(&"Unknown game").to_string(),
                total: number("BytesToDownload"),
                downloaded: number("BytesDownloaded"),
                stage_total: number("BytesToStage"),
                staged: number("BytesStaged"),
                flags,
            });
        }
    }

    downloads.sort_by(|a, b| a.name.cmp(&b.name));
    downloads
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.2} GB", bytes as f64 / 1e9)
    } else {
        format!("{:.1} MB", bytes as f64 / 1e6)
    }
}

pub fn app_name(appid: u64) -> String {
    if appid == 0 {
        return String::new();
    }

    if let Some(home) = std::env::var_os("HOME") {
        let steam = PathBuf::from(home).join(".local/share/Steam");
        let mut libraries = vec![steam.clone()];

        if let Ok(text) = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
            for (key, value) in pairs(&text) {
                if key == "path" {
                    libraries.push(PathBuf::from(value));
                }
            }
        }

        for library in libraries {
            let path = library.join(format!("steamapps/appmanifest_{}.acf", appid));

            if let Ok(text) = fs::read_to_string(path) {
                for (key, value) in pairs(&text) {
                    if key == "name" {
                        return value.to_string();
                    }
                }
            }
        }
    }

    format!("Steam App {}", appid)
}
