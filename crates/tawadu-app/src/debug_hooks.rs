//! Development / QA knobs driven by `TAWADU_DEBUG_*` environment variables.
//!
//! Every hook is OFF by default and mirrors a real user path (the same
//! callbacks, the same applies) so screenshots and headless process tests
//! exercise the production code without click-hunting through Slint's
//! un-exposed internals. See `docs/architecture.md` § "Controlled clock".
//!
//! Kept out of `main.rs` so the boot sequence stays readable; `main` only
//! calls [`debug_view_override`] once and installs the timers returned by
//! [`install_debug_timers`].

use crate::*;

/// `TAWADU_DEBUG_VIEW` opens a specific page at startup (home/settings/
/// calendar/athkar/city-picker/credits). `TAWADU_DEBUG_SETTINGS_SECTION`
/// picks a named settings section; `TAWADU_DEBUG_SEARCH_QUERY` drives the
/// real city-search path. Unknown values are logged and ignored.
pub(crate) fn debug_view_override(ui: &MainWindow, state: &mut AppState) {
    let Ok(view) = std::env::var("TAWADU_DEBUG_VIEW") else {
        return;
    };
    let location = state.location();
    match view.trim().to_ascii_lowercase().as_str() {
        "home" | "" => {}
        "settings" => {
            apply_settings(ui, state);
            ui.set_page("settings".into());
            if let Ok(section) = std::env::var("TAWADU_DEBUG_SETTINGS_SECTION") {
                let section = section.trim();
                if [
                    "location",
                    "mosques",
                    "reminders",
                    "notifications",
                    "calculation",
                    "appearance",
                ]
                .contains(&section)
                {
                    ui.set_settings_section(section.into());
                }
            }
        }
        "calendar" => {
            let today = location.local(now()).date_naive();
            {
                let mut cal = state.calendar.borrow_mut();
                cal.anchor = today;
                cal.selected = Some(today);
            }
            build_calendar(ui, state, &location);
            ui.set_page("calendar".into());
        }
        "athkar" => {
            // Optional QA knobs for captures of the athkar surfaces:
            // TAWADU_DEBUG_ATHKAR_CTX (morning/evening/sleep/after_prayer) and
            // TAWADU_DEBUG_ATHKAR_SCREEN (start/session/complete/review).
            let ctx_override = std::env::var("TAWADU_DEBUG_ATHKAR_CTX")
                .ok()
                .and_then(|k| Context::from_key(k.trim()));
            let screen_override = std::env::var("TAWADU_DEBUG_ATHKAR_SCREEN").ok();
            {
                let mut a = state.athkar.borrow_mut();
                a.dirty = true;
                if let Some(ctx) = ctx_override {
                    a.ctx = ctx;
                    a.manual = true;
                }
                if let Some(screen) = &screen_override {
                    a.screen = match screen.trim() {
                        "session" => AthkarScreen::Session,
                        "complete" => AthkarScreen::Complete,
                        "review" => AthkarScreen::Review,
                        _ => AthkarScreen::Start,
                    };
                }
                if a.screen == AthkarScreen::Complete {
                    // QA only: a full IN-MEMORY done map so the completion
                    // screen reads honestly. Never persisted; the day is
                    // pinned so the tick does not reload over it.
                    a.loaded_ctx = Some(a.ctx);
                    a.day = location.local(now()).format("%Y-%m-%d").to_string();
                    let counts: Vec<((u32, u32), u32)> = state
                        .corpus
                        .as_ref()
                        .map(|c| {
                            athkar::ordered_items(c, a.ctx)
                                .into_iter()
                                .map(|(cat, item)| ((cat, item.id), item.count))
                                .collect()
                        })
                        .unwrap_or_default();
                    for (key, count) in counts {
                        a.done.insert(key, count);
                    }
                }
            }
            ui.set_page("athkar".into());
            apply_home(ui, state);
        }
        "city-picker" => {
            ui.set_recent_cities(recents_model(state));
            // Submit a query through the real debounce → worker → poll path
            // (same as a user typing), so results render exactly as live.
            let debug_query = std::env::var("TAWADU_DEBUG_SEARCH_QUERY").unwrap_or_default();
            ui.set_city_query(debug_query.clone().into());
            ui.set_manual_error("".into());
            if !debug_query.is_empty() {
                state.picker.borrow_mut().pending_query = Some(debug_query);
            } else if let Some(worker) = state.city_search.as_mut() {
                worker.submit(String::new());
            }
            ui.set_page("city-picker".into());
        }
        "sound" => {
            if let Ok(kind) = std::env::var("TAWADU_DEBUG_SOUND_EVENT") {
                let kind = kind.trim();
                if ["athan", "iqamah", "athkar", "chime"].contains(&kind) {
                    *state.sound_event.borrow_mut() = kind.to_string();
                }
            }
            ui.set_page("sound".into());
            apply_audio(ui, state);
            if std::env::var("TAWADU_DEBUG_SOUND_PACKS").is_ok() {
                ui.set_sound_show_packs(true);
            }
        }
        "credits" => {
            apply_credits(ui, state);
            ui.set_page("credits".into());
        }
        other => log::warn!("unknown TAWADU_DEBUG_VIEW {other:?}; leaving on home"),
    }
}

