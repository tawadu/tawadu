//! Slint callback wiring. Rust owns all state; the UI only reports edits here.

use crate::*;

/// Manual-coordinates range error for one axis (`latitude`/`longitude`), from
/// the catalog so the Arabic UI gets Arabic copy; the English sentence stays
/// the honest fallback when the key cannot be resolved.
fn bounds_error(catalog: &i18n::I18n, key: &str, min: i64, max: i64, fallback: &str) -> String {
    let mut args = fluent::FluentArgs::new();
    args.set("min", min);
    args.set("max", max);
    catalog
        .tr(key, Some(&args))
        .unwrap_or_else(|| fallback.to_string())
}

/// Both coordinate fields failed to parse: one sentence naming both ranges,
/// each with its own bounds (lat ±90, lon ±180).
fn both_bounds_error(catalog: &i18n::I18n) -> String {
    let mut args = fluent::FluentArgs::new();
    args.set("latMin", -90);
    args.set("latMax", 90);
    args.set("lonMin", -180);
    args.set("lonMax", 180);
    catalog
        .tr("phase5-city-manual-error-both", Some(&args))
        .unwrap_or_else(|| {
            "Latitude must be between -90 and 90. Longitude must be between -180 and 180."
                .to_string()
        })
}

/// Quiet-hours rejection copy: the field keeps its old time and the settings
/// footer says what a valid time looks like (never a silent drop).
fn quiet_invalid_text(catalog: &i18n::I18n) -> String {
    catalog
        .tr("phase5-quiet-invalid", None)
        .unwrap_or_else(|| "Use a time like 22:00 or 10:00 PM.".to_string())
}

/// Applies one quiet-hours field edit. An unparseable value is NOT applied —
/// the field keeps its old time — but it is never silent either: the settings
/// footer shows `phase5-quiet-invalid` through the existing `state.status` +
/// `apply_settings` path. A valid edit clears that hint again.
fn apply_quiet_edit(weak: &slint::Weak<MainWindow>, state: &mut AppState, value: &str, from: bool) {
    match parse_time(
        value,
        state.settings.time_format,
        state.settings.language == Language::Arabic,
    ) {
        Some(time) => {
            if from {
                state.settings.notifications.quiet_from = time;
            } else {
                state.settings.notifications.quiet_to = time;
            }
            // Correcting the field clears the rejection hint it raised.
            let mut refresh_footer = false;
            if state.status == quiet_invalid_text(&state.i18n) {
                state.status.clear();
                refresh_footer = true;
            }
            state.changed();
            if refresh_footer {
                if let Some(ui) = weak.upgrade() {
                    apply_settings(&ui, state);
                }
            }
        }
        None => {
            state.status = quiet_invalid_text(&state.i18n);
            if let Some(ui) = weak.upgrade() {
                apply_settings(&ui, state);
            }
        }
    }
}

