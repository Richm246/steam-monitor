// SPDX-License-Identifier: MPL-2.0

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub icon: bool,
    pub name: bool,
    pub scrolling: bool,
    pub percentage: bool,
    pub progress_bar: bool,
    pub artwork: bool,
    pub solid_black: bool,
    pub expanded: bool,
    pub controls: bool,
    pub width: u16,
    pub speed: u16,
    pub progress_colour: String,
    pub speed_mbps: bool,
    pub notify_complete: bool,
    pub notify_errors: bool,
    pub auto_updates: bool,
    pub notify_updates: bool,
    pub private_test: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            icon: true,
            name: true,
            scrolling: true,
            percentage: true,
            progress_bar: true,
            artwork: true,
            solid_black: false,
            expanded: false,
            controls: true,
            width: 160,
            speed: 40,
            progress_colour: "system".into(),
            speed_mbps: true,
            notify_complete: true,
            notify_errors: true,
            auto_updates: false,
            notify_updates: true,
            private_test: false,
        }
    }
}

impl Preferences {
    fn path() -> PathBuf {
        let root = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
            });

        root.join("steam-downloads-applet/settings.json")
    }

    pub fn load() -> Self {
        let mut prefs: Self = std::fs::read(Self::path())
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();

        prefs.width = prefs.width.clamp(80, 300);
        prefs.speed = prefs.speed.clamp(10, 100);
        prefs
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::path();

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let temp = path.with_extension(format!("{}.tmp", std::process::id()));

        std::fs::write(&temp, serde_json::to_vec_pretty(self)?)?;

        std::fs::rename(temp, path)?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
pub enum OptionKey {
    Icon,
    Name,
    Scrolling,
    Percentage,
    ProgressBar,
    Artwork,
    SolidBlack,
    Expanded,
    Controls,
}

pub fn parse_colour(value: &str) -> Option<cosmic::iced::Color> {
    let value = value.trim();
    let hex = value.strip_prefix('#').unwrap_or(value);

    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }

    let rgb = u32::from_str_radix(hex, 16).ok()?;

    Some(cosmic::iced::Color::from_rgb8(
        ((rgb >> 16) & 255) as u8,
        ((rgb >> 8) & 255) as u8,
        (rgb & 255) as u8,
    ))
}

impl Preferences {
    pub fn progress_style(&self) -> cosmic::widget::progress_bar::style::Class {
        let style = cosmic::widget::progress_bar::style::Class::default();

        if let Some(colour) = parse_colour(&self.progress_colour) {
            style.bar_color(colour)
        } else {
            style
        }
    }

    pub fn format_speed(&self, bytes: u64) -> String {
        if self.speed_mbps {
            format!("{:.1} Mbps", bytes as f64 * 8.0 / 1e6)
        } else {
            format!("{:.1} MB/s", bytes as f64 / 1e6)
        }
    }
}
