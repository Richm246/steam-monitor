// SPDX-License-Identifier: MPL-2.0

mod app;
mod artwork;
mod config;
mod i18n;
mod live;
mod notifications;
mod preferences;
mod steam;
mod steam_connection;
mod updates;
mod upgrade;
mod signature;

fn main() -> cosmic::iced::Result {
    // Get the system's preferred languages.
    let requested_languages = i18n_embed::DesktopLanguageRequester::requested_languages();

    // Enable localizations to be applied.
    i18n::init(&requested_languages);

    // Starts the applet's event loop with `()` as the application's flags.
    cosmic::applet::run::<app::AppModel>(())
}
