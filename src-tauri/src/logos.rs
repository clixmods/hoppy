//! The paw logo comes in several colors; the user picks one in Settings → General.
//! The choice changes the tray icon and the icon of Hoppy's windows. The installer and the
//! executable keep the default logo (`icons/`), which the OS reads before Hoppy starts.
//! The same logos, as SVG, are in `ui/logos/` for the settings page.

use tauri::{AppHandle, Manager, image::Image};

pub const DEFAULT: &str = "sky";

/// (id, 128 px PNG). Keep in sync with `ui/logos/*.svg` and `LOGOS` in `ui/settings.js`.
const LOGOS: &[(&str, &[u8])] = &[
    ("sky", include_bytes!("../icons/logos/sky.png")),
    ("aurora", include_bytes!("../icons/logos/aurora.png")),
    ("tangerine", include_bytes!("../icons/logos/tangerine.png")),
    ("lilac", include_bytes!("../icons/logos/lilac.png")),
    ("lagoon", include_bytes!("../icons/logos/lagoon.png")),
    ("berry", include_bytes!("../icons/logos/berry.png")),
    ("slate", include_bytes!("../icons/logos/slate.png")),
    ("moonlight", include_bytes!("../icons/logos/moonlight.png")),
    ("cinnamon", include_bytes!("../icons/logos/cinnamon.png")),
    ("rainbow", include_bytes!("../icons/logos/rainbow.png")),
    ("pebble", include_bytes!("../icons/logos/pebble.png")),
    ("gold", include_bytes!("../icons/logos/gold.png")),
];

/// The chosen logo, or the default one for an unknown id (e.g. a hand-edited settings file).
fn image(id: &str) -> Option<Image<'static>> {
    let bytes = LOGOS
        .iter()
        .find(|(i, _)| *i == id)
        .or_else(|| LOGOS.iter().find(|(i, _)| *i == DEFAULT))?
        .1;
    Image::from_bytes(bytes).ok()
}

/// Applies the logo from the settings to the tray and to every open window.
pub fn apply(app: &AppHandle) {
    let id = app.state::<crate::AppState>().settings().app_icon;
    let Some(icon) = image(&id) else {
        crate::log(&format!("logo: can't load {id}"));
        return;
    };
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_icon(Some(icon.clone()));
    }
    for w in app.webview_windows().values() {
        let _ = w.set_icon(icon.clone());
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_logo_decodes() {
        for (id, _) in super::LOGOS {
            assert!(super::image(id).is_some(), "{id}");
        }
    }
}
