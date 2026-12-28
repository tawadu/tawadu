//! Tawadu desktop shell — Slint UI, tray, notifications and scheduler wiring.
//!
//! With a subcommand (`tawadu times …`) it runs headless and exits; with none it
//! opens the window.
//!
//! Rust owns all state. The interface reports edits back through callbacks and
//! nothing in `.slint` persists anything by itself.

// GUI-subsystem exe: no console window on launch (double-click, installer
// finish-run, or autostart). The headless CLI still prints to its terminal.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod autostart;
mod cli;
mod gps;
mod i18n;
mod restore;
mod tray;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use slint::{ModelRc, SharedString, Timer, TimerMode, VecModel};
use tawadu_core::athkar::{self, Context, ContextTimes, Corpus};
use tawadu_core::cities::{CityDb, CityHit};
use tawadu_core::hijri::{from_gregorian, HijriDate, TABLE_FIRST_YEAR, TABLE_LAST_YEAR};
use tawadu_core::locations::{find_city, Location, CITIES};
use tawadu_core::locations::{push_recent, timezone_list, validate_coordinates};
use tawadu_core::mosques::effective_iqamah;
use tawadu_core::notify::{self, NotificationKind};
use tawadu_core::prayer::{
    self, HighLatitudeRule, Madhab, Method, Prayer, PrayerTimes, Rounding, TimeSource,
};
use tawadu_core::scheduler::{self, EventKind, Timeline};
use tawadu_core::settings::{
    AudioSettings, EventVoice, Language, PlaybackMode, Settings, Theme, TimeFormat,
};
use tawadu_core::storage::{LoadOutcome, Storage};
use tawadu_core::time::{format_time, parse_time};

use tawadu_audio::edit::playable_ms;
use tawadu_audio::engine::{self, AudioEngine, PlayRequest, PlaybackPlan};
use tawadu_audio::library::PackLibrary;
use tawadu_audio::routing::{self, InstalledPack, ResolvedVoice};

slint::include_modules!();

mod athkar_ui;
mod calendar_ui;
mod callbacks;
mod debug_hooks;
mod home;
mod i18n_apply;
mod mosque;
mod picker;
mod playback;
mod runtime;
mod settings_ui;
mod state;
#[cfg(test)]
mod tests;
mod theme;
mod util;

use crate::athkar_ui::*;
use crate::calendar_ui::*;
use crate::home::*;
use crate::i18n_apply::*;
use crate::mosque::*;
use crate::picker::*;
use crate::playback::*;
use crate::runtime::*;
use crate::settings_ui::*;
use crate::state::*;
use crate::theme::*;
use crate::util::*;

