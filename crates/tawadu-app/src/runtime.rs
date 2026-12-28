//! Process runtime: controlled clock, scheduler/notification engine, logging, fonts, single instance.

use crate::*;

/// Where "now" comes from.
///
/// `TAWADU_DEBUG_NOW` (an RFC 3339 instant) starts the clock at that moment and
/// then lets it advance in real time, so a notification can be exercised without
/// waiting for a real prayer. Unset, this is the system clock.
///
/// The rest of the app reads `now()` rather than the clock directly: a frozen
/// clock would make the scheduler wait forever for an event that is already due.
pub(crate) static DEBUG_NOW: OnceLock<Option<(DateTime<Utc>, std::time::Instant)>> =
    OnceLock::new();

/// Multiplies real elapsed time. `12` makes a 60-second wait look like twelve
/// minutes to the clock, which is how a machine that slept past an event is
/// exercised without putting the PC to sleep. Unset = 1.0.
pub(crate) static DEBUG_SCALE: OnceLock<f64> = OnceLock::new();

pub(crate) fn now() -> DateTime<Utc> {
    let started = DEBUG_NOW.get_or_init(|| {
        std::env::var("TAWADU_DEBUG_NOW")
            .ok()
            .and_then(|value| value.parse::<DateTime<Utc>>().ok())
            .map(|base| (base, std::time::Instant::now()))
    });
    match started {
        Some((base, at)) => {
            let scale = *DEBUG_SCALE.get_or_init(|| {
                std::env::var("TAWADU_DEBUG_TIME_SCALE")
                    .ok()
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or(1.0)
            });
            let elapsed = Duration::from_secs_f64(at.elapsed().as_secs_f64() * scale);
            *base + chrono::Duration::from_std(elapsed).unwrap_or_default()
        }
        None => Utc::now(),
    }
}

/// The scheduler never sleeps longer than this, so a clock change, a wake from
/// sleep or a settings edit is picked up within a minute.
pub(crate) const MAX_SLICE: Duration = Duration::from_secs(60);

/// Parse the debug slice override. Unset, invalid or zero = the production
/// 60 s — a zero slice would busy-loop the scheduler thread.
pub(crate) fn parse_slice_ms(value: Option<&str>) -> Duration {
    value
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|&ms| ms > 0)
        .map(Duration::from_millis)
        .unwrap_or(MAX_SLICE)
}

/// The scheduler's max sleep slice, read once. `TAWADU_DEBUG_MAX_SLICE_MS`
/// overrides it for the exit test: the slice is REAL time, so at debug scale
/// 12 a 60 s slice advances the debug clock 720 s — past the 120 s late
/// tolerance — and every event is silently dropped. A 5 s slice (60 debug-s)
/// keeps the scale-12 exit test runnable in ~2 minutes. Off by default.
pub(crate) fn max_slice() -> Duration {
    static SLICE: OnceLock<Duration> = OnceLock::new();
    *SLICE
        .get_or_init(|| parse_slice_ms(std::env::var("TAWADU_DEBUG_MAX_SLICE_MS").ok().as_deref()))
}
/// An event the machine slept through is still worth announcing, but only just.
pub(crate) const LATE_TOLERANCE_SECONDS: i64 = 120;
/// How long the in-app banner stays up.
pub(crate) const BANNER_MS: u64 = 8000;

/// How long the in-app banner stays up. `TAWADU_DEBUG_BANNER_MS` overrides it so a
/// screenshot can be taken without racing the auto-hide.
pub(crate) fn banner_hold() -> Duration {
    static HOLD: OnceLock<u64> = OnceLock::new();
    let ms = *HOLD.get_or_init(|| {
        std::env::var("TAWADU_DEBUG_BANNER_MS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(BANNER_MS)
    });
    Duration::from_millis(ms)
}

/// What the scheduler thread hands to the UI thread.
pub(crate) enum Notice {
    Banner { title: String, body: String },
}

pub(crate) fn event_kind(kind: EventKind) -> Option<NotificationKind> {
    match kind {
        EventKind::PreAlert => Some(NotificationKind::PreAlert),
        EventKind::Prayer => Some(NotificationKind::Athan),
        EventKind::Iqamah => Some(NotificationKind::Iqamah),
        EventKind::AthkarWindow => Some(NotificationKind::Athkar),
    }
}

/// Which voice event an announcement maps to. The pre-alert is the short
/// chime moment; the athan/iqamah/athkar events voice from their packs.
pub(crate) fn voice_event(kind: EventKind) -> &'static str {
    match kind {
        EventKind::PreAlert => routing::EVENT_CHIME,
        EventKind::Prayer => routing::EVENT_ATHAN,
        EventKind::Iqamah => routing::EVENT_IQAMAH,
        EventKind::AthkarWindow => routing::EVENT_ATHKAR,
    }
}