/// Timed QA knobs (`TAWADU_DEBUG_AUTOCLOSE_MS`, `…_AUTOQUIT_MS`,
/// `…_TOUCH_SETTING_MS`, `…_RAMADAN_REQUEST_MS`, `…_RAMADAN_ON_MS`,
/// `…_HOW_COMPUTED_MS`). Returns the timers so the caller keeps them alive
/// for the app lifetime (a dropped `Timer` is cancelled).
pub(crate) fn install_debug_timers(
    ui: &MainWindow,
    state: &Arc<Mutex<AppState>>,
) -> Vec<slint::Timer> {
    let mut timers = Vec::new();

    if let Some(ms) = debug_ms("TAWADU_DEBUG_AUTOCLOSE_MS") {
        let weak = ui.as_weak();
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::SingleShot,
            Duration::from_millis(ms),
            move || {
                if let Some(ui) = weak.upgrade() {
                    log::info!("debug: dispatching CloseRequested");
                    ui.window()
                        .dispatch_event(slint::platform::WindowEvent::CloseRequested);
                }
            },
        );
        timers.push(timer);
    }
    if let Some(ms) = debug_ms("TAWADU_DEBUG_AUTOQUIT_MS") {
        let timer = slint::Timer::default();
        let quit_state = Arc::clone(state);
        timer.start(
            slint::TimerMode::SingleShot,
            Duration::from_millis(ms),
            move || {
                log::info!("debug: quitting event loop");
                quit_state.lock().unwrap().flush_save();
                let _ = slint::quit_event_loop();
            },
        );
        timers.push(timer);
    }
    if let Some(ms) = debug_ms("TAWADU_DEBUG_TOUCH_SETTING_MS") {
        let timer = slint::Timer::default();
        let touch_state = Arc::clone(state);
        timer.start(
            slint::TimerMode::SingleShot,
            Duration::from_millis(ms),
            move || {
                // Mutate through the same path as a UI handler: marks the
                // debounce window, no immediate save.
                let mut state = touch_state.lock().unwrap();
                // Contract with tray_lifecycle phase 5: default + 5 (= 15).
                state.settings.pre_alert_minutes =
                    tawadu_core::settings::Settings::default().pre_alert_minutes + 5;
                state.changed();
                log::info!("debug: touched setting (debounce pending)");
            },
        );
        timers.push(timer);
    }
    if let Some(ms) = debug_ms("TAWADU_DEBUG_RAMADAN_REQUEST_MS") {
        // Simulates pressing "Turn on" on the suggest banner (request path).
        let weak = ui.as_weak();
        let modal_state = Arc::clone(state);
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::SingleShot,
            Duration::from_millis(ms),
            move || {
                if let Some(ui) = weak.upgrade() {
                    let s = modal_state.lock().unwrap();
                    *s.ramadan_confirm.borrow_mut() = 1;
                    ui.set_ramadan_confirm(1);
                    log::info!("debug: ramadan confirm modal opened");
                }
            },
        );
        timers.push(timer);
    }
    if let Some(ms) = debug_ms("TAWADU_DEBUG_RAMADAN_ON_MS") {
        // The FULL confirm path: remember theme, set Ramadan, hijri-first,
        // ramadan_mode=true, apply_theme, re-render.
        let weak = ui.as_weak();
        let ramadan_state = Arc::clone(state);
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::SingleShot,
            Duration::from_millis(ms),
            move || {
                if let Some(ui) = weak.upgrade() {
                    let mut s = ramadan_state.lock().unwrap();
                    *s.ramadan_confirm.borrow_mut() = 0;
                    ui.set_ramadan_confirm(0);
                    s.settings.pre_ramadan_theme = Some(s.settings.theme);
                    s.settings.theme = tawadu_core::settings::Theme::Ramadan;
                    s.settings.calendar_hijri_primary = true;
                    s.settings.ramadan_mode = true;
                    ui.set_ramadan_mode(true);
                    s.changed();
                    apply_theme(&ui, s.settings.theme);
                    apply_home(&ui, &s);
                    apply_settings(&ui, &s);
                    let location = s.location();
                    build_calendar(&ui, &s, &location);
                    log::info!("debug: ramadan confirm simulated");
                }
            },
        );
        timers.push(timer);
    }
    if let Some(ms) = debug_ms("TAWADU_DEBUG_OPEN_MOSQUE_EDITOR_MS") {
        // QA knob: simulates pressing "Add mosque" — opens the editor through
        // the same callback a click uses.
        let weak = ui.as_weak();
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::SingleShot,
            Duration::from_millis(ms),
            move || {
                if let Some(ui) = weak.upgrade() {
                    ui.invoke_open_mosque_editor(slint::SharedString::new());
                    log::info!("debug: mosque editor opened");
                }
            },
        );
        timers.push(timer);
    }
    if let Some(ms) = debug_ms("TAWADU_DEBUG_HOW_COMPUTED_MS") {
        // Opens the "How these times are computed" expander.
        let weak = ui.as_weak();
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::SingleShot,
            Duration::from_millis(ms),
            move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_how_computed_open(true);
                    log::info!("debug: how-computed expander opened");
                }
            },
        );
        timers.push(timer);
    }

    timers
}

fn debug_ms(var: &str) -> Option<u64> {
    std::env::var(var).ok().and_then(|v| v.parse().ok())
}
