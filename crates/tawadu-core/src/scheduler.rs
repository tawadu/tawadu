//! Builds the day's event timeline — prayers, iqamah offsets, athkar windows and
//! pre-alerts — and answers "what happens next?".
//!
//! Recompute on: start-up, location/method change, settings change, system clock
//! change, wake from sleep, and every midnight.

use crate::prayer::{Prayer, PrayerTimes};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

/// What kind of thing happens at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    Prayer,
    Iqamah,
    AthkarWindow,
    PreAlert,
}

impl EventKind {
    /// Order when two events share a timestamp.
    pub fn priority(self) -> u8 {
        match self {
            EventKind::PreAlert => 0,
            EventKind::Prayer => 1,
            EventKind::Iqamah => 2,
            EventKind::AthkarWindow => 3,
        }
    }

    /// Stable key for logs.
    pub fn key(self) -> &'static str {
        match self {
            EventKind::PreAlert => "pre_alert",
            EventKind::Prayer => "prayer",
            EventKind::Iqamah => "iqamah",
            EventKind::AthkarWindow => "athkar_window",
        }
    }
}

/// One thing that happens at a moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub kind: EventKind,
    pub label: &'static str,
    pub at: DateTime<Utc>,
}

/// Iqamah offsets in minutes after each prayer's adhan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IqamahOffsets {
    pub fajr: i64,
    pub dhuhr: i64,
    pub asr: i64,
    pub maghrib: i64,
    pub isha: i64,
}

impl IqamahOffsets {
    /// True when at least one prayer has a separate iqamah time. `0` means
    /// "no separate iqamah for this prayer" — never a silent zero offset.
    pub fn has_any(&self) -> bool {
        self.fajr > 0 || self.dhuhr > 0 || self.asr > 0 || self.maghrib > 0 || self.isha > 0
    }

    /// Offset for a prayer, or `None` for sunrise/qiyam.
    pub fn for_prayer(&self, prayer: Prayer) -> Option<i64> {
        match prayer {
            Prayer::Fajr => Some(self.fajr),
            Prayer::Dhuhr => Some(self.dhuhr),
            Prayer::Asr => Some(self.asr),
            Prayer::Maghrib => Some(self.maghrib),
            Prayer::Isha => Some(self.isha),
            Prayer::Sunrise | Prayer::Qiyam => None,
        }
    }
}

const OBLIGATORY: [Prayer; 5] = [
    Prayer::Fajr,
    Prayer::Dhuhr,
    Prayer::Asr,
    Prayer::Maghrib,
    Prayer::Isha,
];

/// A day's worth of ordered events.
#[derive(Debug, Clone, PartialEq)]
pub struct Timeline {
    pub times: PrayerTimes,
    pub events: Vec<Event>,
}

/// Build the timeline for one computed day.
pub fn build(times: PrayerTimes, iqamah: &IqamahOffsets, pre_alert_minutes: u32) -> Timeline {
    let mut events = Vec::new();

    for prayer in OBLIGATORY {
        let Some(at) = times.time(prayer) else {
            continue;
        };

        if pre_alert_minutes > 0 {
            events.push(Event {
                kind: EventKind::PreAlert,
                label: prayer.name_en(),
                at: at - Duration::minutes(i64::from(pre_alert_minutes)),
            });
        }

        events.push(Event {
            kind: EventKind::Prayer,
            label: prayer.name_en(),
            at,
        });

        if let Some(offset) = iqamah.for_prayer(prayer) {
            if offset > 0 {
                events.push(Event {
                    kind: EventKind::Iqamah,
                    label: prayer.name_en(),
                    at: at + Duration::minutes(offset),
                });
            }
        }
    }

    // ONE table drives the athkar windows: see athkar::WINDOWS. Every context
    // (Morning, AfterPrayer, Evening, Sleep) has exactly one event.
    for rule in crate::athkar::WINDOWS {
        if let Some(at) = times.time(rule.anchor) {
            events.push(Event {
                kind: EventKind::AthkarWindow,
                label: rule.context.label(),
                at: at + Duration::minutes(rule.offset_minutes),
            });
        }
    }

    events.sort_by(|a, b| {
        a.at.cmp(&b.at)
            .then_with(|| a.kind.priority().cmp(&b.kind.priority()))
    });

    Timeline { times, events }
}

/// Filter due events down to those not yet announced, consulting the ledger
/// by EXACT identity (kind + prayer + scheduled instant). A restart
/// recomputes the same instant → dedupe holds; a schedule shifted by a
/// method/location change is a NEW identity → never suppressed; a sleep jump
/// across several due events misses nothing. Fail open: a ledger read error
/// must report "not fired", never silence an alert.
pub fn fireable(due: Vec<Event>, mut is_fired: impl FnMut(&Event) -> bool) -> Vec<Event> {
    due.into_iter().filter(|event| !is_fired(event)).collect()
}

