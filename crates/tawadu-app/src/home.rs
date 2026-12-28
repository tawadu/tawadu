//! Home surface: next prayer/iqamah, reminder preview, mosque summary helpers.

use crate::*;

pub(crate) fn hhmm(
    location: &Location,
    instant: DateTime<Utc>,
    format: TimeFormat,
    ar: bool,
) -> String {
    format_time(location.local(instant).time(), format, ar)
}

pub(crate) fn countdown(to: chrono::DateTime<Utc>) -> String {
    let remaining = to.signed_duration_since(now());
    let total = remaining.num_seconds().max(0);
    format!(
        "{:02}:{:02}:{:02}",
        total / 3600,
        (total % 3600) / 60,
        total % 60
    )
}

/// Compute today's times plus the day's timeline for a location and settings.
///
/// Yesterday's events are merged in because a late Isha iqamah, or the sleep
/// athkar window at Isha+30, can fall after local midnight — and today's timeline
/// does not contain them. That only happens at high latitude, which is exactly
/// where the app promises not to invent or drop a time.
pub(crate) fn day(
    location: &Location,
    settings: &Settings,
    mosques: &[tawadu_core::mosques::MosqueProfile],
) -> (PrayerTimes, Timeline) {
    let date = location.local(now()).date_naive();
    // Phase 5: the ACTIVE mosque profile binds the scheduler offsets using
    // the app's single location; no active profile -> legacy settings.iqamah
    // (effective_iqamah never silently reassigns — core-tested).
    let iqamah = effective_iqamah(settings, mosques);

    let times = prayer::compute_local(date, location, &settings.config);
    let mut events = scheduler::build(times.clone(), &iqamah, settings.pre_alert_minutes).events;

    let yesterday = date - chrono::Duration::days(1);
    let ytimes = prayer::compute_local(yesterday, location, &settings.config);
    events.extend(scheduler::build(ytimes, &iqamah, settings.pre_alert_minutes).events);

    events.sort_by(|a, b| {
        a.at.cmp(&b.at)
            .then_with(|| a.kind.priority().cmp(&b.kind.priority()))
    });

    (times.clone(), Timeline { times, events })
}

/// First future iqamah on a computed day, formatted for the home card.
pub(crate) fn next_iqamah_text_for(
    location: &Location,
    settings: &Settings,
    mosques: &[tawadu_core::mosques::MosqueProfile],
    now: DateTime<Utc>,
    i18n: &i18n::I18n,
    times: &PrayerTimes,
) -> Option<String> {
    let iqamah = effective_iqamah(settings, mosques);
    let events = scheduler::build(times.clone(), &iqamah, settings.pre_alert_minutes).events;
    events
        .iter()
        .find(|event| event.kind == EventKind::Iqamah && event.at > now)
        .map(|event| {
            format!(
                "{} · {}",
                prayer_name_for_label(i18n, event.label),
                hhmm(
                    location,
                    event.at,
                    settings.time_format,
                    settings.language == Language::Arabic
                )
            )
        })
}

/// The next future iqamah, rolling to tomorrow when today has none left.
/// The home card must answer even when the next prayer is tomorrow's Fajr.
pub(crate) fn next_iqamah_text(
    location: &Location,
    settings: &Settings,
    mosques: &[tawadu_core::mosques::MosqueProfile],
    now: DateTime<Utc>,
    i18n: &i18n::I18n,
    today: &PrayerTimes,
) -> Option<String> {
    next_iqamah_text_for(location, settings, mosques, now, i18n, today).or_else(|| {
        let tomorrow = location.local(now).date_naive() + chrono::Duration::days(1);
        let times = prayer::compute_local(tomorrow, location, &settings.config);
        next_iqamah_text_for(location, settings, mosques, now, i18n, &times)
    })
}

/// One prayer's row in the reminders preview: the adhan anchor plus the
/// pre-adhan and iqamah events that belong to it.
#[derive(Default)]
pub(crate) struct ReminderRow {
    adhan: Option<DateTime<Utc>>,
    pre_alert: Option<DateTime<Utc>>,
    iqamah: Option<DateTime<Utc>>,
}

