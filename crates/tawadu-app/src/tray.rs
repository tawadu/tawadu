//! System-tray integration — ADR 0002 (close-to-tray).
//!
//! All tray/platform code lives here in `tawadu-app`; `tawadu-core` stays free
//! of UI and platform types. The pure helpers (icon geometry, tooltip text,
//! close policy) are unit-tested headlessly; the live tray path is exercised
//! by the process-level lifecycle test and the desktop exit test.
//!
//! Every user-visible tray string is a catalog key (`tray-*`): the tooltip is
//! `tray-tooltip-next` with a pre-localised prayer name and time, and the
//! menu labels come from `tray-show` / `tray-stop` / `tray-quit` (plus
//! `tray-quit-app` for the macOS app menu). The tray is repainted on a
//! language switch — see `Tray::set_labels` and the 1 s tick in `main.rs`.

use crate::i18n;
use tawadu_core::prayer::Prayer;

/// Brand accent (`design/brand.md`) — the tray mark's fill.
const ACCENT: (u8, u8, u8) = (0x2E, 0x5C, 0x4E);

/// Design-space constants (viewBox 64×64, `design/logo-mark.svg`).
const ARCH_CENTER: (f64, f64) = (32.0, 30.0);
const ARCH_RADIUS: f64 = 16.0;
const STROKE_HALF: f64 = 2.25; // stroke-width 4.5 / 2
const DOT_CENTER: (f64, f64) = (32.0, 45.0);
const DOT_RADIUS: f64 = 4.6;

/// Distance from a design-space point to a segment (inclusive of endpoints).
fn dist_to_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let ab = (b.0 - a.0, b.1 - a.1);
    let ap = (p.0 - a.0, p.1 - a.1);
    let len_sq = ab.0 * ab.0 + ab.1 * ab.1;
    let t = if len_sq == 0.0 {
        0.0
    } else {
        (ap.0 * ab.0 + ap.1 * ab.1) / len_sq
    }
    .clamp(0.0, 1.0);
    let closest = (a.0 + t * ab.0, a.1 + t * ab.1);
    (p.0 - closest.0).hypot(p.1 - closest.1)
}

/// Distance from a design-space point to the arch stroke. The arch is the
/// upper semicircle from (16,30) to (48,30); the verticals descend to (16,52)
/// and (48,52), and the round caps extend STROKE_HALF beyond the bottom ends.
fn dist_to_arch(p: (f64, f64)) -> f64 {
    let c = ARCH_CENTER;
    let dx = p.0 - c.0;
    let dy = p.1 - c.1;
    let theta = dy.atan2(dx); // SVG y-down: up is theta < 0, normalized below
    let theta_norm = if theta < 0.0 {
        theta + 2.0 * std::f64::consts::PI
    } else {
        theta
    };
    let arc_dist = if (std::f64::consts::PI..=2.0 * std::f64::consts::PI).contains(&theta_norm) {
        (dx.hypot(dy) - ARCH_RADIUS).abs()
    } else {
        // Wrong half: the nearest arch points are the two arc endpoints.
        (p.0 - 16.0)
            .hypot(p.1 - 30.0)
            .min((p.0 - 48.0).hypot(p.1 - 30.0))
    };
    let vertical_left = dist_to_segment(p, (16.0, 30.0), (16.0, 52.0));
    let vertical_right = dist_to_segment(p, (48.0, 30.0), (48.0, 52.0));
    let cap_left = (p.0 - 16.0).hypot(p.1 - 52.0);
    let cap_right = (p.0 - 48.0).hypot(p.1 - 52.0);
    arc_dist
        .min(vertical_left)
        .min(vertical_right)
        .min(cap_left)
        .min(cap_right)
}

