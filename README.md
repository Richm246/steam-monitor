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

## Requirements

- Linux with COSMIC Desktop
- Steam desktop client
- Steam CEF debugging for live monitoring
- libnotify-bin for notifications

Tested on Pop!_OS 24.04.

## Steam connection

Steam Monitor uses Steam's unofficial local CEF debugging
interface on port 8080.

Never expose this debugging interface to the network.
Only enable debugging if you understand the risks.

Steam client updates may affect compatibility.
Local Steam manifests provide limited fallback information.

Decky Loader and Python are not runtime requirements.

## Installation

Installation packages are currently in development.

## Updates and recovery

Open Settings > Software updates to check for a release. Automatic checks
are optional; package changes always require explicit confirmation.
Public checks use curl and trusted CA certificates. Private pre-release
testing is opt-in and uses the existing GitHub CLI login.

The experimental graphical installer supports x86_64 Debian-based
systems using APT and a working polkit authentication agent. It verifies
the downloaded packages against the release checksums and saves the
currently installed release package before upgrading.

If an older recovery package exists, select Restore in Software updates.
The package is rechecked against its saved checksum and metadata before
APT is invoked. A rollback may work offline if dependencies are already
available. Restart the applet after the package change.

Recovery files are retained under
`$XDG_CACHE_HOME/steam-monitor/recovery` (or
`~/.cache/steam-monitor/recovery` when XDG_CACHE_HOME is unset).
If the applet cannot start, use the saved Debian package with your
system package manager after verifying the specific package against its
saved checksum. Do not install a package that fails verification.

Checksums establish integrity against the accompanying manifest, not an
independent signature. Automatic crash rollback is not implemented.
Keep recovery packages until the new version is working.

## Roadmap

- Complete runtime validation of graphical update and rollback.
- Independent release authenticity verification.
- Native package installation tests on Fedora and Arch.
- Public release and installation documentation.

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