impl Timeline {
    /// The first event strictly after `now`.
    pub fn next_after(&self, now: DateTime<Utc>) -> Option<&Event> {
        self.events.iter().find(|event| event.at > now)
    }

    /// Every event that became due in `(after, now]`, in order, provided it is not
    /// older than `tolerance`.
    ///
    /// `next_after` only looks forward, so a machine that slept past several events
    /// would hide all but the one the scheduler was waiting on — and that one is
    /// often the *pre-alert*, leaving the athan itself unannounced. The scheduler
    /// sweeps this range after every wake instead of advancing by `next_after`.
    pub fn due(&self, after: DateTime<Utc>, now: DateTime<Utc>, tolerance: Duration) -> Vec<Event> {
        self.events
            .iter()
            .filter(|event| event.at > after && event.at <= now)
            .filter(|event| now.signed_duration_since(event.at) <= tolerance)
            .cloned()
            .collect()
    }

    /// Only the prayer events, in order.
    pub fn prayers(&self) -> impl Iterator<Item = &Event> {
        self.events
            .iter()
            .filter(|event| event.kind == EventKind::Prayer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prayer::{compute, Coordinates, PrayerConfig};
    use chrono::{NaiveDate, NaiveTime, TimeZone};

    fn timeline() -> Timeline {
        let date = NaiveDate::from_ymd_opt(2026, 11, 17).unwrap();
        let times = compute(
            date,
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        build(
            times,
            &IqamahOffsets {
                fajr: 20,
                dhuhr: 18,
                asr: 14,
                maghrib: 8,
                isha: 16,
            },
            10,
        )
    }

    #[test]
    fn events_are_sorted_chronologically() {
        let t = timeline();
        for pair in t.events.windows(2) {
            assert!(pair[0].at <= pair[1].at, "events must be ordered");
        }
    }

    #[test]
    fn contains_five_prayers() {
        assert_eq!(timeline().prayers().count(), 5);
    }

    #[test]
    fn iqamah_is_offset_from_the_prayer() {
        let t = timeline();
        let dhuhr = t
            .prayers()
            .find(|e| e.label == "Dhuhr")
            .expect("dhuhr event");
        let iqamah = t
            .events
            .iter()
            .find(|e| e.kind == EventKind::Iqamah && e.label == "Dhuhr")
            .expect("dhuhr iqamah");
        assert_eq!((iqamah.at - dhuhr.at).num_minutes(), 18);
    }

    #[test]
    fn has_any_is_true_only_with_a_nonzero_offset() {
        let zero = IqamahOffsets::default();
        assert!(!zero.has_any());
        let mut some = zero;
        some.isha = 5;
        assert!(some.has_any());
    }

    #[test]
    fn pre_alert_precedes_the_prayer() {
        let t = timeline();
        let fajr = t.prayers().find(|e| e.label == "Fajr").unwrap();
        let alert = t
            .events
            .iter()
            .find(|e| e.kind == EventKind::PreAlert && e.label == "Fajr")
            .unwrap();
        assert_eq!((fajr.at - alert.at).num_minutes(), 10);
    }

    #[test]
    fn next_after_picks_the_earliest_future_event() {
        let t = timeline();
        // 2026-11-17 01:30 UTC: before the Fajr pre-alert (01:39) and Fajr (01:49).
        let now = Utc.with_ymd_and_hms(2026, 11, 17, 1, 30, 0).unwrap();
        let next = t.next_after(now).expect("an event");
        assert_eq!(next.kind, EventKind::PreAlert);
        assert_eq!(next.label, "Fajr");
    }

    #[test]
    fn athkar_windows_are_present() {
        let t = timeline();
        let labels: Vec<_> = t
            .events
            .iter()
            .filter(|e| e.kind == EventKind::AthkarWindow)
            .map(|e| e.label)
            .collect();
        assert_eq!(
            labels,
            [
                "Morning athkar",
                "After-prayer athkar",
                "Evening athkar",
                "Sleep athkar"
            ],
            "every context has a scheduled window, in day order"
        );
    }

    #[test]
    fn athkar_window_event_matches_its_own_active_context_span() {
        // The scheduler's window instant must fall INSIDE the span that
        // active_context() returns for that same context — one source of
        // truth, checked end to end on a fixed day (Riyadh = UTC+3).
        use crate::athkar::{active_context, Context, ContextTimes, WINDOWS};
        let t = timeline();
        let at_of = |prayer: crate::prayer::Prayer| -> NaiveTime {
            (t.times.time(prayer).expect("prayer defined") + Duration::hours(3)).time()
        };
        let ctx_times = ContextTimes {
            fajr: at_of(crate::prayer::Prayer::Fajr),
            dhuhr: at_of(crate::prayer::Prayer::Dhuhr),
            asr: at_of(crate::prayer::Prayer::Asr),
            isha: at_of(crate::prayer::Prayer::Isha),
        };
        let mut seen: Vec<Context> = Vec::new();
        for rule in WINDOWS {
            let fire = at_of(rule.anchor) + Duration::minutes(rule.offset_minutes);
            assert_eq!(
                active_context(fire, &ctx_times),
                rule.context,
                "the {:?} window notification must land in its own span",
                rule.context
            );
            seen.push(rule.context);
        }
        seen.sort_by_key(|c| c.key());
        seen.dedup();
        assert_eq!(seen.len(), Context::ALL.len(), "one window per context");
    }

    #[test]
    fn due_finds_the_athan_that_slept_through_the_pre_alert() {
        // Asleep across the Fajr pre-alert (01:39) and Fajr (01:49), awake at 01:50.
        // The pre-alert is ~11 min stale and must be dropped; the athan is 1 min
        // late and must still fire. `next_after` alone would drop both.
        let t = timeline();
        let after = Utc.with_ymd_and_hms(2026, 11, 17, 1, 38, 0).unwrap();
        let now = Utc.with_ymd_and_hms(2026, 11, 17, 1, 50, 0).unwrap();
        let fired = t.due(after, now, chrono::Duration::seconds(120));
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].kind, EventKind::Prayer);
        assert_eq!(fired[0].label, "Fajr");
    }

    #[test]
    fn due_is_empty_when_nothing_has_passed() {
        let t = timeline();
        let at = Utc.with_ymd_and_hms(2026, 11, 17, 1, 30, 0).unwrap();
        assert!(t.due(at, at, chrono::Duration::seconds(120)).is_empty());
    }

    #[test]
    fn due_keeps_every_event_within_tolerance_in_order() {
        let t = timeline();
        let after = Utc.with_ymd_and_hms(2026, 11, 17, 1, 30, 0).unwrap();
        // 01:49:30 is after the Fajr pre-alert (01:39) but the pre-alert is stale.
        let now = Utc.with_ymd_and_hms(2026, 11, 17, 1, 49, 30).unwrap();
        let fired = t.due(after, now, chrono::Duration::seconds(120));
        let labels: Vec<_> = fired.iter().map(|e| e.label).collect();
        assert_eq!(labels, ["Fajr"]);
    }

    #[test]
    fn zero_offset_omits_iqamah() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 17).unwrap();
        let times = compute(
            date,
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        let t = build(times, &IqamahOffsets::default(), 0);
        assert_eq!(
            t.events
                .iter()
                .filter(|e| e.kind == EventKind::Iqamah)
                .count(),
            0
        );
        assert_eq!(
            t.events
                .iter()
                .filter(|e| e.kind == EventKind::PreAlert)
                .count(),
            0
        );
    }

