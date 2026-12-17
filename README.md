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

## Roadmap

- Debian installation package
- Built-in update checker
- Copy installation and uninstallation commands
- Integrated updates and rollback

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
