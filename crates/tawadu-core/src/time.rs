//! Time-of-day formatting and parsing at the edge.
//!
//! Prayer computation always works in UTC or naive civil time; the user's
//! clock convention is a display concern only. Keeping the formatter in core
//! makes the 12-hour cases (midnight, noon, Arabic markers) testable without
//! a window, a locale dependency, or a clipboard.

use chrono::{NaiveTime, Timelike};

use crate::settings::TimeFormat;

/// Format a local time for display.
///
/// 24-hour stays `HH:MM` zero-padded. 12-hour is `h:mm AM/PM` with no
/// leading zero on the hour, as requested; Arabic uses `ص`/`م` instead of
/// Latin AM/PM. The countdown is a duration and must not come through here.
pub fn format_time(time: NaiveTime, format: TimeFormat, ar: bool) -> String {
    match format {
        TimeFormat::Hour24 => time.format("%H:%M").to_string(),
        TimeFormat::Hour12 => {
            let (hour, marker) = match time.hour() {
                0 => (12, if ar { "ص" } else { "AM" }),
                1..=11 => (time.hour(), if ar { "ص" } else { "AM" }),
                12 => (12, if ar { "م" } else { "PM" }),
                _ => (time.hour() - 12, if ar { "م" } else { "PM" }),
            };
            format!("{hour}:{:02} {marker}", time.minute())
        }
    }
}

fn arabic_digits_to_ascii(input: &str) -> String {
    input
        .chars()
        .map(|ch| match ch {
            '٠'..='٩' => (ch as u32 - '٠' as u32).to_string(),
            '۰'..='۹' => (ch as u32 - '۰' as u32).to_string(),
            other => other.to_string(),
        })
        .collect()
}

fn parse_hour_minute(body: &str, hour12: bool, marker: Option<&str>) -> Option<NaiveTime> {
    let mut parts = body.split(':');
    let hour: u32 = parts.next()?.parse().ok()?;
    let minute: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || minute > 59 {
        return None;
    }
    let hour = match (hour12, marker) {
        (true, Some(marker)) => {
            if hour > 12 {
                return None;
            }
            let am = marker.eq_ignore_ascii_case("am") || marker == "ص" || marker == "صا";
            let pm = marker.eq_ignore_ascii_case("pm") || marker == "م";
            if am && !pm {
                hour % 12
            } else if pm && !am {
                if hour.is_multiple_of(12) {
                    12
                } else {
                    12 + hour % 12
                }
            } else {
                return None;
            }
        }
        (true, None) => match hour {
            // Unmarked 12-hour hours 0..=11 read literally; 13..=23 are the
            // unambiguous 24-hour form. A bare "12:30" is ambiguous (noon or
            // midnight?) — return None rather than silently picking 00:30.
            12 => return None,
            0..=11 => hour,
            13..=23 => hour,
            _ => return None,
        },
        (false, _) => hour,
    };
    if hour > 23 {
        return None;
    }
    NaiveTime::from_hms_opt(hour, minute, 0)
}

