// SPDX-License-Identifier: MPL-2.0

use crate::steam::{self, Download};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{Length, Limits, Subscription, futures, window::Id};
use cosmic::prelude::*;
use cosmic::widget;
use futures::SinkExt;

#[derive(Default)]
pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    downloads: Vec<Download>,
    scanned: bool,
    details_expanded: bool,
    settings_open: bool,
    updates_open: bool,
    update_pending: bool,
    update_result: Option<Result<Option<crate::updates::Release>, String>>,
    copy_requested: bool,
    update_installing: bool,
    update_confirm: bool,
    rollback_confirm: bool,
    recovery: Option<crate::upgrade::Recovery>,
    install_result: Option<Result<String, String>>,
    last_update_notice: Option<String>,
    uninstall_command: Option<String>,
    previous_events: Option<crate::notifications::Events>,
    colour_draft: Option<String>,
    colour_invalid: bool,
    settings_error: bool,
    prefs: crate::preferences::Preferences,
    control_pending: bool,
    control_error: bool,
    marquee_tick: usize,
    live: Option<crate::live::Snapshot>,
}

#[derive(Debug, Clone)]
pub enum Message {
    OpenUpdates,
    ToggleAutoUpdates,
    ToggleUpdateNotices,
    AutoUpdateTick,
    ConfirmUpgrade,
    ConfirmRollback,
    CancelRollback,
    InstallRollback,
    CancelUpgrade,
    InstallUpgrade,
    UpgradeFinished(Result<String, String>),
    RestartApplet,
    CheckUpdates,
    UpdateResult(Result<Option<crate::updates::Release>, String>),
    TogglePrivateTest,
    CopyCommand(String),
    PackageCommand(String, Option<crate::upgrade::Recovery>),
    OpenReleases,
    ToggleCompletionNotifications,
    ToggleErrorNotifications,
    TestNotification,
    SetProgressColour(String),
    EditProgressColour(String),
    ApplyProgressColour,
    ToggleSpeedUnits,
    ToggleSettings,
    PreferenceChanged(crate::preferences::OptionKey, bool),
    AdjustWidth(i16),
    AdjustSpeed(i16),
    ResetPreferences,
    SetDownloadsEnabled(bool),
    DownloadControlFinished(bool),
    MarqueeTick,
    ToggleDetails,
    TogglePopup,
    PopupClosed(Id),
    DownloadsUpdated(Vec<Download>, Option<crate::live::Snapshot>),
    OpenSteam,
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.rich.SteamDownloads";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(core: cosmic::Core, _flags: ()) -> (Self, Task<cosmic::Action<Message>>) {
        let prefs = crate::preferences::Preferences::load();
        let mut app = Self { core, prefs, ..Default::default() };
        let task = if app.prefs.auto_updates { app.update(Message::CheckUpdates) } else { Task::none() };
        (app, task)
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Message> {
        let panel = &self.core.applet;

        if let Some(live) = &self.live {
            if live.active() && panel.is_horizontal() {
                let (done, total) = live.progress(2);

                let ratio = if total > 0 {
                    (done as f64 / total as f64).clamp(0.0, 1.0) as f32
                } else {
                    live.percent() as f32 / 100.0
                };

                let width = f32::from(self.prefs.width);
                let icon_px = panel.suggested_size(false).0;
                let icon_size = f32::from(icon_px);

                let mut row = widget::row::with_capacity(3)
                    .spacing(6)
                    .align_y(cosmic::iced::alignment::Vertical::Center);

                if self.prefs.icon {
                    let icon: Element<'_, Message> = if let Some(path) = &live.game_icon {
                        widget::image(cosmic::iced::widget::image::Handle::from_path(path.clone()))
                            .width(Length::Fixed(icon_size))
                            .height(Length::Fixed(icon_size))
                            .into()
                    } else {
                        widget::icon::from_name("folder-download-symbolic")
                            .size(icon_px)
                            .symbolic(true)
                            .icon()
                            .into()
                    };

                    row = row.push(icon);
                }

                if self.prefs.name || self.prefs.progress_bar {
                    let mut column = widget::column::with_capacity(2)
                        .spacing(4)
                        .width(Length::Fixed(width));

                    if self.prefs.name {
                        column = column.push(smooth_title(
                            panel,
                            &live.name,
                            if self.prefs.scrolling {
                                self.marquee_tick
                            } else {
                                0
                            },
                            width,
                            f32::from(self.prefs.speed),
                        ));
                    }

                    if self.prefs.progress_bar {
                        column = column.push(
                            widget::determinate_linear(ratio)
                                .class(self.prefs.progress_style())
                                .width(Length::Fixed(width))
                                .girth(Length::Fixed(2.0)),
                        );
                    }

                    row = row.push(column);
                }

                if self.prefs.percentage {
                    row = row.push(panel.text(format!("{:.0}%", ratio * 100.0)));
                }

                if self.prefs.icon
                    || self.prefs.name
                    || self.prefs.progress_bar
                    || self.prefs.percentage
                {
                    let (pad, _) = panel.suggested_padding(true);

                    return panel
                        .autosize_window(
                            widget::button::custom(row)
                                .padding([0, pad])
                                .class(cosmic::theme::Button::AppletIcon)
                                .on_press(Message::TogglePopup),
                        )
                        .into();
                }
            }
        }

