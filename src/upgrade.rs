// SPDX-License-Identifier: MPL-2.0
// Graphical Debian package upgrade. No shell is run with elevated privileges.
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

struct Work(PathBuf);
impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn output(mut cmd: Command, seconds: u64) -> Result<Vec<u8>, String> {
    cmd.kill_on_drop(true).stdin(Stdio::null());
    let result = tokio::time::timeout(Duration::from_secs(seconds), cmd.output())
        .await.map_err(|_| "Package preparation timed out".to_string())?
        .map_err(|_| "A required package tool could not start".to_string())?;
    if !result.status.success() {
        return Err("Package preparation failed. No installation was started.".into());
    }
    Ok(result.stdout)
}

async fn work() -> Result<Work, String> {
    let mut cmd = Command::new("/usr/bin/mktemp");
    cmd.args(["-d", "/tmp/steam-monitor-update.XXXXXXXX"]);
    let path = String::from_utf8(output(cmd, 10).await?).map_err(|_| "Invalid temporary directory")?;
    Ok(Work(PathBuf::from(path.trim())))
}

fn tag_version(tag: &str) -> Option<&str> {
    let v = tag.strip_prefix('v')?;
    let parts: Vec<_> = v.split('.').collect();
    if parts.len() != 3 || !parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && (p.len() == 1 || !p.starts_with('0')) && p.parse::<u64>().is_ok()) {
        return None;
    }
    Some(v)
}

async fn fetch(tag: &str, private: bool, dir: &Path) -> Result<PathBuf, String> {
    let version = tag_version(tag).ok_or("Invalid release version")?;
    let file = format!("steam-monitor_{version}-1_amd64.deb");
    if private {
        let mut cmd = Command::new("gh");
        cmd.args(["release", "download", tag, "--repo", "Richm246/steam-monitor", "--pattern", &file, "--pattern", "SHA256SUMS", "--pattern", "SHA256SUMS.sig"]).current_dir(dir);
        output(cmd, 180).await?;
    } else {
        for name in [&file[..], "SHA256SUMS", "SHA256SUMS.sig"] {
            let mut cmd = Command::new("/usr/bin/curl");
            cmd.args(["--disable", "--fail", "--silent", "--show-error", "--location", "--proto", "=https", "--proto-redir", "=https", "--max-time", "180", "--output", name,
                &format!("https://github.com/Richm246/steam-monitor/releases/download/{tag}/{name}")]).current_dir(dir);
            output(cmd, 190).await?;
        }
    }
    verify(tag, dir).await
}

async fn verify(tag: &str, dir: &Path) -> Result<PathBuf, String> {
    let version = tag_version(tag).ok_or("Invalid release version")?;
    let file = format!("steam-monitor_{version}-1_amd64.deb");
    if !regular_file(&dir.join(&file)) || !regular_file(&dir.join("SHA256SUMS")) {
        return Err("Missing or invalid recovery/package files".into());
    }
    crate::signature::verify_manifest(dir).await?;
    let sums = std::fs::read_to_string(dir.join("SHA256SUMS")).map_err(|_| "Missing release checksums")?;
    let expected = sums.lines().filter_map(|line| line.split_once("  ")).find(|(hash, name)| *name == file && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).ok_or("Package checksum missing")?.0;
    let mut cmd = Command::new("/usr/bin/sha256sum");
    cmd.arg(&file).current_dir(dir);
    let digest = String::from_utf8(output(cmd, 30).await?).map_err(|_| "Invalid checksum")?;
    if !digest.split_whitespace().next().is_some_and(|h| h.eq_ignore_ascii_case(expected)) {
        return Err("Package checksum did not match. Installation blocked.".into());
    }
    let package = dir.join(file);
    for (field, expected) in [("Package", "steam-monitor".to_string()), ("Version", format!("{version}-1")), ("Architecture", "amd64".to_string())] {
        let mut cmd = Command::new("/usr/bin/dpkg-deb");
        cmd.arg("-f").arg(&package).arg(field);
        let value = String::from_utf8(output(cmd, 15).await?).map_err(|_| "Invalid package metadata")?;
        if value.trim() != expected {
            return Err("Unexpected package identity or version. Installation blocked.".into());
        }
    }
    Ok(package)
}

async fn installed_version() -> Result<String, String> {
    let mut cmd = Command::new("/usr/bin/dpkg-query");
    cmd.args(["-W", "-f=${Status}\t${Version}", "steam-monitor"]);
    let value = String::from_utf8(output(cmd, 10).await?).map_err(|_| "Invalid installed version")?;
    value.strip_prefix("install ok installed\t").map(|v| v.trim().to_owned()).ok_or("Steam Monitor is not installed through APT".into())
}

