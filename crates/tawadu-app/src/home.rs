//! Home surface: next prayer/iqamah, reminder preview, mosque summary helpers.

use crate::*;

use tawadu_core::qibla::{self, Cardinal};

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

/// Fluent key suffix for a compass point. Language-free mapping: `Cardinal`
/// in core stays copy-free, and this is the only bridge to the catalog keys.
fn qibla_key_suffix(cardinal: Cardinal) -> &'static str {
    match cardinal {
        Cardinal::N => "n",
        Cardinal::NE => "ne",
        Cardinal::E => "e",
        Cardinal::SE => "se",
        Cardinal::S => "s",
        Cardinal::SW => "sw",
        Cardinal::W => "w",
        Cardinal::NW => "nw",
    }
}

/// Rendered Qibla value for a place: the bearing to the Kaaba rounded to a
/// whole degree plus the localized 8-point cardinal word — `244° SW` in
/// English, `جنوب غرب 244°` in Arabic. Both the template and the direction
/// word come from the catalog, so no catalog value mixes scripts; the degree
/// number uses Western digits like the other home numbers. `None` when the
/// catalog cannot render (the caller shows an honest em dash).
pub(crate) fn qibla_value(
    catalog: &i18n::I18n,
    coordinates: tawadu_core::prayer::Coordinates,
) -> Option<String> {
    let bearing = qibla::bearing_to_kaaba(coordinates);
    let degrees = (bearing.round() as i64).rem_euclid(360);
    let key = format!(
        "phase5-home-qibla-{}",
        qibla_key_suffix(qibla::cardinal_of(bearing))
    );
    let direction = catalog.tr(&key, None)?;
    let bearing_text = degrees.to_string();
    let mut args = fluent::FluentArgs::new();
    args.set("bearing", bearing_text.as_str());
    args.set("direction", direction.as_str());
    catalog.tr("phase5-home-qibla-value", Some(&args))
}

/// Localized label for a high-latitude rule, from the same catalog keys the
/// settings "how computed" summary uses. None when the catalog cannot answer
/// — the strip is then hidden, never filled with English prose.
fn rule_label_localized(catalog: &i18n::I18n, rule: HighLatitudeRule) -> Option<String> {
    let key = match rule {
        HighLatitudeRule::MiddleOfTheNight => "phase5-highlat-rule-middle",
        HighLatitudeRule::SeventhOfTheNight => "phase5-highlat-rule-seventh",
        HighLatitudeRule::TwilightAngle => "phase5-highlat-rule-angle",
    };
    catalog.tr(key, None)
}

/// The event's prayer name in the active script (never the English name in
/// the Arabic strip): the engine's own localized names, the same ones the
/// prayer rows, tray and notifications use.
fn explain_event_name(catalog: &i18n::I18n, event: prayer::ExplainEvent) -> String {
    match catalog.locale() {
        i18n::Locale::Arabic => event.prayer().name_ar().to_owned(),
        i18n::Locale::English => event.prayer().name_en().to_owned(),
    }
}

/// Join one strip bucket's events into a single localized run. Only Fajr and
/// Isha can be estimated, so the catalog covers the 1- and 2-event shapes;
/// any other shape is None (never a guessed separator, and the Arabic cell
/// attaches its conjunction so the pair reads as one phrase).
fn explain_events_run(catalog: &i18n::I18n, events: &[prayer::ExplainEvent]) -> Option<String> {
    match events {
        [] => None,
        [only] => Some(explain_event_name(catalog, *only)),
        [first, second] => {
            let mut args = fluent::FluentArgs::new();
            args.set("a", explain_event_name(catalog, *first));
            args.set("b", explain_event_name(catalog, *second));
            catalog.tr("phase5-highlat-events-pair", Some(&args))
        }
        _ => None,
    }
}

