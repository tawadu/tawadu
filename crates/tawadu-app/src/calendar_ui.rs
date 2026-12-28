//! Hijri/Gregorian calendar view builder.

use crate::*;

/// Compact weekday keys, Monday first (`chrono::Weekday::num_days_from_monday`).
const WEEKDAY_KEYS: [&str; 7] = [
    "phase5-date-weekday-mon",
    "phase5-date-weekday-tue",
    "phase5-date-weekday-wed",
    "phase5-date-weekday-thu",
    "phase5-date-weekday-fri",
    "phase5-date-weekday-sat",
    "phase5-date-weekday-sun",
];
/// English fallbacks (the catalog's own EN values) for an unresolvable key.
const WEEKDAY_FALLBACK: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTH_FALLBACK: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A compact Gregorian date in the active script: "Sun 29 Dec 2026" in
/// English, "الأحد 29 ديسمبر 2026" in Arabic. `chrono`'s `%a`/`%b` are
/// English-only, so the weekday and month come from the catalog (§4.10) —
/// the Arabic UI never shows an English weekday. `with_year` adds the year
/// (the calendar's selected-day header); the reminders preview shows only
/// weekday + day.
pub(crate) fn localized_date(catalog: &i18n::I18n, date: NaiveDate, with_year: bool) -> String {
    let weekday = date.weekday().num_days_from_monday() as usize;
    let month = date.month() as usize; // 1..=12
    let weekday_name = catalog
        .tr(WEEKDAY_KEYS[weekday], None)
        .unwrap_or_else(|| WEEKDAY_FALLBACK[weekday].to_string());
    let month_name = catalog
        .tr(&format!("phase5-date-month-{month:02}"), None)
        .unwrap_or_else(|| MONTH_FALLBACK[month - 1].to_string());
    if with_year {
        format!("{weekday_name} {} {month_name} {}", date.day(), date.year())
    } else {
        format!("{weekday_name} {} {month_name}", date.day())
    }
}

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
    let times = prayer::compute_local(sel, location, &state.settings.config);
    let prov = prayer::provenance_local_from(&times, sel, location, &state.settings.config);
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
    ui.set_selected_day_date(localized_date(&state.i18n, sel, true).into());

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

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(locale: i18n::Locale) -> i18n::I18n {
        let mut catalog = i18n::I18n::load().expect("catalogs load (build invariant)");
        catalog.set_locale(locale);
        catalog
    }

    #[test]
    fn localized_date_never_uses_chrono_english_in_arabic() {
        // 2026-12-29 is a Tuesday.
        let date = NaiveDate::from_ymd_opt(2026, 12, 29).expect("valid date");
        assert_eq!(
            localized_date(&catalog(i18n::Locale::English), date, true),
            "Tue 29 Dec 2026"
        );
        assert_eq!(
            localized_date(&catalog(i18n::Locale::English), date, false),
            "Tue 29 Dec"
        );
        assert_eq!(
            localized_date(&catalog(i18n::Locale::Arabic), date, true),
            "الثلاثاء 29 ديسمبر 2026"
        );
        assert_eq!(
            localized_date(&catalog(i18n::Locale::Arabic), date, false),
            "الثلاثاء 29 ديسمبر"
        );
    }

    #[test]
    fn every_weekday_and_month_resolves_in_both_locales() {
        let ar = catalog(i18n::Locale::Arabic);
        let en = catalog(i18n::Locale::English);
        // Monday-first week covers all seven weekday keys.
        let monday = NaiveDate::from_ymd_opt(2026, 1, 5).expect("valid date");
        for offset in 0..7 {
            let date = monday + chrono::Duration::days(offset);
            let ar_text = localized_date(&ar, date, true);
            assert!(
                !ar_text.chars().any(|c| c.is_ascii_alphabetic()),
                "Arabic date carries Latin letters: {ar_text:?}"
            );
            assert!(
                !localized_date(&en, date, true).is_empty(),
                "English date is empty for {date}"
            );
        }
        // The first of every month covers all twelve month keys.
        for month in 1..=12 {
            let date = NaiveDate::from_ymd_opt(2026, month, 1).expect("valid date");
            let ar_text = localized_date(&ar, date, false);
            assert!(
                !ar_text.chars().any(|c| c.is_ascii_alphabetic()),
                "Arabic date carries Latin letters: {ar_text:?}"
            );
        }
    }
}
