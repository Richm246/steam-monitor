// SPDX-License-Identifier: MPL-2.0

use std::fs;
use std::path::{Path, PathBuf};

fn find_file(directory: &Path, filename: &str, depth: usize) -> Option<PathBuf> {
    let direct = directory.join(filename);

    if direct.is_file() {
        return Some(direct);
    }

    if depth == 0 {
        return None;
    }

    let entries = fs::read_dir(directory).ok()?;

    for entry in entries.flatten() {
        if entry.file_type().ok().is_some_and(|t| t.is_dir()) {
            if let Some(path) = find_file(&entry.path(), filename, depth - 1) {
                return Some(path);
            }
        }
    }

    None
}

pub fn find(appid: u64) -> Option<PathBuf> {
    if appid == 0 {
        return None;
    }

    let steam = PathBuf::from(std::env::var_os("HOME")?).join(".local/share/Steam");

    // Prefer a custom portrait cover when unambiguous.
    let mut custom = Vec::new();

    if let Ok(users) = fs::read_dir(steam.join("userdata")) {
        for user in users.flatten() {
            let grid = user.path().join("config/grid");

            for extension in ["png", "jpg", "jpeg"] {
                let path = grid.join(format!("{appid}p.{extension}"));

                if path.is_file() {
                    custom.push(path);
                }
            }
        }
    }

    if custom.len() == 1 {
        return custom.pop();
    }

    let cache = steam.join("appcache/librarycache");
    let game = cache.join(appid.to_string());

    for filename in [
        "library_600x900_2x.jpg",
        "library_600x900.jpg",
        "library_capsule.jpg",
        "header.jpg",
        "library_header.jpg",
        "capsule_616x353.jpg",
        "library_hero.jpg",
    ] {
        let legacy = cache.join(format!("{appid}_{filename}"));

        if legacy.is_file() {
            return Some(legacy);
        }

        if let Some(path) = find_file(&game, filename, 3) {
            return Some(path);
        }
    }

    None
}

pub fn game_icon(appid: u64) -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let cache = home.join(".local/share/Steam/appcache/librarycache");
    let game = cache.join(appid.to_string());

    for extension in ["jpg", "png", "jpeg"] {
        let legacy = cache.join(format!("{appid}_icon.{extension}"));

        if legacy.is_file() {
            return Some(legacy);
        }

        let filename = format!("icon.{extension}");

        if let Some(path) = find_file(&game, &filename, 2) {
            return Some(path);
        }
    }

    let mut candidates = Vec::new();

    for entry in fs::read_dir(&game).ok()?.flatten() {
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");

        let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");

        if stem.len() == 40
            && stem.chars().all(|c| c.is_ascii_hexdigit())
            && matches!(extension, "jpg" | "png" | "jpeg")
        {
            candidates.push(path);
        }
    }

    if candidates.len() == 1 {
        candidates.pop()
    } else {
        None
    }
}
