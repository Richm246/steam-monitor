<p align="center">
  <img src="resources/icon.svg" width="96" alt="Steam Monitor">
</p>

<h1 align="center">Steam Monitor</h1>

<p align="center">
Real-time Steam download monitoring for COSMIC.
</p>

## About

Steam Monitor is a customisable COSMIC desktop applet
written in Rust for monitoring and controlling Steam downloads.

## Features

- Real-time download progress
- Game icons and artwork
- Smooth scrolling titles
- Download and installation progress
- Network, peak and disk speeds
- Estimated remaining time
- Download queue monitoring
- Pause and resume controls
- Shader pre-caching detection
- Desktop completion and error notifications
- Custom progress bar colours
- Adjustable panel width and scrolling speed
- System-themed or solid black popup
- Persistent preferences
- Native Rust backend

## Screenshots

### Live download monitoring

<p align="center">
  <img src="docs/screenshots/download-details.webp" width="420" alt="Live Steam download statistics">
</p>

### Shader pre-caching

<p align="center">
  <img src="docs/screenshots/shader-precache.webp" width="320" alt="Shader pre-caching progress">
</p>

### Compact panel indicator

<p align="center">
  <img src="docs/screenshots/panel-indicator.webp" width="400" alt="COSMIC panel download indicator">
</p>

## Requirements

- Linux with COSMIC Desktop
- Steam desktop client
- Steam CEF debugging for live monitoring
- libnotify-bin for notifications

Tested on Pop!_OS 24.04.

## Steam connection

Steam Monitor uses Steam's unofficial local CEF debugging
interface on port 8080.

For native Steam, exit the client and launch it with
`steam -cef-enable-debugging`. If your Steam setup already enables CEF
debugging (for example through Decky), no additional launch flag is needed.
The applet connects to 127.0.0.1:8080.

Never expose this debugging interface to the network. Other local
processes may be able to interact with the Steam client through it.
Only enable debugging if you understand the risks; restart Steam
without debugging to disable it.

Steam client updates may affect compatibility.
Local Steam manifests provide limited fallback information.

Decky Loader and Python are not runtime requirements.

## Installation

### Supported systems

Steam Monitor is a COSMIC panel applet, not a standalone desktop application.
The x86_64 Debian package has been tested on Pop!_OS 24.04.
Other Debian-based COSMIC installations, Fedora RPMs and Arch packaging
are experimental. The generic archive requires compatible system libraries
(including glibc 2.39 or newer). Steam Flatpak paths are not yet supported.

### Install from a signed release

Download the matching package, SHA256SUMS and SHA256SUMS.sig from the
[releases page](https://github.com/Richm246/steam-monitor/releases).
Obtain the public verification key from a trusted copy of the project's
source, not from an untrusted package download.

For the command-line installer, check out the matching trusted source tag
and put the three downloaded files in a separate directory. Run
`bash install.sh --dry-run /path/to/downloads` first, then
`bash install.sh /path/to/downloads` to install. OpenSSL 3 is required.
The installer verifies the signed manifest and selected package before
installation. For Arch it generates the PKGBUILD from the checked-out
source template, rather than executing an arbitrary downloaded recipe.

On Debian-based systems the package uses APT. On Fedora the RPM uses DNF.
On Arch the experimental recipe uses makepkg and pacman. The archive is
not a universal self-contained package.

After installing, open COSMIC Settings > Desktop > Panel > Applets,
then add Steam Monitor to the panel. Remove the applet from the panel
before uninstalling via your native package manager. Settings are kept.

The initial manual installation and copied commands authenticate packages
as the desktop user. The Debian graphical updater additionally verifies
them in a root-owned staging directory after authentication.

## Updates and recovery

Open Settings > Software updates to check for a release. Automatic checks
are optional; package changes always require explicit confirmation.
Public checks use curl and trusted CA certificates; signed package verification requires OpenSSL 3. Private pre-release
testing is opt-in and uses the existing GitHub CLI login.

The graphical installer has been tested on Pop!_OS 24.04 and targets x86_64 Debian-based
systems using APT and a working polkit authentication agent. It verifies
the signed release manifest using its pinned Ed25519 public key, then
checks the downloaded packages against the authenticated checksums and saves the
currently installed release package before upgrading.

If an older recovery package exists, select Restore in Software updates.
The saved manifest signature, checksum and package metadata are rechecked before
APT is invoked. A rollback may work offline if dependencies are already
available. Restart the applet after the package change.

Recovery files are retained under
`$XDG_CACHE_HOME/steam-monitor/recovery` (or
`~/.cache/steam-monitor/recovery` when XDG_CACHE_HOME is unset).
If the applet cannot start, use the saved Debian package with your
system package manager after verifying its manifest signature with a trusted public key and
checking the specific package against the authenticated checksum. Do not install a package that fails verification.

From v0.9.6, unsigned releases and invalid signatures are rejected by
the updater. Older unsigned recovery packages are not offered for
graphical rollback. From v0.9.8, recovery also requires v0.9.7 or newer
to retain the hardened installer. The 1.x series cannot graphically roll
back to the initial 0.x test series. Public update checks exclude drafts,
pre-releases and versions below 1.0.0. Automatic crash rollback is not implemented.
Keep signed recovery packages until the new version is working.
See [release signing](docs/release-signing.md) for the trust model.

## Known limitations and roadmap

- Steam's unofficial debugger may change with Steam client updates.
- Native Steam paths are supported; Flatpak Steam is not yet supported.
- Native package installation tests on Fedora and Arch remain outstanding.
- Graphical package upgrades and recovery currently require the Debian package.
- Automatic crash recovery is not implemented.
- The initial 0.x releases are development builds, not supported stable versions.

## Credits

Created by Rich (Richm246), with AI-assisted development.

Built using:

- https://github.com/pop-os/cosmic-applet-template
- https://github.com/pop-os/libcosmic

Steam Monitor is independent and is not affiliated
with Valve or System76.

## Licence

Mozilla Public License 2.0 (MPL-2.0).
See LICENSE for details.
