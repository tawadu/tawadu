//! Hijri/Gregorian calendar view builder.

use crate::*;

/// Render the calendar month: dual numbering (both engine values), today
/// anchor, engine-bound navigation (Umm al-Qura table 1343–1500 AH — never
/// an extrapolated guess), selected-day times with the same —/estimated
/// honesty rules, and the Ramadan banner state (Prism §6, Quill §4.4).
pub(crate) fn build_calendar(
    ui: &MainWindow,
    state: &AppState,
    location: &tawadu_core::locations::Location,
) {
    let today = location.local(now()).date_naive();
    let cal = state.calendar.borrow();
    let first = cal.anchor.with_day(1).unwrap_or(today);
    let start = first - chrono::Duration::days(i64::from(first.weekday().num_days_from_monday()));
    let mut days = Vec::with_capacity(42);
    for i in 0..42 {
        let d = start + chrono::Duration::days(i);
        let h = from_gregorian(d);
        days.push(CalendarDay {
            iso: d.format("%Y-%m-%d").to_string().into(),
            gregorian: d.day() as i32,
            hijri: h.map(|x| i32::from(x.day)).unwrap_or(0),
            in_month: d.month() == first.month() && d.year() == first.year(),
            is_today: d == today,
            is_ramadan: h.map(|x| x.is_ramadan()).unwrap_or(false),
            in_table: h.map(|x| x.in_table()).unwrap_or(false),
        });
    }
    ui.set_calendar_days(ModelRc::new(VecModel::from(days)));
    // N8: month names come from the engine's own table (Quill §7 single
    // source), never from a second copy in the app.
    ui.set_calendar_month_label(
        format!(
            "{} {}",
            tawadu_core::hijri::gregorian_month_name_en(first),
            first.format("%Y")
        )
        .into(),
    );
    let mid_h = from_gregorian(first + chrono::Duration::days(14));
    ui.set_calendar_month_label_ar(
        mid_h
            .map(|h| format!("{} {}", h.month_name_ar(), h.year))
            .unwrap_or_default()
            .into(),
    );

    // Engine bounds: the published table's first/last Gregorian days. If the
    // engine cannot supply them, fail soft — disable both directions rather
    // than invent a bound (Quill §2.6: no typed-in dates).
    let bound_first = HijriDate::new(TABLE_FIRST_YEAR, 1, 1).and_then(|h| h.to_gregorian());
    let bound_last = HijriDate::new(TABLE_LAST_YEAR, 12, 1).and_then(|h| {
        let len = i64::from(h.month_len());
        h.to_gregorian()
            .map(|g| g + chrono::Duration::days(len - 1))
    });
    let (prev_enabled, next_enabled) = match (bound_first, bound_last) {
        (Some(f), Some(l)) => (
            first > f.with_day(1).unwrap_or(f),
            first < l.with_day(1).unwrap_or(l),
        ),
        _ => (false, false),
    };
    ui.set_calendar_prev_enabled(prev_enabled);
    ui.set_calendar_next_enabled(next_enabled);
    let note = if !next_enabled {
        bound_last
            .map(|l| {
                let bound = format!(
                    "{} {}",
                    tawadu_core::hijri::gregorian_month_name_en(l),
                    l.format("%Y")
                );
                let mut args = fluent::FluentArgs::new();
                args.set("bound", bound.as_str());
                state
                    .i18n
                    .tr("phase5-cal-nav-disabled", Some(&args))
                    .unwrap_or_else(|| format!("Dates unavailable beyond {bound}"))
            })
            .unwrap_or_default()
    } else if !prev_enabled {
        bound_first
            .map(|f| {
                let bound = format!(
                    "{} {}",
                    tawadu_core::hijri::gregorian_month_name_en(f),
                    f.format("%Y")
                );
                let mut args = fluent::FluentArgs::new();
                args.set("bound", bound.as_str());
                state
                    .i18n
                    .tr("phase5-cal-nav-disabled-before", Some(&args))
                    .unwrap_or_else(|| format!("Dates unavailable before {bound}"))
            })
            .unwrap_or_default()
    } else {
        String::new()
    };
    ui.set_hijri_range_note(note.into());

    // Selected day: five times, same honesty rules as the Today panel.
    let sel = cal.selected.unwrap_or(today);
    let times = prayer::compute(sel, location.coordinates, &state.settings.config);
    let prov = provenance(sel, location.coordinates, &state.settings.config);
    let strip: Vec<DayTime> = [
        (Prayer::Fajr, prov.fajr),
        (Prayer::Dhuhr, prov.dhuhr),
        (Prayer::Asr, prov.asr),
        (Prayer::Maghrib, prov.maghrib),
        (Prayer::Isha, prov.isha),
    ]
    .iter()
    .map(|(p, src)| {
        let t = times.time(*p);
        DayTime {
            name: p.name_en().into(),
            name_ar: p.name_ar().into(),
            time: t
                .map(|i| {
                    hhmm(
                        location,
                        i,
                        state.settings.time_format,
                        state.settings.language == Language::Arabic,
                    )
                })
                .unwrap_or_else(|| "\u{2014}".to_string())
                .into(),
            estimated: *src == TimeSource::Rule,
            is_none: t.is_none(),
        }
    })
    .collect();
    ui.set_selected_day_times(ModelRc::new(VecModel::from(strip)));
    let day_strip = state
        .i18n
        .tr("phase5-cal-day-strip", None)
        .unwrap_or_else(|| "Times for this day".to_string());
    ui.set_selected_day_strip(day_strip.into());
    ui.set_selected_day_date(sel.format("%a %d %b %Y").to_string().into());

    // Ramadan banner: offer during Ramadan when off; gentle end notice.
    let cur_ramadan = from_gregorian(today)
        .map(|h| h.is_ramadan())
        .unwrap_or(false);
    let banner = if cur_ramadan && !state.settings.ramadan_mode {
        1
    } else if state.settings.ramadan_mode && !cur_ramadan {
        2
    } else {
        0
    };
    ui.set_ramadan_month(cur_ramadan);
    ui.set_ramadan_banner(banner);
    ui.set_ramadan_mode(state.settings.ramadan_mode);
    ui.set_ramadan_confirm(*state.ramadan_confirm.borrow() as i32);
    ui.set_calendar_primary(
        if state.settings.calendar_hijri_primary {
            "hijri"
        } else {
            "greg"
        }
        .into(),
    );
}