    fn fajr_events() -> Vec<Event> {
        let at = |s: &str| DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc);
        vec![
            Event {
                kind: EventKind::PreAlert,
                label: "Fajr",
                at: at("2026-11-19T01:41:00Z"),
            },
            Event {
                kind: EventKind::Prayer,
                label: "Fajr",
                at: at("2026-11-19T01:51:00Z"),
            },
            Event {
                kind: EventKind::Iqamah,
                label: "Fajr",
                at: at("2026-11-19T02:01:00Z"),
            },
        ]
    }

    #[test]
    fn fireable_skips_only_the_already_fired_identity() {
        let events = fajr_events();
        let pre = events[0].at;
        // Restart boundary: the ledger holds this EXACT instant -> skip.
        let kept = fireable(events, |e| e.kind == EventKind::PreAlert && e.at == pre);
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0].kind, EventKind::Prayer);
        assert_eq!(kept[1].kind, EventKind::Iqamah);
    }

    #[test]
    fn fireable_sleep_jump_misses_nothing_due() {
        // A sleep jump makes several events due at once; only the identities
        // already announced are filtered — every other due event survives.
        let events = fajr_events();
        let pre = events[0].at;
        let prayer = events[1].at;
        let kept = fireable(events, |e| {
            (e.kind == EventKind::PreAlert && e.at == pre)
                || (e.kind == EventKind::Prayer && e.at == prayer)
        });
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].kind, EventKind::Iqamah);
        // Nothing recorded: everything due stays due.
        let all = fireable(fajr_events(), |_| false);
        assert_eq!(all.len(), 3);
    }

    #[test]
    fn fireable_schedule_shift_keeps_the_shifted_event() {
        // Same kind+prayer, EARLIER recomputed instant: a new identity.
        let mut events = fajr_events();
        let stored = events[0].at;
        events[0].at = stored - Duration::minutes(2);
        let kept = fireable(events, |e| e.kind == EventKind::PreAlert && e.at == stored);
        assert_eq!(kept.len(), 3, "the shifted pre-alert must still fire");
    }
}