        panel
            .autosize_window(
                panel
                    .icon_button("folder-download-symbolic")
                    .on_press(Message::TogglePopup),
            )
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        if self.updates_open {
            return self.updates_view();
        }
        if self.settings_open {
            return self.settings_view();
        }

        let header = widget::row::with_capacity(2)
            .spacing(12)
            .align_y(cosmic::iced::alignment::Vertical::Center)
            .push(widget::text::heading("Steam Monitor"))
            .push(widget::button::standard("⚙").on_press(Message::ToggleSettings));

        let mut content = widget::column::with_capacity(12)
            .spacing(10)
            .padding(16)
            .push(widget::container(header).center_x(Length::Fill));

        let mut details = widget::column::with_capacity(16).spacing(8);

        if let Some(live) = &self.live {
            if live.active() {
                if let Some(path) = live.artwork.as_ref().filter(|_| self.prefs.artwork) {
                    content = content.push(
                        widget::container(
                            widget::image(cosmic::iced::widget::image::Handle::from_path(
                                path.clone(),
                            ))
                            .width(Length::Fixed(240.0))
                            .height(Length::Fixed(180.0)),
                        )
                        .center_x(Length::Fill),
                    );
                }

                content = content.push(
                    widget::container(widget::text::heading(live.name.clone()))
                        .center_x(Length::Fill),
                );

                let (done, total) = live.progress(2);

                let ratio = if total > 0 {
                    (done as f64 / total as f64).clamp(0.0, 1.0) as f32
                } else {
                    0.0
                };

                let status = if total > 0 {
                    format!("{} · {:.0}%", live.status(), ratio * 100.0)
                } else {
                    live.status()
                };

                content = content
                    .push(widget::container(widget::text::body(status)).center_x(Length::Fill));

                if total > 0 {
                    content = content
                        .push(
                            widget::determinate_linear(ratio)
                                .class(self.prefs.progress_style())
                                .width(Length::Fill)
                                .girth(Length::Fixed(6.0)),
                        )
                        .push(
                            widget::container(widget::text::caption(format!(
                                "{} / {}",
                                steam::format_bytes(done),
                                steam::format_bytes(total)
                            )))
                            .center_x(Length::Fill),
                        );
                }

                let (staged, stage_total) = live.progress(3);

                if stage_total > 0 {
                    let ratio = (staged as f64 / stage_total as f64).clamp(0.0, 1.0) as f32;

                    details = details
                        .push(widget::text::caption(format!(
                            "Installing files · {:.0}%",
                            ratio * 100.0
                        )))
                        .push(
                            widget::determinate_linear(ratio)
                                .class(self.prefs.progress_style())
                                .width(Length::Fill)
                                .girth(Length::Fixed(6.0)),
                        );
                }

                details = details
                    .push(widget::text::body(format!(
                        "Network: {}",
                        self.prefs
                            .format_speed(live.number("update_network_bytes_per_second"))
                    )))
                    .push(widget::text::caption(format!(
                        "Peak: {}",
                        self.prefs
                            .format_speed(live.number("update_peak_network_bytes_per_second"))
                    )))
                    .push(widget::text::caption(format!(
                        "Disk: {:.1} MB/s",
                        live.number("update_disc_bytes_per_second") as f64 / 1e6
                    )))
                    .push(widget::text::body(format!("Remaining: {}", live.eta())));
            } else {
                content = content.push(
                    widget::container(widget::text::body(if live.queue.is_empty() {
                        "No active downloads".to_string()
                    } else {
                        format!(
                            "{} game{} queued",
                            live.queue.len(),
                            if live.queue.len() == 1 { "" } else { "s" }
                        )
                    }))
                    .center_x(Length::Fill),
                );
            }

            details = details.push(widget::text::caption("Steam connected · Live data"));

            if !live.queue.is_empty() {
                details = details.push(widget::text::heading(format!(
                    "Download queue ({})",
                    live.queue.len()
                )));

                for (name, status) in &live.queue {
                    details = details.push(widget::text::body(format!("{} · {}", name, status)));
                }
            }
        } else {
            content = content.push(widget::text::caption(
                "Saved progress · Live data unavailable",
            ));

            if let Some(game) = self.downloads.first() {
                let ratio = if game.total > 0 {
                    (game.downloaded as f64 / game.total as f64).clamp(0.0, 1.0) as f32
                } else {
                    0.0
                };

                content = content.push(widget::text::heading(game.name.clone()));

                if game.total > 0 {
                    content = content
                        .push(
                            widget::determinate_linear(ratio)
                                .class(self.prefs.progress_style())
                                .width(Length::Fill)
                                .girth(Length::Fixed(6.0)),
                        )
                        .push(widget::text::caption(format!(
                            "{} / {} · {:.0}%",
                            steam::format_bytes(game.downloaded),
                            steam::format_bytes(game.total),
                            ratio * 100.0
                        )));
                }

                for game in &self.downloads {
                    details = details.push(widget::text::body(format!(
                        "{} · {}",
                        game.name,
                        game.status()
                    )));
                }
            } else {
                content = content.push(widget::text::body("No started downloads detected"));
            }
        }