/// Compose the "how these times are computed" strip (Prism §5.3) in the
/// ACTIVE language from the engine's language-free [`prayer::ExplainFacts`].
///
/// Every sentence is a catalog template; the event names, rule label and
/// city are localized precomposed runs joined in Rust, so no single Fluent
/// value mixes Arabic and Latin scripts. The honesty rules stay engine-owned:
/// the named-rule sentence appears only for rule-SENSITIVE products, the
/// rule-independent ones never name a rule, undefined events are stated as
/// undefined, and the Moonsighting seasonal substitution never claims the sun
/// failed to reach the twilight angle. Returns None when there is nothing to
/// explain (a normal day).
pub(crate) fn explain_strip_localized(
    catalog: &i18n::I18n,
    city: &str,
    rule: HighLatitudeRule,
    prov: &prayer::Provenance,
    moonsighting_substituted: bool,
) -> Option<(String, String)> {
    let facts = prayer::explain_facts(prov, moonsighting_substituted);
    if facts.polar.is_none() && !facts.any_estimated {
        return None;
    }
    // Estimated per-event sentences (the polar bodies also carry the
    // undefined ones; the non-polar "never reaches" line does not — it ends
    // in "so <estimated sentences>").
    let mut estimated: Vec<String> = Vec::new();
    if !facts.named_rule_events.is_empty() {
        let events = explain_events_run(catalog, &facts.named_rule_events)?;
        let rule_label = rule_label_localized(catalog, rule)?;
        let mut args = fluent::FluentArgs::new();
        args.set(
            "count",
            i18n::number_value(facts.named_rule_events.len() as i64),
        );
        args.set("events", events.as_str());
        args.set("rule", rule_label.as_str());
        estimated.push(catalog.tr("phase5-highlat-strip-rule-estimated", Some(&args))?);
    }
    if !facts.plain_rule_events.is_empty() {
        let events = explain_events_run(catalog, &facts.plain_rule_events)?;
        let mut args = fluent::FluentArgs::new();
        args.set(
            "count",
            i18n::number_value(facts.plain_rule_events.len() as i64),
        );
        args.set("events", events.as_str());
        estimated.push(catalog.tr("phase5-highlat-strip-plain-estimated", Some(&args))?);
    }
    let undefined = if facts.undefined_events.is_empty() {
        None
    } else {
        let events = explain_events_run(catalog, &facts.undefined_events)?;
        let mut args = fluent::FluentArgs::new();
        args.set(
            "count",
            i18n::number_value(facts.undefined_events.len() as i64),
        );
        args.set("events", events.as_str());
        Some(catalog.tr("phase5-highlat-strip-undefined", Some(&args))?)
    };

    if let Some(polar) = facts.polar {
        let (title_key, body_key) = match polar {
            prayer::PolarState::Day => (
                "phase5-highlat-explain-title-day",
                "phase5-highlat-explain-body-day",
            ),
            prayer::PolarState::Night => (
                "phase5-highlat-explain-title-night",
                "phase5-highlat-explain-body-night",
            ),
        };
        let mut args = fluent::FluentArgs::new();
        args.set("city", city);
        let title = catalog.tr(title_key, Some(&args))?;
        let mut details: Vec<String> = estimated;
        details.extend(undefined);
        let details_text = details.join(" ");
        let mut args = fluent::FluentArgs::new();
        args.set("city", city);
        args.set("details", details_text.as_str());
        let body = catalog.tr(body_key, Some(&args))?;
        return Some((title, body));
    }

    if !facts.any_estimated {
        return None;
    }
    let title = catalog.tr("phase5-highlat-strip-title-estimated", None)?;
    let body = if facts.moonsighting_substituted {
        // Seasonal substitution: name the events, never claim an angle
        // failure (honest Moonsighting semantics).
        let mut events = facts.named_rule_events.clone();
        events.extend(facts.plain_rule_events.iter().copied());
        let events_text = explain_events_run(catalog, &events)?;
        let mut args = fluent::FluentArgs::new();
        args.set("events", events_text.as_str());
        catalog.tr("phase5-highlat-moonsighting-substitution", Some(&args))?
    } else {
        let estimated_text = estimated.join(" ");
        let mut args = fluent::FluentArgs::new();
        args.set("estimated", estimated_text.as_str());
        let mut body = catalog.tr("phase5-highlat-sun-never-reaches", Some(&args))?;
        if facts.sunrise_sun && facts.maghrib_sun {
            body.push(' ');
            body.push_str(&catalog.tr("phase5-highlat-sun-computed", None)?);
        }
        body
    };
    Some((title, body))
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
    // Qibla: whole-degree bearing to the Kaaba + localized cardinal word,
    // re-derived from the current location on every home render.
    let qibla_line =
        qibla_value(&state.i18n, location.coordinates).unwrap_or_else(|| "\u{2014}".to_string());
    ui.set_qibla_value(qibla_line.into());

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
    // Reuses the day's already-computed times; the rule variants use the SAME
    // civil-day placement, so a date-line plain Fajr is never marked estimated.
    let prov = prayer::provenance_local_from(
        &times,
        location.local(now).date_naive(),
        &location,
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
    // Sentinel F1: the engine supplies only FACTS (explain_facts: per-event
    // provenance buckets — no city, no rule label, no prose); every word
    // comes from the catalog so the honesty screen reads in the active
    // language instead of hardcoded English.
    let moonsighting_substituted = state.settings.config.method == Method::MoonsightingCommittee
        && location.coordinates.latitude.abs() >= 55.0;
    // Arabic UI names the city in Arabic when the location carries one, so
    // the Arabic sentence never embeds a Latin city name.
    let city = if state.settings.language == Language::Arabic && !location.name_ar.is_empty() {
        location.name_ar.as_str()
    } else {
        location.name.as_str()
    };
    let (explain_visible, explain_title, explain_body) = match explain_strip_localized(
        &state.i18n,
        city,
        state.settings.config.high_latitude_rule,
        &prov,
        moonsighting_substituted,
    ) {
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

#[cfg(test)]
mod explain_tests {
    //! The "how these times are computed" strip must read in the active
    //! language: the engine supplies facts only, the catalog supplies every
    //! word. These tests pin the composed AR/EN sentences, including the
    //! no-Latin-in-Arabic rule for the polar and high-latitude cases (only
    //! the supplied city name may stay Latin).
    use super::*;
    use tawadu_core::prayer::{Coordinates, PrayerConfig};

    const OSLO: (f64, f64) = (59.9139, 10.7522);
    const TROMSO: (f64, f64) = (69.6492, 18.9553);
    const RIYADH: (f64, f64) = (24.7136, 46.6753);

    fn catalog(locale: i18n::Locale) -> i18n::I18n {
        let mut catalog = i18n::I18n::load().expect("catalogs load (build invariant)");
        catalog.set_locale(locale);
        catalog
    }

    fn provenance_for(
        (lat, lon): (f64, f64),
        (year, month, day): (i32, u32, u32),
        config: &PrayerConfig,
    ) -> prayer::Provenance {
        prayer::provenance(
            NaiveDate::from_ymd_opt(year, month, day).expect("valid date"),
            Coordinates::new(lat, lon),
            config,
        )
    }

    /// ASCII letters left after removing the supplied city name — must be
    /// empty for an Arabic strip (no English prose in the Arabic UI).
    fn latin_residue(text: &str, city: &str) -> String {
        text.replace(city, "")
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .collect()
    }

    #[test]
    fn polar_night_arabic_strip_has_no_english_prose() {
        // Tromsø in December is the engine's polar-night case (core test
        // `tromsoe_december_provenance_is_polar_night`; Oslo at 59.9°N is
        // outside the polar circle and keeps its sunrise/sunset).
        let ar = catalog(i18n::Locale::Arabic);
        let prov = provenance_for(TROMSO, (2027, 12, 21), &PrayerConfig::default());
        let (title, body) = explain_strip_localized(
            &ar,
            "Tromsø",
            HighLatitudeRule::MiddleOfTheNight,
            &prov,
            false,
        )
        .expect("polar night has a strip");
        assert!(
            title.contains("الليل القطبي"),
            "localized polar-night title: {title}"
        );
        assert!(
            title.contains("Tromsø"),
            "city stays the supplied run: {title}"
        );
        assert!(
            body.contains("يُقدَّر الفجر."),
            "rule-independent Fajr fallback, Arabic: {body}"
        );
        assert!(
            body.contains("لا وقت محدد"),
            "honest Isha undefined, Arabic: {body}"
        );
        assert!(
            !body.contains("منتصف الليل"),
            "the rule-independent fallback must not name a rule: {body}"
        );
        let residue = latin_residue(&format!("{title} {body}"), "Tromsø");
        assert!(
            residue.is_empty(),
            "Arabic strip must not carry English prose: {title} / {body} (residue {residue:?})"
        );
    }

    #[test]
    fn normal_day_has_no_strip() {
        let prov = provenance_for(RIYADH, (2027, 6, 21), &PrayerConfig::default());
        for locale in [i18n::Locale::English, i18n::Locale::Arabic] {
            assert!(
                explain_strip_localized(
                    &catalog(locale),
                    "Riyadh",
                    HighLatitudeRule::MiddleOfTheNight,
                    &prov,
                    false
                )
                .is_none(),
                "{locale:?}: a sun-computed day needs no explanation strip"
            );
        }
    }

    #[test]
    fn moonsighting_substitution_sentence_in_both_locales() {
        let cfg = PrayerConfig {
            method: Method::MoonsightingCommittee,
            ..Default::default()
        };
        let prov = provenance_for(OSLO, (2027, 6, 21), &cfg);

        let (en_title, en_body) = explain_strip_localized(
            &catalog(i18n::Locale::English),
            "Oslo",
            HighLatitudeRule::MiddleOfTheNight,
            &prov,
            true,
        )
        .expect("substitution has a strip");
        assert_eq!(en_title, "Some times are estimated");
        assert!(
            en_body.contains("Moonsighting Committee method substitutes seasonal estimates for "),
            "EN seasonal-substitution sentence: {en_body}"
        );
        assert!(
            !en_body.contains("never reaches the twilight angle"),
            "EN must not claim angle failure: {en_body}"
        );

        let (ar_title, ar_body) = explain_strip_localized(
            &catalog(i18n::Locale::Arabic),
            "Oslo",
            HighLatitudeRule::MiddleOfTheNight,
            &prov,
            true,
        )
        .expect("substitution has a strip");
        assert_eq!(ar_title, "بعض الأوقات مُقدَّرة");
        assert!(
            ar_body.contains("لجنة رؤية الهلال"),
            "AR seasonal-substitution sentence: {ar_body}"
        );
        assert!(
            !ar_body.contains("الشمس لا تصل"),
            "AR must not claim angle failure: {ar_body}"
        );
        assert!(
            latin_residue(&ar_body, "Oslo").is_empty(),
            "AR substitution body must be Arabic apart from the city: {ar_body}"
        );
    }

    #[test]
    fn rule_sensitive_fajr_names_the_rule_label_in_arabic() {
        let prov = provenance_for(OSLO, (2027, 6, 21), &PrayerConfig::default());
        let (title, body) = explain_strip_localized(
            &catalog(i18n::Locale::Arabic),
            "Oslo",
            HighLatitudeRule::MiddleOfTheNight,
            &prov,
            false,
        )
        .expect("rule-sensitive Fajr has a strip");
        assert_eq!(title, "بعض الأوقات مُقدَّرة");
        assert!(
            body.contains("يُقدَّر الفجر باستخدام منتصف الليل."),
            "AR names the rule label for rule-sensitive Fajr: {body}"
        );
        assert!(
            !body.contains("العشاء"),
            "Isha is sun-computed and must not be named: {body}"
        );
        assert!(
            latin_residue(&body, "Oslo").is_empty(),
            "AR body must be Arabic apart from the city: {body}"
        );

        // The AR rule label tracks the configured rule (existing catalog keys).
        let (_, seventh_body) = explain_strip_localized(
            &catalog(i18n::Locale::Arabic),
            "Oslo",
            HighLatitudeRule::SeventhOfTheNight,
            &prov,
            false,
        )
        .expect("rule-sensitive Fajr has a strip");
        assert!(
            seventh_body.contains("سُبع الليل"),
            "the AR rule label tracks the configured rule: {seventh_body}"
        );

        // EN keeps the reference wording of the old core renderer.
        let (en_title, en_body) = explain_strip_localized(
            &catalog(i18n::Locale::English),
            "Oslo",
            HighLatitudeRule::MiddleOfTheNight,
            &prov,
            false,
        )
        .expect("rule-sensitive Fajr has a strip");
        assert_eq!(en_title, "Some times are estimated");
        assert!(
            en_body.contains("Fajr is estimated using Middle of the night."),
            "{en_body}"
        );
        assert!(
            en_body.contains("Sunrise and sunset are sun-computed."),
            "{en_body}"
        );
    }

    #[test]
    fn arabic_pair_joins_fajr_and_isha_as_one_phrase() {
        // Synthetic both-estimated provenance: Fajr AND Isha name the rule.
        let prov = prayer::Provenance {
            fajr: TimeSource::Rule,
            sunrise: TimeSource::Sun,
            dhuhr: TimeSource::Sun,
            asr: TimeSource::Sun,
            maghrib: TimeSource::Sun,
            isha: TimeSource::Rule,
            polar: None,
            fajr_rule_sensitive: true,
            isha_rule_sensitive: true,
        };
        let (_, body) = explain_strip_localized(
            &catalog(i18n::Locale::Arabic),
            "Oslo",
            HighLatitudeRule::MiddleOfTheNight,
            &prov,
            false,
        )
        .expect("both events estimated");
        assert_eq!(
            body,
            "الشمس لا تصل إلى زاوية الشفق هنا اليوم، لذا يُقدَّر الفجر والعشاء باستخدام منتصف الليل. الشروق والغروب محسوبان من الشمس."
        );
        let (_, body) = explain_strip_localized(
            &catalog(i18n::Locale::English),
            "Oslo",
            HighLatitudeRule::MiddleOfTheNight,
            &prov,
            false,
        )
        .expect("both events estimated");
        assert_eq!(
            body,
            "The sun never reaches the twilight angle here today, so Fajr and Isha are estimated using Middle of the night. Sunrise and sunset are sun-computed."
        );
    }

    #[test]
    fn polar_day_arabic_strip_states_both_undefined_together() {
        let prov = provenance_for(TROMSO, (2027, 6, 21), &PrayerConfig::default());
        let (title, body) = explain_strip_localized(
            &catalog(i18n::Locale::Arabic),
            "Tromsø",
            HighLatitudeRule::MiddleOfTheNight,
            &prov,
            false,
        )
        .expect("polar day has a strip");
        assert!(
            title.starts_with("شمس منتصف الليل في "),
            "localized polar-day title: {title}"
        );
        assert!(
            body.contains("يقع Tromsø داخل الدائرة القطبية"),
            "localized polar intro: {body}"
        );
        assert!(
            body.contains("الفجر والعشاء: لا وقت محدد."),
            "both undefined, AR pair join: {body}"
        );
        assert!(
            !body.contains("مُقدَّر"),
            "polar day has no estimated event: {body}"
        );
        assert!(
            latin_residue(&format!("{title} {body}"), "Tromsø").is_empty(),
            "{title} / {body}"
        );
    }
}

#[cfg(test)]
mod qibla_tests {
    //! The home Qibla fact: exact English value for a known place, and an
    //! Arabic value with no ASCII letters (same one-script rule as the
    //! explain-strip tests).
    use super::*;
    use tawadu_core::prayer::Coordinates;

    const RIYADH: (f64, f64) = (24.7136, 46.6753);

    fn catalog(locale: i18n::Locale) -> i18n::I18n {
        let mut catalog = i18n::I18n::load().expect("catalogs load (build invariant)");
        catalog.set_locale(locale);
        catalog
    }

    #[test]
    fn qibla_value_for_riyadh_is_exact_in_english() {
        // 243.7982° rounds to 244°, bearing sector SW.
        assert_eq!(
            qibla_value(
                &catalog(i18n::Locale::English),
                Coordinates::new(RIYADH.0, RIYADH.1)
            ),
            Some("244° SW".to_string())
        );
    }

    #[test]
    fn qibla_value_arabic_has_no_ascii_letters() {
        let value = qibla_value(
            &catalog(i18n::Locale::Arabic),
            Coordinates::new(RIYADH.0, RIYADH.1),
        )
        .expect("Arabic qibla value renders");
        assert_eq!(value, "جنوب غرب 244°");
        assert!(
            !value.chars().any(|c| c.is_ascii_alphabetic()),
            "Arabic qibla value must not carry ASCII letters: {value:?}"
        );
        assert!(
            value.contains("جنوب غرب"),
            "localized cardinal word missing: {value}"
        );
    }

    #[test]
    fn every_cardinal_has_a_localized_word_in_both_locales() {
        for cardinal in [
            Cardinal::N,
            Cardinal::NE,
            Cardinal::E,
            Cardinal::SE,
            Cardinal::S,
            Cardinal::SW,
            Cardinal::W,
            Cardinal::NW,
        ] {
            let key = format!("phase5-home-qibla-{}", qibla_key_suffix(cardinal));
            for locale in [i18n::Locale::English, i18n::Locale::Arabic] {
                let word = catalog(locale).tr(&key, None);
                assert!(
                    word.as_deref().is_some_and(|w| !w.is_empty()),
                    "{locale:?}: {key} missing or empty"
                );
            }
        }
    }
}
