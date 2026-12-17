// SPDX-License-Identifier: MPL-2.0
use serde::Deserialize;
use std::cmp::Ordering;
use std::process::Stdio;
use std::time::Duration;
pub const RELEASES: &str = "https://github.com/Richm246/steam-monitor/releases";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub body: Option<String>,
    pub prerelease: bool,
    pub draft: bool,
}
fn version(tag: &str) -> Option<(u64,u64,u64)> {
    let mut parts = tag.strip_prefix('v')?.split('.');
    let mut next = || {
        let part = parts.next()?;
        if part.is_empty() || (part.len() > 1 && part.starts_with('0')) || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        part.parse::<u64>().ok()
    };
    let result = (next()?, next()?, next()?);
    if parts.next().is_some() { return None; }
    Some(result)
}
fn current_version() -> Option<(u64,u64,u64)> {
    version(&format!("v{CURRENT}"))
}

pub fn is_newer_tag(tag: &str) -> bool {
    matches!((version(tag), current_version()), (Some(a), Some(b)) if a > b)
}

pub fn compare(release: &Release) -> Option<Ordering> {
    Some(version(&release.tag_name)?.cmp(&current_version()?))
}

// Display simple Markdown headings and lists as safe text.
pub fn note_lines(notes: &str) -> Vec<(bool, String)> {
    notes.chars().take(5000).collect::<String>().lines().map(|line| {
        let line = line.trim();
        if let Some((prefix, title)) = line.split_once(' ') {
            if (1..=6).contains(&prefix.len()) && prefix.bytes().all(|b| b == b'#') {
                return (true, title.to_string());
            }
        }
        if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            return (false, format!("• {item}"));
        }
        (false, line.to_string())
    }).collect()
}
fn select_release(releases: Vec<Release>, test_private: bool) -> Option<Release> {
    releases.into_iter().filter(|r| {
        !r.draft && (test_private || !r.prerelease)
            && version(&r.tag_name).is_some_and(|v| test_private || v >= (1, 0, 0))
    }).max_by_key(|r| version(&r.tag_name))
}