/// Decide whether to announce an event, and with what words. `None` means the
/// user's switches say stay quiet.
pub(crate) fn announce(
    catalog: &i18n::I18n,
    event: &scheduler::Event,
    location: &Location,
    settings: &Settings,
    now: DateTime<Utc>,
) -> Option<(String, String)> {
    let kind = event_kind(event.kind)?;
    // Quiet hours are judged at the EVENT's local time, not the fire time:
    // a late fire (sleep/wake) must not sneak a quiet-hours alert past the
    // window, nor silence an alert whose event fell outside it. The athan
    // is essential and bypasses quiet hours entirely (should_notify).
    //
    // SEMANTICS (intentional — do not "fix"): PreAlert's event.at is the
    // ALERT instant (prayer time minus pre_alert_minutes), so quiet hours
    // bind to the alert instant, not the prayer instant. A pre-alert that
    // falls inside quiet hours is suppressed even when the prayer itself
    // falls outside them; that is the user's quiet window speaking.
    let event_local = location.local(event.at);
    if !notify::should_notify(kind, &settings.notifications, event_local.time()) {
        return None;
    }
    let at = format_time(
        event_local.time(),
        settings.time_format,
        settings.language == Language::Arabic,
    );
    let prayer = match event.label {
        "Fajr" => Some(Prayer::Fajr),
        "Sunrise" => Some(Prayer::Sunrise),
        "Dhuhr" => Some(Prayer::Dhuhr),
        "Asr" => Some(Prayer::Asr),
        "Maghrib" => Some(Prayer::Maghrib),
        "Isha" => Some(Prayer::Isha),
        _ => None,
    };
    let prayer_name = match prayer {
        Some(prayer) => match catalog.locale() {
            i18n::Locale::Arabic => prayer.name_ar().to_owned(),
            i18n::Locale::English => prayer.name_en().to_owned(),
        },
        None => event.label.to_string(),
    };
    let (title, body) = match kind {
        NotificationKind::PreAlert => {
            // The alert fires pre_alert_minutes BEFORE the prayer; show the
            // prayer's own time (exact by construction: scheduler::build
            // places the alert at prayer_at - pre_alert_minutes), and floor
            // the LIVE remaining minutes so a late fire never contradicts
            // the countdown ("in 10 min" next to 00:09:50).
            let prayer_at =
                event.at + chrono::Duration::minutes(i64::from(settings.pre_alert_minutes));
            let minutes = (prayer_at - now).num_minutes().max(0);
            let mut args = fluent::FluentArgs::new();
            args.set("prayer", prayer_name.as_str());
            let mut title = if minutes == 0 {
                catalog
                    .tr("phase5-notify-pre-now", Some(&args))
                    .unwrap_or_else(|| format!("{prayer_name} now"))
            } else {
                args.set("minutes", i18n::number_value(minutes));
                catalog
                    .tr("phase5-notify-pre-in", Some(&args))
                    .unwrap_or_else(|| format!("{prayer_name} in {minutes} min"))
            };
            // Ramadan mode (Phase 5 §6.2): renamed copy ONLY — same
            // pre-alert machinery, same event kinds, no new notifications.
            if settings.ramadan_mode && prayer == Some(Prayer::Fajr) {
                let mut args = fluent::FluentArgs::new();
                args.set("title", title.as_str());
                title = catalog
                    .tr("phase5-notify-suhur", Some(&args))
                    .unwrap_or_else(|| format!("Suhur reminder · {title}"));
            } else if settings.ramadan_mode && prayer == Some(Prayer::Maghrib) {
                let mut args = fluent::FluentArgs::new();
                args.set("title", title.as_str());
                title = catalog
                    .tr("phase5-notify-iftar", Some(&args))
                    .unwrap_or_else(|| format!("Iftar reminder · {title}"));
            }
            let prayer_time = format_time(
                location.local(prayer_at).time(),
                settings.time_format,
                settings.language == Language::Arabic,
            );
            let mut args = fluent::FluentArgs::new();
            args.set("prayer", prayer_name.as_str());
            args.set("time", prayer_time.as_str());
            args.set("city", location.name.as_str());
            let body = catalog
                .tr("phase5-notify-pre-body", Some(&args))
                .unwrap_or_else(|| format!("{prayer_name} at {prayer_time} · {}", location.name));
            (title, body)
        }
        NotificationKind::Athan => {
            let mut args = fluent::FluentArgs::new();
            args.set("prayer", prayer_name.as_str());
            let title = catalog
                .tr("phase5-notify-athan-title", Some(&args))
                .unwrap_or_else(|| format!("Athan · {prayer_name}"));
            let mut args = fluent::FluentArgs::new();
            args.set("prayer", prayer_name.as_str());
            args.set("time", at.as_str());
            let body = catalog
                .tr("phase5-notify-athan-body", Some(&args))
                .unwrap_or_else(|| format!("It is time for {prayer_name} prayer · {at}"));
            (title, body)
        }
        NotificationKind::Iqamah => {
            let mut args = fluent::FluentArgs::new();
            args.set("prayer", prayer_name.as_str());
            let title = catalog
                .tr("phase5-notify-iqamah-title", Some(&args))
                .unwrap_or_else(|| format!("Iqamah · {prayer_name}"));
            let body = catalog
                .tr("phase5-notify-mosque-started", None)
                .unwrap_or_else(|| "The prayer has started at the mosque".to_string());
            (title, body)
        }
        NotificationKind::Athkar => (
            context_from_label(event.label)
                .map(|ctx| localized_context_label(catalog, ctx))
                .unwrap_or_else(|| event.label.to_string()),
            catalog
                .tr("phase5-notify-athkar-body", None)
                .unwrap_or_else(|| "Your athkar window is open".to_string()),
        ),
        NotificationKind::System => return None,
    };
    Some((title, body))
}

