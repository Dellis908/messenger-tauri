use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    webview::NewWindowResponse,
    Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_opener::OpenerExt;
use url::Url;

const MESSENGER_URL: &str = "https://www.messenger.com";

fn is_messenger_or_auth_host(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    // Keep Messenger, Facebook login/OAuth, and Meta CDN/auth flows inside the app.
    // External link-shim URLs (l.messenger.com / l.facebook.com) are opened in the system browser.
    if host == "l.messenger.com" || host == "l.facebook.com" || host == "lm.facebook.com" {
        return false;
    }
    host == "messenger.com"
        || host.ends_with(".messenger.com")
        || host == "facebook.com"
        || host.ends_with(".facebook.com")
        || host == "fb.com"
        || host.ends_with(".fb.com")
        || host == "fbcdn.net"
        || host.ends_with(".fbcdn.net")
        || host == "meta.com"
        || host.ends_with(".meta.com")
}

fn show_and_focus_main(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_and_focus_main(app);
        }))
        .setup(|app| {
            let app_handle = app.handle().clone();
            let nav_handle = app.handle().clone();

            let external_url: Url = MESSENGER_URL.parse().expect("valid Messenger URL");

            let _window = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(external_url),
            )
            .title("Messenger")
            .inner_size(1160.0, 780.0)
            .min_inner_size(420.0, 560.0)
            .center()
            .on_new_window(move |url, _features| {
                if is_messenger_or_auth_host(&url) {
                    NewWindowResponse::Allow
                } else {
                    let _ = app_handle.opener().open_url(url.as_str(), None::<&str>);
                    NewWindowResponse::Deny
                }
            })
            .on_navigation(move |url| {
                let scheme = url.scheme();
                if scheme != "http" && scheme != "https" {
                    let _ = nav_handle.opener().open_url(url.as_str(), None::<&str>);
                    return false;
                }
                if is_messenger_or_auth_host(url) {
                    true
                } else {
                    let _ = nav_handle.opener().open_url(url.as_str(), None::<&str>);
                    false
                }
            })
            .build()?;

            // System tray menu and icon
            let show_item = MenuItem::with_id(app, "show", "Show Messenger", true, None::<&str>)?;
            let reload_item = MenuItem::with_id(app, "reload", "Reload", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &reload_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Messenger")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_and_focus_main(app),
                    "reload" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.eval("window.location.reload()");
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_and_focus_main(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            tray_builder.build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Keep Messenger running in the system tray when the window is closed
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
