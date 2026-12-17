%global debug_package %{nil}
%global __os_install_post %{nil}

Name: steam-monitor
Version: %{monitor_version}
Release: 1
Summary: Real-time Steam download monitor for COSMIC
License: MPL-2.0
URL: https://github.com/Richm246/steam-monitor
Source0: steam-monitor-%{version}-linux-%{monitor_arch}.tar.gz
BuildArch: %{monitor_arch}

Requires: cosmic-panel
Requires: /usr/bin/notify-send
Requires: /usr/bin/curl
Requires: ca-certificates
Requires: /usr/bin/openssl
Requires: glibc >= 2.39

%description
Monitor and control Steam downloads directly from the
COSMIC desktop panel, with game artwork, progress indicators,
desktop notifications and customisable appearance.

%prep
%setup -q -n steam-monitor-%{version}-linux-%{monitor_arch}

%build
# Uses the existing release binary.

%install
install -Dm755 bin/steam-downloads-applet \
    %{buildroot}/usr/bin/steam-downloads-applet

cp -a share %{buildroot}/usr/

install -Dm644 LICENSE \
    %{buildroot}/usr/share/licenses/steam-monitor/LICENSE

install -Dm644 README.md \
    %{buildroot}/usr/share/doc/steam-monitor/README.md

install -Dm644 CHANGELOG.md \
    %{buildroot}/usr/share/doc/steam-monitor/CHANGELOG.md

%files
/usr/bin/steam-downloads-applet
/usr/share/applications/io.github.rich.SteamDownloads.desktop
/usr/share/icons/hicolor/scalable/apps/io.github.rich.SteamDownloads.svg
/usr/share/icons/hicolor/scalable/apps/io.github.rich.SteamDownloads-red.svg
/usr/share/metainfo/io.github.rich.SteamDownloads.metainfo.xml
%license /usr/share/licenses/steam-monitor/LICENSE
%doc /usr/share/doc/steam-monitor/README.md
%doc /usr/share/doc/steam-monitor/CHANGELOG.md
