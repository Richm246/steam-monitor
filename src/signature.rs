// SPDX-License-Identifier: MPL-2.0
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

pub const PUBLIC_KEY: &str = include_str!("../resources/release-signing-public.pem");

fn regular_size(path: &Path, min: u64, max: u64) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_file() && (min..=max).contains(&m.len()))
}

// The caller uses a fresh private staging directory. Never trust a key
// obtained from a release or recovery directory.
pub async fn verify_manifest(dir: &Path) -> Result<(), String> {
    let key = dir.join("trusted-release-key.pem");
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&key)
        .map_err(|_| "Cannot stage pinned public key".to_string())?;
    file.write_all(PUBLIC_KEY.as_bytes()).map_err(|_| "Cannot write pinned public key".to_string())?;
    drop(file);
    verify_with_key(dir, &key).await
}

async fn verify_with_key(dir: &Path, key: &Path) -> Result<(), String> {
    let manifest = dir.join("SHA256SUMS");
    let signature = dir.join("SHA256SUMS.sig");
    if !regular_size(&manifest, 1, 65536) || !regular_size(&signature, 64, 64) {
        return Err("Release signature or manifest is missing or invalid. Installation blocked.".into());
    }
    let mut cmd = tokio::process::Command::new("/usr/bin/openssl");
    cmd.args(["pkeyutl", "-verify", "-rawin", "-pubin", "-inkey"])
        .arg(key).arg("-in").arg(manifest).arg("-sigfile").arg(signature)
        .stdin(Stdio::null()).kill_on_drop(true);
    let result = tokio::time::timeout(Duration::from_secs(10), cmd.output()).await
        .map_err(|_| "Release signature verification timed out".to_string())?
        .map_err(|_| "OpenSSL is unavailable; cannot verify release".to_string())?;
    if !result.status.success() {
        return Err("Release signature does not match our trusted key. Installation blocked.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
    fn run(dir: &Path, args: &[&str]) {
        assert!(std::process::Command::new("/usr/bin/openssl").args(args).current_dir(dir).output().unwrap().status.success());
    }

    #[tokio::test]
    async fn accepts_valid_signature_and_rejects_tampering() {
        let output = std::process::Command::new("/usr/bin/mktemp").args(["-d", "/tmp/steam-monitor-signature-test.XXXXXXXX"]).output().unwrap();
        assert!(output.status.success());
        let temp = Temp(PathBuf::from(String::from_utf8(output.stdout).unwrap().trim()));
        let dir = &temp.0;
        // Test-only ephemeral keys; never use the maintainer key in CI.
        run(dir, &["genpkey", "-algorithm", "ED25519", "-out", "test-private.pem"]);
        run(dir, &["pkey", "-in", "test-private.pem", "-pubout", "-out", "test-public.pem"]);
        let key = dir.join("test-public.pem");
        std::fs::write(dir.join("SHA256SUMS"), b"test manifest\n").unwrap();
        assert!(verify_with_key(dir, &key).await.is_err());
        run(dir, &["pkeyutl", "-sign", "-rawin", "-inkey", "test-private.pem", "-in", "SHA256SUMS", "-out", "SHA256SUMS.sig"]);
        assert!(verify_with_key(dir, &key).await.is_ok());
        // A valid signature from a different key must fail.
        assert!(verify_manifest(dir).await.is_err());
        std::fs::write(dir.join("SHA256SUMS"), b"modified manifest\n").unwrap();
        assert!(verify_with_key(dir, &key).await.is_err());
        std::fs::write(dir.join("SHA256SUMS"), b"test manifest\n").unwrap();
        let mut signature = std::fs::read(dir.join("SHA256SUMS.sig")).unwrap();
        signature[0] ^= 1;
        std::fs::write(dir.join("SHA256SUMS.sig"), signature).unwrap();
        assert!(verify_with_key(dir, &key).await.is_err());
    }
}