/// Send an OS notification. Returns `false` when the platform has no usable
/// notification service; the in-app banner then carries the message.
pub(crate) fn os_notify(title: &str, body: &str) -> bool {
    let mut notification = notify_rust::Notification::new();
    notification.appname("Tawadu").summary(title).body(body);
    // Windows: attribute the toast to our registered AUMID instead of
    // notify-rust's PowerShell default (ADR 0002 condition 3). `app_id` is a
    // Windows-only method in notify-rust 4 — it does not exist on macOS.
    #[cfg(target_os = "windows")]
    notification.app_id(tray::AUMID);
    match notification.show() {
        Ok(_) => true,
        Err(error) => {
            log::warn!("OS notification unavailable ({error}); the in-app banner carried it");
            false
        }
    }
}

/// Sleep until the next event, fire it, advance.
///
/// The loop recomputes the timeline after every slice, which is what makes a
/// clock change, a wake from sleep and a settings edit all correct without a
/// platform-specific wake-up signal.
pub(crate) fn spawn_scheduler(
    state: Arc<Mutex<AppState>>,
    wake: mpsc::Receiver<()>,
    notices: mpsc::Sender<Notice>,
) {
    std::thread::Builder::new()
        .name("tawadu-scheduler".into())
        .spawn(move || {
            // Read once: the slice is a debug-clock testing knob, not a
            // setting that changes mid-run.
            let max_slice = max_slice();
            // The instant up to which every event has been considered. It only
            // advances after a sweep, which is what stops a machine that slept past
            // several events from hiding all but the one it was waiting on.
            let mut watermark = now();
            loop {
                let (location, settings, mosques, catalog) = {
                    let guard = state_lock(&state);
                    (
                        guard.location(),
                        guard.settings.clone(),
                        guard.mosques.clone(),
                        guard.i18n.clone(),
                    )
                };
                let (_, timeline) = day(&location, &settings, &mosques);
                let next = timeline.next_after(watermark).cloned();

                let wait = next
                    .as_ref()
                    .map(|event| (event.at - watermark).to_std().unwrap_or(Duration::ZERO))
                    .unwrap_or(max_slice)
                    .min(max_slice);

                match wake.recv_timeout(wait) {
                    Ok(()) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }

                let fired_at = now();
                let due = timeline.due(
                    watermark,
                    fired_at,
                    chrono::Duration::seconds(LATE_TOLERANCE_SECONDS),
                );
                // Ledger filter: skip already-announced EXACT identities
                // (kind, prayer, scheduled instant). Read errors fail open
                // (false -> fire): a broken ledger must never silence.
                let fireable = scheduler::fireable(due, |event| {
                    let guard = state_lock(&state);
                    let fired = guard
                        .storage
                        .as_ref()
                        .and_then(|storage| {
                            storage
                                .has_fired(event.kind.key(), event.label, event.at)
                                .ok()
                        })
                        .unwrap_or(false);
                    if fired {
                        log::info!("skipping already-fired {} · {}", event.kind.key(), event.at);
                    }
                    fired
                });
                for event in fireable {
                    if let Some((title, body)) =
                        announce(&catalog, &event, &location, &settings, now())
                    {
                        // Transactional order: persist the fire BEFORE the
                        // announcement, so a crash after announcing can never
                        // re-announce on restart. Record event.at — the
                        // SCHEDULED instant, NEVER the fire wall-time: a late
                        // fire recorded as wall-time would widen the dedupe
                        // identity and suppress the true event later. Write
                        // failure is logged and fails open (alert still goes).
                        {
                            let guard = state_lock(&state);
                            if let Some(storage) = guard.storage.as_ref() {
                                if let Err(error) =
                                    storage.record_fired(event.kind.key(), event.label, event.at)
                                {
                                    log::warn!("fired-ledger write failed: {error}");
                                }
                            }
                        }
                        log::info!("firing {} · {} — {}", event.kind.key(), event.at, title);
                        let _ = notices.send(Notice::Banner {
                            title: title.clone(),
                            body: body.clone(),
                        });
                        // Audio rides the SAME should_notify gate as the
                        // banner: announce() already judged quiet hours at
                        // the EVENT's local time and applied the
                        // athan-essential exemption. There is no separate
                        // audio gate to drift out of sync.
                        {
                            let guard = state_lock(&state);
                            if let (Some(engine), Some(library)) = (&guard.engine, &guard.library) {
                                let lib = library.lock().unwrap();
                                if let Some(plan) = engine::plan_for_event(
                                    voice_event(event.kind),
                                    &settings.audio,
                                    lib.packs(),
                                ) {
                                    let (label, label_ar) = playback_label(&catalog, event.kind);
                                    begin_playback(
                                        &guard.playback,
                                        &guard.playback_id,
                                        (label, label_ar),
                                        &plan,
                                        lib.packs(),
                                    );
                                    engine.play(PlayRequest {
                                        plan,
                                        volume: settings.athan_volume,
                                        library_dir: lib.dir().to_path_buf(),
                                        cache_dir: lib.cache_root().to_path_buf(),
                                    });
                                }
                            }
                        }
                        // OS delivery must NEVER block the scheduler:
                        // notify-rust's macOS backend waits for a click by
                        // default (nsusernotifications.rs wait_for_click),
                        // which froze the loop after the first alert on CI.
                        // Toasts are secondary — the banner above is the
                        // correctness floor. Events are rare; a thread per
                        // toast costs nothing.
                        std::thread::spawn(move || {
                            os_notify(&title, &body);
                        });
                    }
                }
                watermark = fired_at;
            }
        })
        .expect("spawn the scheduler thread");
}

