// SPDX-License-Identifier: MPL-2.0
// Privileged Debian installer. Only a signed package stream is accepted;
// no caller-supplied paths, shell, environment, or package manager flags.
use std::fs::{self, OpenOptions, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const KEY: &str = include_str!("../../resources/release-signing-public.pem");
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const MAX_PACKAGE: u64 = 256 * 1024 * 1024;

struct Stage(PathBuf);
impl Drop for Stage {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.env_clear().env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .env("HOME", "/root").env("LANG", "C").current_dir("/")
        .stdin(Stdio::null());
    cmd
}

fn output(cmd: &mut Command) -> Result<String, String> {
    let result = cmd.output().map_err(|e| e.to_string())?;
    if !result.status.success() { return Err("Required verification tool failed".into()); }
    String::from_utf8(result.stdout).map_err(|_| "Invalid tool output".into())
}

fn version(s: &str) -> Option<(u64,u64,u64)> {
    let mut parts = s.split('.');
    let mut next = || {
        let p = parts.next()?;
        if p.is_empty() || (p.len() > 1 && p.starts_with('0')) || !p.bytes().all(|b| b.is_ascii_digit()) { return None; }
        p.parse::<u64>().ok()
    };
    let result = (next()?, next()?, next()?);
    if parts.next().is_some() { return None; }
    Some(result)
}

fn eligible(mode: &str, target: &str, current: &str) -> bool {
    match (version(target), version(current)) {
        (Some(t), Some(c)) if t >= (0,9,7) => match mode {
            "upgrade" => t > c,
            "rollback" => t < c && (c < (1, 0, 0) || t >= (1, 0, 0)),
            _ => false,
        },
        _ => false,
    }
}

fn installed() -> Result<String, String> {
    output(command("/usr/bin/dpkg-query").args(["-W", "-f=${Status}\t${Version}", "steam-monitor"]))
}

fn read_part(input: &mut impl Read, dest: &Path, min: u64, max: u64) -> Result<(), String> {
    let mut header = [0u8; 8];
    input.read_exact(&mut header).map_err(|_| "Missing package stream header")?;
    let size = u64::from_be_bytes(header);
    if !(min..=max).contains(&size) { return Err("Invalid package stream size".into()); }
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600)
        .open(dest).map_err(|e| e.to_string())?;
    let written = io::copy(&mut input.take(size), &mut file).map_err(|e| e.to_string())?;
    if written != size { return Err("Truncated package stream".into()); }
    file.flush().map_err(|e| e.to_string())
}

use std::os::unix::fs::OpenOptionsExt;

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 || !eligible(&args[1], &args[2], CURRENT) {
        return Err("Invalid requested package transition".into());
    }
    if output(command("/usr/bin/id").arg("-u"))?.trim() != "0" {
        return Err("Administrator authorisation required".into());
    }
    if installed()?.trim() != format!("install ok installed\t{CURRENT}-1") {
        return Err("Installed package does not match installer version".into());
    }
    let target = &args[2];
    let name = format!("steam-monitor_{target}-1_amd64.deb");
    let path = output(command("/usr/bin/mktemp").args(["-d", "/var/tmp/steam-monitor-install.XXXXXXXX"]))?;
    let stage = Stage(PathBuf::from(path.trim()));
    let dir = &stage.0;
    let manifest = dir.join("SHA256SUMS");
    let signature = dir.join("SHA256SUMS.sig");
    let package = dir.join(&name);
    let key = dir.join("trusted-key.pem");
    let mut input = io::stdin().lock();
    read_part(&mut input, &manifest, 1, 65536)?;
    read_part(&mut input, &signature, 64, 64)?;
    read_part(&mut input, &package, 1, MAX_PACKAGE)?;
    let mut trailing = [0u8; 1];
    if input.read(&mut trailing).map_err(|e| e.to_string())? != 0 {
        return Err("Unexpected trailing package data".into());
    }
    fs::write(&key, KEY).map_err(|e| e.to_string())?;
    output(command("/usr/bin/openssl").args(["pkeyutl", "-verify", "-rawin", "-pubin", "-inkey"])
        .arg(&key).arg("-in").arg(&manifest).arg("-sigfile").arg(&signature))?;
    let sums = fs::read_to_string(&manifest).map_err(|e| e.to_string())?;
    let mut matches = sums.lines().filter_map(|line| line.split_once("  ")).filter(|(_, filename)| *filename == name);
    let (hash, _) = matches.next().ok_or("Signed manifest does not cover package")?;
    if matches.next().is_some() || hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid signed checksum".into());
    }
    let digest = output(command("/usr/bin/sha256sum").arg(&package))?;
    if !digest.split_whitespace().next().is_some_and(|s| s.eq_ignore_ascii_case(hash)) {
        return Err("Root-side package checksum verification failed".into());
    }
    for (field, expected) in [("Package", "steam-monitor".to_string()), ("Version", format!("{target}-1")), ("Architecture", "amd64".to_string())] {
        if output(command("/usr/bin/dpkg-deb").arg("-f").arg(&package).arg(field))?.trim() != expected {
            return Err("Root-side package identity verification failed".into());
        }
    }
    if installed()?.trim() != format!("install ok installed\t{CURRENT}-1") {
        return Err("Installed version changed during verification".into());
    }
    // Root owns both the package and its parent. Allow _apt to read, never write.
    fs::set_permissions(dir, Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    fs::set_permissions(&package, Permissions::from_mode(0o644)).map_err(|e| e.to_string())?;
    let mut apt = command("/usr/bin/apt-get");
    apt.args(["--assume-yes", "--no-remove"]);
    if args[1] == "rollback" { apt.arg("--allow-downgrades"); }
    let status = apt.arg("install").arg(&package).status().map_err(|e| e.to_string())?;
    if !status.success() || installed()?.trim() != format!("install ok installed\t{target}-1") {
        return Err("APT did not confirm requested installation".into());
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Steam Monitor installer: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transitions() {
        assert!(eligible("upgrade", "0.10.0", "0.9.8"));
        assert!(eligible("rollback", "0.9.7", "0.9.8"));
        assert!(!eligible("rollback", "0.9.6", "0.9.8"));
        assert!(!eligible("rollback", "0.9.9", "1.0.0"));
        assert!(eligible("rollback", "1.0.0", "1.0.1"));
        for (mode, target) in [("upgrade","0.9.6"),("rollback","0.9.5"),("rollback","0.9.7"),("upgrade","01.2.3"),("upgrade","1.2.3/.."),("anything","1.2.3")] {
            assert!(!eligible(mode, target, "0.9.7"));
        }
    }
    #[test]
    fn rejects_bad_streams() {
        let path = std::env::temp_dir().join(format!("unused-steam-monitor-test-{}", std::process::id()));
        assert!(read_part(&mut &[][..], &path, 1, 64).is_err());
        assert!(read_part(&mut &0u64.to_be_bytes()[..], &path, 1, 64).is_err());
        assert!(read_part(&mut &65u64.to_be_bytes()[..], &path, 1, 64).is_err());
    }
}