        content = content.push(
            widget::container(
                widget::button::standard(if self.details_expanded {
                    "Hide details ▴"
                } else {
                    "Show details ▾"
                })
                .on_press(Message::ToggleDetails),
            )
            .center_x(Length::Fill),
        );

        if let Some(live) = &self.live {
            let paused = live.overview["paused"].as_bool().unwrap_or(false);

            let local = live.overview["remote_client_id"].as_str() == Some("0");

            if self.prefs.controls && local && (live.active() || paused || !live.queue.is_empty()) {
                let label = if self.control_pending {
                    "Contacting Steam..."
                } else if paused {
                    "▶ Resume downloads"
                } else {
                    "Ⅱ Pause downloads"
                };

                let mut button = widget::button::standard(label);

                if !self.control_pending {
                    button = button.on_press(Message::SetDownloadsEnabled(paused));
                }

                content = content.push(widget::container(button).center_x(Length::Fill));
            }
        }

        if self.control_error {
            content = content.push(widget::text::caption(
                "Steam did not confirm the command. Check Downloads.",
            ));
        }

        if self.details_expanded {
            content = content
                .push({
                    let count = self
                        .live
                        .as_ref()
                        .map(|l| l.queue.len())
                        .unwrap_or(self.downloads.len());

                    let view: Element<'_, Message> = if count > 3 {
                        widget::scrollable(details)
                            .height(Length::Fixed(180.0))
                            .into()
                    } else {
                        details.into()
                    };
                    view
                })
                .push(
                    widget::container(
                        widget::button::standard("Open Steam Downloads")
                            .on_press(Message::OpenSteam),
                    )
                    .center_x(Length::Fill),
                );
        }

        if self.prefs.solid_black {
            black_popup(content)
        } else {
            self.core.applet.popup_container(content).into()
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let downloads = {
            Subscription::run(|| {
                cosmic::iced::stream::channel(
                    4,
                    |mut channel: futures::channel::mpsc::Sender<Message>| async move {
                        loop {
                            if let Ok((downloads, live)) = tokio::task::spawn_blocking(|| {
                                let live = crate::live::read();
                                let saved = if live.is_none() {
                                    steam::scan()
                                } else {
                                    Vec::new()
                                };
                                (saved, live)
                            })
                            .await
                            {
                                if channel
                                    .send(Message::DownloadsUpdated(downloads, live))
                                    .await
                                    .is_err()
                                {
                                    break;
                                }
                            }

                            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                        }
                    },
                )
            })
        };

        let mut subscriptions = vec![downloads];
        if self.prefs.auto_updates {
            subscriptions.push(cosmic::iced::time::every(std::time::Duration::from_secs(6 * 3600)).map(|_| Message::AutoUpdateTick));
        }
        if self.live.as_ref().is_some_and(|l| {
            l.active()
                && self.prefs.name
                && self.prefs.scrolling
                && title_width(&l.name) > f32::from(self.prefs.width)
        }) {
            subscriptions.push(cosmic::iced::time::every(std::time::Duration::from_millis(16)).map(|_| Message::MarqueeTick));
        }
        Subscription::batch(subscriptions)
    }

    fn update(&mut self, message: Message) -> Task<cosmic::Action<Message>> {
        match message {
            Message::ToggleAutoUpdates => {
                self.prefs.auto_updates = !self.prefs.auto_updates;
                self.save_preferences();
                if self.prefs.auto_updates { return self.update(Message::CheckUpdates); }
            }
            Message::ToggleUpdateNotices => {
                self.prefs.notify_updates = !self.prefs.notify_updates;
                self.save_preferences();
            }
            Message::AutoUpdateTick => {
                if self.prefs.auto_updates { return self.update(Message::CheckUpdates); }
            }
            Message::ConfirmUpgrade => {
                if !self.update_pending && !self.update_installing && !self.rollback_confirm && !matches!(self.install_result, Some(Ok(_))) { self.update_confirm = true; }
            }
            Message::CancelUpgrade => { self.update_confirm = false; }
            Message::ConfirmRollback => {
                if !self.update_pending && !self.update_installing && !self.update_confirm
                    && !matches!(self.install_result, Some(Ok(_)))
                    && self.recovery.is_some()
                    && crate::upgrade::supported(self.uninstall_command.as_deref().unwrap_or_default()) {
                    self.rollback_confirm = true;
                }
            }
            Message::CancelRollback => { self.rollback_confirm = false; }
            Message::InstallRollback => {
                if !self.rollback_confirm || self.update_confirm || self.update_installing || self.update_pending
                    || matches!(self.install_result, Some(Ok(_))) { return Task::none(); }
                if !crate::upgrade::supported(self.uninstall_command.as_deref().unwrap_or_default()) { return Task::none(); }
                if let Some(candidate) = self.recovery.clone() {
                    self.rollback_confirm = false;
                    self.update_installing = true;
                    self.install_result = None;
                    return Task::perform(crate::upgrade::rollback(candidate), |result| cosmic::Action::App(Message::UpgradeFinished(result)));
                }
            }
            Message::InstallUpgrade => {
                if !self.update_confirm || self.rollback_confirm || self.update_installing || self.update_pending || matches!(self.install_result, Some(Ok(_))) { return Task::none(); }
                if !crate::upgrade::supported(self.uninstall_command.as_deref().unwrap_or_default()) { return Task::none(); }
                if let Some(Ok(Some(release))) = &self.update_result {
                    if crate::updates::compare(release) == Some(std::cmp::Ordering::Greater) {
                        self.update_confirm = false;
                        self.update_installing = true;
                        self.install_result = None;
                        let tag = release.tag_name.clone();
                        let private = self.prefs.private_test;
                        return Task::perform(crate::upgrade::install(tag, private), |result| cosmic::Action::App(Message::UpgradeFinished(result)));
                    }
                }
            }
            Message::UpgradeFinished(result) => {
                self.update_installing = false;
                if result.is_ok() { crate::notifications::send("Steam Monitor installation complete", "Open Software updates and restart the applet.".into(), 0); }
                self.install_result = Some(result);
            }
            Message::RestartApplet => {
                if !self.update_installing && !self.update_pending && (self.prefs.private_test || matches!(self.install_result, Some(Ok(_)))) {
                    // COSMIC supervises applets and respawns failed processes with a fresh
                    // Wayland socket. A clean exit deliberately stops the applet.
                    eprintln!("Steam Monitor: requesting supervisor restart after update");
                    std::process::exit(1);
                }
            }
            Message::OpenUpdates => {
                self.updates_open = !self.updates_open;
                self.copy_requested = false;
                self.update_confirm = false;
                self.rollback_confirm = false;
                if self.updates_open {
                    return Task::perform(
                        async { tokio::task::spawn_blocking(|| (crate::updates::uninstall_command().to_string(), crate::upgrade::find_recovery())).await.unwrap_or_default() },
                        |(command, recovery)| cosmic::Action::App(Message::PackageCommand(command, recovery)),
                    );
                }
            }
            Message::TogglePrivateTest => {
                if !self.update_pending && !self.update_installing && !self.update_confirm && !self.rollback_confirm && !matches!(self.install_result, Some(Ok(_))) {
                    self.prefs.private_test = !self.prefs.private_test;
                    self.update_result = None;
                    self.last_update_notice = None;
                    self.save_preferences();
                    if self.prefs.auto_updates { return self.update(Message::CheckUpdates); }
                }
            }
            Message::CheckUpdates => {
                if self.update_pending || self.update_installing || self.update_confirm || self.rollback_confirm || matches!(self.install_result, Some(Ok(_))) { return Task::none(); }
                self.update_pending = true;
                let private = self.prefs.private_test;
                return Task::perform(crate::updates::check(private), |result| cosmic::Action::App(Message::UpdateResult(result)));
            }
            Message::UpdateResult(result) => {
                self.update_pending = false;
                if let Ok(Some(release)) = &result {
                    if self.prefs.notify_updates && crate::updates::compare(release) == Some(std::cmp::Ordering::Greater) && self.last_update_notice.as_ref() != Some(&release.tag_name) {
                        crate::notifications::send("Steam Monitor update available", format!("{} is available. Open Software updates.", release.tag_name), 0);
                        self.last_update_notice = Some(release.tag_name.clone());
                    }
                }
                self.update_result = Some(result);
            }
            Message::PackageCommand(command, recovery) => { self.uninstall_command = Some(command); self.recovery = recovery; }
            Message::CopyCommand(command) => {
                self.copy_requested = true;
                return cosmic::iced::clipboard::write(command);
            }
            Message::OpenReleases => {
                let _ = std::process::Command::new("xdg-open").arg(crate::updates::RELEASES).spawn();
            }
            Message::ToggleCompletionNotifications => {
                self.prefs.notify_complete = !self.prefs.notify_complete;
                self.save_preferences();
            }

            Message::ToggleErrorNotifications => {
                self.prefs.notify_errors = !self.prefs.notify_errors;
                self.save_preferences();
            }

            Message::TestNotification => {
                crate::notifications::send(
                    "Test notification",
                    "Steam Monitor notifications are working!".into(),
                    0,
                );
            }
            Message::SetProgressColour(colour) => {
                self.prefs.progress_colour = colour;
                self.colour_draft = None;
                self.colour_invalid = false;
                self.save_preferences();
            }

            Message::EditProgressColour(value) => {
                self.colour_draft = Some(value);
                self.colour_invalid = false;
            }

            Message::ApplyProgressColour => {
                if let Some(value) = self.colour_draft.clone() {
                    if crate::preferences::parse_colour(&value).is_some() {
                        self.prefs.progress_colour =
                            format!("#{}", value.trim().trim_start_matches('#'));
                        self.colour_draft = None;
                        self.colour_invalid = false;
                        self.save_preferences();
                    } else {
                        self.colour_invalid = true;
                    }
                }
            }

            Message::ToggleSpeedUnits => {
                self.prefs.speed_mbps = !self.prefs.speed_mbps;
                self.save_preferences();
            }
            Message::ToggleSettings => {
                self.settings_open = !self.settings_open;
            }

            Message::PreferenceChanged(key, value) => {
                use crate::preferences::OptionKey::*;

                match key {
                    Icon => self.prefs.icon = value,
                    Name => self.prefs.name = value,
                    Scrolling => self.prefs.scrolling = value,
                    Percentage => self.prefs.percentage = value,
                    ProgressBar => self.prefs.progress_bar = value,
                    Artwork => self.prefs.artwork = value,
                    SolidBlack => self.prefs.solid_black = value,
                    Expanded => self.prefs.expanded = value,
                    Controls => self.prefs.controls = value,
                }

                self.marquee_tick = 0;
                self.save_preferences();
            }

            Message::AdjustWidth(delta) => {
                self.prefs.width = self.prefs.width.saturating_add_signed(delta).clamp(80, 300);

                self.marquee_tick = 0;
                self.save_preferences();
            }

            Message::AdjustSpeed(delta) => {
                self.prefs.speed = self.prefs.speed.saturating_add_signed(delta).clamp(10, 100);

                self.marquee_tick = 0;
                self.save_preferences();
            }

            Message::ResetPreferences => {
                self.prefs = Default::default();
                self.colour_draft = None;
                self.colour_invalid = false;
                self.marquee_tick = 0;
                self.save_preferences();
            }
            Message::SetDownloadsEnabled(enabled) => {
                if self.control_pending {
                    return Task::none();
                }

                self.control_pending = true;
                self.control_error = false;

                return Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            crate::live::set_downloads_enabled(enabled)
                        })
                        .await
                        .unwrap_or(false)
                    },
                    |ok| cosmic::Action::App(Message::DownloadControlFinished(ok)),
                );
            }
            Message::DownloadControlFinished(ok) => {
                self.control_pending = false;
                self.control_error = !ok;
            }
            Message::MarqueeTick => {
                self.marquee_tick = self.marquee_tick.wrapping_add(1);
            }
            Message::ToggleDetails => {
                self.details_expanded = !self.details_expanded;
            }
            Message::DownloadsUpdated(downloads, live) => {
                self.downloads = downloads;
                if self.live.as_ref().map(|l| l.number("update_appid"))
                    != live.as_ref().map(|l| l.number("update_appid"))
                {
                    self.marquee_tick = 0;
                }

                if let Some(snapshot) = &live {
                    if let Some(events) = &snapshot.events {
                        if let Some(previous) = &mut self.previous_events {
                            for (&id, event) in events {
                                if let Some(old) = previous.get(&id) {
                                    if self.prefs.notify_complete
                                        && event.completed
                                        && !old.completed
                                    {
                                        crate::notifications::send(
                                            "Download completed",
                                            format!(
                                                "{} is ready to play.",
                                                crate::steam::app_name(id)
                                            ),
                                            id,
                                        );
                                    }

                                    if self.prefs.notify_errors
                                        && !event.completed
                                        && !event.error.is_empty()
                                        && event.error != old.error
                                    {
                                        crate::notifications::send(
                                            "Download error",
                                            format!(
                                                "{}: {}",
                                                crate::steam::app_name(id),
                                                event.error
                                            ),
                                            id,
                                        );
                                    }
                                }
                            }

                            previous.extend(events.clone());
                        } else {
                            self.previous_events = Some(events.clone());
                        }
                    }
                } else {
                    self.previous_events = None;
                }

                self.live = live;

                self.scanned = true;
            }
            Message::OpenSteam => {
                std::thread::spawn(|| {
                    let _ = std::process::Command::new("xdg-open")
                        .arg("steam://open/downloads")
                        .status();
                });
            }
            Message::TogglePopup => {
                return if let Some(p) = self.popup.take() {
                    cosmic::surface::surface_task(cosmic::surface::action::destroy_popup(p))
                } else {
                    self.details_expanded = self.prefs.expanded;
                    self.settings_open = false;
                self.updates_open = false;
                    let new_id = Id::unique();
                    self.popup.replace(new_id);

                    cosmic::surface::surface_task(cosmic::surface::action::app_popup::<Self>(
                        |_| cosmic::surface::action::LiveSettings {
                            blur: Some(false),
                            ..Default::default()
                        },
                        move |app| {
                            let mut settings = app.core.applet.get_popup_settings(
                                app.core.main_window_id().unwrap(),
                                new_id,
                                None,
                                None,
                                None,
                            );
                            settings.positioner.size_limits = Limits::NONE
                                .min_width(360.0)
                                .max_width(360.0)
                                .min_height(1.0)
                                .max_height(740.0);
                            settings
                        },
                        None,
                    ))
                };
            }
            Message::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
            }
        }

        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