/// A second instance would run a second scheduler and notify twice, so only the
/// GUI claims the name; the CLI stays free to run alongside it.
///
/// The handle is deliberately leaked: dropping it releases the lock, and a
/// dropped lock is exactly the bug this is here to prevent.
pub(crate) fn claim_single_instance() -> bool {
    match single_instance::SingleInstance::new("tawadu-app") {
        Ok(instance) => {
            let single = instance.is_single();
            Box::leak(Box::new(instance));
            single
        }
        Err(error) => {
            log::warn!("could not check for another instance ({error}); continuing");
            true
        }
    }
}

/// Registers the bundled OFL fonts (assets/fonts/) into Slint's shared
/// fontique collection: IBM Plex Sans (Latin UI), IBM Plex Sans Arabic
/// (UI Arabic), Amiri (scripture/athar display). Call before the first
/// Slint component is created.
///
/// The generic sans-serif chain is [Plex Sans, Plex Sans Arabic, Amiri]:
/// fontique walks the family list in order per script run, so Latin runs
/// land on Plex Sans and Arabic runs fall through to Plex Sans Arabic
/// (Plex Sans has no Arabic glyphs). The explicit per-script fallback
/// additionally guarantees Plex Sans Arabic for any element that names a
/// different family.
pub(crate) fn register_bundled_fonts() {
    use slint::fontique_012::fontique;

    const PLEX_SANS: [&[u8]; 5] = [
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans/IBMPlexSans-Light.ttf"),
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans/IBMPlexSans-Regular.ttf"),
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans/IBMPlexSans-Medium.ttf"),
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans/IBMPlexSans-SemiBold.ttf"),
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans/IBMPlexSans-Bold.ttf"),
    ];
    const PLEX_SANS_ARABIC: [&[u8]; 5] = [
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans-Arabic/IBMPlexSansArabic-Light.ttf"),
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans-Arabic/IBMPlexSansArabic-Regular.ttf"),
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans-Arabic/IBMPlexSansArabic-Medium.ttf"),
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans-Arabic/IBMPlexSansArabic-SemiBold.ttf"),
        include_bytes!("../../../assets/fonts/IBM-Plex-Sans-Arabic/IBMPlexSansArabic-Bold.ttf"),
    ];
    const AMIRI: [&[u8]; 2] = [
        include_bytes!("../../../assets/fonts/Amiri/Amiri-Regular.ttf"),
        include_bytes!("../../../assets/fonts/Amiri/Amiri-Bold.ttf"),
    ];

    let mut collection = slint::fontique_012::shared_collection();
    let mut family_ids = |bytes: &'static [u8]| {
        let fonts = collection.register_fonts(
            fontique::Blob::new(std::sync::Arc::new(bytes.to_vec())),
            None,
        );
        fonts.iter().map(|(id, _)| *id).collect::<Vec<_>>()
    };
    let sans = PLEX_SANS
        .iter()
        .flat_map(|b| family_ids(b))
        .collect::<Vec<_>>();
    let arabic = PLEX_SANS_ARABIC
        .iter()
        .flat_map(|b| family_ids(b))
        .collect::<Vec<_>>();
    let amiri = AMIRI.iter().flat_map(|b| family_ids(b)).collect::<Vec<_>>();
    // A zero here means one of the bundled TTFs failed to parse and the
    // app would silently render with system fonts — fail loudly in logs.
    log::info!(
        "bundled fonts registered: plex-sans={} plex-sans-arabic={} amiri={}",
        sans.len(),
        arabic.len(),
        amiri.len()
    );

    let mut chain = sans;
    chain.extend(arabic.iter().copied());
    chain.extend(amiri.iter().copied());
    collection.set_generic_families(fontique::GenericFamily::SansSerif, chain.into_iter());
    collection.append_fallbacks(
        fontique::FallbackKey::new(fontique::Script::from_bytes(*b"Arab"), None),
        arabic.into_iter(),
    );
}