/// The Tawadu "niche" mark — an arch over a dot (the worshipper in the mihrab),
/// rasterised at runtime so no image asset (and no licence entry) is needed.
/// Hard edges, no antialiasing: deterministic and crisp at tray sizes.
/// Mirrors `design/logo-mark.svg` exactly.
pub fn icon_rgba(size: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size as i64 {
        for x in 0..size as i64 {
            // Center of the pixel, mapped into the 64×64 design space.
            let p = (
                (x as f64 + 0.5) * (64.0 / size as f64),
                (y as f64 + 0.5) * (64.0 / size as f64),
            );
            let in_arch = dist_to_arch(p) <= STROKE_HALF;
            let in_dot = (p.0 - DOT_CENTER.0).hypot(p.1 - DOT_CENTER.1) <= DOT_RADIUS;
            if in_arch || in_dot {
                rgba.extend_from_slice(&[ACCENT.0, ACCENT.1, ACCENT.2, 255]);
            } else {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    rgba
}

/// Tray tooltip for the next obligatory prayer: the prayer NAME is resolved
/// from the active catalog locale (الفجر / Fajr) and `time` is the already
/// formatted local time, so the tooltip never mixes an English name with an
/// Arabic time. `catalog.tr` yields the locale's own sentence; the English one
/// is the honest fallback when the key cannot be resolved.
pub fn next_tooltip(catalog: &i18n::I18n, prayer: Prayer, time: &str) -> String {
    let name = crate::athkar_ui::prayer_name_for_label(catalog, prayer.name_en());
    let mut args = fluent::FluentArgs::new();
    args.set("prayer", name.as_str());
    args.set("time", time);
    catalog
        .tr("tray-tooltip-next", Some(&args))
        .unwrap_or_else(|| format!("Next: {name} · {time}"))
}

/// Tooltip when the engine defines no next prayer (a polar day with no
/// answer): the em dash — never an invented time.
pub fn idle_tooltip(catalog: &i18n::I18n) -> String {
    catalog
        .tr("tray-tooltip-none", None)
        .unwrap_or_else(|| "Tawadu · —".to_string())
}

/// The tray menu labels in the active script. `quit_app` is the macOS app
/// menu's Quit item (same `quit` id as the tray's).
pub struct TrayLabels {
    pub show: String,
    pub stop: String,
    pub quit: String,
    /// macOS app-menu Quit item; unused on other platforms.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub quit_app: String,
}

/// Reads the tray labels from the catalog; a missing key leaves the English
/// default in place — never a raw key id, never an empty menu item.
pub fn labels(catalog: &i18n::I18n) -> TrayLabels {
    TrayLabels {
        show: catalog
            .tr("tray-show", None)
            .unwrap_or_else(|| "Show Tawadu".to_string()),
        stop: catalog
            .tr("tray-stop", None)
            .unwrap_or_else(|| "Stop".to_string()),
        quit: catalog
            .tr("tray-quit", None)
            .unwrap_or_else(|| "Quit".to_string()),
        quit_app: catalog
            .tr("tray-quit-app", None)
            .unwrap_or_else(|| "Quit Tawadu".to_string()),
    }
}

/// Close policy: hide to tray when a tray exists; otherwise keep the window
/// shown — never hide into nothing (ADR 0002 condition 4).
pub fn close_response(tray_ok: bool) -> slint::CloseRequestResponse {
    if tray_ok {
        slint::CloseRequestResponse::HideWindow
    } else {
        slint::CloseRequestResponse::KeepWindowShown
    }
}

/// The AUMID toasts are attributed to. Registered with the shell before any
/// toast (Windows) and passed to `notify-rust` via `app_id` — its default is
/// PowerShell's AUMID, which is why unpackaged-exe toasts silently vanish.
/// Windows-only: both uses are cfg-gated, so the constant is too (dead-code
/// lint on macOS/Linux otherwise).
#[cfg(target_os = "windows")]
pub const AUMID: &str = "org.tawadu.Tawadu";

/// ADR 0002 adapter: the ONE place that touches `private_unstable_api`.
/// `hide()` drops the window's keepalive; holding this `KeepAlive` for the
/// app lifetime keeps the event loop running while hidden. The type is not
/// nameable from the `slint` facade, so callers hold the returned value as a
/// `main()` local (type inference) — never a struct field.
pub fn hold_event_loop() -> Result<impl Sized, slint::PlatformError> {
    Ok(slint::private_unstable_api::ensure_context()?.keep_alive())
}

/// Register our AUMID so Windows attributes toasts to Tawadu (ADR 0002
/// condition 3). Until this succeeds the show-window + banner path is the
/// floor; a failed registration is logged, never fatal.
#[cfg(target_os = "windows")]
pub fn register_aumid() {
    use windows::core::HSTRING;
    use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    unsafe {
        if let Err(error) = SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(AUMID)) {
            log::warn!(
                "could not register AUMID ({error}); toasts may not appear — \
                 the in-app banner remains the floor"
            );
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn register_aumid() {}

/// ksni's `spawn` assumes an SNI watcher exists (`assume_sni_available(true)`),
/// so probe the session bus ourselves: no watcher → no tray → `KeepWindowShown`
/// fallback. Never hide into nothing (ADR 0002 condition 4).
#[cfg(target_os = "linux")]
fn sni_watcher_present() -> bool {
    let Ok(connection) = zbus::blocking::Connection::session() else {
        return false;
    };
    let Ok(proxy) = zbus::blocking::Proxy::new(
        &connection,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    ) else {
        return false;
    };
    proxy
        .call_method("NameHasOwner", &("org.kde.StatusNotifierWatcher",))
        .ok()
        .and_then(|message| message.body().deserialize::<bool>().ok())
        .unwrap_or(false)
}

/// Build the tray icon: generated rounded-square mark, Show/Quit menu,
/// next-prayer tooltip. Menu clicks arrive through `muda::MenuEvent::receiver()`
/// on every platform (ksni routes them via the muda snapshot's activate).
/// The tray plus the playback item the UI can enable/disable. The item is
/// kept as a handle so the 1 s tick can stop it when the audio ends, and
/// the scheduler/preview Start path can enable it immediately.
pub struct Tray {
    icon: tray_icon::TrayIcon,
    show: muda::MenuItem,
    stop: muda::MenuItem,
    quit: muda::MenuItem,
}

impl Tray {
    pub fn set_playing(&mut self, playing: bool) {
        self.stop.set_enabled(playing);
    }

    pub fn set_tooltip(&mut self, tooltip: Option<String>) {
        let _ = self.icon.set_tooltip(tooltip);
    }

    /// Repaints the menu item labels in place (language switch). The item ids
    /// (`show` / `stop` / `quit`) never change — only their text does.
    pub fn set_labels(&mut self, labels: &TrayLabels) {
        self.show.set_text(labels.show.as_str());
        self.stop.set_text(labels.stop.as_str());
        self.quit.set_text(labels.quit.as_str());
    }
}

pub fn build_tray(tooltip: &str, labels: &TrayLabels) -> Result<Tray, Box<dyn std::error::Error>> {
    #[cfg(target_os = "linux")]
    if !sni_watcher_present() {
        return Err("no StatusNotifier watcher on the session bus".into());
    }
    let menu = muda::Menu::new();
    let show = muda::MenuItem::with_id("show", labels.show.as_str(), true, None);
    menu.append(&show)?;
    let stop = muda::MenuItem::with_id("stop", labels.stop.as_str(), true, None);
    stop.set_enabled(false);
    menu.append(&stop)?;
    let quit = muda::MenuItem::with_id("quit", labels.quit.as_str(), true, None);
    menu.append(&quit)?;
    let icon = tray_icon::Icon::from_rgba(icon_rgba(32), 32, 32)?;
    Ok(Tray {
        icon: tray_icon::TrayIcon::builder()
            .with_id("tawadu-tray")
            .with_icon(icon)
            .with_tooltip(tooltip)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(true)
            .build()?,
        show,
        stop,
        quit,
    })
}

/// macOS app menu with a Cmd+Q Quit item. Slint 1.19's winit backend creates
/// no default app menu (verified in the vendored sources — only the dormant
/// muda menubar path exists), so without this Cmd+Q is inert. The Quit item
/// uses the same "quit" id as the tray menu, so one poll handles both.
#[cfg(target_os = "macos")]
pub fn macos_app_menu(labels: &TrayLabels) -> muda::Menu {
    use muda::accelerator::{Accelerator, Code, Modifiers};
    let menu = muda::Menu::new();
    let quit = muda::MenuItem::with_id(
        "quit",
        labels.quit_app.as_str(),
        true,
        Some(Accelerator::new(Modifiers::META, Code::KeyQ)),
    );
    if let Err(error) = menu.append(&quit) {
        log::warn!("could not build the macOS app menu ({error}); Cmd+Q may not quit");
    }
    menu.init_for_nsapp();
    menu
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(rgba: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * size + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    #[test]
    fn icon_has_exact_rgba_dimensions() {
        assert_eq!(icon_rgba(32).len(), 32 * 32 * 4);
        assert_eq!(icon_rgba(16).len(), 16 * 16 * 4);
    }

    #[test]
    fn icon_corners_are_transparent() {
        let rgba = icon_rgba(32);
        for (x, y) in [(0, 0), (31, 0), (0, 31), (31, 31)] {
            assert_eq!(pixel(&rgba, 32, x, y)[3], 0, "corner ({x},{y})");
        }
    }

    #[test]
    fn icon_arch_top_and_dot_are_brand_accent() {
        let rgba = icon_rgba(32);
        let accent = [ACCENT.0, ACCENT.1, ACCENT.2, 255];
        assert_eq!(pixel(&rgba, 32, 16, 7), accent, "arch top center (16,7)");
        assert_eq!(pixel(&rgba, 32, 16, 22), accent, "dot center (16,22)");
        // The same mark must hold on the 16px canvas (tray sizes).
        let rgba16 = icon_rgba(16);
        assert_eq!(pixel(&rgba16, 16, 8, 3), accent, "arch top in 16px canvas");
        assert_eq!(pixel(&rgba16, 16, 8, 11), accent, "dot in 16px canvas");
    }

    #[test]
    fn icon_is_symmetric_in_x() {
        let rgba = icon_rgba(32);
        // Left and right legs at the same height must match pixel-for-pixel.
        assert_eq!(pixel(&rgba, 32, 8, 22), pixel(&rgba, 32, 23, 22));
        // The dot must sit dead-center on the vertical axis.
        assert_eq!(pixel(&rgba, 32, 15, 22)[3], pixel(&rgba, 32, 16, 22)[3]);
    }

    #[test]
    fn icon_gap_between_the_legs_is_transparent() {
        let rgba = icon_rgba(32);
        assert_eq!(
            pixel(&rgba, 32, 16, 27),
            [0, 0, 0, 0],
            "gap between the legs"
        );
        assert_eq!(pixel(&rgba, 32, 16, 30), [0, 0, 0, 0], "below the legs");
    }

    #[test]
    fn icon_contains_only_accent_or_transparency() {
        let rgba = icon_rgba(32);
        for i in (0..rgba.len()).step_by(4) {
            let px = &rgba[i..i + 4];
            assert!(
                px == [ACCENT.0, ACCENT.1, ACCENT.2, 255] || px == [0, 0, 0, 0],
                "stray pixel {px:?}"
            );
        }
    }

    fn catalog(locale: i18n::Locale) -> i18n::I18n {
        let mut catalog = i18n::I18n::load().expect("catalogs load (build invariant)");
        catalog.set_locale(locale);
        catalog
    }

    #[test]
    fn tooltip_names_the_next_prayer_and_time() {
        assert_eq!(
            next_tooltip(&catalog(i18n::Locale::English), Prayer::Fajr, "04:49"),
            "Next: Fajr · 04:49"
        );
    }

    #[test]
    fn arabic_tooltip_uses_the_arabic_name_and_template() {
        // One script per run: the prayer name is Arabic (not "Fajr") beside
        // the Arabic template — the old code glued the English name on.
        assert_eq!(
            next_tooltip(&catalog(i18n::Locale::Arabic), Prayer::Fajr, "04:49"),
            "الصلاة القادمة: الفجر · 04:49"
        );
    }

    #[test]
    fn tooltip_never_invents_a_time() {
        assert_eq!(idle_tooltip(&catalog(i18n::Locale::English)), "Tawadu · —");
        assert_eq!(idle_tooltip(&catalog(i18n::Locale::Arabic)), "تواضع · —");
    }

    #[test]
    fn menu_labels_are_localized_in_both_locales() {
        let en = labels(&catalog(i18n::Locale::English));
        assert_eq!(
            (en.show.as_str(), en.stop.as_str(), en.quit.as_str()),
            ("Show Tawadu", "Stop", "Quit")
        );
        assert_eq!(en.quit_app, "Quit Tawadu");
        let ar = labels(&catalog(i18n::Locale::Arabic));
        assert_eq!(
            (ar.show.as_str(), ar.stop.as_str(), ar.quit.as_str()),
            ("إظهار تواضع", "إيقاف", "إنهاء")
        );
        assert_eq!(ar.quit_app, "إنهاء تواضع");
        for value in [&ar.show, &ar.stop, &ar.quit, &ar.quit_app] {
            assert!(
                !value.chars().any(|c| c.is_ascii_alphabetic()),
                "Arabic tray label carries Latin letters: {value:?}"
            );
        }
    }

    #[test]
    fn close_hides_when_a_tray_exists() {
        assert_eq!(
            close_response(true),
            slint::CloseRequestResponse::HideWindow
        );
    }

    #[test]
    fn close_keeps_window_when_tray_creation_failed() {
        assert_eq!(
            close_response(false),
            slint::CloseRequestResponse::KeepWindowShown
        );
    }
}