fn black_popup<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let panel = widget::container(content)
        .width(Length::Fixed(360.0))
        .height(Length::Shrink)
        .style(|_: &cosmic::Theme| cosmic::iced::widget::container::Style {
            background: Some(cosmic::iced::Color::BLACK.into()),
            text_color: Some(cosmic::iced::Color::WHITE),
            border: cosmic::iced::Border {
                radius: 14.0.into(),
                width: 1.0,
                color: cosmic::iced::Color::from_rgb8(35, 35, 35),
            },
            ..Default::default()
        });

    widget::autosize::autosize(panel, cosmic::iced::id::Id::new("cosmic-applet-autosize"))
        .limits(
            Limits::NONE
                .min_width(360.0)
                .max_width(360.0)
                .min_height(1.0)
                .max_height(740.0),
        )
        .into()
}

// Pixel-based marquee inspired by Cosmictify's
// clipped-container scrolling technique.

fn title_width(name: &str) -> f32 {
    name.chars()
        .map(|c| match c {
            'i' | 'l' | 'I' | '!' | '.' | ',' => 4.5,
            'm' | 'w' | 'M' | 'W' => 11.0,
            ' ' => 4.5,
            c if !c.is_ascii() => 13.0,
            _ => 8.0,
        })
        .sum::<f32>()
        + 8.0
}