/// Initialize logging for the GUI path. On Windows the GUI-subsystem exe has
/// no console, so the primary log goes to a file (`<data dir>/tawadu.log`);
/// stderr is also written best-effort (for a launched-from-CMD terminal and
/// the lifecycle test's piped markers) with errors ignored, so a
/// console-less launch can never panic on an unattached stderr. Other
/// platforms keep the usual stderr logger (they run from a terminal).
#[cfg(windows)]
pub(crate) fn init_logging() {
    let dir = Storage::default_data_dir().unwrap_or_else(std::env::temp_dir);
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("tawadu.log");
    // Roll over an oversized log so it can't grow without bound.
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 5 * 1024 * 1024 {
            let _ = std::fs::remove_file(&path);
        }
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .ok();
    let has_file = file.is_some();
    // Default to `info` when RUST_LOG is unset: env_logger's own default is
    // `error`, which left tawadu.log empty on a healthy run. The file is rolled
    // over at 5 MB above, so startup lines cannot grow it without bound.
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .target(env_logger::Target::Pipe(Box::new(Fanout::new(file))))
        .init();
    if has_file {
        log::info!("logging to {}", path.display());
    } else {
        log::warn!("could not open {} for logging; stderr only", path.display());
    }
}

/// Fan-out writer: the log file (when available) and best-effort stderr.
/// Stderr errors are ignored — a console-less launch has an invalid stderr
/// handle and writing to it must not panic — and the writer never returns
/// `Err`, so the logger can't propagate a write failure.
/// Windows-only: the other platforms use the plain stderr logger.
#[cfg(windows)]
pub(crate) struct Fanout {
    file: Option<std::io::LineWriter<std::fs::File>>,
}

#[cfg(windows)]
impl Fanout {
    fn new(file: Option<std::fs::File>) -> Self {
        Self {
            file: file.map(std::io::LineWriter::new),
        }
    }
}

#[cfg(windows)]
impl std::io::Write for Fanout {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Some(ref mut file) = self.file {
            let _ = file.write(buf);
            let _ = file.flush();
        }
        let _ = std::io::stderr().write_all(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        if let Some(ref mut file) = self.file {
            let _ = file.flush();
        }
        Ok(())
    }
}

#[cfg(not(windows))]
pub(crate) fn init_logging() {
    // Same default as the Windows file logger, so the two platforms agree on
    // what a default run logs.
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
}
