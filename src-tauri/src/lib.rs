//! slides.club for the desktop: a borderless window showing a live Session's Audience view, so
//! it can be shared into Zoom or Teams as a clean window. See README.md and CONTRACT.md.

mod session;

use std::time::Duration;

use session::{audience_url, session_from};
use tauri::{
    AppHandle, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_window_state::StateFlags;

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

/// Put into the Audience view: the bridge it talks to (CONTRACT.md: one function, frozen so the
/// page can't swap it), and the window's own handling: drag anywhere (but its buttons) to move it,
/// Esc to leave full screen, Cmd-W to close it (macOS's own Cmd-W won't close a borderless window).
const BRIDGE: &str = r#"
(() => {
  const invoke = (command, args) => window.__TAURI_INTERNALS__.invoke(command, args);
  window.slidesClubDesktop = Object.freeze({
    postMessage: (message) => invoke('desktop_message', { message }),
  });
  addEventListener('mousedown', (event) => {
    if (event.button === 0 && !event.target.closest('button, a, input')) invoke('start_drag');
  });
  addEventListener('keydown', (event) => {
    if (event.key === 'Escape') invoke('leave_fullscreen');
    if (event.metaKey && event.key.toLowerCase() === 'w') {
      event.preventDefault();
      invoke('close_window');
    }
  });
})();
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

/// What's remembered of the Audience window between Sessions: where it was, and its size.
const PLACE: StateFlags = StateFlags::SIZE.union(StateFlags::POSITION);

/// Close the Audience window (the window-state plugin remembers its size and place).
fn close_audience(app: &AppHandle) {
    if let Some(audience) = app.get_webview_window(AUDIENCE) {
        let _ = audience.destroy();
    }
}

/// Show the Session `id` in the borderless window: the one already open if there is one (it moves
/// to this Session), otherwise a new one where it was last (centred the first time). Never on top
/// of other windows.
fn open_audience(app: &AppHandle, id: &str) -> tauri::Result<()> {
    let url: tauri::Url = audience_url(ORIGIN, id)
        .parse()
        .expect("the origin and a checked id make a valid URL");
    let audience = match app.get_webview_window(AUDIENCE) {
        Some(open) => {
            open.navigate(url)?;
            open
        }
        // The window-state plugin puts it back where it was as it's created. (Restoring it by
        // hand deadlocks: the plugin holds its lock while moving the window, and its own handler
        // for the move waits for the same lock.)
        None => WebviewWindowBuilder::new(app, AUDIENCE, WebviewUrl::External(url))
            .title("slides.club")
            .decorations(false)
            .inner_size(1280.0, 720.0)
            .center()
            .initialization_script(BRIDGE)
            .build()?,
    };
    let _ = audience.set_focus();
    if let Some(home) = app.get_webview_window(HOME) {
        let _ = home.hide();
    }
    Ok(())
}

/// The 16:9 size with this width (what "Fit 16:9" snaps to).
fn fit_16_9(width: f64) -> LogicalSize<f64> {
    LogicalSize::new(width, (width * 9.0 / 16.0).round())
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
enum DesktopMessage {
    Size { width: f64, height: f64 },
    Fit,
    Fullscreen,
    Ended,
}

#[tauri::command]
fn desktop_message(app: AppHandle, window: WebviewWindow, message: DesktopMessage) {
    match message {
        DesktopMessage::Size { width, height } => {
            let _ = window.set_fullscreen(false);
            let _ = window.set_size(LogicalSize::new(width, height));
        }
        DesktopMessage::Fit => {
            let scale = window.scale_factor().unwrap_or(1.0);
            if let Ok(size) = window.inner_size() {
                let _ = window.set_size(fit_16_9(size.to_logical::<f64>(scale).width));
            }
        }
        DesktopMessage::Fullscreen => {
            let _ = window.set_fullscreen(!window.is_fullscreen().unwrap_or(false));
        }
        // Let the page say so for a moment, then back to the first screen.
        DesktopMessage::Ended => {
            std::thread::spawn(move || {
                std::thread::sleep(ENDED_FOR);
                close_audience(&app);
            });
        }
    }
}

/// Drag anywhere on the Slide to move the borderless window.
#[tauri::command]
fn start_drag(window: WebviewWindow) {
    let _ = window.start_dragging();
}

/// Cmd-W closes the Slide window (and so shows the first screen).
#[tauri::command]
fn close_window(window: WebviewWindow) {
    let _ = window.destroy();
}

/// Esc leaves full screen (macOS's own).
#[tauri::command]
fn leave_fullscreen(window: WebviewWindow) {
    let _ = window.set_fullscreen(false);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_deep_link::init())
        // Remembers the Audience window's size and place (not the first screen's).
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_denylist(&[HOME])
                .with_state_flags(PLACE)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            open_session,
            desktop_message,
            start_drag,
            leave_fullscreen,
            close_window
        ])
        // Closing the Audience window (Cmd-W, or the Session ending) goes back to the first screen.
        .on_window_event(|window, event| {
            if window.label() == AUDIENCE && matches!(event, WindowEvent::Destroyed) {
                show_home(window.app_handle());
            }
        })
        .setup(|app| {
            WebviewWindowBuilder::new(app, HOME, WebviewUrl::App("index.html".into()))
                .title("slides.club")
                .inner_size(460.0, 280.0)
                .resizable(false)
                .build()?;
            let handle = app.handle().clone();
            // A link arrives while Tauri holds its plugins lock, which creating a window needs: open
            // it from another thread, once the lock is free. (run_on_main_thread runs it straight
            // away, still inside the lock.)
            app.deep_link().on_open_url(move |event| {
                let (app, urls) = (handle.clone(), event.urls());
                std::thread::spawn(move || {
                    urls.iter().any(|url| open_input(&app, url.as_str()));
                });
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

#[cfg(test)]
mod tests {
    use super::fit_16_9;

    #[test]
    fn fit_keeps_the_width_and_makes_it_16_9() {
        assert_eq!(fit_16_9(1280.0), tauri::LogicalSize::new(1280.0, 720.0));
        assert_eq!(fit_16_9(1000.0), tauri::LogicalSize::new(1000.0, 563.0));
    }
}