pub async fn check(test_private: bool) -> Result<Option<Release>, String> {
    let api = "https://api.github.com/repos/Richm246/steam-monitor/releases?per_page=100";
    let mut command = if test_private {
        let mut c = tokio::process::Command::new("gh");
        c.args(["api", "repos/Richm246/steam-monitor/releases?per_page=100"]);
        c
    } else {
        let mut c = tokio::process::Command::new("curl");
        c.args(["--disable", "--fail", "--silent", "--show-error", "--max-time", "15", "--proto", "=https", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: Steam-Monitor", api]);
        c
    };
    command.kill_on_drop(true).stdin(Stdio::null());
    let output = tokio::time::timeout(Duration::from_secs(20), command.output()).await
        .map_err(|_| "Update check timed out".to_string())?
        .map_err(|_| if test_private { "GitHub CLI is unavailable".to_string() } else { "curl is unavailable".to_string() })?;
    if !output.status.success() {
        return Err(if test_private { "GitHub CLI check failed. Check your login.".into() } else { "Cannot reach public releases. The repository may still be private.".into() });
    }
    let releases: Vec<Release> = serde_json::from_slice(&output.stdout)
        .map_err(|_| "Invalid release response".to_string())?;
    Ok(select_release(releases, test_private))
}
pub fn uninstall_command() -> &'static str {
    if installed("dpkg-query", &["-W", "-f=${Status}", "steam-monitor"], Some("install ok installed")) {
        "sudo apt remove steam-monitor"
    } else if installed("rpm", &["-q", "steam-monitor"], None) {
        "sudo dnf remove steam-monitor"
    } else if installed("pacman", &["-Q", "steam-monitor-bin"], None) {
        "sudo pacman -R steam-monitor-bin"
    } else {
        "Manual installation: see the Steam Monitor documentation."
    }
}
fn installed(program: &str, args: &[&str], expected: Option<&str>) -> bool {
    std::process::Command::new(program).args(args).output().ok().is_some_and(|o| o.status.success() && expected.is_none_or(|e| String::from_utf8_lossy(&o.stdout).trim() == e))
}
pub fn install_command(release: &Release, private: bool, uninstall: &str) -> Option<String> {
    let (a,b,c) = version(&release.tag_name)?;
    let tag = format!("v{a}.{b}.{c}");
    if release.tag_name != tag || std::env::consts::ARCH != "x86_64" { return None; }
    let (file, install) = if uninstall.starts_with("sudo apt") {
        (format!("steam-monitor_{a}.{b}.{c}-1_amd64.deb"), "sudo apt install")
    } else if uninstall.starts_with("sudo dnf") {
        (format!("steam-monitor-{a}.{b}.{c}-1.x86_64.rpm"), "sudo dnf install")
    } else { return None; };
    let download = if private {
        format!("gh release download {tag} --repo Richm246/steam-monitor --pattern '{file}' --pattern SHA256SUMS --pattern SHA256SUMS.sig")
    } else {
        format!("curl --disable --fail --location --proto '=https' --proto-redir '=https' --remote-name 'https://github.com/Richm246/steam-monitor/releases/download/{tag}/{file}' && curl --disable --fail --location --proto '=https' --proto-redir '=https' --remote-name 'https://github.com/Richm246/steam-monitor/releases/download/{tag}/SHA256SUMS' && curl --disable --fail --location --proto '=https' --proto-redir '=https' --remote-name 'https://github.com/Richm246/steam-monitor/releases/download/{tag}/SHA256SUMS.sig'")
    };
    let key = crate::signature::PUBLIC_KEY;
    Some(format!("(set -e; work=$(mktemp -d); trap 'rm -rf -- \"$work\"' EXIT; cd \"$work\"; {download}; printf '%s' '{key}' > trusted-release-key.pem; /usr/bin/openssl pkeyutl -verify -rawin -pubin -inkey trusted-release-key.pem -in SHA256SUMS -sigfile SHA256SUMS.sig; grep -E '^[0-9a-fA-F]{{64}}  {}$' SHA256SUMS > checksum; sha256sum --strict -c checksum; chmod 755 \"$work\"; chmod 644 '{file}'; {install} './{file}')", file.replace('.', "\\.")))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numeric_versions() {
        assert!(version("v0.10.0") > version("v0.9.0"));
        assert_eq!(version("v1.0.0"), Some((1,0,0)));
        assert_eq!(version("v1.0.0-rc1"), None);
        assert_eq!(version("v1.0.0.1"), None);
        assert_eq!(version("v01.0.0"), None);
        assert_eq!(version("1.0.0"), None);
    }
    #[test]
    fn compares_release_to_compiled_version() {
        let (major, minor, patch) = current_version().expect("valid compiled version");
        let same = Release { tag_name: format!("v{CURRENT}"), body: None, prerelease: false, draft: false };
        let newer = Release { tag_name: format!("v{major}.{minor}.{}", patch + 1), ..same.clone() };
        assert_eq!(compare(&same), Some(Ordering::Equal));
        assert_eq!(compare(&newer), Some(Ordering::Greater));
        assert!(!is_newer_tag(&same.tag_name));
        assert!(is_newer_tag(&newer.tag_name));
    }
    #[test]
    fn stable_channel_excludes_test_and_draft_releases() {
        let release = |tag: &str, prerelease, draft| Release { tag_name: tag.into(), body: None, prerelease, draft };
        let releases = vec![
            release("v0.9.9", false, false),
            release("v1.0.0", false, false),
            release("v1.1.0", true, false),
            release("v2.0.0", false, true),
            release("v03.0.0", false, false),
        ];
        assert_eq!(select_release(releases.clone(), false).unwrap().tag_name, "v1.0.0");
        assert_eq!(select_release(releases, true).unwrap().tag_name, "v1.1.0");
    }
    #[test]
    fn copied_command_requires_signature() {
        if std::env::consts::ARCH != "x86_64" { return; }
        let release = Release { tag_name: "v1.0.0".into(), body: None, prerelease: false, draft: false };
        let command = install_command(&release, false, "sudo apt remove steam-monitor").unwrap();
        assert!(command.contains(crate::signature::PUBLIC_KEY));
        assert!(command.contains("SHA256SUMS.sig"));
        assert!(command.find("pkeyutl -verify").unwrap() < command.find("sha256sum --strict").unwrap());
        assert!(command.find("sha256sum --strict").unwrap() < command.find("sudo apt install").unwrap());
    }
    #[test]
    fn release_note_formatting() {
        assert_eq!(note_lines("## Features\n- New menu\nPlain text"), vec![(true, "Features".into()), (false, "• New menu".into()), (false, "Plain text".into())]);
    }
}
