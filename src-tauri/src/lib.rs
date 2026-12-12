mod navigation;
mod settings;
mod suspend;

use std::{
    net::{TcpStream, ToSocketAddrs},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use navigation::{NavigationDecision, decide_frame_navigation, decide_main_navigation};
use settings::Settings;

use tauri::{
    AppHandle, Manager, Runtime, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    webview::{NewWindowFeatures, NewWindowResponse, PageLoadEvent},
};

struct AppSettings {
    settings: Mutex<Settings>,
    path: PathBuf,
}

impl AppSettings {
    fn close_to_tray(&self) -> bool {
        let guard = match self.settings.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.close_to_tray
    }

    fn suspend_on_hide(&self) -> bool {
        let guard = match self.settings.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.suspend_on_hide
    }

    fn toggle_suspend_on_hide(&self) -> std::io::Result<bool> {
        let mut guard = match self.settings.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.suspend_on_hide = !guard.suspend_on_hide;
        if let Err(error) = settings::save(&self.path, &guard) {
            guard.suspend_on_hide = !guard.suspend_on_hide;
            return Err(error);
        }
        Ok(guard.suspend_on_hide)
    }

    fn toggle_close_to_tray(&self) -> std::io::Result<bool> {
        let mut guard = match self.settings.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };

        guard.close_to_tray = !guard.close_to_tray;
        if let Err(error) = settings::save(&self.path, &guard) {
            guard.close_to_tray = !guard.close_to_tray;
            return Err(error);
        }

        Ok(guard.close_to_tray)
    }
}

const HOME_URL: &str = "https://muse.ai";
const OFFLINE_URL: &str = "emus://localhost/offline";

// Fungsi ieu mariksa dua hal: DNS muse.ai bisa ditarjamahkeun, jeung koneksi TCP ka port 443 bisa dibuka dina 3 detik.
// Mun salah sahijina gagal, dianggap offline.
fn muse_is_reachable() -> bool {
    let Ok(addresses) = ("muse.ai", 443).to_socket_addrs() else {
        return false;
    };

    addresses
        .into_iter()
        .any(|address| TcpStream::connect_timeout(&address, Duration::from_secs(3)).is_ok())
}

fn log_navigation(kind: &str, decision: NavigationDecision, url: &Url) {
    match url.host_str() {
        Some(host) => {
            eprintln!(
                "[emus:navigation] {kind} {decision:?} {}://{host}",
                url.scheme()
            );
        }
        None => {
            eprintln!("[emus:navigation] {kind} {decision:?} {}:", url.scheme());
        }
    }
}

fn open_external(url: &Url) {
    if let Err(error) = tauri_plugin_opener::open_url(url.as_str(), None::<&str>) {
        eprintln!("[emus:navigation] gagal muka tautan eksternal: {error}");
    }
}

fn show_main_window<R: Runtime>(app: &AppHandle<R>) {
    suspend::resume();
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn remember_safe_url(last_safe_url: &Mutex<Url>, url: &Url) {
    if url.scheme() != "https" {
        return;
    }

    let mut guard = match last_safe_url.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    *guard = url.clone();
}

fn safe_url_snapshot(last_safe_url: &Mutex<Url>) -> Url {
    let guard = match last_safe_url.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    guard.clone()
}

fn attach_navigation_handlers<'a, R, M>(
    builder: WebviewWindowBuilder<'a, R, M>,
    app: AppHandle<R>,
    last_safe_url: Arc<Mutex<Url>>,
    next_window_id: Arc<AtomicUsize>,
) -> WebviewWindowBuilder<'a, R, M>
where
    R: Runtime,
    M: Manager<R>,
{
    let page_load_safe_url = Arc::clone(&last_safe_url);
    let new_window_counter = Arc::clone(&next_window_id);

    builder
        .on_navigation(|url| {
            let decision = decide_frame_navigation(url);
            log_navigation("frame", decision, url);

            match decision {
                NavigationDecision::AllowInApp => true,
                NavigationDecision::OpenExternal => {
                    open_external(url);
                    false
                }
                NavigationDecision::Block => false,
            }
        })
        .on_page_load(move |window, payload| {
            if payload.event() != PageLoadEvent::Started {
                return;
            }

            let url = payload.url();
            let decision = decide_main_navigation(url);
            log_navigation("main", decision, url);

            match decision {
                NavigationDecision::AllowInApp => {
                    remember_safe_url(&page_load_safe_url, url);
                }
                NavigationDecision::OpenExternal => {
                    open_external(url);
                    let _ = window.navigate(safe_url_snapshot(&page_load_safe_url));
                }
                NavigationDecision::Block => {
                    let _ = window.navigate(safe_url_snapshot(&page_load_safe_url));
                }
            }
        })
        .on_new_window(move |url, features| {
            let decision = decide_main_navigation(&url);
            log_navigation("new-window", decision, &url);

            match decision {
                NavigationDecision::AllowInApp => {
                    let id = new_window_counter.fetch_add(1, Ordering::Relaxed);
                    let label = format!("popup-{id}");
                    let child_safe_url = Arc::new(Mutex::new(url.clone()));

                    match build_child_window(
                        &app,
                        label,
                        url,
                        features,
                        child_safe_url,
                        Arc::clone(&new_window_counter),
                    ) {
                        Ok(window) => NewWindowResponse::Create { window },
                        Err(error) => {
                            eprintln!("[emus:navigation] gagal nyieun popup: {error}");
                            NewWindowResponse::Deny
                        }
                    }
                }
                NavigationDecision::OpenExternal => {
                    open_external(&url);
                    NewWindowResponse::Deny
                }
                NavigationDecision::Block => NewWindowResponse::Deny,
            }
        })
}