/// Compact, derived next-reminders preview. Reuses the same `scheduler::build`
/// timeline the notification scheduler uses, filtered by the current channel
/// toggles, so the preview cannot drift from what actually fires.
pub(crate) fn reminder_preview(
    location: &Location,
    settings: &Settings,
    mosques: &[tawadu_core::mosques::MosqueProfile],
    now: DateTime<Utc>,
    i18n: &i18n::I18n,
) -> String {
    let iqamah = effective_iqamah(settings, mosques);
    let show_iqamah = settings.notifications.iqamah && iqamah.has_any();
    let show_pre = settings.notifications.pre_alert && settings.pre_alert_minutes > 0;
    if !show_iqamah && !show_pre {
        return String::new();
    }

    let athan_label = i18n
        .tr("phase5-settings-athan", None)
        .unwrap_or_else(|| "Athan".to_string());
    let pre_label = i18n
        .tr("phase5-settings-pre-alert-minutes", None)
        .unwrap_or_else(|| "Before adhan".to_string());
    let iq_label = i18n
        .tr("audio-event-iqamah", None)
        .unwrap_or_else(|| "Iqamah".to_string());
    let ar = settings.language == Language::Arabic;
    let today = location.local(now).date_naive();

    let mut rows: Vec<(NaiveDate, &'static str, ReminderRow)> = Vec::new();
    for offset in 0..=1 {
        let date = today + chrono::Duration::days(offset);
        let times = prayer::compute_local(date, location, &settings.config);
        let timeline = scheduler::build(times, &iqamah, settings.pre_alert_minutes);
        for event in timeline.events {
            if event.at <= now {
                continue;
            }
            let key = (location.local(event.at).date_naive(), event.label);
            if let Some((_, _, row)) = rows.iter_mut().find(|(d, l, _)| *d == key.0 && *l == key.1)
            {
                match event.kind {
                    EventKind::Prayer => row.adhan = Some(event.at),
                    EventKind::PreAlert => row.pre_alert = Some(event.at),
                    EventKind::Iqamah => row.iqamah = Some(event.at),
                    _ => {}
                }
            } else {
                rows.push((
                    key.0,
                    key.1,
                    ReminderRow {
                        adhan: matches!(event.kind, EventKind::Prayer).then_some(event.at),
                        pre_alert: matches!(event.kind, EventKind::PreAlert).then_some(event.at),
                        iqamah: matches!(event.kind, EventKind::Iqamah).then_some(event.at),
                    },
                ));
            }
        }
    }

    rows.retain(|(_, _, row)| row.adhan.is_some_and(|at| at > now));
    rows.sort_by_key(|(_, _, row)| row.adhan.expect("retained rows have an adhan"));
    rows.truncate(3);

    rows.into_iter()
        .map(|(_, label, row)| {
            let adhan = row.adhan.expect("retained rows have an adhan");
            let local_date = location.local(adhan).date_naive();
            let prefix = if local_date == today {
                String::new()
            } else {
                // Localised weekday + day ("Tue 29" / "الثلاثاء 29"), never
                // chrono's English `%a` inside the Arabic preview.
                format!("{} · ", localized_date(i18n, local_date, false))
            };
            let mut bits = vec![format!(
                "{athan_label} {}",
                hhmm(location, adhan, settings.time_format, ar)
            )];
            if show_pre {
                if let Some(at) = row.pre_alert {
                    bits.push(format!(
                        "{pre_label} {}",
                        hhmm(location, at, settings.time_format, ar)
                    ));
                }
            }
            if show_iqamah {
                if let Some(at) = row.iqamah {
                    bits.push(format!(
                        "{iq_label} {}",
                        hhmm(location, at, settings.time_format, ar)
                    ));
                }
            }
            format!(
                "{}{} · {}",
                prefix,
                prayer_name_for_label(i18n, label),
                bits.join(" · ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The iqamah helper names the active mosque and the next iqamah time, or
/// explains why the alert cannot fire yet. Derived, never stored.
pub(crate) fn iqamah_helper(
    location: &Location,
    settings: &Settings,
    mosques: &[tawadu_core::mosques::MosqueProfile],
    now: DateTime<Utc>,
    i18n: &i18n::I18n,
) -> String {
    let helper = i18n
        .tr("phase5-reminder-iqamah-helper", None)
        .unwrap_or_else(|| "At the start of prayer, after the adhan.".to_string());
    if !settings.notifications.iqamah {
        return helper;
    }
    let iqamah = effective_iqamah(settings, mosques);
    if !iqamah.has_any() {
        return i18n
            .tr("phase5-mosque-no-offsets", None)
            .unwrap_or_else(|| "No offsets set".to_string());
    }
    let today = prayer::compute_local(location.local(now).date_naive(), location, &settings.config);
    let next = next_iqamah_text(location, settings, mosques, now, i18n, &today);
    if let Some(active) = mosques
        .iter()
        .find(|m| Some(m.id.as_str()) == settings.active_mosque.as_deref())
    {
        let uses = i18n
            .tr("phase5-reminder-iqamah-uses", None)
            .unwrap_or_else(|| "Uses the active mosque".to_string());
        return match next {
            Some(next) => format!("{helper} {uses} · {} · {next}", active.name),
            None => format!("{helper} {uses} · {}", active.name),
        };
    }
    // No active profile, but the legacy saved iqamah has offsets: say so
    // explicitly (never silently present the legacy values as a mosque).
    let legacy = i18n
        .tr("phase5-mosque-legacy-label", None)
        .unwrap_or_else(|| "Default iqamah (saved before mosques)".to_string());
    match next {
        Some(next) => format!("{helper} {legacy} · {next}"),
        None => format!("{helper} {legacy}"),
    }
}

/// The next obligatory prayer, rolling into tomorrow when today is done.
pub(crate) fn next_prayer(
    times: &PrayerTimes,
    location: &Location,
    settings: &Settings,
) -> Option<(Prayer, chrono::DateTime<Utc>)> {
    if let Some(next) = times.next_obligatory(now()) {
        return Some(next);
    }
    let tomorrow = location.local(now()).date_naive() + chrono::Duration::days(1);
    let times = prayer::compute_local(tomorrow, location, &settings.config);
    times.fajr.map(|at| (Prayer::Fajr, at))
}

/// Push the computed day into the home surface.
pub(crate) fn apply_home(ui: &MainWindow, state: &AppState) {
    let location = state.location();
    let now = now();
    let times = prayer::compute_local(
        location.local(now).date_naive(),
        &location,
        &state.settings.config,
    );
    let next = next_prayer(&times, &location, &state.settings);

    let display_name = if location.name.is_empty() {
        format!(
            "{:.4}, {:.4}",
            location.coordinates.latitude, location.coordinates.longitude
        )
    } else {
        location.name.clone()
    };
    ui.set_location_name(display_name.into());
    ui.set_location_name_ar(location.name_ar.clone().into());
    let hijri = from_gregorian(location.local(now).date_naive())
        .map(|h| format!("{} {} {} هـ", h.day, h.month_name_ar(), h.year))
        .unwrap_or_default();
    ui.set_hijri_date(hijri.into());

    match next {
        Some((prayer, at)) => {
            ui.set_next_name(prayer.name_en().to_owned().into());
            ui.set_next_name_ar(prayer.name_ar().to_owned().into());
            ui.set_countdown(countdown(at).into());
        }
        None => {
            ui.set_next_name("\u{2014}".into());
            ui.set_next_name_ar("\u{2014}".into());
            ui.set_countdown("\u{2014}".into());
        }
    }

    let iqamah_text = next_iqamah_text(
        &location,
        &state.settings,
        &state.mosques,
        now,
        &state.i18n,
        &times,
    )
    .unwrap_or_else(|| {
        state
            .i18n
            .tr("phase5-mosque-home-empty", None)
            .unwrap_or_else(|| "Set your mosque's iqamah offsets".to_string())
    });
    let has_iqamah = tawadu_core::mosques::has_any_iqamah(&state.settings, &state.mosques);
    ui.set_next_iqamah_empty(!has_iqamah);
    ui.set_reminder_preview(
        reminder_preview(&location, &state.settings, &state.mosques, now, &state.i18n).into(),
    );
    ui.set_iqamah_helper(
        iqamah_helper(&location, &state.settings, &state.mosques, now, &state.i18n).into(),
    );
    ui.set_next_iqamah(iqamah_text.into());
    // Phase 5: active-mosque caption (Quill home-caption, Rust-composed).
    let (caption, caption_ar) = home_iqamah_caption(&state.i18n, &state.settings, &state.mosques);
    ui.set_next_iqamah_caption(caption.into());
    ui.set_next_iqamah_caption_ar(caption_ar.into());

    // Phase 4: the real athkar engine — context-aware card, honest progress.
    apply_athkar(ui, state, &location, &times);
    apply_athkar_summary(ui, state);

    let order = [
        Prayer::Fajr,
        Prayer::Sunrise,
        Prayer::Dhuhr,
        Prayer::Asr,
        Prayer::Maghrib,
        Prayer::Isha,
    ];
    let next_name = next.map(|(prayer, _)| prayer);
    // Phase 5: per-event provenance — estimated / undefined markers and the
    // explanation strip come from the ENGINE, never UI-invented facts.
    // Reuses the day's already-computed times instead of recomputing them.
    let prov = prayer::provenance_from(
        &times,
        location.local(now).date_naive(),
        location.coordinates,
        &state.settings.config,
    );
    let source_of = |prayer: Prayer| match prayer {
        Prayer::Fajr => prov.fajr,
        Prayer::Sunrise => prov.sunrise,
        Prayer::Dhuhr => prov.dhuhr,
        Prayer::Asr => prov.asr,
        Prayer::Maghrib => prov.maghrib,
        Prayer::Isha => prov.isha,
        Prayer::Qiyam => TimeSource::Sun,
    };
    let rows: Vec<Row> = order
        .into_iter()
        .map(|prayer| {
            let instant = times.time(prayer);
            let time = instant
                .map(|i| {
                    hhmm(
                        &location,
                        i,
                        state.settings.time_format,
                        state.settings.language == Language::Arabic,
                    )
                })
                .unwrap_or_else(|| "\u{2014}".to_string());
            let src = source_of(prayer);
            row(
                prayer.name_en(),
                prayer.name_ar(),
                time,
                Some(prayer) == next_name,
                prayer.is_prayer(),
                src == TimeSource::Rule,
                instant.is_none(),
            )
        })
        .collect();
    ui.set_rows(ModelRc::new(VecModel::from(rows)));

    // Explanation strip (Prism §5.3): polar state or any estimated event.
    // Facts the engine cannot supply are OMITTED, never filled in.
    let rule_label = match state.settings.config.high_latitude_rule {
        HighLatitudeRule::MiddleOfTheNight => "Middle of the night",
        HighLatitudeRule::SeventhOfTheNight => "Seventh of the night",
        HighLatitudeRule::TwilightAngle => "Twilight angle",
    };
    // Sentinel F1: the strip is composed PER EVENT by the core from the
    // provenance (engine-bound, unit-tested for both mixed exit-gate cases)
    // — never a template that names events the engine contradicts.
    let moonsighting_substituted = state.settings.config.method == Method::MoonsightingCommittee
        && location.coordinates.latitude.abs() >= 55.0;
    let (explain_visible, explain_title, explain_body) =
        match explain_strip(&location.name, rule_label, &prov, moonsighting_substituted) {
            Some((t, b)) => (true, t, b),
            None => (false, String::new(), String::new()),
        };
    // Sentinel F2: the variance figure is engine-derived (max Fajr/Isha
    // spread across the supported methods here today) — never a constant.
    // Rendered through the catalog so both locales read it the same way
    // (the AR CLDR select gives minutes-count-aware forms).
    let variance_line = match prayer::method_spread_minutes(
        location.local(now).date_naive(),
        location.coordinates,
        &state.settings.config,
    ) {
        Some(n) => {
            let mut args = fluent::FluentArgs::new();
            args.set("minutes", i18n::number_value(n as i64));
            state
                .i18n
                .tr("phase5-highlat-variance", Some(&args))
                .unwrap_or_else(|| {
                    if n == 1 {
                        "Different sources can differ by about 1 minute. Fine-tune any prayer below."
                            .to_string()
                    } else {
                        format!(
                            "Different sources can differ by about {n} minutes. Fine-tune any prayer below."
                        )
                    }
                })
        }
        None => state
            .i18n
            .tr("phase5-highlat-variance-unknown", None)
            .unwrap_or_else(|| {
                "Different sources can give different times. Fine-tune any prayer below."
                    .to_string()
            }),
    };
    ui.set_variance_line(variance_line.into());
    ui.set_explain_visible(explain_visible);
    ui.set_explain_title(explain_title.into());
    ui.set_explain_body(explain_body.into());
    ui.set_next_none_visible(next.is_none());
}

pub(crate) fn row(
    name: &str,
    name_ar: &str,
    time: String,
    is_next: bool,
    is_prayer: bool,
    estimated: bool,
    is_none: bool,
) -> Row {
    Row {
        name: name.into(),
        name_ar: name_ar.into(),
        time: time.into(),
        is_next,
        is_prayer,
        estimated,
        is_none,
    }
}

/// Readable, localized offset summary for the mosque row and home caption:
/// "Fajr: 15 min after adhan · Dhuhr: 10 min after adhan". Empty when every
/// offset is zero (the UI shows "No offsets set" instead).
pub(crate) fn offsets_summary_localized(
    catalog: &i18n::I18n,
    m: &tawadu_core::mosques::MosqueProfile,
) -> String {
    let ar = catalog.locale() == i18n::Locale::Arabic;
    let parts: Vec<String> = [
        (Prayer::Fajr, m.offsets.fajr),
        (Prayer::Dhuhr, m.offsets.dhuhr),
        (Prayer::Asr, m.offsets.asr),
        (Prayer::Maghrib, m.offsets.maghrib),
        (Prayer::Isha, m.offsets.isha),
    ]
    .into_iter()
    .filter(|(_, minutes)| *minutes > 0)
    .filter_map(|(prayer, minutes)| {
        let name = if ar {
            prayer.name_ar()
        } else {
            prayer.name_en()
        };
        let mut unit_args = fluent::FluentArgs::new();
        unit_args.set("n", i18n::number_value(minutes));
        let amount = catalog
            .tr("phase5-mosque-minutes-unit", Some(&unit_args))
            .unwrap_or_else(|| format!("{minutes} min"));
        let mut args = fluent::FluentArgs::new();
        args.set("prayer", name);
        args.set("amount", amount.as_str());
        catalog.tr("phase5-mosque-offset-summary", Some(&args))
    })
    .collect();
    parts.join(" · ")
}

/// Home next-iqamah caption: the active mosque's name + readable offsets, or
/// the legacy label when no active mosque exists but the saved-before-mosques
/// offsets are what drive the card. Empty when there is no iqamah at all
/// (the card then shows the Add action instead).
pub(crate) fn home_iqamah_caption(
    catalog: &i18n::I18n,
    settings: &Settings,
    mosques: &[tawadu_core::mosques::MosqueProfile],
) -> (String, String) {
    let active = settings
        .active_mosque
        .as_ref()
        .and_then(|id| mosques.iter().find(|m| &m.id == id));
    match active {
        Some(m) => {
            // F4: activation is name-gated — the active profile always has
            // a real user-given name; no fabricated fallback.
            let name = m.name.as_str();
            let summary = offsets_summary_localized(catalog, m);
            let cap = if summary.is_empty() {
                name.to_string()
            } else {
                format!("{name} · {summary}")
            };
            (cap, m.name_ar.clone())
        }
        None if settings.iqamah.has_any() => (
            catalog
                .tr("phase5-mosque-legacy-label", None)
                .unwrap_or_else(|| "Default iqamah (saved before mosques)".to_string()),
            String::new(),
        ),
        None => (String::new(), String::new()),
    }
}

pub(crate) fn mosques_model(state: &AppState) -> ModelRc<MosqueProfile> {
    let rows: Vec<MosqueProfile> = state
        .mosques
        .iter()
        .map(|m| MosqueProfile {
            id: m.id.clone().into(),
            name: m.name.clone().into(),
            name_ar: m.name_ar.clone().into(),
            offsets_summary: offsets_summary_localized(&state.i18n, m).into(),
            is_active: state.settings.active_mosque.as_deref() == Some(m.id.as_str()),
        })
        .collect();
    ModelRc::new(VecModel::from(rows))
}