fn cache_root() -> Result<PathBuf, String> {
    let base = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()).map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache"))).ok_or("No user cache directory")?;
    Ok(base.join("steam-monitor/recovery"))
}

fn backup(package: &Path, work: &Path) -> Result<PathBuf, String> {
    use std::os::unix::fs::PermissionsExt;
    let root = cache_root()?;
    std::fs::create_dir_all(&root).map_err(|_| "Cannot create recovery directory")?;
    let dir = root.join(work.file_name().ok_or("Invalid recovery directory")?);
    std::fs::create_dir(&dir).map_err(|_| "Cannot create recovery copy")?;
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).map_err(|_| "Cannot secure recovery directory")?;
    let dest = dir.join(package.file_name().ok_or("Invalid package name")?);
    std::fs::copy(package, &dest).map_err(|_| "Cannot save recovery package")?;
    std::fs::copy(work.join("SHA256SUMS"), dir.join("SHA256SUMS")).map_err(|_| "Cannot save recovery checksum")?;
    std::fs::copy(work.join("SHA256SUMS.sig"), dir.join("SHA256SUMS.sig")).map_err(|_| "Cannot save recovery signature")?;
    Ok(dest)
}

fn regular_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_file())
}

#[derive(Debug, Clone)]
pub struct Recovery {
    pub tag: String,
    directory: PathBuf,
}

fn number(tag: &str) -> Option<(u64, u64, u64)> {
    let mut parts = tag_version(tag)?.split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

fn older(tag: &str) -> bool {
    matches!((number(tag), number(&format!("v{}", crate::updates::CURRENT))), (Some(a), Some(b)) if a >= (0, 9, 7) && a < b && (b < (1, 0, 0) || a >= (1, 0, 0)))
}

// Only consider previously saved local copies, never arbitrary paths from release notes.
pub fn find_recovery() -> Option<Recovery> {
    let root = cache_root().ok()?;
    let mut candidates = Vec::new();
    for entry in std::fs::read_dir(root).ok()?.flatten() {
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) { continue; }
        let dir = entry.path();
        if !entry.file_name().to_string_lossy().starts_with("steam-monitor-update.") || !regular_file(&dir.join("SHA256SUMS")) || !regular_file(&dir.join("SHA256SUMS.sig")) { continue; }
        let Ok(files) = std::fs::read_dir(&dir) else { continue; };
        for file in files.flatten() {
            if !file.file_type().is_ok_and(|kind| kind.is_file()) { continue; }
            let name = file.file_name();
            let Some(version) = name.to_str().and_then(|name| name.strip_prefix("steam-monitor_")).and_then(|name| name.strip_suffix("-1_amd64.deb")) else { continue; };
            let tag = format!("v{version}");
            if older(&tag) { candidates.push(Recovery { tag, directory: dir.clone() }); }
        }
    }
    candidates.into_iter().max_by_key(|candidate| number(&candidate.tag))
}

const INSTALLER: &str = "/usr/libexec/steam-monitor-install";

fn bundle(dir: &Path, package: &Path) -> Result<std::fs::File, String> {
    use std::io::{Read, Write, Seek, SeekFrom};
    use std::os::unix::fs::OpenOptionsExt;
    let path = dir.join("install-stream");
    let mut out = std::fs::OpenOptions::new().read(true).write(true).create_new(true)
        .mode(0o600).open(&path).map_err(|_| "Cannot create installation stream")?;
    for (source, min, max) in [(dir.join("SHA256SUMS"), 1, 65536), (dir.join("SHA256SUMS.sig"), 64, 64), (package.to_path_buf(), 1, 256 * 1024 * 1024)] {
        if !regular_file(&source) { return Err("Invalid installation stream input".into()); }
        let input = std::fs::File::open(&source).map_err(|_| "Cannot open verified package")?;
        let size = input.metadata().map_err(|_| "Cannot inspect package")?.len();
        if !(min..=max).contains(&size) { return Err("Invalid installation stream size".into()); }
        out.write_all(&size.to_be_bytes()).map_err(|_| "Cannot write installation stream")?;
        if std::io::copy(&mut input.take(size), &mut out).map_err(|_| "Cannot stage installation stream")? != size {
            return Err("Incomplete installation stream".into());
        }
    }
    out.flush().map_err(|_| "Cannot flush installation stream")?;
    out.seek(SeekFrom::Start(0)).map_err(|_| "Cannot rewind installation stream")?;
    Ok(out)
}

