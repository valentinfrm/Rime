use tauri::webview::WebviewBuilder;
use tauri::window::WindowBuilder;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WindowEvent};

const BAR: f64 = 44.0;

fn window_size(win: &tauri::Window) -> LogicalSize<f64> {
    let scale = win.scale_factor().unwrap_or(1.0);
    win.inner_size()
        .map(|p| p.to_logical::<f64>(scale))
        .unwrap_or(LogicalSize::new(1200.0, 800.0))
}

// async, weil das Erzeugen von Webviews in synchronen Commands unter Windows blockieren kann
#[tauri::command]
async fn open_site(app: AppHandle, id: String, url: String) -> Result<(), String> {
    let window = app.get_window("main").ok_or("Fenster nicht gefunden")?;
    let label = format!("site-{id}");

    // alle anderen Seiten schließen
    for (name, wv) in app.webviews() {
        if name.starts_with("site-") && name != label {
            let _ = wv.close();
        }
    }

    if let Some(wv) = app.get_webview(&label) {
        wv.show().map_err(|e| e.to_string())?;
    } else {
        let parsed: tauri::Url = url.parse().map_err(|e| format!("{e}"))?;
        let s = window_size(&window);
        window
            .add_child(
                WebviewBuilder::new(&label, WebviewUrl::External(parsed))
                    .disable_drag_drop_handler(),
                LogicalPosition::new(0.0, BAR),
                LogicalSize::new(s.width, (s.height - BAR).max(0.0)),
            )
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![open_site])
        .setup(|app| {
            let window = WindowBuilder::new(app, "main")
                .title("Rime")
                .inner_size(1200.0, 800.0)
                .decorations(false)
                .build()?;

            // Top-Bar: dein Frontend aus src/
            window.add_child(
                WebviewBuilder::new("topbar", WebviewUrl::App("index.html".into())),
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(1200.0, BAR),
            )?;

            // Beim Skalieren: Bar bleibt BAR hoch, Seiten füllen den Rest
            let handle = app.handle().clone();
            window.on_window_event(move |event| {
                if let WindowEvent::Resized(_) = event {
                    let Some(win) = handle.get_window("main") else {
                        return;
                    };
                    let s = window_size(&win);

                    if let Some(bar) = handle.get_webview("topbar") {
                        let _ = bar.set_size(LogicalSize::new(s.width, BAR));
                    }
                    for (name, wv) in handle.webviews() {
                        if name.starts_with("site-") {
                            let _ =
                                wv.set_size(LogicalSize::new(s.width, (s.height - BAR).max(0.0)));
                        }
                    }
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