fn smooth_title<'a>(
    panel: &cosmic::applet::Context,
    name: &str,
    tick: usize,
    viewport: f32,
    speed: f32,
) -> Element<'a, Message> {
    let width = title_width(name);

    let label = || {
        panel
            .text(name.to_owned())
            .wrapping(cosmic::iced::widget::text::Wrapping::None)
    };

    if width <= viewport {
        return widget::container(label())
            .width(Length::Fixed(viewport))
            .height(Length::Fixed(20.0))
            .align_y(cosmic::iced::Alignment::Center)
            .clip(true)
            .into();
    }

    let period = width + 32.0;
    let step = speed * 0.016;
    let pause_frames = 48;
    let travel_frames = (period / step).ceil() as usize;

    let frame = tick % (pause_frames + travel_frames);

    let offset = (frame.saturating_sub(pause_frames) as f32 * step).min(period);

    let strip = widget::row::with_capacity(2)
        .push(widget::container(label()).width(Length::Fixed(period)))
        .push(widget::container(label()).width(Length::Fixed(period)));

    widget::container(strip)
        .width(Length::Fixed(viewport))
        .height(Length::Fixed(20.0))
        .align_y(cosmic::iced::Alignment::Center)
        .clip(true)
        .padding(cosmic::iced::Padding {
            left: -offset,
            right: 0.0,
            top: 0.0,
            bottom: 0.0,
        })
        .into()
}