/// The named methods offered in the interface. `Method::Custom` needs angle
/// inputs, so it arrives with the manual-angle field later.
const METHODS: [(&str, &str, &str); 12] = [
    (
        "muslim_world_league",
        "Muslim World League",
        "رابطة العالم الإسلامي",
    ),
    ("egyptian", "Egyptian", "الهيئة المصرية العامة للمساحة"),
    ("karachi", "Karachi", "جامعة كراتشي"),
    ("umm_al_qura", "Umm al-Qura", "أم القرى"),
    ("dubai", "Dubai", "دبي"),
    ("moonsighting_committee", "Moonsighting", "لجنة رؤية الهلال"),
    ("north_america", "ISNA", "أمريكا الشمالية"),
    ("kuwait", "Kuwait", "الكويت"),
    ("qatar", "Qatar", "قطر"),
    ("singapore", "Singapore", "سنغافورة"),
    ("tehran", "Tehran", "طهران"),
    ("turkey", "Turkey", "تركيا"),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = <cli::Cli as clap::Parser>::parse();

    if cli.command.is_some() {
        if let Err(message) = cli::run(&cli) {
            eprintln!("tawadu: {message}");
            std::process::exit(2);
        }
        return Ok(());
    }

    init_logging();

    if !claim_single_instance() {
        // ADR 0002 condition 5: restore the existing (possibly hidden) window.
        if restore::signal_existing() {
            log::info!("Tawadu is already running — restoring its window.");
        } else {
            log::info!("Tawadu is already running.");
        }
        return Ok(());
    }

    // Bundled fonts must reach Slint's font collection before the first
    // component is created; the AUMID step below already touches desktop
    // state, so register here at the earliest safe point.
    register_bundled_fonts();
    // Before any toast: attribute notifications to Tawadu, not PowerShell.
    tray::register_aumid();
    log::info!("Tawadu starting (core v{})", tawadu_core::VERSION);

    // Open the database explicitly instead of `Storage::open_default()`: that
    // helper maps ANY error to None, which would silently turn a refused
    // newer-schema database into factory-default Riyadh settings with no
    // warning (the exact failure storage's own contract forbids).
    let warning_i18n = i18n::I18n::load_or_empty();
    let mut warning: Option<String> = None;
    let storage = match Storage::default_db_path() {
        None => None,
        Some(path) => match Storage::open(&path) {
            Ok(store) => Some(store),
            Err(error) => {
                log::error!("could not open the database at {}: {error}", path.display());
                let message = error.to_string();
                let mut args = fluent::FluentArgs::new();
                args.set("message", message.as_str());
                warning = Some(
                    warning_i18n
                        .tr("phase5-settings-warn-failed", Some(&args))
                        .unwrap_or_else(|| {
                            format!("Could not open your saved data ({error}). Using defaults.")
                        }),
                );
                None
            }
        },
    };
    let mut settings = Settings::default();
    if let Some(store) = storage.as_ref() {
        match store.load_settings() {
            LoadOutcome::Fresh => {}
            LoadOutcome::Loaded(loaded) => settings = loaded,
            // Never silent: a corrupt blob or a failed read falls back to
            // defaults, but the user is told, because defaults are Riyadh and
            // the app will otherwise announce the wrong times with confidence.
            LoadOutcome::Corrupt(raw) => {
                log::error!("settings blob unreadable, using defaults: {raw}");
                warning = Some(
                    warning_i18n
                        .tr("phase5-settings-warn-corrupt", None)
                        .unwrap_or_else(|| "Your saved settings could not be read — using defaults. Press Save to reset.".to_string()),
                );
            }
            LoadOutcome::Failed(message) => {
                log::error!("could not read settings: {message}");
                let mut args = fluent::FluentArgs::new();
                args.set("message", message.as_str());
                warning = Some(
                    warning_i18n
                        .tr("phase5-settings-warn-failed", Some(&args))
                        .unwrap_or_else(|| format!("Could not read your saved settings ({message}). Using defaults — press Save to retry.")),
                );
            }
        }
    }

    // ---- audio: library + engine ----
    // The device opens on the audio thread (fail-soft when absent); the
    // bundled floor materializes on a background thread because first-run
    // duration probing must never block the UI. Lock order everywhere:
    // AppState mutex, THEN library mutex.
    let (library, engine) = match Storage::default_data_dir() {
        Some(dir) => {
            let library = Arc::new(Mutex::new(PackLibrary::open(
                dir.join("voices"),
                dir.join("audio-cache"),
            )));
            (Some(library), Some(AudioEngine::spawn()))
        }
        None => {
            log::warn!("no data directory available; audio disabled");
            (None, None)
        }
    };

    // F4 delta (Sentinel): legacy builds persisted unnamed drafts — prune
    // them from memory AND storage at load, disarming a stale active
    // pointer at a dropped row.
    let (initial_mosques, active_mosque) = prune_unnamed_mosques(
        storage.as_ref(),
        storage
            .as_ref()
            .and_then(|s| s.load_mosques().ok())
            .unwrap_or_default(),
        settings.active_mosque.clone(),
    );
    settings.active_mosque = active_mosque;
    let state = Arc::new(Mutex::new(AppState {
        settings,
        storage,
        status: String::new(),
        wake: None,
        debounce: std::cell::RefCell::new(SaveDebounce::new(Duration::from_millis(800))),
        library,
        engine,
        playback: Arc::new(Mutex::new(None)),
        playback_id: Arc::new(AtomicU64::new(0)),
        corpus: match Corpus::bundled() {
            Ok(corpus) => Some(corpus),
            Err(e) => {
                log::error!("athkar corpus unavailable: {e}");
                None
            }
        },
        athkar: std::cell::RefCell::new(AthkarUi {
            ctx: Context::Morning,
            loaded_ctx: None,
            manual: false,
            day: String::new(),
            done: std::collections::HashMap::new(),
            dirty: true,
            screen: AthkarScreen::Start,
            just_completed: None,
            advance_at: None,
            reset_confirm: false,
        }),
        city_db: match city_db_path().and_then(|p| CityDb::open(&p).ok()) {
            Some(db) => Some(db),
            None => {
                log::warn!("city database unavailable; picker falls back to manual coordinates");
                None
            }
        },
        city_search: CitySearchWorker::spawn(),
        picker: std::cell::RefCell::new(PickerUi {
            pending_query: None,
            results: Vec::new(),
            highlight: -1,
            applied_seq: 0,
        }),
        mosques: initial_mosques,
        mosque_confirm: std::cell::RefCell::new(String::new()),
        preview: std::cell::RefCell::new(None),
        ramadan_confirm: std::cell::RefCell::new(0),
        calendar: std::cell::RefCell::new(CalendarUi {
            anchor: Utc::now().date_naive(),
            selected: None,
        }),
        sound_event: std::cell::RefCell::new("athan".to_string()),
        i18n: i18n::I18n::load_or_empty(),
        tray_refresh: Arc::new(AtomicBool::new(false)),
    }));

    let (wake_tx, wake_rx) = mpsc::channel::<()>();
    state_lock(&state).wake = Some(Arc::new(wake_tx));

    // Phase 6A: the i18n service answers from the persisted language; a
    // smoke translation proves the catalogs loaded (UI binding is 6B).
    {
        let mut state = state_lock(&state);
        let locale = i18n::Locale::from(state.settings.language);
        // TAWADU_DEBUG_LANG overrides the locale for headless screenshots —
        // a dev knob, mirroring TAWADU_DEBUG_NOW/SCALE.
        let debug_locale = std::env::var("TAWADU_DEBUG_LANG")
            .ok()
            .and_then(|v| match v.as_str() {
                "en" => Some(i18n::Locale::English),
                "ar" => Some(i18n::Locale::Arabic),
                _ => None,
            });
        state.i18n.set_locale(debug_locale.unwrap_or(locale));
        log::info!(
            "i18n ready: {locale:?}, audio-title = {:?}",
            state.i18n.tr("audio-title", None)
        );
    }

    // Opt-in autostart: reconcile the registration against the setting on
    // every launch (on-but-missing → register; off-but-stale → unregister).
    autostart::reconcile_at_startup(state_lock(&state).settings.start_at_login);

    let ui = MainWindow::new()?;
    // ADR 0002: hide() drops the window's keepalive; without this held
    // KeepAlive the event loop would quit on the first close-to-tray. The
    // type is not nameable from the facade — a main() local for the app
    // lifetime, dropped only when main returns after Quit.
    let _keepalive = tray::hold_event_loop()?;
    // TAWADU_DEBUG_THEME overrides the persisted theme for headless
    // screenshots — a dev knob, mirroring TAWADU_DEBUG_LANG.
    let startup_theme = effective_theme(&state_lock(&state).settings);
    apply_theme(&ui, startup_theme);
    if debug_theme_override().is_some() {
        log::warn!("TAWADU_DEBUG_THEME override: {startup_theme:?}");
    }
    ui.set_gps_available(cfg!(target_os = "windows"));
    apply_home(&ui, &state_lock(&state));
    apply_settings(&ui, &state_lock(&state));
    apply_i18n(&ui, &state_lock(&state));

    {
        let mut guard = state_lock(&state);
        debug_hooks::debug_view_override(&ui, &mut guard);
    }

    if let Some(message) = &warning {
        ui.set_status_message(message.clone().into());
    }

    // Materialize the bundled floor in the background, then refresh the
    // band when it lands: first-run duration probing never blocks the UI,
    // and the packs appear as soon as they are really installed.
    {
        let library = state_lock(&state).library.clone();
        if let Some(library) = library {
            let weak = ui.as_weak();
            let refresh_state = Arc::clone(&state);
            if let Err(error) = std::thread::Builder::new()
                .name("tawadu-audio-floor".into())
                .spawn(move || {
                    library.lock().unwrap().install_bundled();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = weak.upgrade() {
                            let state = state_lock(&refresh_state);
                            apply_audio(&ui, &state);
                        }
                    });
                })
            {
                log::warn!("could not spawn bundled-pack materialization: {error}");
            }
        }
    }

    // ---- tray (ADR 0002) ----
    let hidden = Arc::new(AtomicBool::new(false));
    let initial_target = {
        let guard = state_lock(&state);
        let location = guard.location();
        let (times, _) = day(&location, &guard.settings, &guard.mosques);
        next_prayer(&times, &location, &guard.settings)
    };
    let initial_tooltip = match initial_target {
        Some((prayer, at)) => {
            let guard = state_lock(&state);
            let location = guard.location();
            // Fully localised: prayer name in the active script AND the
            // language's time format — never "Next: Fajr · ٤:٤٩ م".
            tray::next_tooltip(
                &guard.i18n,
                prayer,
                &hhmm(
                    &location,
                    at,
                    guard.settings.time_format,
                    guard.settings.language == Language::Arabic,
                ),
            )
        }
        None => tray::idle_tooltip(&state_lock(&state).i18n),
    };
    let initial_labels = tray::labels(&state_lock(&state).i18n);
    let mut tray = match tray::build_tray(&initial_tooltip, &initial_labels) {
        Ok(tray) => Some(tray),
        Err(error) => {
            log::warn!("tray unavailable ({error}); closing will keep the window shown");
            None
        }
    };
    let tray_ok = tray.is_some();
    {
        let hidden = Arc::clone(&hidden);
        let flush_state = Arc::clone(&state);
        ui.window().on_close_requested(move || {
            if tray_ok {
                // Flush the trailing debounced write before hiding: the
                // process may stay hidden for days, or be killed outright.
                state_lock(&flush_state).flush_save();
                hidden.store(true, Ordering::SeqCst);
                log::info!("hidden to tray");
            }
            tray::close_response(tray_ok)
        });
    }
    let show_window = {
        let weak = ui.as_weak();
        let hidden = Arc::clone(&hidden);
        move || {
            if let Some(ui) = weak.upgrade() {
                if let Err(error) = ui.window().show() {
                    log::warn!("could not show window ({error})");
                }
                hidden.store(false, Ordering::SeqCst);
            }
        }
    };
    {
        let show_window = show_window.clone();
        restore::listen(move || {
            let show_window = show_window.clone();
            let _ = slint::invoke_from_event_loop(move || {
                show_window();
                log::info!("restored window (second launch)");
            });
        });
    }
    // Tray/menu events: muda delivers them on a global channel; poll it on
    // the UI thread (the winit backend's own muda feature stays dormant).
    let menu_timer = Timer::default();
    {
        let show_window = show_window.clone();
        let quit_state = Arc::clone(&state);
        let stop_ui = ui.as_weak();
        menu_timer.start(TimerMode::Repeated, Duration::from_millis(250), move || {
            while let Ok(event) = muda::MenuEvent::receiver().try_recv() {
                match event.id().0.as_str() {
                    "show" => show_window(),
                    "stop" => {
                        if let Some(ui) = stop_ui.upgrade() {
                            stop_playback(&ui, &quit_state);
                        }
                    }
                    "quit" => {
                        log::info!("quitting (tray menu)");
                        state_lock(&quit_state).flush_save();
                        let _ = slint::quit_event_loop();
                    }
                    _ => {}
                }
            }
        });
    }

    callbacks::wire(&ui, &state);

    let save_timer = Timer::default();
    let save_state = Arc::clone(&state);
    let save_handle = ui.as_weak();
    save_timer.start(TimerMode::Repeated, Duration::from_millis(200), move || {
        let Some(ui) = save_handle.upgrade() else {
            return;
        };
        let mut state = state_lock(&save_state);
        let due = state.debounce.borrow_mut().take_if_due(Instant::now());
        if due {
            state.save();
            // Status feedback ONLY: a full apply_settings here could clobber
            // a location_query typed during the debounce window (Sentinel).
            ui.set_status_message(state.status.clone().into());
        } else if state.debounce.borrow().is_pending() {
            let saving = state
                .i18n
                .tr("phase5-settings-saving", None)
                .unwrap_or_else(|| "Saving…".to_string());
            if ui.get_status_message().as_str() != saving {
                ui.set_status_message(saving.into());
            }
        }
    });

    // Once a second: the countdown text AND the athkar card/view refresh
    // (Sentinel F1). Auto must re-follow window boundaries while idle — the
    // Dhuhr Morning→AfterPrayer boundary has no scheduler event at all — and
    // the day rollover must reload honest counts without user interaction.
    // The tick runs while the window is hidden to tray, so a restored window
    // shows the real current context, never a stale one. The athkar refresh
    // is pure + cheap (one day's prayer compute + a card scan; ROADMAP debt
    // #7 measures the full home rebuild at ~165 µs). The tray lives in this
    // closure so its tooltip rides the same tick — recomputed once per prayer
    // change, never per tick. TrayIcon is !Send (Rc<RefCell> inside), so it
    // must stay on the UI thread.
    let handle = ui.as_weak();
    let timer = Timer::default();
    let timer_state = Arc::clone(&state);
    let tray_refresh = Arc::clone(&state_lock(&state).tray_refresh);
    let mut target = initial_target.map(|(_, at)| at);
    timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
        let Some(ui) = handle.upgrade() else {
            return;
        };
        let guard = state_lock(&timer_state);
        // A language switch flags the tray (on_set_language): repaint the
        // menu labels in place and force the tooltip to recompute below —
        // both the prayer name and the time format are language-dependent.
        if tray_refresh.swap(false, Ordering::SeqCst) {
            if let Some(tray) = &mut tray {
                tray.set_labels(&tray::labels(&guard.i18n));
            }
            target = None;
        }
        // The playback bar and the tray Stop item mirror the shared session;
        // the tick also clears the bar when the plan's probed length ends.
        let playback = guard.playback.lock().unwrap().clone();
        // A preview's Stop state lives exactly as long as the playback
        // generation that started it: clear it once that session ended or a
        // newer playback (scheduler or another preview) took over. No preview
        // thread races the flag any more.
        let active_playback_id = playback.as_ref().map(|session| session.id);
        let stale_preview = stale_preview_flag(guard.preview.borrow().as_ref(), active_playback_id);
        if let Some(flag) = stale_preview {
            *guard.preview.borrow_mut() = None;
            match flag {
                PreviewFlag::Pack(_) => ui.set_previewing_pack_id(SharedString::new()),
                PreviewFlag::Sound => ui.set_sound_previewing(false),
            }
        }
        let playing = playback.is_some();
        if ui.get_playback_visible() != playing {
            ui.set_playback_visible(playing);
        }
        if let Some(session) = &playback {
            ui.set_playback_label(session.label.clone().into());
            ui.set_playback_label_ar(session.label_ar.clone().into());
        }
        if let Some(tray) = &mut tray {
            tray.set_playing(playing);
        }
        let location = guard.location();
        let times = prayer::compute_local(
            location.local(now()).date_naive(),
            &location,
            &guard.settings.config,
        );
        // Athkar rides the same idle tick: Auto re-follows window boundaries
        // and the day rollover reloads progress without any interaction.
        apply_athkar(&ui, &guard, &location, &times);
        let stale = match target {
            Some(at) => at <= now(),
            None => true,
        };
        if stale {
            match next_prayer(&times, &location, &guard.settings) {
                Some((prayer, at)) => {
                    ui.set_next_name(prayer.name_en().to_owned().into());
                    ui.set_next_name_ar(prayer.name_ar().to_owned().into());
                    if let Some(tray) = &mut tray {
                        tray.set_tooltip(Some(tray::next_tooltip(
                            &guard.i18n,
                            prayer,
                            &hhmm(
                                &location,
                                at,
                                guard.settings.time_format,
                                guard.settings.language == Language::Arabic,
                            ),
                        )));
                    }
                    target = Some(at);
                }
                None => {
                    target = None;
                    if let Some(tray) = &mut tray {
                        tray.set_tooltip(Some(tray::idle_tooltip(&guard.i18n)));
                    }
                }
            }
        }
        if let Some(at) = target {
            ui.set_countdown(countdown(at).into());
        }
    });

    // City-picker search debounce (~150 ms, Prism §3): the scan runs once
    // per pause, never per keystroke — and since N10 it runs on the worker
    // thread. This tick only submits the pending query and renders whatever
    // result is newest.
    let picker_timer = Timer::default();
    {
        let handle = ui.as_weak();
        let picker_state = Arc::clone(&state);
        picker_timer.start(TimerMode::Repeated, Duration::from_millis(150), move || {
            let Some(ui) = handle.upgrade() else {
                return;
            };
            let mut s = state_lock(&picker_state);
            let pending = s.picker.borrow_mut().pending_query.take();
            if let Some(q) = pending {
                if let Some(worker) = s.city_search.as_mut() {
                    worker.submit(q);
                }
            }
            // The worker borrow has ended; re-borrow immutably to poll.
            let newest = s.city_search.as_ref().and_then(|w| w.poll());
            drop(s);
            let Some((seq, q, outcome)) = newest else {
                return;
            };
            let s = state_lock(&picker_state);
            if seq < s.picker.borrow().applied_seq {
                return;
            }
            s.picker.borrow_mut().applied_seq = seq;
            apply_picker_results(&ui, &s, &q, outcome);
        });
    }
    callbacks::wire_audio(&ui, &state);

    // ---- notification engine ----
    let (notice_tx, notice_rx) = mpsc::channel::<Notice>();
    spawn_scheduler(Arc::clone(&state), wake_rx, notice_tx);

    let banner_handle = ui.as_weak();
    let banner_hidden = Arc::clone(&hidden);
    let mut shown_at: Option<std::time::Instant> = None;
    let banner_timer = Timer::default();
    banner_timer.start(TimerMode::Repeated, Duration::from_millis(500), move || {
        let Some(ui) = banner_handle.upgrade() else {
            return;
        };
        while let Ok(notice) = notice_rx.try_recv() {
            match notice {
                Notice::Banner { title, body } => {
                    // ADR 0002 condition 2: the banner is the correctness
                    // floor — while hidden, restore + show the window first
                    // so the alert is never invisible.
                    if banner_hidden.swap(false, Ordering::SeqCst) {
                        if let Err(error) = ui.window().show() {
                            log::warn!("could not restore window for banner ({error})");
                        }
                        log::info!("restored window for alert banner");
                    }
                    ui.set_banner_title(title.into());
                    ui.set_banner_body(body.into());
                    ui.set_banner_visible(true);
                    shown_at = Some(std::time::Instant::now());
                }
            }
        }
        if let Some(at) = shown_at {
            if at.elapsed() >= banner_hold() {
                ui.set_banner_visible(false);
                shown_at = None;
            }
        }
    });

    // macOS: Slint's winit backend creates no default app menu, so Cmd+Q is
    // inert without one. The muda app menu's Quit item shares the tray menu's
    // "quit" id, so the same poll handles both.
    #[cfg(target_os = "macos")]
    let _app_menu = tray::macos_app_menu(&tray::labels(&state_lock(&state).i18n));

    let _debug_timers = debug_hooks::install_debug_timers(&ui, &state);

    // Sentinel hardening: a platform event-loop failure must be visible at
    // app level, not just propagate as main's Err.
    if let Err(error) = ui.run() {
        log::error!("event loop failed: {error}");
        state_lock(&state).flush_save();
        return Err(error.into());
    }
    // Catch-all exit flush (macOS Cmd+Q and any other loop exit): the
    // trailing debounced write must survive an abrupt exit mid-debounce.
    state_lock(&state).flush_save();
    if let Some(engine) = &state_lock(&state).engine {
        engine.shutdown();
    }
    Ok(())
}
