// SPDX-License-Identifier: MPL-2.0
use serde::Deserialize;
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
    let mut parts = tag.strip_prefix('v').unwrap_or(tag).split('.');
    let result = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    if parts.next().is_some() { return None; }
    Some(result)
}
pub fn newer(release: &Release) -> bool {
    matches!((version(&release.tag_name), version(CURRENT)), (Some(a), Some(b)) if a > b)
}
pub async fn check(test_private: bool) -> Result<Option<Release>, String> {
    let api = "https://api.github.com/repos/Richm246/steam-monitor/releases?per_page=100";
    let mut command = if test_private {
        let mut c = tokio::process::Command::new("gh");
        c.args(["api", "repos/Richm246/steam-monitor/releases?per_page=100"]);
        c
    } else {
        let mut c = tokio::process::Command::new("curl");
        c.args(["--fail", "--silent", "--show-error", "--max-time", "15", "--proto", "=https", "-H", "Accept: application/vnd.github+json", "-H", "User-Agent: Steam-Monitor", api]);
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
    Ok(releases.into_iter().filter(|r| !r.draft && (test_private || !r.prerelease) && version(&r.tag_name).is_some()).max_by_key(|r| version(&r.tag_name)))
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
pub fn install_command(release: &Release, private: bool) -> Option<String> {
    let (a,b,c) = version(&release.tag_name)?;
    let tag = format!("v{a}.{b}.{c}");
    if release.tag_name != tag || std::env::consts::ARCH != "x86_64" { return None; }
    let uninstall = uninstall_command();
    let (file, install) = if uninstall.starts_with("sudo apt") {
        (format!("steam-monitor_{a}.{b}.{c}-1_amd64.deb"), "sudo apt install")
    } else if uninstall.starts_with("sudo dnf") {
        (format!("steam-monitor-{a}.{b}.{c}-1.x86_64.rpm"), "sudo dnf install")
    } else { return None; };
    let download = if private {
        format!("gh release download {tag} --repo Richm246/steam-monitor --pattern '{file}' --pattern SHA256SUMS")
    } else {
        format!("curl --fail --location --proto '=https' --remote-name 'https://github.com/Richm246/steam-monitor/releases/download/{tag}/{file}' && curl --fail --location --proto '=https' --remote-name 'https://github.com/Richm246/steam-monitor/releases/download/{tag}/SHA256SUMS'")
    };
    Some(format!("(set -e; cd \"$(mktemp -d)\"; {download}; grep -E '^[0-9a-fA-F]{{64}}  {}$' SHA256SUMS > checksum; sha256sum -c checksum; {install} './{file}')", file.replace('.', "\\.")))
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
    }
}