async fn privileged_install(mode: &str, target: &str, dir: &Path, package: &Path) -> Result<(), String> {
    let dir = dir.to_path_buf();
    let package = package.to_path_buf();
    let input = tokio::task::spawn_blocking(move || bundle(&dir, &package)).await
        .map_err(|_| "Cannot prepare installation stream")??;
    // The installed helper receives data only, never user-selected paths.
    // It re-verifies in a private root-owned directory after authentication.
    let status = Command::new("/usr/bin/pkexec").arg("--disable-internal-agent").arg(INSTALLER)
        .arg(mode).arg(target).stdin(Stdio::from(input)).stdout(Stdio::null())
        .stderr(Stdio::inherit()).status().await.map_err(|_| "Could not start graphical authentication")?;
    if !status.success() { return Err("Authentication cancelled, package rejected, or installation failed.".into()); }
    Ok(())
}

pub async fn rollback(candidate: Recovery) -> Result<String, String> {
    if !older(&candidate.tag) { return Err("Recovery version is not eligible for signed rollback.".into()); }
    if installed_version().await? != format!("{}-1", crate::updates::CURRENT) {
        return Err("Installed package differs from running applet. Restart first.".into());
    }
    let version = tag_version(&candidate.tag).ok_or("Invalid recovery version")?;
    let file = format!("steam-monitor_{version}-1_amd64.deb");
    // Stage a private copy and recheck it immediately before requesting privilege.
    let staged = work().await?;
    for name in [&file[..], "SHA256SUMS", "SHA256SUMS.sig"] {
        let source = candidate.directory.join(name);
        if !regular_file(&source) { return Err("Recovery files are missing or invalid.".into()); }
        std::fs::copy(source, staged.0.join(name)).map_err(|_| "Cannot read recovery files")?;
    }
    let package = verify(&candidate.tag, &staged.0).await?;
    privileged_install("rollback", version, &staged.0, &package).await
        .map_err(|e| format!("{e} Recovery files retained."))?;
    if installed_version().await? != format!("{version}-1") {
        return Err("APT did not confirm the recovery version. Recovery files retained.".into());
    }
    Ok(format!("Restored {}. Restart Steam Monitor to use it. Your settings were not changed.", candidate.tag))
}

pub fn supported(uninstall: &str) -> bool {
    uninstall == "sudo apt remove steam-monitor" && std::env::consts::ARCH == "x86_64"
        && Path::new("/usr/bin/pkexec").is_file() && Path::new("/usr/bin/apt-get").is_file()
        && Path::new(INSTALLER).is_file()
}

pub async fn install(tag: String, private: bool) -> Result<String, String> {
    let current = crate::updates::CURRENT;
    let target = tag_version(&tag).ok_or("Invalid target version")?;
    let installed = installed_version().await?;
    if installed != format!("{current}-1") {
        return Err("Installed package differs from running applet. Restart it first.".into());
    }
    if !crate::updates::is_newer_tag(&tag) {
        return Err("Target is not a newer version.".into());
    }
    let previous = work().await?;
    let old = fetch(&format!("v{current}"), private, &previous.0).await
        .map_err(|e| format!("Cannot prepare recovery package: {e}"))?;
    let recovery = backup(&old, &previous.0)?;
    let next = work().await?;
    let package = fetch(&tag, private, &next.0).await?;
    privileged_install("upgrade", target, &next.0, &package).await
        .map_err(|e| format!("{e} Recovery package: {}", recovery.display()))?;
    if installed_version().await? != format!("{target}-1") {
        return Err(format!("APT did not confirm the new version. Recovery package: {}", recovery.display()));
    }
    Ok(format!("Installed {tag}. Restart Steam Monitor to use it. Recovery package: {}", recovery.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_ordering() {
        assert!(number("v0.10.0") > number("v0.9.9"));
        assert_eq!(number("v01.2.3"), None);
        assert!(!older("v0.9.5"));
        assert!(!older("v0.9.6"));
        assert!(!older(&format!("v{}", crate::updates::CURRENT)));
    }
    #[test]
    fn valid_tags() {
        assert_eq!(tag_version("v0.9.3"), Some("0.9.3"));
        for tag in ["v0.9.3-rc1", "v0.9.3/..", "v01.2.3", "1.2.3", "v1.2", "v1.2.3;id"] {
            assert!(tag_version(tag).is_none());
        }
    }
}