pub(crate) fn wire(ui: &MainWindow, state: &Arc<Mutex<AppState>>) {
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_open_settings(move || {
            let state = state_lock(&state);
            if let Some(ui) = weak.upgrade() {
                // Opening Settings is read-only: no debounce, so the footer
                // does not flash "Saving…" unless the user edits something.
                apply_settings(&ui, &state);
                ui.set_page("settings".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_close_settings(move || {
            if let Some(ui) = weak.upgrade() {
                // Leaving Settings commits any write still inside its debounce
                // window; the status is already persisted for the next open.
                state_lock(&state).flush_save();
                ui.set_page("home".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_open_athkar(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                {
                    let mut a = s.athkar.borrow_mut();
                    a.screen = AthkarScreen::Start;
                    a.reset_confirm = false;
                    a.dirty = true;
                }
                ui.set_page("athkar".into());
                apply_home(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_close_athkar(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_page("home".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_athkar_switch_context(move |key| {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                if let Some(ctx) = Context::from_key(&key) {
                    let mut a = s.athkar.borrow_mut();
                    a.manual = true;
                    a.ctx = ctx;
                    athkar_reload(&s, &mut a);
                    drop(a);
                    apply_home(&ui, &s);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_athkar_follow_window(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let mut a = s.athkar.borrow_mut();
                a.manual = false;
                a.loaded_ctx = None;
                drop(a);
                apply_home(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_athkar_repeat(move |category, item| {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                if athkar_record_repeat(&s, category as u32, item as u32) {
                    apply_home(&ui, &s);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_open_city_picker(move || {
            if let Some(ui) = weak.upgrade() {
                let mut s = state_lock(&state);
                ui.set_recent_cities(recents_model(&s));
                ui.set_city_query("".into());
                ui.set_manual_error("".into());
                if let Some(worker) = s.city_search.as_mut() {
                    worker.submit(String::new());
                }
                ui.set_page("city-picker".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_open_calendar(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let location = s.location();
                let today = location.local(now()).date_naive();
                {
                    let mut cal = s.calendar.borrow_mut();
                    cal.anchor = today;
                    cal.selected = Some(today);
                }
                build_calendar(&ui, &s, &location);
                ui.set_page("calendar".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_calendar_back(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_page("home".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_calendar_nav(move |delta| {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let location = s.location();
                {
                    let mut cal = s.calendar.borrow_mut();
                    let months = chrono::Months::new(delta.unsigned_abs());
                    cal.anchor = if delta < 0 {
                        cal.anchor.checked_sub_months(months)
                    } else {
                        cal.anchor.checked_add_months(months)
                    }
                    .unwrap_or(cal.anchor);
                }
                build_calendar(&ui, &s, &location);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_calendar_today(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let location = s.location();
                let today = location.local(now()).date_naive();
                {
                    let mut cal = s.calendar.borrow_mut();
                    cal.anchor = today;
                    cal.selected = Some(today);
                }
                build_calendar(&ui, &s, &location);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_calendar_primary(move |key| {
            if let Some(ui) = weak.upgrade() {
                let mut s = state_lock(&state);
                s.settings.calendar_hijri_primary = key.as_str() == "hijri";
                s.changed();
                let location = s.location();
                build_calendar(&ui, &s, &location);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_pick_day(move |iso| {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                if let Ok(d) = NaiveDate::parse_from_str(iso.as_str(), "%Y-%m-%d") {
                    s.calendar.borrow_mut().selected = Some(d);
                    let location = s.location();
                    build_calendar(&ui, &s, &location);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_ramadan_mode(move |on| {
            if let Some(ui) = weak.upgrade() {
                let mut s = state_lock(&state);
                // N7: reached only from the confirm card — clear it, then
                // apply all three effects together.
                *s.ramadan_confirm.borrow_mut() = 0;
                ui.set_ramadan_confirm(0);
                if on {
                    // Opt-in only. Remember the theme; suggest Ramadan's.
                    s.settings.pre_ramadan_theme = Some(s.settings.theme);
                    s.settings.theme = tawadu_core::settings::Theme::Ramadan;
                    s.settings.calendar_hijri_primary = true;
                } else {
                    // Restore the remembered theme — never a silent switch.
                    s.settings.theme = s
                        .settings
                        .pre_ramadan_theme
                        .take()
                        .unwrap_or(tawadu_core::settings::Theme::Plaster);
                }
                s.settings.ramadan_mode = on;
                s.changed();
                apply_theme(&ui, s.settings.theme);
                apply_home(&ui, &s);
                apply_settings(&ui, &s);
                let location = s.location();
                build_calendar(&ui, &s, &location);
            }
        });
    }
    {
        // N7: the banner/toggle only REQUEST the change; the card confirms it.
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_request_ramadan_mode(move |on| {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                *s.ramadan_confirm.borrow_mut() = if on { 1 } else { 2 };
                ui.set_ramadan_confirm(if on { 1 } else { 2 });
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_cancel_ramadan_confirm(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                *s.ramadan_confirm.borrow_mut() = 0;
                ui.set_ramadan_confirm(0);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_high_lat(move |key| {
            let mut s = state_lock(&state);
            if let Some(rule) = decode::<HighLatitudeRule>(&key) {
                s.settings.config.high_latitude_rule = rule;
                s.changed();
                if let Some(wake) = &s.wake {
                    let _ = wake.send(());
                }
                if let Some(ui) = weak.upgrade() {
                    apply_home(&ui, &s);
                    apply_settings(&ui, &s);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_fine_tune(move |prayer, value| {
            let mut s = state_lock(&state);
            let v = value.clamp(-30, 30) as i64;
            let adj = &mut s.settings.config.adjustments;
            match prayer.as_str() {
                "fajr" => adj.fajr = v,
                "dhuhr" => adj.dhuhr = v,
                "asr" => adj.asr = v,
                "maghrib" => adj.maghrib = v,
                "isha" => adj.isha = v,
                _ => return,
            }
            s.changed();
            if let Some(wake) = &s.wake {
                let _ = wake.send(());
            }
            if let Some(ui) = weak.upgrade() {
                apply_home(&ui, &s);
                apply_settings(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_show_explain(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_explain_visible(true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_explain_change_rule(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_page("settings".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_explain_why_rules(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_page("settings".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_picker_back(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_page("settings".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_search_cities(move |text| {
            if weak.upgrade().is_some() {
                let s = state_lock(&state);
                s.picker.borrow_mut().pending_query = Some(text.to_string());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_pick_city(move |id| {
            if let Some(ui) = weak.upgrade() {
                let mut s = state_lock(&state);
                let hit = id
                    .parse::<u32>()
                    .ok()
                    .and_then(|gid| s.city_db.as_ref()?.by_id(gid).ok().flatten());
                if let Some(hit) = hit {
                    apply_location(&ui, &mut s, hit.location());
                    ui.set_page("settings".into());
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_pick_recent(move |id| {
            if let Some(ui) = weak.upgrade() {
                let mut s = state_lock(&state);
                let stored = id
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| s.settings.recent_cities.get(i).cloned());
                if let Some(stored) = stored {
                    apply_location(&ui, &mut s, stored.resolve());
                    ui.set_page("settings".into());
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_nav_result(move |delta| {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let mut p = s.picker.borrow_mut();
                let len = p.results.len() as i32;
                if len > 0 {
                    p.highlight = (p.highlight + delta).rem_euclid(len);
                    ui.set_highlighted_result(p.highlight);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state_clone = Arc::clone(state);
        ui.on_use_gps(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if ui.get_gps_busy() {
                return;
            }
            ui.set_gps_busy(true);
            ui.set_gps_confirm_visible(false);
            let state = state_lock(&state_clone);
            // Privacy caption doubles as the busy line (existing Quill key).
            if let Some(s) = state.i18n.tr("phase5-city-use-location-privacy", None) {
                ui.set_picker_message(s.into());
            }
            ui.set_picker_message_body("".into());
            let i18n = state.i18n.clone();
            drop(state);
            let weak2 = ui.as_weak();
            std::thread::spawn(move || {
                let fix = gps::read_fix();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = weak2.upgrade() else {
                        return;
                    };
                    ui.set_gps_busy(false);
                    match fix {
                        gps::GpsFix::Found { lat, lon } => {
                            // N9: the factual sentence is composed in Rust
                            // (Prism §8 — never compose factual strings in
                            // Slint); the UI places it verbatim.
                            let mut args = fluent::FluentArgs::new();
                            args.set("lat", format!("{lat:.4}"));
                            args.set("lon", format!("{lon:.4}"));
                            let body = i18n
                                .tr("phase5-city-use-location-confirm-body", Some(&args))
                                .unwrap_or_else(|| {
                                    format!("Latitude {lat:.4}, longitude {lon:.4}. This becomes your location.")
                                });
                            ui.set_gps_confirm_body(body.into());
                            ui.set_gps_lat(format!("{lat:.4}").into());
                            ui.set_gps_lon(format!("{lon:.4}").into());
                            ui.set_gps_confirm_visible(true);
                            ui.set_picker_message("".into());
                        }
                        gps::GpsFix::Denied => {
                            if let Some(s) = i18n.tr("phase5-city-use-location-denied", None) {
                                ui.set_picker_message(s.into());
                            }
                        }
                        gps::GpsFix::Unavailable => {
                            if let Some(s) = i18n.tr("phase5-city-use-location-unavailable", None) {
                                ui.set_picker_message(s.into());
                            }
                        }
                        gps::GpsFix::Timeout => {
                            if let Some(s) = i18n.tr("phase5-city-use-location-timeout", None) {
                                ui.set_picker_message(s.into());
                            }
                        }
                    }
                });
            });
        });
    }
    {
        let weak = ui.as_weak();
        let state_clone = Arc::clone(state);
        ui.on_gps_confirm(move || {
            if let Some(ui) = weak.upgrade() {
                // CONFIRMED fix prefills the manual form; the timezone is
                // still chosen EXPLICITLY (never guessed from longitude).
                ui.set_manual_lat(ui.get_gps_lat());
                ui.set_manual_lon(ui.get_gps_lon());
                ui.set_coords_open(true);
                ui.set_gps_confirm_visible(false);
                let state = state_lock(&state_clone);
                if let Some(s) = state.i18n.tr("phase5-city-coords-filled", None) {
                    ui.set_picker_message(s.into());
                }
                ui.set_picker_message_body("".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_gps_cancel(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_gps_confirm_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_apply_coords(move |lat, lon, tz, name| {
            if let Some(ui) = weak.upgrade() {
                let mut s = state_lock(&state);
                let lat_parsed = lat.trim().parse::<f64>();
                let lon_parsed = lon.trim().parse::<f64>();
                let (lat, lon) = match (lat_parsed, lon_parsed) {
                    (Ok(a), Ok(b)) => (a, b),
                    (lat_parsed, lon_parsed) => {
                        // Say WHICH field failed: one unparseable field names
                        // its own range, both say both — never the same
                        // bounds for latitude and longitude.
                        let msg = match (lat_parsed.is_ok(), lon_parsed.is_ok()) {
                            (false, true) => bounds_error(
                                &s.i18n,
                                "phase5-city-manual-error-lat",
                                -90,
                                90,
                                "Latitude must be between -90 and 90.",
                            ),
                            (true, false) => bounds_error(
                                &s.i18n,
                                "phase5-city-manual-error-lon",
                                -180,
                                180,
                                "Longitude must be between -180 and 180.",
                            ),
                            _ => both_bounds_error(&s.i18n),
                        };
                        ui.set_manual_error(msg.into());
                        return;
                    }
                };
                if let Err(which) = validate_coordinates(lat, lon) {
                    let msg = if which == "latitude" {
                        bounds_error(
                            &s.i18n,
                            "phase5-city-manual-error-lat",
                            -90,
                            90,
                            "Latitude must be between -90 and 90.",
                        )
                    } else {
                        bounds_error(
                            &s.i18n,
                            "phase5-city-manual-error-lon",
                            -180,
                            180,
                            "Longitude must be between -180 and 180.",
                        )
                    };
                    ui.set_manual_error(msg.into());
                    return;
                }
                let zone: chrono_tz::Tz = match tz.trim().parse() {
                    Ok(z) => z,
                    Err(_) => {
                        ui.set_manual_error(
                            s.i18n
                                .tr("phase5-city-manual-error-timezone", None)
                                .unwrap_or_else(|| "Choose a timezone.".to_string())
                                .into(),
                        );
                        return;
                    }
                };
                let loc = tawadu_core::locations::Location::new(
                    name.trim(),
                    "",
                    tawadu_core::prayer::Coordinates::new(lat, lon),
                    zone,
                );
                ui.set_manual_error("".into());
                apply_location(&ui, &mut s, loc);
                ui.set_page("settings".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_search_tz(move |q| {
            if let Some(ui) = weak.upgrade() {
                let q = q.trim().to_lowercase();
                let rows: Vec<OptionRow> = if q.is_empty() {
                    Vec::new()
                } else {
                    timezone_list()
                        .into_iter()
                        .filter(|z| z.to_lowercase().contains(&q))
                        .take(30)
                        .map(|z| OptionRow {
                            value: z.into(),
                            label: z.into(),
                        })
                        .collect()
                };
                ui.set_tz_results(ModelRc::new(VecModel::from(rows)));
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_pick_tz(move |zone| {
            if let Some(ui) = weak.upgrade() {
                ui.set_manual_tz(zone.clone());
                ui.set_manual_tz_query("".into());
                ui.set_tz_results(ModelRc::new(VecModel::from(Vec::<OptionRow>::new())));
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_promote_default_mosque(move || {
            if let Some(ui) = weak.upgrade() {
                let mut s = state_lock(&state);
                promote_legacy_iqamah(&mut s, &ui);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_open_mosque_editor(move |id: SharedString| {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let (title, empty_fields) = if id.is_empty() {
                    (
                        s.i18n
                            .tr("phase5-mosque-add", None)
                            .unwrap_or_else(|| "Add mosque".to_string()),
                        true,
                    )
                } else {
                    (
                        s.i18n
                            .tr("phase5-mosque-edit", None)
                            .unwrap_or_else(|| "Edit".to_string()),
                        false,
                    )
                };
                let (name, name_ar, fajr, dhuhr, asr, maghrib, isha) = if empty_fields {
                    (String::new(), String::new(), 0, 0, 0, 0, 0)
                } else {
                    match s.mosques.iter().find(|m| m.id == id.as_str()) {
                        Some(m) => (
                            m.name.clone(),
                            m.name_ar.clone(),
                            m.offsets.fajr as i32,
                            m.offsets.dhuhr as i32,
                            m.offsets.asr as i32,
                            m.offsets.maghrib as i32,
                            m.offsets.isha as i32,
                        ),
                        None => {
                            let msg =
                                s.i18n
                                    .tr("phase5-mosque-not-found", None)
                                    .unwrap_or_else(|| {
                                        "Mosque not found. Close the dialog and try again."
                                            .to_string()
                                    });
                            drop(s);
                            ui.set_mosque_editor_error(msg.into());
                            return;
                        }
                    }
                };
                ui.set_mosque_editor_id(id.clone());
                ui.set_mosque_editor_name(name.into());
                ui.set_mosque_editor_name_ar(name_ar.into());
                ui.set_mosque_editor_fajr(fajr);
                ui.set_mosque_editor_dhuhr(dhuhr);
                ui.set_mosque_editor_asr(asr);
                ui.set_mosque_editor_maghrib(maghrib);
                ui.set_mosque_editor_isha(isha);
                ui.set_mosque_editor_title(title.into());
                ui.set_mosque_editor_error(SharedString::new());
                ui.set_mosque_editor_open(true);
                *s.mosque_confirm.borrow_mut() = String::new();
                refresh_mosques_ui(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_save_mosque_editor(
            move |id: SharedString,
                  name: SharedString,
                  name_ar: SharedString,
                  fajr: i32,
                  dhuhr: i32,
                  asr: i32,
                  maghrib: i32,
                  isha: i32| {
                if let Some(ui) = weak.upgrade() {
                    let mut guard = state_lock(&state);
                    let s = &mut *guard;
                    let name = name.trim().to_string();
                    if name.is_empty() {
                        let msg = s
                            .i18n
                            .tr("phase5-mosque-name-required", None)
                            .unwrap_or_else(|| "Enter a name to save.".to_string());
                        ui.set_mosque_editor_error(msg.into());
                        return;
                    }
                    let fajr = fajr.clamp(0, 60) as i64;
                    let dhuhr = dhuhr.clamp(0, 60) as i64;
                    let asr = asr.clamp(0, 60) as i64;
                    let maghrib = maghrib.clamp(0, 60) as i64;
                    let isha = isha.clamp(0, 60) as i64;
                    let Some(storage) = &s.storage else {
                        let msg = s
                            .i18n
                            .tr("phase5-home-save-unavailable", None)
                            .unwrap_or_else(|| "Saving is unavailable".to_string());
                        ui.set_mosque_editor_error(msg.into());
                        return;
                    };
                    let result = if id.is_empty() {
                        let new_id = format!(
                            "m{}.{}",
                            now()
                                .timestamp_nanos_opt()
                                .unwrap_or_else(|| now().timestamp_millis()),
                            s.mosques.len()
                        );
                        let mut profile = tawadu_core::mosques::MosqueProfile::new(new_id.clone());
                        profile.name = name.clone();
                        profile.name_ar = name_ar.trim().to_string();
                        profile.offsets.fajr = fajr;
                        profile.offsets.dhuhr = dhuhr;
                        profile.offsets.asr = asr;
                        profile.offsets.maghrib = maghrib;
                        profile.offsets.isha = isha;
                        // Persist first: a failed write must not leave a
                        // phantom profile in memory. The first profile added
                        // becomes the active one (there is nothing to reassign).
                        match storage.save_mosque(&profile) {
                            Ok(()) => {
                                s.mosques.push(profile);
                                if s.settings.active_mosque.is_none() {
                                    s.settings.active_mosque = Some(new_id);
                                }
                                Ok(())
                            }
                            Err(error) => Err(error.to_string()),
                        }
                    } else {
                        let Some(index) = s
                            .mosques
                            .iter()
                            .position(|profile| profile.id == id.as_str())
                        else {
                            return;
                        };
                        let original = s.mosques[index].clone();
                        s.mosques[index].name = name.clone();
                        s.mosques[index].name_ar = name_ar.trim().to_string();
                        s.mosques[index].offsets.fajr = fajr;
                        s.mosques[index].offsets.dhuhr = dhuhr;
                        s.mosques[index].offsets.asr = asr;
                        s.mosques[index].offsets.maghrib = maghrib;
                        s.mosques[index].offsets.isha = isha;
                        // Roll the in-memory edit back if the write fails.
                        match storage.save_mosque(&s.mosques[index]) {
                            Ok(()) => Ok(()),
                            Err(error) => {
                                s.mosques[index] = original;
                                Err(error.to_string())
                            }
                        }
                    };
                    match result {
                        Ok(()) => {
                            ui.set_mosque_editor_open(false);
                            ui.set_mosque_editor_error(SharedString::new());
                            // Done flushes immediately: mosque row written
                            // above, settings pointer written here, so the
                            // profile survives a restart right away.
                            s.changed();
                            s.flush_save();
                            apply_home(&ui, s);
                            refresh_mosques_ui(&ui, s);
                            ui.set_status_message(s.status.clone().into());
                        }
                        Err(error) => {
                            let mut args = fluent::FluentArgs::new();
                            args.set("error", error);
                            let msg = s
                                .i18n
                                .tr("phase5-home-save-failed", Some(&args))
                                .unwrap_or_else(|| "Could not save the mosque.".to_string());
                            ui.set_mosque_editor_error(msg.into());
                        }
                    }
                }
            },
        );
    }
    {
        let weak = ui.as_weak();
        ui.on_cancel_mosque_editor(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_mosque_editor_open(false);
                ui.set_mosque_editor_error(SharedString::new());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_stop_playback(move || {
            if let Some(ui) = weak.upgrade() {
                stop_playback(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_cancel_mosque_remove(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                *s.mosque_confirm.borrow_mut() = String::new();
                refresh_mosques_ui(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_activate_mosque(move |id| {
            if let Some(ui) = weak.upgrade() {
                let mut s = state_lock(&state);
                if s.mosques
                    .iter()
                    .any(|m| m.id == id.as_str() && m.is_named())
                {
                    s.settings.active_mosque = Some(id.to_string());
                    s.changed();
                    if let Some(wake) = &s.wake {
                        let _ = wake.send(());
                    }
                    apply_home(&ui, &s);
                    refresh_mosques_ui(&ui, &s);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_remove_mosque(move |id| {
            if let Some(ui) = weak.upgrade() {
                let mut s = state_lock(&state);
                let confirming = s.mosque_confirm.borrow().clone();
                if confirming != id.as_str() {
                    // First click: arm the two-step confirm (Prism §4) with
                    // the Quill remove copy — the consequence is VISIBLE at
                    // confirm time (N4), never a silent reassignment.
                    *s.mosque_confirm.borrow_mut() = id.to_string();
                    let name = s
                        .mosques
                        .iter()
                        .find(|m| m.id == id.as_str())
                        .map(|m| m.name.clone())
                        .unwrap_or_default();
                    let mut args = fluent::FluentArgs::new();
                    args.set("name", name.as_str());
                    ui.set_mosque_remove_body(
                        s.i18n
                            .tr("phase5-mosque-remove-body", Some(&args))
                            .unwrap_or_else(|| {
                                format!(
                                    "\u{201C}{name}\u{201D} will be removed. The app will use no active mosque."
                                )
                            })
                            .into(),
                    );
                    ui.set_mosque_remove_active(
                        s.settings.active_mosque.as_deref() == Some(id.as_str()),
                    );
                    refresh_mosques_ui(&ui, &s);
                    return;
                }
                // N11: a pending write for the profile being removed must not
                // resurrect it later — drop it, then let the rest flush.
                s.mosque_write_pending
                    .borrow_mut()
                    .retain(|x| x != id.as_str());
                flush_mosque_writes(&mut s);
                // Second click: remove. Active profile -> NO active mosque
                // (honest fallback, never a silent reassignment).
                if let Some(storage) = &s.storage {
                    let _ = storage.delete_mosque(id.as_str());
                }
                s.mosques.retain(|m| m.id != id.as_str());
                if s.settings.active_mosque.as_deref() == Some(id.as_str()) {
                    s.settings.active_mosque = None;
                    s.status = s
                        .i18n
                        .tr("phase5-mosque-removed-status", None)
                        .unwrap_or_else(|| "Mosque removed — no active mosque.".to_string());
                }
                *s.mosque_confirm.borrow_mut() = String::new();
                s.changed();
                if let Some(wake) = &s.wake {
                    let _ = wake.send(());
                }
                apply_home(&ui, &s);
                apply_settings(&ui, &s);
                refresh_mosques_ui(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_athkar_reset(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let mut a = s.athkar.borrow_mut();
                // Two-step: this only opens the inline confirm.
                a.reset_confirm = true;
                a.dirty = true;
                drop(a);
                apply_home(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_athkar_reset_yes(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let mut a = s.athkar.borrow_mut();
                if let Some(storage) = &s.storage {
                    if let Err(e) = storage.reset_athkar_context(a.ctx.key(), &a.day) {
                        log::error!("athkar reset failed: {e}");
                    }
                }
                a.done.clear();
                a.reset_confirm = false;
                a.advance_at = None;
                a.just_completed = None;
                if a.screen == AthkarScreen::Complete {
                    a.screen = AthkarScreen::Session;
                }
                a.dirty = true;
                drop(a);
                apply_home(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_athkar_reset_no(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                s.athkar.borrow_mut().reset_confirm = false;
                s.athkar.borrow_mut().dirty = true;
                apply_home(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        // Start a set: pin the context, open the one-item session. The item
        // itself is derived (first incomplete) when the view builds.
        ui.on_athkar_start(move |key: SharedString| {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                if let Some(ctx) = Context::from_key(&key) {
                    let mut a = s.athkar.borrow_mut();
                    a.manual = true;
                    a.ctx = ctx;
                    a.loaded_ctx = None;
                    a.screen = AthkarScreen::Session;
                    a.just_completed = None;
                    a.advance_at = None;
                    a.reset_confirm = false;
                    a.dirty = true;
                    drop(a);
                    apply_home(&ui, &s);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_athkar_review(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let mut a = s.athkar.borrow_mut();
                a.screen = AthkarScreen::Review;
                a.advance_at = None;
                a.just_completed = None;
                a.dirty = true;
                drop(a);
                apply_home(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_athkar_review_all(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let mut a = s.athkar.borrow_mut();
                a.screen = AthkarScreen::Review;
                a.dirty = true;
                drop(a);
                apply_home(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_athkar_back(move || {
            if let Some(ui) = weak.upgrade() {
                let s = state_lock(&state);
                let mut a = s.athkar.borrow_mut();
                a.screen = AthkarScreen::Start;
                a.reset_confirm = false;
                a.advance_at = None;
                a.just_completed = None;
                a.dirty = true;
                drop(a);
                apply_home(&ui, &s);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_athkar_done(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_page("home".into());
            }
        });
        {
            let weak = ui.as_weak();
            let state = Arc::clone(state);
            // Home summary row: open the athkar page straight into that set.
            ui.on_athkar_open_set(move |key: SharedString| {
                if let Some(ui) = weak.upgrade() {
                    let s = state_lock(&state);
                    if let Some(ctx) = Context::from_key(&key) {
                        {
                            let mut a = s.athkar.borrow_mut();
                            a.manual = true;
                            a.ctx = ctx;
                            a.loaded_ctx = None;
                            a.screen = AthkarScreen::Session;
                            a.just_completed = None;
                            a.advance_at = None;
                            a.reset_confirm = false;
                            a.dirty = true;
                        }
                        ui.set_page("athkar".into());
                        apply_home(&ui, &s);
                    }
                }
            });
        }
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_search_city(move |query: SharedString| {
            let rows = city_rows(&query);
            if let Some(ui) = weak.upgrade() {
                ui.set_city_results(ModelRc::new(VecModel::from(rows)));
            }
            let _ = state;
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_select_city(move |name: SharedString| {
            let mut state = state_lock(&state);
            if let Some(location) = find_city(&name) {
                state.settings.location =
                    tawadu_core::settings::StoredLocation::from_location(&location);
                let mut args = fluent::FluentArgs::new();
                args.set("label", location.name.as_str());
                state.status = state
                    .i18n
                    .tr("phase5-home-location-set", Some(&args))
                    .unwrap_or_else(|| format!("Location set to {}.", location.name));
            }
            if let Some(ui) = weak.upgrade() {
                apply_home(&ui, &state);
                state.changed();
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_method(move |key: SharedString| {
            let mut state = state_lock(&state);
            if let Some(method) = decode::<Method>(&key) {
                state.settings.config.method = method;
            }
            if let Some(ui) = weak.upgrade() {
                apply_home(&ui, &state);
                state.changed();
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_madhab(move |key: SharedString| {
            let mut state = state_lock(&state);
            if let Some(madhab) = decode::<Madhab>(&key) {
                state.settings.config.madhab = madhab;
            }
            if let Some(ui) = weak.upgrade() {
                apply_home(&ui, &state);
                state.changed();
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_high_latitude(move |key: SharedString| {
            let mut state = state_lock(&state);
            if let Some(rule) = decode::<HighLatitudeRule>(&key) {
                state.settings.config.high_latitude_rule = rule;
            }
            if let Some(ui) = weak.upgrade() {
                apply_home(&ui, &state);
                state.changed();
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_rounding(move |key: SharedString| {
            let mut state = state_lock(&state);
            if let Some(rounding) = decode::<Rounding>(&key) {
                state.settings.config.rounding = rounding;
            }
            if let Some(ui) = weak.upgrade() {
                apply_home(&ui, &state);
                state.changed();
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_theme(move |key: SharedString| {
            let mut state = state_lock(&state);
            if let Some(theme) = decode::<Theme>(&key) {
                state.settings.theme = theme;
            }
            if let Some(ui) = weak.upgrade() {
                apply_theme(&ui, state.settings.theme);
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_language(move |key: SharedString| {
            let mut state = state_lock(&state);
            if let Some(language) = decode::<Language>(&key) {
                state.settings.language = language;
                state.i18n.set_locale(language.into());
                // The tray (tooltip + menu) is painted in the old language;
                // the 1 s tick in main() owns the platform icon, so flag it.
                state.tray_refresh.store(true, Ordering::SeqCst);
            }
            if let Some(ui) = weak.upgrade() {
                apply_settings(&ui, &state);
                apply_i18n(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_time_format(move |key: SharedString| {
            let format = match key.as_ref() {
                "24" => TimeFormat::Hour24,
                "12" => TimeFormat::Hour12,
                _ => return,
            };
            let mut state = state_lock(&state);
            state.settings.time_format = format;
            if let Some(ui) = weak.upgrade() {
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_pre_alert(move |minutes: i32| {
            let mut state = state_lock(&state);
            // Same 0..=60 window the stepper and the mosque offsets enforce —
            // a typed/out-of-contract value can never push a reminder past
            // the hour or negative.
            state.settings.pre_alert_minutes = minutes.clamp(0, 60) as u32;
            if let Some(ui) = weak.upgrade() {
                apply_home(&ui, &state);
                state.changed();
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    // Debounced save-on-change: every settings mutation marks the window via
    // state.changed(); this short tick drains it once 800 ms of quiet have
    // passed (worst-case latency 800 ms + one tick). The settings footer shows
    // "Saving…" while a write is pending and the result once it lands.
    // Main scope: dropping a Slint Timer stops it, so it must outlive ui.run().
}

pub(crate) fn wire_audio(ui: &MainWindow, state: &Arc<Mutex<AppState>>) {
    // ---- notification switches ----
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_notif_kind(move |key: SharedString, on: bool| {
            let mut state = state_lock(&state);
            if let Some(kind) = decode::<NotificationKind>(&key) {
                state.settings.notifications.set_enabled(kind, on);
            }
            if let Some(ui) = weak.upgrade() {
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_quiet_enabled(move |on: bool| {
            let mut state = state_lock(&state);
            state.settings.notifications.quiet_hours_enabled = on;
            if let Some(ui) = weak.upgrade() {
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_start_at_login(move |on: bool| {
            let mut state = state_lock(&state);
            state.settings.start_at_login = on;
            // Apply the registration immediately; the flag itself persists
            // through the debounced save-on-change like every other setting.
            autostart::set(on);
            if let Some(ui) = weak.upgrade() {
                apply_settings(&ui, &state);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_quiet_from(move |value: SharedString| {
            let mut state = state_lock(&state);
            apply_quiet_edit(&weak, &mut state, value.as_str(), true);
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_quiet_to(move |value: SharedString| {
            let mut state = state_lock(&state);
            apply_quiet_edit(&weak, &mut state, value.as_str(), false);
        });
    }

    // ---- audio callbacks ----
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_import_pack_file(move || {
            spawn_import(Arc::clone(&state), weak.clone(), false);
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_import_pack_folder(move || {
            spawn_import(Arc::clone(&state), weak.clone(), true);
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_preview_pack(move |id: SharedString| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let state = state_lock(&state);
            // One preview at a time: clicking the active card stops it.
            if ui.get_previewing_pack_id() == id {
                if let Some(engine) = &state.engine {
                    engine.stop();
                }
                ui.set_previewing_pack_id(SharedString::new());
                return;
            }
            let (Some(engine), Some(library)) = (&state.engine, &state.library) else {
                return;
            };
            let lib = library.lock().unwrap();
            // Preview plays THIS pack with the current trim/fade/volume —
            // exactly what the event will sound like (Prism §3).
            let mut audio = state.settings.audio.clone();
            let mode_override = audio
                .event_voices
                .get(routing::EVENT_ATHAN)
                .and_then(|voice| voice.mode_override);
            audio.event_voices.insert(
                routing::EVENT_ATHAN.into(),
                EventVoice {
                    pack: Some(id.to_string()),
                    mode_override,
                },
            );
            let Some(plan) = engine::plan_for_event(routing::EVENT_ATHAN, &audio, lib.packs())
            else {
                return;
            };
            let (label, label_ar) = state
                .i18n
                .tr_both("audio-preview", None)
                .unwrap_or_else(|| ("Preview".to_string(), "معاينة".to_string()));
            begin_playback(
                &state.playback,
                &state.playback_id,
                (label, label_ar),
                &plan,
                lib.packs(),
            );
            engine.play(PlayRequest {
                plan: plan.clone(),
                volume: state.settings.athan_volume,
                library_dir: lib.dir().to_path_buf(),
                cache_dir: lib.cache_root().to_path_buf(),
            });
            ui.set_previewing_pack_id(id.clone());
            // Auto-clear the Stop state when the preview's real probed
            // length is known; unknown length → the user stops it (honest).
            if let Some(ms) = preview_duration_ms(&plan, lib.packs()) {
                let weak = weak.clone();
                let id = id.to_string();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(ms + 300));
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = weak.upgrade() {
                            if ui.get_previewing_pack_id().as_str() == id {
                                ui.set_previewing_pack_id(SharedString::new());
                            }
                        }
                    });
                });
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_remove_pack(move |id: SharedString| {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state_lock(&state);
            let Some(library) = state.library.clone() else {
                return;
            };
            let name = library
                .lock()
                .unwrap()
                .packs()
                .iter()
                .find(|pack| pack.id == id.as_str())
                .map(|pack| pack.manifest.name.clone());
            let removed = library.lock().unwrap().remove(&id);
            match removed {
                Ok(true) => {
                    let name = name.unwrap_or_else(|| id.to_string());
                    // Never silent: assigned events fall back (routing),
                    // and the status line says so (Prism §3). The stale
                    // references are dropped here so a re-import on the
                    // same slug id cannot resurrect them (Sentinel N3);
                    // `changed()` below persists the cleanup.
                    let affected = forget_removed_pack(&mut state.settings.audio, id.as_str());
                    state.status = remove_status(&state.i18n, &name, affected);
                    if ui.get_previewing_pack_id() == id {
                        if let Some(engine) = &state.engine {
                            engine.stop();
                        }
                        ui.set_previewing_pack_id(SharedString::new());
                    }
                    state.changed();
                    apply_audio(&ui, &state);
                    ui.set_status_message(state.status.clone().into());
                }
                Ok(false) => {}
                Err(error) => {
                    {
                        let mut args = fluent::FluentArgs::new();
                        args.set("error", error.to_string());
                        state.status = state
                            .i18n
                            .tr("phase5-home-removed-failed", Some(&args))
                            .unwrap_or_else(|| format!("Could not remove: {error}"));
                    }
                    ui.set_status_message(state.status.clone().into());
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_show_attribution(move |_id: SharedString| {
            if let Some(ui) = weak.upgrade() {
                let state = state_lock(&state);
                apply_credits(&ui, &state);
                ui.set_page("credits".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_close_credits(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_page("settings".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_pick_event_voice(move |kind: SharedString, id: SharedString| {
            let mut state = state_lock(&state);
            set_event_voice(&mut state.settings.audio, &kind, &id);
            if let Some(ui) = weak.upgrade() {
                state.changed();
                apply_audio(&ui, &state);
                // No collapse / reflow: only the selected row and the detail's
                // selection/warning change in place (§5.5).
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_event_mode(move |kind: SharedString, mode: SharedString| {
            let mut state = state_lock(&state);
            if let Some(mode) = decode::<PlaybackMode>(&mode) {
                state
                    .settings
                    .audio
                    .event_voices
                    .entry(kind.to_string())
                    .or_default()
                    .mode_override = Some(mode);
            }
            if let Some(ui) = weak.upgrade() {
                state.changed();
                apply_audio(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_reset_event_mode(move |kind: SharedString| {
            let mut state = state_lock(&state);
            routing::reset_mode_override(&kind, &mut state.settings.audio);
            if let Some(ui) = weak.upgrade() {
                state.changed();
                apply_audio(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_toggle_event_expanded(move |kind: SharedString| {
            if let Some(ui) = weak.upgrade() {
                // Only one row expanded at a time (Prism §4).
                let next = if ui.get_expanded_event() == kind {
                    SharedString::new()
                } else {
                    kind
                };
                ui.set_expanded_event(next);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_audio_volume(move |value: i32| {
            let mut state = state_lock(&state);
            let value = value.clamp(0, 100);
            state.settings.athan_volume = value as f32 / 100.0;
            if let Some(engine) = &state.engine {
                engine.set_volume(state.settings.athan_volume);
            }
            if let Some(ui) = weak.upgrade() {
                ui.set_audio_volume(value);
                state.changed();
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_set_athan_trim(move |value: i32| {
            let mut state = state_lock(&state);
            state.settings.audio.athan_stop_after_s = value.clamp(0, 300) as u32;
            if let Some(ui) = weak.upgrade() {
                state.changed();
                apply_audio(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_dismiss_audio_message(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_audio_message(SharedString::new());
                ui.set_audio_message_ar(SharedString::new());
                ui.set_audio_message_arg(SharedString::new());
                ui.set_audio_message_ar_after(SharedString::new());
            }
        });
    }

    // ---- Sound page master-detail (Phase 6.5 phase 4) ----
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_open_sound(move || {
            if let Some(ui) = weak.upgrade() {
                let state = state_lock(&state);
                ui.set_sound_show_packs(false);
                ui.set_page("sound".into());
                apply_audio(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_sound_back(move || {
            if let Some(ui) = weak.upgrade() {
                // Back to Settings. The Sound content lives on its own page now,
                // so the settings pane opens on Appearance (a real section).
                ui.set_sound_show_packs(false);
                ui.set_settings_section("appearance".into());
                ui.set_page("settings".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_sound_select_event(move |kind: SharedString| {
            if let Some(ui) = weak.upgrade() {
                // Switching events stops a running preview — no stale audio
                // labelled as a different event.
                if ui.get_sound_previewing() {
                    stop_playback(&ui, &state);
                    ui.set_sound_previewing(false);
                }
                let state = state_lock(&state);
                *state.sound_event.borrow_mut() = kind.to_string();
                apply_audio(&ui, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_sound_preview(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let state = state_lock(&state);
            let (Some(engine), Some(library)) = (&state.engine, &state.library) else {
                return;
            };
            let kind = state.sound_event.borrow().clone();
            let lib = library.lock().unwrap();
            // The SAME resolution path the scheduler uses — a preview that
            // differs from reality would be a lie (§5.5).
            let Some(plan) = engine::plan_for_event(&kind, &state.settings.audio, lib.packs())
            else {
                ui.set_sound_previewing(false);
                return;
            };
            let (label, label_ar) = state
                .i18n
                .tr_both("audio-preview", None)
                .unwrap_or_else(|| ("Preview".to_string(), "معاينة".to_string()));
            begin_playback(
                &state.playback,
                &state.playback_id,
                (label, label_ar),
                &plan,
                lib.packs(),
            );
            engine.play(PlayRequest {
                plan: plan.clone(),
                volume: state.settings.athan_volume,
                library_dir: lib.dir().to_path_buf(),
                cache_dir: lib.cache_root().to_path_buf(),
            });
            ui.set_sound_previewing(true);
            // Clear the Stop state when the probed length ends; unknown length
            // → the user stops it (honest, same as the pack preview).
            if let Some(ms) = preview_duration_ms(&plan, lib.packs()) {
                let weak = weak.clone();
                let expected = kind.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(ms + 300));
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = weak.upgrade() {
                            if ui.get_sound_event() == expected.as_str() {
                                ui.set_sound_previewing(false);
                            }
                        }
                    });
                });
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = Arc::clone(state);
        ui.on_sound_stop(move || {
            if let Some(ui) = weak.upgrade() {
                stop_playback(&ui, &state);
                ui.set_sound_previewing(false);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(locale: i18n::Locale) -> i18n::I18n {
        let mut catalog = i18n::I18n::load().expect("catalogs load (build invariant)");
        catalog.set_locale(locale);
        catalog
    }

    #[test]
    fn coordinate_errors_render_one_script_in_both_locales() {
        let en = catalog(i18n::Locale::English);
        let ar = catalog(i18n::Locale::Arabic);
        assert_eq!(
            bounds_error(&en, "phase5-city-manual-error-lat", -90, 90, "fallback"),
            "Latitude must be between -90 and 90."
        );
        assert_eq!(
            bounds_error(&ar, "phase5-city-manual-error-lat", -90, 90, "fallback"),
            "يجب أن يكون خط العرض بين -90 و 90."
        );
        assert_eq!(
            bounds_error(&ar, "phase5-city-manual-error-lon", -180, 180, "fallback"),
            "يجب أن يكون خط الطول بين -180 و 180."
        );
        // The combined parse error names EACH bound with its own range.
        assert_eq!(
            both_bounds_error(&en),
            "Latitude must be between -90 and 90. Longitude must be between -180 and 180."
        );
        let both_ar = both_bounds_error(&ar);
        assert!(
            both_ar.contains("-90") && both_ar.contains("-180"),
            "each bound keeps its own range: {both_ar:?}"
        );
        assert!(
            !both_ar.chars().any(|c| c.is_ascii_alphabetic()),
            "Arabic copy carries no Latin letters: {both_ar:?}"
        );
    }

    #[test]
    fn quiet_rejection_copy_is_localized() {
        assert_eq!(
            quiet_invalid_text(&catalog(i18n::Locale::English)),
            "Use a time like 22:00 or 10:00 PM."
        );
        assert_eq!(
            quiet_invalid_text(&catalog(i18n::Locale::Arabic)),
            "استخدم وقتاً مثل 22:00 أو 10:00 م."
        );
    }

    #[test]
    fn mosque_errors_are_localized() {
        let ar = catalog(i18n::Locale::Arabic);
        let not_found = ar
            .tr("phase5-mosque-not-found", None)
            .expect("phase5-mosque-not-found is catalogued");
        assert!(
            !not_found.chars().any(|c| c.is_ascii_alphabetic()),
            "Arabic mosque error carries Latin letters: {not_found:?}"
        );
        let unavailable = ar
            .tr("phase5-home-save-unavailable", None)
            .expect("phase5-home-save-unavailable is catalogued");
        assert_eq!(unavailable, "الحفظ غير متاح");
    }
}