impl AppModel {
    fn save_preferences(&mut self) {
        self.settings_error = self.prefs.save().is_err();

        if self.settings_error {
            eprintln!("Steam Monitor: could not save settings");
        }
    }

    fn updates_view(&self) -> Element<'_, Message> {
        let mut options = widget::column::with_capacity(12).spacing(12)
            .push(widget::text::body(concat!("Installed version: ", env!("CARGO_PKG_VERSION"))))
            .push(widget::settings::item("Automatic update checks", widget::toggler(self.prefs.auto_updates).on_toggle(|_| Message::ToggleAutoUpdates)))
            .push(widget::settings::item("Update notifications", widget::toggler(self.prefs.notify_updates).on_toggle(|_| Message::ToggleUpdateNotices)))
            .push(widget::text::caption("Automatic checks run at startup and every six hours. Updates are never installed automatically."))
            .push(widget::settings::item("Private pre-release testing", widget::toggler(self.prefs.private_test).on_toggle(|_| Message::TogglePrivateTest)))
            .push(widget::text::caption("Private testing uses your existing GitHub CLI login. This choice is saved. Public checks need no login."));
        let mut check = widget::button::standard(if self.update_pending { "Checking..." } else { "Check for updates" });
        if !self.update_pending && !self.update_installing && !self.update_confirm && !self.rollback_confirm && !matches!(self.install_result, Some(Ok(_))) { check = check.on_press(Message::CheckUpdates); }
        options = options.push(check);
        if self.update_installing {
            options = options.push(widget::text::heading("Preparing or installing package..."))
                .push(widget::text::caption("Please keep Steam Monitor running. Administrator authentication may appear after both packages are verified."));
        }
        if let Some(result) = &self.install_result {
            match result {
                Ok(message) => {
                    options = options.push(widget::text::body(message.clone()))
                        .push(widget::button::standard("Restart applet").on_press(Message::RestartApplet));
                }
                Err(message) => { options = options.push(widget::text::body(message.clone())); }
            }
        }
        if crate::upgrade::supported(self.uninstall_command.as_deref().unwrap_or_default()) {
            if let Some(candidate) = &self.recovery {
                options = options.push(widget::text::heading("Recovery"))
                    .push(widget::text::caption(format!("Saved recovery package: {}", candidate.tag)));
                if !self.update_pending && !self.update_installing && !self.update_confirm && !matches!(self.install_result, Some(Ok(_))) {
                    if self.rollback_confirm {
                        options = options.push(widget::text::body(format!("Restore {}? This replaces the installed package. Your preferences are kept. Administrator authentication is required.", candidate.tag)))
                            .push(widget::button::standard("Confirm rollback").on_press(Message::InstallRollback))
                            .push(widget::button::standard("Cancel").on_press(Message::CancelRollback));
                    } else {
                        options = options.push(widget::button::standard(format!("Restore {}", candidate.tag)).on_press(Message::ConfirmRollback));
                    }
                }
            }
        }
        match &self.update_result {
            Some(Ok(Some(release))) => {
                options = options.push(widget::text::body(format!("Latest release: {}", release.tag_name)));
                if crate::updates::compare(release) == Some(std::cmp::Ordering::Greater) {
                    options = options.push(widget::text::heading("Update available"));
                    if !self.update_pending && !self.update_installing && !self.rollback_confirm && !matches!(self.install_result, Some(Ok(_))) && crate::upgrade::supported(self.uninstall_command.as_deref().unwrap_or_default()) {
                        if self.update_confirm {
                            options = options.push(widget::text::body(format!("Install {}? Both packages must pass verification. A recovery package is saved before administrator authentication.", release.tag_name)))
                                .push(widget::button::standard("Confirm installation").on_press(Message::InstallUpgrade))
                                .push(widget::button::standard("Cancel").on_press(Message::CancelUpgrade));
                        } else {
                            options = options.push(widget::button::standard("Install update").on_press(Message::ConfirmUpgrade));
                        }
                    }
                    if !self.update_installing && !self.rollback_confirm && !self.update_confirm && !matches!(self.install_result, Some(Ok(_))) {
                    if let Some(command) = crate::updates::install_command(release, self.prefs.private_test, self.uninstall_command.as_deref().unwrap_or_default()) {
                        options = options.push(widget::button::standard("Copy installation command").on_press(Message::CopyCommand(command)));
                    }
                    }
                } else if crate::updates::compare(release) == Some(std::cmp::Ordering::Less) {
                    options = options.push(widget::text::body("You're running a newer development version."));
                } else {
                    options = options.push(widget::text::body("You're up to date"));
                }
                if let Some(notes) = &release.body {
                    options = options.push(widget::text::heading("Release notes"));
                    let mut lines = widget::column::with_capacity(16).spacing(4);
                    for (heading, line) in crate::updates::note_lines(notes) {
                        if heading {
                            lines = lines.push(widget::text::heading(line));
                        } else if line.is_empty() {
                            lines = lines.push(widget::text::caption(" "));
                        } else {
                            lines = lines.push(widget::text::caption(line));
                        }
                    }
                    options = options.push(lines);
                }
            }
            Some(Ok(None)) => { options = options.push(widget::text::caption("No matching releases found.")); }
            Some(Err(error)) => { options = options.push(widget::text::caption(error.clone())); }
            None => {}
        }
        let uninstall = self.uninstall_command.as_deref().unwrap_or_default();
        if uninstall.starts_with("sudo ") && !self.update_installing && !self.update_confirm && !self.rollback_confirm {
            options = options.push(widget::button::standard("Copy uninstallation command").on_press(Message::CopyCommand(uninstall.to_string())));
        }
        if self.copy_requested {
            options = options.push(widget::text::caption("Copy requested. Paste into a text editor to verify before running."));
        }
        if self.prefs.private_test && !self.update_pending && !self.update_installing && !self.update_confirm && !self.rollback_confirm && !matches!(self.install_result, Some(Ok(_))) {
            options = options.push(widget::button::standard("Test applet restart").on_press(Message::RestartApplet));
        }
        options = options.push(widget::button::standard("Open GitHub releases").on_press(Message::OpenReleases));
        let content = widget::column::with_capacity(2).spacing(12).padding(16)
            .push(widget::row::with_capacity(2).spacing(12)
                .push(widget::button::standard("← Back").on_press(Message::OpenUpdates))
                .push(widget::text::heading("Software updates")))
            .push(widget::container(widget::scrollable(widget::container(options).padding([0, 12])).height(Length::Shrink)).max_height(420.0));
        if self.prefs.solid_black { black_popup(content) } else { self.core.applet.popup_container(content).into() }
    }

    fn settings_view(&self) -> Element<'_, Message> {
        use crate::preferences::OptionKey::*;

        let mut options = widget::column::with_capacity(20)
            .spacing(12)
            .push(widget::button::standard("Software updates").on_press(Message::OpenUpdates))
            .push(widget::text::heading("Panel appearance"));

        for (label, key, value) in [
            ("Game icon", Icon, self.prefs.icon),
            ("Game name", Name, self.prefs.name),
            ("Smooth scrolling", Scrolling, self.prefs.scrolling),
            ("Percentage", Percentage, self.prefs.percentage),
            ("Progress bar", ProgressBar, self.prefs.progress_bar),
        ] {
            options = options
                .push(widget::text::heading("Progress bar colour"))
                .push(widget::text::caption(format!(
                    "Current: {}",
                    self.prefs.progress_colour
                )))
                .push(
                    widget::button::standard("System accent")
                        .on_press(Message::SetProgressColour("system".into())),
                );

            for presets in [
                [("Red", "#ff0000"), ("Dark red", "#790000")],
                [("Blue", "#1a9fff"), ("Green", "#22c55e")],
                [("Purple", "#9333ea"), ("White", "#ffffff")],
            ] {
                let mut row = widget::row::with_capacity(2).spacing(8);

                for (label, colour) in presets {
                    row = row.push(
                        widget::button::standard(label)
                            .on_press(Message::SetProgressColour(colour.to_string())),
                    );
                }

                options = options.push(row);
            }

            options = options
                .push(widget::text::caption("Custom HEX colour"))
                .push(
                    widget::text_input(
                        "#ff0000",
                        self.colour_draft.as_deref().unwrap_or(
                            if self.prefs.progress_colour == "system" {
                                ""
                            } else {
                                &self.prefs.progress_colour
                            },
                        ),
                    )
                    .on_input(Message::EditProgressColour),
                )
                .push(
                    widget::button::standard("Apply colour").on_press(Message::ApplyProgressColour),
                )
                .push(
                    widget::determinate_linear(0.67)
                        .class(self.prefs.progress_style())
                        .width(Length::Fill)
                        .girth(Length::Fixed(6.0)),
                )
                .push(widget::text::caption("Colour preview"));

            if self.colour_invalid {
                options = options.push(widget::text::caption(
                    "Enter six hexadecimal digits, e.g. #790000",
                ));
            }

            options = options
                .push(widget::text::heading("Network speed units"))
                .push(
                    widget::button::standard(if self.prefs.speed_mbps {
                        "Mbps (switch to MB/s)"
                    } else {
                        "MB/s (switch to Mbps)"
                    })
                    .on_press(Message::ToggleSpeedUnits),
                )
                .push(widget::text::caption(format!(
                    "Example: {}",
                    self.prefs.format_speed(117_000_000)
                )));

            options = options.push(widget::settings::item(
                label,
                widget::toggler(value)
                    .on_toggle(move |value| Message::PreferenceChanged(key, value)),
            ));
        }

        options = options
            .push(widget::text::body(format!(
                "Title width: {} px",
                self.prefs.width
            )))
            .push(
                widget::row::with_capacity(2)
                    .spacing(8)
                    .push(widget::button::standard("−").on_press(Message::AdjustWidth(-10)))
                    .push(widget::button::standard("+").on_press(Message::AdjustWidth(10))),
            )
            .push(widget::text::body(format!(
                "Scroll speed: {} px/s",
                self.prefs.speed
            )))
            .push(
                widget::row::with_capacity(2)
                    .spacing(8)
                    .push(widget::button::standard("−").on_press(Message::AdjustSpeed(-5)))
                    .push(widget::button::standard("+").on_press(Message::AdjustSpeed(5))),
            )
            .push(widget::text::heading("Popup appearance"));

        for (label, key, value) in [
            ("Game artwork", Artwork, self.prefs.artwork),
            ("Solid black background", SolidBlack, self.prefs.solid_black),
            ("Expand details by default", Expanded, self.prefs.expanded),
            ("Download controls", Controls, self.prefs.controls),
        ] {
            options = options.push(widget::settings::item(
                label,
                widget::toggler(value)
                    .on_toggle(move |value| Message::PreferenceChanged(key, value)),
            ));
        }

        options = options
            .push(widget::button::standard("Restore defaults").on_press(Message::ResetPreferences))
            .push(widget::text::caption(concat!(
                "Steam Monitor v",
                env!("CARGO_PKG_VERSION")
            )));

        options = options
            .push(widget::text::heading("Notifications"))
            .push(widget::settings::item(
                "Download completed",
                widget::toggler(self.prefs.notify_complete)
                    .on_toggle(|_| Message::ToggleCompletionNotifications),
            ))
            .push(widget::settings::item(
                "Download failed",
                widget::toggler(self.prefs.notify_errors)
                    .on_toggle(|_| Message::ToggleErrorNotifications),
            ))
            .push(
                widget::button::standard("Send test notification")
                    .on_press(Message::TestNotification),
            );

        let mut content = widget::column::with_capacity(4)
            .spacing(12)
            .padding(16)
            .push(
                widget::row::with_capacity(2)
                    .spacing(12)
                    .align_y(cosmic::iced::alignment::Vertical::Center)
                    .push(widget::button::standard("← Back").on_press(Message::ToggleSettings))
                    .push(widget::text::heading("Settings")),
            )
            .push(widget::scrollable(options).height(Length::Fixed(420.0)));

        if self.settings_error {
            content = content.push(widget::text::caption("Could not save settings"));
        } else {
            content = content.push(widget::text::caption("Changes are saved automatically"));
        }

        if self.prefs.solid_black {
            black_popup(content)
        } else {
            self.core.applet.popup_container(content).into()
        }
    }
}