/// Parse a quiet-hours boundary. Accepts the app's displayed format plus the
/// unambiguous 24-hour form (`HH:MM`) even when 12-hour is selected, so a
/// pasted time is not silently rejected.
pub fn parse_time(input: &str, format: TimeFormat, _ar: bool) -> Option<NaiveTime> {
    let trimmed = arabic_digits_to_ascii(input).trim().to_string();
    if trimmed.is_empty() {
        return None;
    }

    // Pull a trailing English or Arabic marker out if present.
    let (body, marker) = {
        let lower = trimmed.to_ascii_lowercase();
        let english = if lower.ends_with("am") || lower.ends_with("pm") {
            Some(&trimmed[trimmed.len() - 2..])
        } else {
            None
        };
        let arabic = if trimmed.ends_with("صا") {
            Some("صا")
        } else if trimmed.ends_with('ص') || trimmed.ends_with('م') {
            Some(if trimmed.ends_with('م') { "م" } else { "ص" })
        } else {
            None
        };
        let marker = english.or(arabic);
        let body = match marker {
            Some(m) => trimmed[..trimmed.len() - m.len()].trim_end(),
            None => trimmed.as_str(),
        };
        (body, marker)
    };

    let hour12 = matches!(format, TimeFormat::Hour12) || marker.is_some();
    parse_hour_minute(body, hour12, marker)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(hour: u32, minute: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(hour, minute, 0).unwrap()
    }

    #[test]
    fn twenty_four_hour_is_zero_padded() {
        assert_eq!(format_time(t(0, 5), TimeFormat::Hour24, false), "00:05");
        assert_eq!(format_time(t(9, 5), TimeFormat::Hour24, false), "09:05");
        assert_eq!(format_time(t(23, 59), TimeFormat::Hour24, false), "23:59");
    }

    #[test]
    fn twelve_hour_omits_leading_zero_and_handles_midnight_noon() {
        assert_eq!(format_time(t(0, 5), TimeFormat::Hour12, false), "12:05 AM");
        assert_eq!(format_time(t(9, 5), TimeFormat::Hour12, false), "9:05 AM");
        assert_eq!(format_time(t(12, 0), TimeFormat::Hour12, false), "12:00 PM");
        assert_eq!(format_time(t(13, 5), TimeFormat::Hour12, false), "1:05 PM");
        assert_eq!(
            format_time(t(23, 59), TimeFormat::Hour12, false),
            "11:59 PM"
        );
    }

    #[test]
    fn twelve_hour_uses_localized_arabic_markers() {
        assert_eq!(format_time(t(0, 5), TimeFormat::Hour12, true), "12:05 ص");
        assert_eq!(format_time(t(9, 5), TimeFormat::Hour12, true), "9:05 ص");
        assert_eq!(format_time(t(12, 0), TimeFormat::Hour12, true), "12:00 م");
        assert_eq!(format_time(t(13, 5), TimeFormat::Hour12, true), "1:05 م");
    }

    #[test]
    fn parses_displayed_forms() {
        assert_eq!(
            parse_time("12:05 AM", TimeFormat::Hour12, false),
            Some(t(0, 5))
        );
        assert_eq!(
            parse_time("1:05 pm", TimeFormat::Hour12, false),
            Some(t(13, 5))
        );
        assert_eq!(
            parse_time("9:05 ص", TimeFormat::Hour12, true),
            Some(t(9, 5))
        );
        assert_eq!(
            parse_time("12:00 م", TimeFormat::Hour12, true),
            Some(t(12, 0))
        );
        assert_eq!(
            parse_time("13:05", TimeFormat::Hour12, false),
            Some(t(13, 5))
        );
        assert_eq!(
            parse_time("٢٣:٥٩", TimeFormat::Hour24, false),
            Some(t(23, 59))
        );
    }

    #[test]
    fn unmarked_twelve_is_ambiguous_and_rejected() {
        // "12:30" with no AM/PM marker could be noon or midnight: never guess.
        assert_eq!(parse_time("12:30", TimeFormat::Hour12, false), None);
        assert_eq!(parse_time("12:30", TimeFormat::Hour12, true), None);
        // With a marker it is unambiguous, and 24-hour mode reads it as noon.
        assert_eq!(
            parse_time("12:30 am", TimeFormat::Hour12, false),
            Some(t(0, 30))
        );
        assert_eq!(
            parse_time("12:30 pm", TimeFormat::Hour12, false),
            Some(t(12, 30))
        );
        assert_eq!(
            parse_time("12:30", TimeFormat::Hour24, false),
            Some(t(12, 30))
        );
        assert_eq!(
            parse_time("0:30", TimeFormat::Hour12, false),
            Some(t(0, 30))
        );
    }

    #[test]
    fn rejects_invalid_boundaries() {
        assert_eq!(parse_time("", TimeFormat::Hour24, false), None);
        assert_eq!(parse_time("24:00", TimeFormat::Hour24, false), None);
        assert_eq!(parse_time("12:60", TimeFormat::Hour12, false), None);
        assert_eq!(parse_time("13:05 PM", TimeFormat::Hour24, false), None);
    }
}