fn build_child_window<R>(
    app: &AppHandle<R>,
    label: String,
    url: Url,
    features: NewWindowFeatures,
    last_safe_url: Arc<Mutex<Url>>,
    next_window_id: Arc<AtomicUsize>,
) -> tauri::Result<WebviewWindow<R>>
where
    R: Runtime,
{
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::External(url))
        .title("emuS")
        .inner_size(1000.0, 750.0)
        .window_features(features);

    let window =
        attach_navigation_handlers(builder, app.clone(), last_safe_url, next_window_id).build()?;

    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png"))?;
    let _ = window.set_icon(icon);

    Ok(window)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // SAFETY: disetel samemeh Tauri/WebKit nyieun thread webview.
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
    let mut builder = tauri::Builder::default().register_asynchronous_uri_scheme_protocol(
    "emus",
    |_context, request, responder| {
		let path = request.uri().path().to_string();
		std::thread::spawn(move || {
		    let reachable = path == "/retry" && muse_is_reachable();
		    if path == "/retry" {
		    	eprintln!("[emus:offline] retry reachable={reachable}");
		    }

		    let response = if reachable {
		    tauri::http::Response::builder()
			    .status(200)
			    .header("Content-Type", "text/html; charset=utf-8")
			    .header(
				"Content-Security-Policy",
				"default-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
			    )
			    .header("Cache-Control", "no-store")
			    .body(
				"<!doctype html><meta http-equiv=\"refresh\" content=\"0; url=https://muse.ai\">"
				    .as_bytes()
				    .to_vec(),
			    )
			    .expect("valid retry response")
		    } else if matches!(path.as_str(), "/offline" | "/retry") {
		        tauri::http::Response::builder()
		            .status(200)
		            .header("Content-Type", "text/html; charset=utf-8")
		            .header(
		                "Content-Security-Policy",
		                "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
		            )
		            .header("Cache-Control", "no-store")
		            .body(include_str!("offline.html").as_bytes().to_vec())
		            .expect("valid offline response")
		    } else {
		        tauri::http::Response::builder()
		            .status(404)
		            .header("Content-Type", "text/plain; charset=utf-8")
		            .body("Not found".as_bytes().to_vec())
		            .expect("valid not-found response")
		    };
		    responder.respond(response);
		});
	    },
	);
    #[cfg(desktop)]
    {
        builder = builder
            .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
                show_main_window(app);
            }))
            .plugin(tauri_plugin_autostart::init(
                tauri_plugin_autostart::MacosLauncher::LaunchAgent,
                None,
            ))
            .plugin(
                tauri_plugin_window_state::Builder::default()
                    .with_state_flags(
                        tauri_plugin_window_state::StateFlags::SIZE
                            | tauri_plugin_window_state::StateFlags::POSITION
                            | tauri_plugin_window_state::StateFlags::MAXIMIZED,
                    )
                    .build(),
            );
    }

    builder
        .setup(|app| {
            let Some(window_config) = app.config().app.windows.first() else {
                return Err("konfigurasi jendela utama teu kapanggih".into());
            };

            #[cfg(desktop)]
            let app_settings = {
                let settings_path = app.path().app_config_dir()?.join("settings.json");
                Arc::new(AppSettings {
                    settings: Mutex::new(settings::load(&settings_path)),
                    path: settings_path,
                })
            };

            let last_safe_url = Arc::new(Mutex::new(Url::parse(HOME_URL)?));
            let next_window_id = Arc::new(AtomicUsize::new(1));

            // OFFLINE_URL jeung muse_is_reachable() geus dijieun, tapi can aya anu make.
            // Ku sabab clippy make -D warnings, kode anu teu kapake dianggap error dead_code.
            //            let builder = WebviewWindowBuilder::from_config(app, window_config)?;

            let initial_url = if muse_is_reachable() {
                HOME_URL
            } else {
                OFFLINE_URL
            };

            let mut window_config = window_config.clone();
            window_config.url = WebviewUrl::External(Url::parse(initial_url)?);
            let builder = WebviewWindowBuilder::from_config(app, &window_config)?;

            let window = attach_navigation_handlers(
                builder,
                app.handle().clone(),
                last_safe_url,
                next_window_id,
            )
            .build()?;

            let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png"))?;
            let _ = window.set_icon(icon.clone());

            #[cfg(desktop)]
            {
                let close_settings = Arc::clone(&app_settings);
                let close_app = app.handle().clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event
                        && close_settings.close_to_tray()
                    {
                        api.prevent_close();
                        if let Some(window) = close_app.get_webview_window("main") {
                            let _ = window.hide();
                        }
                        if close_settings.suspend_on_hide() {
                            suspend::schedule();
                        }
                    }
                });

                let open_item =
                    tauri::menu::MenuItemBuilder::with_id("open", "Buka emuS").build(app)?;
                let close_to_tray_item =
                    tauri::menu::CheckMenuItemBuilder::with_id("close-to-tray", "Tutup ke tray")
                        .checked(app_settings.close_to_tray())
                        .build(app)?;
                let autostart_enabled = {
                    use tauri_plugin_autostart::ManagerExt;
                    app.autolaunch().is_enabled().unwrap_or(false)
                };
                let suspend_item = tauri::menu::CheckMenuItemBuilder::with_id(
                    "suspend-on-hide",
                    "Suspend pas nyumput",
                )
                .checked(app_settings.suspend_on_hide())
                .build(app)?;
                let autostart_item =
                    tauri::menu::CheckMenuItemBuilder::with_id("autostart", "Jalankan saat login")
                        .checked(autostart_enabled)
                        .build(app)?;
                let reload_item =
                    tauri::menu::MenuItemBuilder::with_id("reload", "Muat ulang").build(app)?;

                let quit_item =
                    tauri::menu::MenuItemBuilder::with_id("quit", "Keluar").build(app)?;
                let menu = tauri::menu::MenuBuilder::new(app)
                    .item(&open_item)
                    .item(&close_to_tray_item)
                    .item(&suspend_item)
                    .item(&autostart_item)
                    .separator()
                    .item(&reload_item)
                    .item(&quit_item)
                    .build()?;

                let tray_settings = Arc::clone(&app_settings);
                let tray_check_item = close_to_tray_item.clone();
                let tray_autostart_item = autostart_item.clone();
                let tray_suspend_item = suspend_item.clone();

                tauri::tray::TrayIconBuilder::with_id("emus-tray")
                    .icon(icon)
                    .tooltip("emuS")
                    .menu(&menu)
                    .show_menu_on_left_click(true)
                    .on_menu_event(move |app, event| match event.id().as_ref() {
                        "open" => show_main_window(app),
                        "close-to-tray" => match tray_settings.toggle_close_to_tray() {
                            Ok(close_to_tray) => {
                                let _ = tray_check_item.set_checked(close_to_tray);
                            }
                            Err(error) => {
                                eprintln!("[emus:settings] gagal nyimpen pengaturan: {error}");
                                let _ = tray_check_item.set_checked(tray_settings.close_to_tray());
                            }
                        },
                        "suspend-on-hide" => match tray_settings.toggle_suspend_on_hide() {
                            Ok(enabled) => {
                                let _ = tray_suspend_item.set_checked(enabled);
                                if !enabled {
                                    suspend::resume();
                                }
                            }
                            Err(error) => {
                                eprintln!("[emus:settings] gagal nyimpen pengaturan: {error}");
                                let _ =
                                    tray_suspend_item.set_checked(tray_settings.suspend_on_hide());
                            }
                        },
                        "autostart" => {
                            use tauri_plugin_autostart::ManagerExt;

                            let autolaunch = app.autolaunch();
                            let was_enabled = autolaunch.is_enabled().unwrap_or(false);
                            let result = if was_enabled {
                                autolaunch.disable()
                            } else {
                                autolaunch.enable()
                            };

                            match result {
                                Ok(()) => {
                                    let enabled = autolaunch.is_enabled().unwrap_or(was_enabled);
                                    let _ = tray_autostart_item.set_checked(enabled);
                                }
                                Err(error) => {
                                    eprintln!("[emus:autostart] gagal ngarobah autostart: {error}");
                                    let _ = tray_autostart_item.set_checked(was_enabled);
                                }
                            }
                        }
                        "reload" => {
                            suspend::resume();
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.reload();
                            }
                            show_main_window(app);
                        }
                        "quit" => {
                            suspend::resume();
                            use tauri_plugin_window_state::AppHandleExt;

                            let _ = app.save_window_state(
                                tauri_plugin_window_state::StateFlags::SIZE
                                    | tauri_plugin_window_state::StateFlags::POSITION
                                    | tauri_plugin_window_state::StateFlags::MAXIMIZED,
                            );
                            app.exit(0);
                        }
                        _ => {}
                    })
                    .build(app)?;
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
