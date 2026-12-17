# Changelog

## 1.0.0

- First stable release candidate of Steam Monitor, a native Rust COSMIC panel applet.
- Real-time Steam download progress, queue, artwork, speed, ETA, pause/resume and notifications.
- Customisable appearance and persistent preferences.
- Signed release verification, confirmed Debian graphical updates and local recovery.
- Fix compiled-version comparison and test it against the release tag parser.
- Pop!_OS 24.04 x86_64 is the tested platform; Fedora and Arch packaging remain experimental.

## 0.9.9

- Require a signed release manifest in the standalone installer and generate Arch recipes from trusted source.
- Stop copying Git author email addresses into Debian package metadata.
- Add signing-key ignore rules and document experimental distribution support.
- Test stable release selection, reject malformed version tags, and prevent graphical rollback from 1.x to initial 0.x test builds.

## 0.9.8

- Add a maintainer-only local publisher that verifies the exact successful build and signs its manifest before publishing an experimental release.
- Retain the signing key on the maintainer's computer; no GitHub signing secret is required.
- Restrict graphical rollback to v0.9.7 or later to retain the hardened installer.
- Prepare end-to-end validation of protected graphical upgrades.

## 0.9.7

- Add a dedicated Debian installation helper invoked with administrator authentication.
- Reverify signatures, package hashes and metadata in root-owned staging before APT runs.
- Accept only bounded package streams and validated upgrade or rollback targets; no caller-supplied privileged file paths or APT flags.
- Add installer transition and malformed stream tests.

## 0.9.6

- Pin the maintainer Ed25519 verification key.
- Require signed release manifests for graphical upgrades, rollback and copied installation commands.
- Save the signature alongside recovery packages; reject missing or invalid signatures.
- Exclude pre-signing versions from graphical rollback to prevent loss of signature enforcement.
- Add automated signature and tampering tests.

## 0.9.5

- Discover the newest older locally saved Debian recovery package.
- Add confirmed graphical rollback with package checksum and identity verification, polkit authentication and installed-version verification.
- Preserve recovery files and user preferences when restoring a package.
- Allow offline rollback when dependencies are already available locally.
- Automatic crash recovery and independent release signatures remain future work.

## 0.9.4

- Request a supervised COSMIC applet restart instead of a clean exit after an upgrade.
- Add an independent restart test in private testing mode.
- Shorten successful update notifications.

## 0.9.3

- Remember the opt-in private pre-release testing preference across restarts.
- Use the saved release channel for automatic startup checks.
- Refresh release information when switching channels with automatic checks enabled.
- Private test release for validating graphical upgrades from 0.9.2.

## 0.9.2

- Optional checks at startup and every six hours; optional desktop update notifications.
- Experimental graphical Debian/Ubuntu/Pop!_OS upgrade with explicit confirmation and polkit authentication.
- Verify release checksums and package metadata; save a recovery package before installation.
- Verify the installed package version after APT completes.
- Manual rollback recovery; automatic rollback is not yet implemented.

## 0.9.1

- Clearer release comparison, including development builds newer than published releases.
- Render release-note headings and lists as readable text.
- Add clipboard feedback and adjust update panel spacing.
- Improve generated installation command cleanup and APT access.
- Generate and verify release checksums in the build workflow.

## 0.9.0

- Add software updates screen with manual release checking.
- Opt-in private release checks through GitHub CLI.
- Copy installation and uninstallation commands.

## 0.6.3

- System-themed defaults for new installations.
- Removed obsolete Python bridge.
- Preserved existing user preferences.

## 0.6.2

- Official white application logo.
- Alternative red logo.
- Transparent icon background.
- Connection and reliability testing.

## 0.6.1

- Renamed application to Steam Monitor.

## 0.6.0

- Native Rust HTTP and WebSocket backend.

## 0.5.2

- Desktop notifications and notification settings.

## 0.5.0 - 0.5.1

- Persistent preferences and customisation.

## 0.4.0

- Pause and resume controls.

## Earlier development

- COSMIC panel integration.
- Live download monitoring.
- Game artwork and icons.
- Smooth scrolling titles.
- Expandable download details.
