//! slides.club for the desktop: a borderless window showing a live Session's Audience view, so
//! it can be shared into Zoom or Teams as a clean window. See README.md and CONTRACT.md.

mod session;

use std::time::Duration;

use session::{audience_url, session_from};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_deep_link::DeepLinkExt;

/// The site this build shows, fixed at build time (a preview build sets it to preview's).
const ORIGIN: &str = match option_env!("SLIDES_CLUB_ORIGIN") {
    Some(origin) => origin,
    None => "https://slides.club",
};

/// The link scheme this build answers to (CONTRACT.md).
const SCHEME: &str = match option_env!("SLIDES_CLUB_SCHEME") {
    Some(scheme) => scheme,
    None => "slides-club",
};

/// What the Audience view talks to (CONTRACT.md): one function, frozen so the page can't swap it.
const BRIDGE: &str = r#"
window.slidesClubDesktop = Object.freeze({
  postMessage: (message) => window.__TAURI_INTERNALS__.invoke('desktop_message', { message }),
});
"#;

/// The first screen, and the window that shows a Session.
const HOME: &str = "home";
const AUDIENCE: &str = "audience";

/// How long the page's "This Session has ended." stays before the first screen comes back.
const ENDED_FOR: Duration = Duration::from_secs(3);

fn show_home(app: &AppHandle) {
    if let Some(home) = app.get_webview_window(HOME) {
        let _ = home.show();
        let _ = home.set_focus();
    }
}

/// Show the Session `id` in the borderless window, replacing any Session already showing.
fn open_audience(app: &AppHandle, id: &str) -> tauri::Result<()> {
    if let Some(open) = app.get_webview_window(AUDIENCE) {
        open.destroy()?;
    }
    let url = audience_url(ORIGIN, id)
        .parse()
        .expect("the origin and a checked id make a valid URL");
    WebviewWindowBuilder::new(app, AUDIENCE, WebviewUrl::External(url))
        .title("slides.club")
        .decorations(false)
        .inner_size(1280.0, 720.0)
        .initialization_script(BRIDGE)
        .build()?;
    if let Some(home) = app.get_webview_window(HOME) {
        let _ = home.hide();
    }
    Ok(())
}

/// Open the Session `input` names, if it names one this build may show.
fn open_input(app: &AppHandle, input: &str) -> bool {
    session_from(input, SCHEME, ORIGIN).is_some_and(|id| open_audience(app, &id).is_ok())
}

/// The first screen's "Open": a pasted link or id.
#[tauri::command]
fn open_session(app: AppHandle, input: String) -> Result<(), String> {
    if open_input(&app, &input) {
        Ok(())
    } else {
        Err("That isn’t a Session link.".into())
    }
}

/// Messages from the Audience view (CONTRACT.md).
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
#[allow(dead_code)] // The window controls' fields are read in phase 6 (the window's behaviour).
enum DesktopMessage {
    Size { width: f64, height: f64 },
    Fit,
    Fullscreen,
    Ended,
}

#[tauri::command]
fn desktop_message(app: AppHandle, message: DesktopMessage) {
    match message {
        // Let the page say so for a moment, then back to the first screen.
        DesktopMessage::Ended => {
            std::thread::spawn(move || {
                std::thread::sleep(ENDED_FOR);
                if let Some(audience) = app.get_webview_window(AUDIENCE) {
                    let _ = audience.destroy();
                }
                show_home(&app);
            });
        }
        // The window controls arrive with the window's behaviour (plans: phase 6).
        DesktopMessage::Size { .. } | DesktopMessage::Fit | DesktopMessage::Fullscreen => {}
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_deep_link::init())
        .invoke_handler(tauri::generate_handler![open_session, desktop_message])
        .setup(|app| {
            WebviewWindowBuilder::new(app, HOME, WebviewUrl::App("index.html".into()))
                .title("slides.club")
                .inner_size(460.0, 280.0)
                .resizable(false)
                .build()?;
            let handle = app.handle().clone();
            app.deep_link().on_open_url(move |event| {
                event.urls().iter().any(|url| open_input(&handle, url.as_str()));
            });
            // Opened by a link while it wasn't running.
            if let Some(urls) = app.deep_link().get_current()? {
                urls.iter().any(|url| open_input(app.handle(), url.as_str()));
            }
            // Or given one on the command line (handy when building from source).
            if let Some(input) = std::env::args().nth(1) {
                open_input(app.handle(), &input);
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("slides.club couldn’t start");
}
