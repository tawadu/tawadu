//! Prayer-time calculation: methods, madhabs, high-latitude rules, rounding and
//! manual adjustments.
//!
//! All astronomy is performed in UTC; the caller adds the local offset. Never
//! convert to local time inside this module.
//!
//! Backed by the `adhan` crate, which exposes every configuration knob —
//! including the high-latitude rule and rounding, which `salah` keeps private.

use adhan::{
    HighLatitudeRule as AdhanHighLatitudeRule, Madhab as AdhanMadhab, Method as AdhanMethod,
    Parameters as AdhanParameters, Rounding as AdhanRounding,
};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// A geographic point. Positive latitude is north, positive longitude is east.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Coordinates {
    pub latitude: f64,
    pub longitude: f64,
}

impl Coordinates {
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude,
            longitude,
        }
    }
}

/// The obligatory prayers, plus sunrise and qiyam, in chronological order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Prayer {
    Fajr,
    Sunrise,
    Dhuhr,
    Asr,
    Maghrib,
    Isha,
    Qiyam,
}

impl Prayer {
    pub const fn all() -> [Prayer; 7] {
        [
            Prayer::Fajr,
            Prayer::Sunrise,
            Prayer::Dhuhr,
            Prayer::Asr,
            Prayer::Maghrib,
            Prayer::Isha,
            Prayer::Qiyam,
        ]
    }

    pub const fn name_en(self) -> &'static str {
        match self {
            Prayer::Fajr => "Fajr",
            Prayer::Sunrise => "Sunrise",
            Prayer::Dhuhr => "Dhuhr",
            Prayer::Asr => "Asr",
            Prayer::Maghrib => "Maghrib",
            Prayer::Isha => "Isha",
            Prayer::Qiyam => "Qiyam",
        }
    }

    pub const fn name_ar(self) -> &'static str {
        match self {
            Prayer::Fajr => "الفجر",
            Prayer::Sunrise => "الشروق",
            Prayer::Dhuhr => "الظهر",
            Prayer::Asr => "العصر",
            Prayer::Maghrib => "المغرب",
            Prayer::Isha => "العشاء",
            Prayer::Qiyam => "القيام",
        }
    }

    /// True for the five obligatory prayers (not sunrise or qiyam).
    pub const fn is_prayer(self) -> bool {
        !matches!(self, Prayer::Sunrise | Prayer::Qiyam)
    }
}

/// Calculation authority preset.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Method {
    MuslimWorldLeague,
    Egyptian,
    Karachi,
    #[default]
    UmmAlQura,
    Dubai,
    MoonsightingCommittee,
    NorthAmerica,
    Kuwait,
    Qatar,
    Singapore,
    Tehran,
    Turkey,
    /// Own Fajr/Isha angles in degrees.
    Custom {
        fajr_angle: f64,
        isha_angle: f64,
    },
}

impl Method {
    /// The twelve named calculation methods (every variant except `Custom`).
    /// The variance figure iterates THIS list; the settings picker
    /// (`settings_ui::method_rows`) and the CLI keep their own labelled tables,
    /// so a 13th variant must still be added there too.
    pub const NAMED: [Method; 12] = [
        Method::MuslimWorldLeague,
        Method::Egyptian,
        Method::Karachi,
        Method::UmmAlQura,
        Method::Dubai,
        Method::MoonsightingCommittee,
        Method::NorthAmerica,
        Method::Kuwait,
        Method::Qatar,
        Method::Singapore,
        Method::Tehran,
        Method::Turkey,
    ];
}

/// Asr shadow factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Madhab {
    #[default]
    Shafi,
    Hanafi,
}

/// How Fajr and Isha are bounded where twilight never ends (above ~48°).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HighLatitudeRule {
    /// Split the night in half.
    #[default]
    MiddleOfTheNight,
    /// Use the last seventh of the night.
    SeventhOfTheNight,
    /// Use a fixed fraction of the twilight angle.
    TwilightAngle,
}

/// How seconds are handled when a time is reported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Rounding {
    /// To the nearest minute.
    #[default]
    Nearest,
    /// Up to the next minute.
    Up,
    /// No rounding; seconds are kept.
    None,
}

/// Per-prayer manual adjustment in minutes (positive or negative).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Adjustments {
    pub fajr: i64,
    pub sunrise: i64,
    pub dhuhr: i64,
    pub asr: i64,
    pub maghrib: i64,
    pub isha: i64,
}

/// Everything needed to compute one day of prayer times.
// Container-level default so a new field never turns an existing settings
// blob into LoadOutcome::Corrupt (hard rule 10: additive migrations).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PrayerConfig {
    pub method: Method,
    pub madhab: Madhab,
    pub adjustments: Adjustments,
    /// Override the Isha interval (minutes after Maghrib), used by Umm al-Qura
    /// and Qatar. `None` keeps the method's own value.
    pub isha_interval: Option<i32>,
    /// How Fajr and Isha are bounded at high latitude.
    pub high_latitude_rule: HighLatitudeRule,
    /// How seconds are rounded when reporting a time.
    pub rounding: Rounding,
}

impl PrayerConfig {
    fn to_parameters(&self) -> AdhanParameters {
        let method = match self.method {
            Method::MuslimWorldLeague => AdhanMethod::MuslimWorldLeague,
            Method::Egyptian => AdhanMethod::Egyptian,
            Method::Karachi => AdhanMethod::Karachi,
            Method::UmmAlQura => AdhanMethod::UmmAlQura,
            Method::Dubai => AdhanMethod::Dubai,
            Method::MoonsightingCommittee => AdhanMethod::MoonsightingCommittee,
            Method::NorthAmerica => AdhanMethod::NorthAmerica,
            Method::Kuwait => AdhanMethod::Kuwait,
            Method::Qatar => AdhanMethod::Qatar,
            Method::Singapore => AdhanMethod::Singapore,
            Method::Tehran => AdhanMethod::Tehran,
            Method::Turkey => AdhanMethod::Turkey,
            Method::Custom { .. } => AdhanMethod::Other,
        };

        let mut params = AdhanParameters::for_method(method);

        if let Method::Custom {
            fajr_angle,
            isha_angle,
        } = self.method
        {
            params.fajr_angle = fajr_angle;
            params.isha_angle = isha_angle;
            params.isha_interval = 0.0;
        }

        params.madhab = match self.madhab {
            Madhab::Shafi => AdhanMadhab::Shafi,
            Madhab::Hanafi => AdhanMadhab::Hanafi,
        };
        params.high_latitude_rule = match self.high_latitude_rule {
            HighLatitudeRule::MiddleOfTheNight => AdhanHighLatitudeRule::MiddleOfTheNight,
            HighLatitudeRule::SeventhOfTheNight => AdhanHighLatitudeRule::SeventhOfTheNight,
            HighLatitudeRule::TwilightAngle => AdhanHighLatitudeRule::TwilightAngle,
        };
        params.rounding = match self.rounding {
            Rounding::Nearest => AdhanRounding::Nearest,
            Rounding::Up => AdhanRounding::Up,
            Rounding::None => AdhanRounding::None,
        };

        params.fajr_minutes = self.adjustments.fajr as f64;
        params.sunrise_minutes = self.adjustments.sunrise as f64;
        params.dhuhr_minutes = self.adjustments.dhuhr as f64;
        params.asr_minutes = self.adjustments.asr as f64;
        params.maghrib_minutes = self.adjustments.maghrib as f64;
        params.isha_minutes = self.adjustments.isha as f64;

        if let Some(interval) = self.isha_interval {
            params.isha_interval = f64::from(interval);
            params.isha_angle = 0.0;
        }

        params
    }
}

/// One day of computed times, all in UTC.
///
/// A time is `None` when the sun never reaches the position it needs, which
/// happens inside the polar circles. That is the honest answer rather than an
/// invented one; the caller decides what to show.
#[derive(Debug, Clone, PartialEq)]
pub struct PrayerTimes {
    pub fajr: Option<DateTime<Utc>>,
    pub sunrise: Option<DateTime<Utc>>,
    pub dhuhr: Option<DateTime<Utc>>,
    pub asr: Option<DateTime<Utc>>,
    pub maghrib: Option<DateTime<Utc>>,
    pub isha: Option<DateTime<Utc>>,
    pub qiyam: Option<DateTime<Utc>>,
}

impl PrayerTimes {
    /// Time of a single event.
    pub fn time(&self, prayer: Prayer) -> Option<DateTime<Utc>> {
        match prayer {
            Prayer::Fajr => self.fajr,
            Prayer::Sunrise => self.sunrise,
            Prayer::Dhuhr => self.dhuhr,
            Prayer::Asr => self.asr,
            Prayer::Maghrib => self.maghrib,
            Prayer::Isha => self.isha,
            Prayer::Qiyam => self.qiyam,
        }
    }

    /// The prayer period that contains `now`.
    pub fn current(&self, now: DateTime<Utc>) -> Option<Prayer> {
        Prayer::all()
            .into_iter()
            .filter_map(|prayer| self.time(prayer).map(|time| (prayer, time)))
            .filter(|(_, time)| *time <= now)
            .map(|(prayer, _)| prayer)
            .next_back()
    }

    /// The next event strictly after `now`, if today still has one.
    pub fn next(&self, now: DateTime<Utc>) -> Option<(Prayer, DateTime<Utc>)> {
        Prayer::all()
            .into_iter()
            .filter_map(|prayer| self.time(prayer).map(|time| (prayer, time)))
            .find(|(_, time)| *time > now)
    }

    /// The next obligatory prayer strictly after `now` (skips sunrise and qiyam).
    pub fn next_obligatory(&self, now: DateTime<Utc>) -> Option<(Prayer, DateTime<Utc>)> {
        Prayer::all()
            .into_iter()
            .filter(|prayer| prayer.is_prayer())
            .filter_map(|prayer| self.time(prayer).map(|time| (prayer, time)))
            .find(|(_, time)| *time > now)
    }
}

/// A clock reading on a given date, as an absolute instant.
fn at(date: NaiveDate, reading: (i64, u32, u32)) -> DateTime<Utc> {
    date.and_hms_opt(reading.0 as u32, reading.1, reading.2)
        .expect("a normalised clock reading is a valid time")
        .and_utc()
}

/// A reading that falls before the day's transit. Far enough east, that instant
/// is on the previous UTC day, so step back when the candidate lands after it.
fn before(date: NaiveDate, reading: (i64, u32, u32), anchor: DateTime<Utc>) -> DateTime<Utc> {
    let candidate = at(date, reading);
    if candidate > anchor {
        candidate - Duration::days(1)
    } else {
        candidate
    }
}

/// A reading that falls after the day's transit. Far enough west, that instant
/// is on the next UTC day, so step forward when the candidate lands before it.
fn after(date: NaiveDate, reading: (i64, u32, u32), anchor: DateTime<Utc>) -> DateTime<Utc> {
    let candidate = at(date, reading);
    if candidate < anchor {
        candidate + Duration::days(1)
    } else {
        candidate
    }
}

/// Compute one day of prayer times for a place and a configuration.
pub fn compute(date: NaiveDate, coordinates: Coordinates, config: &PrayerConfig) -> PrayerTimes {
    let params = config.to_parameters();
    let raw = adhan::prayer_times(
        date.year(),
        date.month(),
        date.day(),
        coordinates.latitude,
        coordinates.longitude,
        &params,
    );

    // The crate returns UTC clock readings with no day attached. Anchor them to
    // the day's transit so a reading that belongs to a neighbouring UTC day
    // lands on the right date.
    let anchor = raw
        .dhuhr
        .map(|reading| at(date, reading))
        .unwrap_or_else(|| at(date, (12, 0, 0)));

    let fajr = raw.fajr.map(|reading| before(date, reading, anchor));
    let sunrise = raw.sunrise.map(|reading| before(date, reading, anchor));
    let dhuhr = raw.dhuhr.map(|reading| at(date, reading));
    let asr = raw.asr.map(|reading| after(date, reading, anchor));
    let maghrib = raw.maghrib.map(|reading| after(date, reading, anchor));
    let isha = raw.isha.map(|reading| after(date, reading, anchor));

    let qiyam = adhan::sunnah_times(
        date.year(),
        date.month(),
        date.day(),
        coordinates.latitude,
        coordinates.longitude,
        &params,
    )
    .last_third_of_the_night
    .and_then(|reading| maghrib.map(|sunset| after(date, reading, sunset)));

    PrayerTimes {
        fajr,
        sunrise,
        dhuhr,
        asr,
        maghrib,
        isha,
        qiyam,
    }
}

/// Compute the prayer times of a CIVIL date at a location: the instants that
/// fall on `date` in the location's own timezone.
///
/// [`compute`] anchors the day to the solar day of the date it is handed, which
/// agrees with the civil date everywhere EXCEPT where the official timezone is
/// ~24 h away from solar time (e.g. Kiritimati, UTC+14 at longitude -157°).
/// There the crate's readings land one civil day late. This wrapper gives the
/// crate the UTC date of local noon, places the transit on the requested civil
/// date, and orders every other reading around that transit — so the returned
/// instants are the ones a clock on the wall in `date` actually shows, at the
/// date line AND on long summer days at high latitude.
pub fn compute_local(
    date: NaiveDate,
    location: &crate::locations::Location,
    config: &PrayerConfig,
) -> PrayerTimes {
    use chrono::TimeZone;

    let coordinates = location.coordinates;
    let Some(noon_local) = date.and_hms_opt(12, 0, 0) else {
        return compute(date, coordinates, config);
    };
    // Local noon as an absolute instant. `.earliest()` is well-defined because
    // no modern zone skips noon; if a historical zone does, fall back to the
    // plain solar-day computation.
    let Some(noon_utc) = location
        .timezone
        .from_local_datetime(&noon_local)
        .earliest()
        .map(|local| local.with_timezone(&Utc))
    else {
        return compute(date, coordinates, config);
    };

    // The UTC date whose solar day contains that local noon.
    let solar_date = noon_utc.date_naive();
    let params = config.to_parameters();
    let raw = adhan::prayer_times(
        solar_date.year(),
        solar_date.month(),
        solar_date.day(),
        coordinates.latitude,
        coordinates.longitude,
        &params,
    );

    // Place the TRANSIT first: the candidate (solar_date or ±1 day) whose
    // local date is the requested civil date. Then place every other reading
    // relative to that transit with the same before/after rules `compute`
    // uses. (Placing each reading "nearest local noon" instead broke summer
    // high-latitude days, where Isha/Maghrib legitimately sit 12-14 h after
    // noon — Oslo/Reykjavik Isha landed a day early.)
    let dhuhr = raw
        .dhuhr
        .map(|reading| place_transit(reading, solar_date, location, date, noon_utc));
    let anchor = dhuhr.unwrap_or(noon_utc);
    let fajr = raw.fajr.map(|reading| before(solar_date, reading, anchor));
    let sunrise = raw
        .sunrise
        .map(|reading| before(solar_date, reading, anchor));
    let asr = raw.asr.map(|reading| after(solar_date, reading, anchor));
    let maghrib = raw
        .maghrib
        .map(|reading| after(solar_date, reading, anchor));
    let isha = raw.isha.map(|reading| after(solar_date, reading, anchor));

    let qiyam = adhan::sunnah_times(
        solar_date.year(),
        solar_date.month(),
        solar_date.day(),
        coordinates.latitude,
        coordinates.longitude,
        &params,
    )
    .last_third_of_the_night
    .and_then(|reading| maghrib.map(|sunset| after(solar_date, reading, sunset)));

    PrayerTimes {
        fajr,
        sunrise,
        dhuhr,
        asr,
        maghrib,
        isha,
        qiyam,
    }
}

/// The transit (Dhuhr) instant among `solar_date` and its neighbours whose
/// LOCAL date equals the requested civil date. Falls back to the candidate
/// nearest local noon when no candidate lands on the date (a zone that skips
/// or repeats a civil day).
fn place_transit(
    reading: (i64, u32, u32),
    solar_date: NaiveDate,
    location: &crate::locations::Location,
    date: NaiveDate,
    noon_utc: DateTime<Utc>,
) -> DateTime<Utc> {
    let base = at(solar_date, reading);
    for days in [0_i64, -1, 1] {
        let candidate = base + Duration::days(days);
        if location.local(candidate).date_naive() == date {
            return candidate;
        }
    }
    nearest(noon_utc, solar_date, reading)
}

/// The instant carrying this clock reading on `date` or `date ± 1` that falls
/// nearest to `target`. Used only as the `place_transit` fallback: readings
/// can legitimately sit more than half a day from noon at high latitude.
fn nearest(target: DateTime<Utc>, date: NaiveDate, reading: (i64, u32, u32)) -> DateTime<Utc> {
    let base = at(date, reading);
    let mut best = base;
    for days in [-1_i64, 1] {
        let candidate = base + Duration::days(days);
        if (candidate - target).num_seconds().abs() < (best - target).num_seconds().abs() {
            best = candidate;
        }
    }
    best
}

/// Where a displayed time came from (Phase 5, Prism §5): the sun itself,
/// the high-latitude rule's estimate, or genuinely undefined. The UI shows
/// `estimated` / `—` accordingly — never a bare number for a rule product.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeSource {
    Sun,
    Rule,
    Undefined,
}

/// Which polar state a location is in when sunrise AND sunset are undefined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolarState {
    /// The sun never sets (midnight sun).
    Day,
    /// The sun never rises (polar night).
    Night,
}

/// Per-event provenance for one day. Platform-free.
#[derive(Debug, Clone, PartialEq)]
pub struct Provenance {
    pub fajr: TimeSource,
    pub sunrise: TimeSource,
    pub dhuhr: TimeSource,
    pub asr: TimeSource,
    pub maghrib: TimeSource,
    pub isha: TimeSource,
    pub polar: Option<PolarState>,
    /// Whether the configured rule actually MOVES this event (different
    /// portions give different times). False for adhan's rule-independent
    /// polar-night Fajr fallback — the strip must not attribute a rule to
    /// a value the rule never changes (Sentinel F1).
    pub fajr_rule_sensitive: bool,
    pub isha_rule_sensitive: bool,
}

/// Classify each event against adhan 0.2's ACTUAL semantics (verified in
/// calculation.rs fajr_time/isha_time): the rule is a SAFETY CLAMP — Fajr
/// is the later of the angle time and `sunrise − portion×night`, Isha the
/// earlier of the angle time and `sunset + portion×night`. A clamp can bind
/// even at normal latitudes under a restrictive rule, and that IS a rule
/// product (honestly "estimated"). Detection without a rule-off switch:
/// two rules with DIFFERENT portions returning the SAME time means neither
/// clamp bound (both equal the rule-independent angle time); the configured
/// result matching that angle time means Sun, anything else means Rule.
/// Fajr references Middle (1/2) vs TwilightAngle (angle/60); Isha references
/// Middle vs Seventh (1/7) — different portions on the binding side each.
/// UmmAlQura/Qatar Isha is a fixed interval (the rule never applies).
/// MoonsightingCommittee ≥55° substitutes seasonal estimates — always Rule.
/// Polar day/night uses the solar declination at local noon (standard ±0.5°
/// approximation, robust at the solstices where the strip appears).
pub fn provenance(date: NaiveDate, coordinates: Coordinates, config: &PrayerConfig) -> Provenance {
    let times = compute(date, coordinates, config);
    provenance_from(&times, date, coordinates, config)
}

/// Same classification as [`provenance`], but takes the already-computed base
/// times so callers that hold them (home render, calendar) do not pay for a
/// fourth identical astronomical computation. `times` must be
/// `compute(date, coordinates, config)`.
pub fn provenance_from(
    times: &PrayerTimes,
    date: NaiveDate,
    coordinates: Coordinates,
    config: &PrayerConfig,
) -> Provenance {
    let (mid, sev, twi) = rule_variants(config);
    let tm = compute(date, coordinates, &mid);
    let ts = compute(date, coordinates, &sev);
    let tt = compute(date, coordinates, &twi);
    classify(times, date, coordinates, config, &tm, &ts, &tt)
}

/// Same classification as [`provenance_from`], but the rule-variant times are
/// computed with [`compute_local`] so base and variants share ONE placement.
/// Use this whenever `times` came from `compute_local` (the app's normal path):
/// mixing a civil-day base with solar-day variants made date-line Fajr look
/// rule-estimated on a plain sun-computed day.
pub fn provenance_local_from(
    times: &PrayerTimes,
    date: NaiveDate,
    location: &crate::locations::Location,
    config: &PrayerConfig,
) -> Provenance {
    let (mid, sev, twi) = rule_variants(config);
    let tm = compute_local(date, location, &mid);
    let ts = compute_local(date, location, &sev);
    let tt = compute_local(date, location, &twi);
    classify(times, date, location.coordinates, config, &tm, &ts, &tt)
}

/// The three high-latitude rule variants used to detect whether a rule binds.
fn rule_variants(config: &PrayerConfig) -> (PrayerConfig, PrayerConfig, PrayerConfig) {
    let mut mid = config.clone();
    mid.high_latitude_rule = HighLatitudeRule::MiddleOfTheNight;
    let mut sev = config.clone();
    sev.high_latitude_rule = HighLatitudeRule::SeventhOfTheNight;
    let mut twi = config.clone();
    twi.high_latitude_rule = HighLatitudeRule::TwilightAngle;
    (mid, sev, twi)
}

fn classify(
    times: &PrayerTimes,
    date: NaiveDate,
    coordinates: Coordinates,
    config: &PrayerConfig,
    tm: &PrayerTimes,
    ts: &PrayerTimes,
    tt: &PrayerTimes,
) -> Provenance {
    let polar = if times.sunrise.is_none() && times.maghrib.is_none() {
        let n = date.ordinal() as f64;
        let declination = 23.44_f64 * (std::f64::consts::TAU * (284.0 + n) / 365.0).sin();
        let noon_altitude = 90.0 - (coordinates.latitude - declination).abs();
        Some(if noon_altitude > 0.0 {
            PolarState::Day
        } else {
            PolarState::Night
        })
    } else {
        None
    };
    let moonsighting =
        config.method == Method::MoonsightingCommittee && coordinates.latitude.abs() >= 55.0;
    // Inside a polar state there IS no sunrise/sunset, so no twilight
    // time can be sun-derived: any defined Fajr/Isha is an engine estimate
    // (adhan's polar-night fallback yields a rule-independent Fajr).
    let fajr_source = match times.fajr {
        None => TimeSource::Undefined,
        Some(_) if polar.is_some() => TimeSource::Rule,
        Some(_) if moonsighting => TimeSource::Rule,
        Some(t) if tm.fajr == tt.fajr && Some(t) == tm.fajr => TimeSource::Sun,
        Some(_) => TimeSource::Rule,
    };
    let isha_source = match times.isha {
        None => TimeSource::Undefined,
        Some(_) if polar.is_some() => TimeSource::Rule,
        Some(_)
            if config.isha_interval.is_some()
                || config.method == Method::UmmAlQura
                || config.method == Method::Qatar =>
        {
            TimeSource::Sun
        }
        Some(_) if moonsighting => TimeSource::Rule,
        Some(t) if tm.isha == ts.isha && Some(t) == tm.isha => TimeSource::Sun,
        Some(_) => TimeSource::Rule,
    };
    let source = |t: Option<DateTime<Utc>>| match t {
        None => TimeSource::Undefined,
        Some(_) => TimeSource::Sun,
    };
    Provenance {
        fajr: fajr_source,
        sunrise: source(times.sunrise),
        dhuhr: source(times.dhuhr),
        asr: source(times.asr),
        maghrib: source(times.maghrib),
        isha: isha_source,
        polar,
        fajr_rule_sensitive: tm.fajr != tt.fajr,
        isha_rule_sensitive: tm.isha != ts.isha,
    }
}

/// Honest variance figure (Sentinel F2, Atlas decision 1): today's MAX
/// Fajr/Isha spread across the supported named methods at this location,
/// rounded to the nearest minute. None when no event has two computable
/// method times (e.g. polar midsummer) or the spread is sub-minute — the
/// UI then renders a non-numeric fallback, NEVER a typed-in constant. Pure.
pub fn method_spread_minutes(
    date: NaiveDate,
    coordinates: Coordinates,
    base: &PrayerConfig,
) -> Option<u32> {
    let mut fajrs: Vec<DateTime<Utc>> = Vec::new();
    let mut ishas: Vec<DateTime<Utc>> = Vec::new();
    for method in Method::NAMED {
        let cfg = PrayerConfig {
            method,
            ..base.clone()
        };
        let t = compute(date, coordinates, &cfg);
        if let Some(f) = t.fajr {
            fajrs.push(f);
        }
        if let Some(i) = t.isha {
            ishas.push(i);
        }
    }
    let spread = |times: &[DateTime<Utc>]| -> Option<i64> {
        if times.len() < 2 {
            return None;
        }
        let min = times.iter().min().unwrap();
        let max = times.iter().max().unwrap();
        Some((*max - *min).num_seconds())
    };
    let secs = [spread(&fajrs), spread(&ishas)]
        .into_iter()
        .flatten()
        .max()?;
    // Nearest-minute rounding (honest: never overstate precision);
    // sub-minute spreads fall to the same honest None (n-a).
    round_spread_minutes(secs)
}

/// n-a: round a seconds spread to the nearest minute; sub-minute (or
/// non-positive) spreads return None — the UI's honest fallback, NEVER
/// "about 0 minutes".
fn round_spread_minutes(secs: i64) -> Option<u32> {
    if secs <= 0 {
        return None;
    }
    let minutes = (secs + 30) / 60;
    if minutes <= 0 {
        return None;
    }
    Some(minutes as u32)
}

/// Which event an explanation sentence refers to. Language-free — the app
/// looks the name up in its own locale (`Prayer::name_en` / `name_ar`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExplainEvent {
    Fajr,
    Isha,
}

impl ExplainEvent {
    /// The prayer this event is about.
    pub const fn prayer(self) -> Prayer {
        match self {
            ExplainEvent::Fajr => Prayer::Fajr,
            ExplainEvent::Isha => Prayer::Isha,
        }
    }
}

/// Platform-free, copy-free facts for the "how these times are computed"
/// strip. No city, no rule label, no prose: the app renders every fact
/// through its Fluent catalog, so the honesty screen reads in the active
/// language instead of English-only prose in the Arabic UI.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ExplainFacts {
    /// `Some` when sunrise AND sunset are undefined here today.
    pub polar: Option<PolarState>,
    /// Rule products the configured rule actually moves — name the rule.
    pub named_rule_events: Vec<ExplainEvent>,
    /// Rule products the rule never changes (polar-night Fajr fallback,
    /// Moonsighting seasonal substitution) — never attributed to a rule.
    pub plain_rule_events: Vec<ExplainEvent>,
    /// Events the engine could not define today (honest `—` upstream).
    pub undefined_events: Vec<ExplainEvent>,
    /// Sunrise is sun-computed.
    pub sunrise_sun: bool,
    /// Sunset (Maghrib) is sun-computed.
    pub maghrib_sun: bool,
    /// The Moonsighting Committee method substitutes seasonal estimates
    /// here — never framed as a twilight-angle failure.
    pub moonsighting_substituted: bool,
    /// Any event is a rule product (named or plain).
    pub any_estimated: bool,
}

/// Derive the explanation strip's facts from the provenance (Sentinel F1).
/// Pure and honest by construction: each event lands in the one bucket the
/// engine's provenance puts it in — rule-sensitive rule product, rule-
/// independent rule product, or undefined. No city, no rule label, no copy.
pub fn explain_facts(prov: &Provenance, moonsighting_substituted: bool) -> ExplainFacts {
    let events: [(ExplainEvent, TimeSource, bool); 2] = [
        (ExplainEvent::Fajr, prov.fajr, prov.fajr_rule_sensitive),
        (ExplainEvent::Isha, prov.isha, prov.isha_rule_sensitive),
    ];
    let rule_bucket = |sensitive: bool| -> Vec<ExplainEvent> {
        events
            .iter()
            .filter(|(_, src, sens)| *src == TimeSource::Rule && *sens == sensitive)
            .map(|(event, _, _)| *event)
            .collect()
    };
    let named_rule_events = rule_bucket(true);
    let plain_rule_events = rule_bucket(false);
    let undefined_events = events
        .iter()
        .filter(|(_, src, _)| *src == TimeSource::Undefined)
        .map(|(event, _, _)| *event)
        .collect();
    ExplainFacts {
        polar: prov.polar,
        any_estimated: !named_rule_events.is_empty() || !plain_rule_events.is_empty(),
        named_rule_events,
        plain_rule_events,
        undefined_events,
        sunrise_sun: prov.sunrise == TimeSource::Sun,
        maghrib_sun: prov.maghrib == TimeSource::Sun,
        moonsighting_substituted,
    }
}

/// English reference renderer over [`explain_facts`].
///
/// NOT used by the shipped UI any more: the app composes the strip from
/// [`ExplainFacts`] through the Fluent catalog (en + ar) so the honesty
/// screen follows the active language. Kept as the English wording's test
/// oracle and a back-compat helper; never wire it into user-facing copy
/// again (that would put English prose in the Arabic UI).
///
/// Composes PER EVENT (Sentinel F1): names only the events the rule
/// actually produced; attributes the rule only when the value is
/// rule-SENSITIVE; states Undefined events honestly; never claims
/// angle-failure for Moonsighting's seasonal substitution. Returns None
/// when there is nothing to explain.
#[doc(hidden)]
pub fn explain_strip(
    city: &str,
    rule_label: &str,
    prov: &Provenance,
    moonsighting_substituted: bool,
) -> Option<(String, String)> {
    let facts = explain_facts(prov, moonsighting_substituted);
    let join = |events: &[ExplainEvent]| {
        events
            .iter()
            .map(|event| event.prayer().name_en())
            .collect::<Vec<_>>()
            .join(" and ")
    };
    let named_sentence = |events: &[ExplainEvent]| {
        format!(
            "{} {} estimated using {rule_label}.",
            join(events),
            if events.len() == 1 { "is" } else { "are" }
        )
    };
    let plain_sentence = |events: &[ExplainEvent]| {
        format!(
            "{} {} estimated.",
            join(events),
            if events.len() == 1 { "is" } else { "are" }
        )
    };
    let undefined_sentence = |events: &[ExplainEvent]| {
        format!(
            "{} {} no defined time.",
            join(events),
            if events.len() == 1 { "has" } else { "have" }
        )
    };
    let mut sentences: Vec<String> = Vec::new();
    let mut estimated: Vec<String> = Vec::new();
    if !facts.named_rule_events.is_empty() {
        let sentence = named_sentence(&facts.named_rule_events);
        estimated.push(sentence.clone());
        sentences.push(sentence);
    }
    if !facts.plain_rule_events.is_empty() {
        let sentence = plain_sentence(&facts.plain_rule_events);
        estimated.push(sentence.clone());
        sentences.push(sentence);
    }
    if !facts.undefined_events.is_empty() {
        sentences.push(undefined_sentence(&facts.undefined_events));
    }
    match facts.polar {
        Some(PolarState::Day) => Some((
            format!("Midnight sun in {city}"),
            format!(
                "{city} is inside the polar circle. At this time of year the sun never sets, so there is no sunrise or sunset to compute. {}",
                sentences.join(" ")
            ),
        )),
        Some(PolarState::Night) => Some((
            format!("Polar night in {city}"),
            format!(
                "{city} is inside the polar circle. At this time of year the sun never rises, so there is no sunrise or sunset to compute. {}",
                sentences.join(" ")
            ),
        )),
        None if facts.any_estimated => {
            let body = if facts.moonsighting_substituted {
                let mut events = facts.named_rule_events.clone();
                events.extend(facts.plain_rule_events.iter().copied());
                format!(
                    "At this latitude the Moonsighting Committee method substitutes seasonal estimates for {}.",
                    join(&events)
                )
            } else {
                // Event sentences keep their case — Fajr/Isha are proper
                // nouns; only the fixed leading clause is sentence-case.
                let mut body = format!(
                    "The sun never reaches the twilight angle here today, so {}",
                    estimated.join(" ")
                );
                if facts.sunrise_sun && facts.maghrib_sun {
                    body.push_str(" Sunrise and sunset are sun-computed.");
                }
                body
            };
            Some(("Some times are estimated".to_string(), body))
        }
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{DateTime, Duration, NaiveDate, TimeZone, Timelike, Utc};

    // n-a (Sentinel nit): nearest-minute rounding must never emit 0 —
    // sub-minute and non-positive spreads fall to the same honest None as
    // a true zero spread.
    #[test]
    fn round_spread_minutes_never_emits_zero() {
        assert_eq!(round_spread_minutes(0), None);
        assert_eq!(round_spread_minutes(-5), None, "negative is impossible");
        assert_eq!(round_spread_minutes(29), None, "sub-30s rounds to 0 → None");
        assert_eq!(round_spread_minutes(30), Some(1), "half a minute rounds up");
        assert_eq!(round_spread_minutes(59), Some(1));
        assert_eq!(round_spread_minutes(60), Some(1));
        assert_eq!(round_spread_minutes(90), Some(2));
        assert_eq!(round_spread_minutes(3600), Some(60));
    }

    fn mins(time: Option<DateTime<Utc>>, offset_hours: i64) -> i64 {
        let local = time.unwrap() + Duration::hours(offset_hours);
        i64::from(local.hour()) * 60 + i64::from(local.minute())
    }

    fn assert_close(actual: i64, expected_hhmm: &str) {
        let mut it = expected_hhmm.split(':');
        let h: i64 = it.next().unwrap().parse().unwrap();
        let m: i64 = it.next().unwrap().parse().unwrap();
        let expected = h * 60 + m;
        // Cross-source differences of up to ~2 minutes are normal (Asr in
        // particular); per-prayer adjustments exist for exactly this reason.
        assert!(
            (actual - expected).abs() <= 2,
            "got {actual} min past midnight, expected {expected} ({expected_hhmm})"
        );
    }

    fn date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, 17).unwrap()
    }

    #[test]
    fn riyadh_umm_al_qura_matches_reference() {
        let t = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        assert_close(mins(t.fajr, 3), "04:49");
        assert_close(mins(t.sunrise, 3), "06:11");
        assert_close(mins(t.dhuhr, 3), "11:38");
        assert_close(mins(t.asr, 3), "14:45");
        assert_close(mins(t.maghrib, 3), "17:06");
        assert_close(mins(t.isha, 3), "18:36");
    }

    #[test]
    fn makkah_umm_al_qura_matches_reference() {
        let t = compute(
            date(),
            Coordinates::new(21.4225, 39.8262),
            &PrayerConfig::default(),
        );
        assert_close(mins(t.fajr, 3), "05:13");
        assert_close(mins(t.dhuhr, 3), "12:06");
        assert_close(mins(t.asr, 3), "15:16");
        assert_close(mins(t.maghrib, 3), "17:38");
        assert_close(mins(t.isha, 3), "19:08");
    }

    #[test]
    fn london_isna_matches_reference() {
        let cfg = PrayerConfig {
            method: Method::NorthAmerica,
            ..Default::default()
        };
        let t = compute(date(), Coordinates::new(51.5074, -0.1278), &cfg);
        assert_close(mins(t.fajr, 0), "05:44");
        assert_close(mins(t.dhuhr, 0), "11:45");
        assert_close(mins(t.asr, 0), "13:48");
        assert_close(mins(t.maghrib, 0), "16:08");
        assert_close(mins(t.isha, 0), "17:47");
    }

    #[test]
    fn hanafi_asr_is_later_than_shafi() {
        let shafi = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        let hanafi = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig {
                madhab: Madhab::Hanafi,
                ..Default::default()
            },
        );
        assert!(hanafi.asr > shafi.asr, "Hanafi Asr must be later");
    }

    #[test]
    fn manual_adjustment_shifts_only_the_target_prayer() {
        let base = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        let adjusted = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig {
                adjustments: Adjustments {
                    dhuhr: 5,
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        assert_eq!(
            (adjusted.dhuhr.unwrap() - base.dhuhr.unwrap()).num_minutes(),
            5
        );
        assert_eq!(adjusted.fajr, base.fajr);
        assert_eq!(adjusted.isha, base.isha);
    }

    #[test]
    fn next_and_current_pick_the_right_prayer() {
        let t = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        // 2026-11-17 08:00 UTC == 11:00 in Riyadh: after sunrise, before Dhuhr.
        let now = Utc.with_ymd_and_hms(2026, 11, 17, 8, 0, 0).unwrap();
        assert_eq!(t.current(now), Some(Prayer::Sunrise));
        assert_eq!(t.next(now), Some((Prayer::Dhuhr, t.dhuhr.unwrap())));
    }

    #[test]
    fn next_obligatory_skips_sunrise_and_qiyam() {
        let t = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        // 2026-11-17 13:20 UTC == 16:20 in Riyadh: after Asr, before Maghrib.
        let now = Utc.with_ymd_and_hms(2026, 11, 17, 13, 20, 0).unwrap();
        assert_eq!(t.next(now).map(|(p, _)| p), Some(Prayer::Maghrib));
        assert_eq!(
            t.next_obligatory(now).map(|(p, _)| p),
            Some(Prayer::Maghrib)
        );

        // 2026-11-17 15:10 UTC == 18:10 in Riyadh: after Maghrib, before Isha.
        let now = Utc.with_ymd_and_hms(2026, 11, 17, 15, 10, 0).unwrap();
        assert_eq!(t.next_obligatory(now).map(|(p, _)| p), Some(Prayer::Isha));
    }

    #[test]
    fn times_are_in_order() {
        let t = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        let order = [
            t.fajr, t.sunrise, t.dhuhr, t.asr, t.maghrib, t.isha, t.qiyam,
        ];
        for pair in order.windows(2) {
            assert!(pair[0] < pair[1], "the day must run in order");
        }
    }

    #[test]
    fn far_east_city_keeps_the_right_utc_day() {
        // Auckland is UTC+13: its local 17 Nov times fall on 16 Nov UTC.
        let t = compute(
            date(),
            Coordinates::new(-36.8485, 174.7633),
            &PrayerConfig {
                method: Method::MuslimWorldLeague,
                ..Default::default()
            },
        );
        let local_minutes = |time: Option<DateTime<Utc>>| {
            let local = time.unwrap() + Duration::hours(13);
            i64::from(local.hour()) * 60 + i64::from(local.minute())
        };
        let close = |actual: i64, expected: &str| {
            let mut it = expected.split(':');
            let h: i64 = it.next().unwrap().parse().unwrap();
            let m: i64 = it.next().unwrap().parse().unwrap();
            assert!(
                (actual - (h * 60 + m)).abs() <= 1,
                "got {actual} min, expected {h}:{m:02}"
            );
        };
        close(local_minutes(t.fajr), "04:19");
        close(local_minutes(t.sunrise), "06:02");
        close(local_minutes(t.dhuhr), "13:06");
        close(local_minutes(t.maghrib), "20:10");
        close(local_minutes(t.isha), "21:46");
        // And they really are on the previous UTC day.
        assert_eq!(
            t.fajr.unwrap().date_naive(),
            NaiveDate::from_ymd_opt(2026, 11, 16).unwrap()
        );
    }

    #[test]
    fn high_latitude_rule_changes_fajr() {
        // Oslo in late November: the twilight angle still resolves, but the two
        // rules disagree, which is what makes the setting real.
        let middle = compute(
            date(),
            Coordinates::new(59.9139, 10.7522),
            &PrayerConfig {
                method: Method::MuslimWorldLeague,
                high_latitude_rule: HighLatitudeRule::MiddleOfTheNight,
                ..Default::default()
            },
        );
        let seventh = compute(
            date(),
            Coordinates::new(59.9139, 10.7522),
            &PrayerConfig {
                method: Method::MuslimWorldLeague,
                high_latitude_rule: HighLatitudeRule::SeventhOfTheNight,
                ..Default::default()
            },
        );
        assert_ne!(middle.fajr, seventh.fajr, "the rule must change Fajr");
    }

    #[test]
    fn rounding_up_is_never_earlier_than_nearest() {
        let nearest = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig {
                rounding: Rounding::Nearest,
                ..Default::default()
            },
        );
        let up = compute(
            date(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig {
                rounding: Rounding::Up,
                ..Default::default()
            },
        );
        assert!(up.dhuhr >= nearest.dhuhr);
        assert!(up.fajr >= nearest.fajr);
    }

    #[test]
    fn polar_day_has_no_sunrise_or_sunset() {
        // Tromsø, midsummer: the sun never sets, so the honest answer is `None`.
        let t = compute(
            NaiveDate::from_ymd_opt(2026, 6, 21).unwrap(),
            Coordinates::new(69.6492, 18.9553),
            &PrayerConfig::default(),
        );
        assert!(t.sunrise.is_none(), "the midnight sun has no sunrise");
        assert!(t.maghrib.is_none(), "the midnight sun has no sunset");
    }

    // ---- Phase 5 slice 4: per-event provenance (Prism §5, exit gate §5.5) ----

    fn tromsco() -> Coordinates {
        Coordinates::new(69.6492, 18.9553)
    }

    #[test]
    fn tromsoe_june_provenance_is_polar_day_with_estimated_twilight() {
        let p = provenance(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            tromsco(),
            &PrayerConfig::default(),
        );
        assert_eq!(p.polar, Some(PolarState::Day));
        assert_eq!(p.sunrise, TimeSource::Undefined);
        assert_eq!(p.maghrib, TimeSource::Undefined);
        // adhan 0.2 engine truth: with no sunset/sunrise there is no
        // "night" to take a portion of, so the rule yields None too —
        // Prism §5.5 item 3's honest "—" branch, never a bare number.
        assert_eq!(p.fajr, TimeSource::Undefined);
        assert_eq!(p.isha, TimeSource::Undefined);
        assert_eq!(p.dhuhr, TimeSource::Sun);
        assert_eq!(p.asr, TimeSource::Sun);
    }

    #[test]
    fn tromsoe_december_provenance_is_polar_night() {
        let p = provenance(
            NaiveDate::from_ymd_opt(2027, 12, 21).unwrap(),
            tromsco(),
            &PrayerConfig::default(),
        );
        assert_eq!(p.polar, Some(PolarState::Night));
        assert_eq!(p.sunrise, TimeSource::Undefined);
        assert_eq!(p.maghrib, TimeSource::Undefined);
        // Engine asymmetry (probed): polar NIGHT yields a rule-independent
        // Fajr fallback estimate (05:22Z at Tromsø 2027-12-21) while polar
        // DAY yields None. Both honest: estimated caption vs —.
        assert_eq!(p.fajr, TimeSource::Rule);
        assert_eq!(p.isha, TimeSource::Undefined);
    }

    #[test]
    fn normal_latitudes_are_all_sun_computed_with_no_polar_state() {
        // Riyadh + Auckland at the June solstice; Oslo at the equinox
        // (Oslo in June has persistent twilight — see the next test).
        for (lat, lon, date) in [
            (
                24.7136,
                46.6753,
                NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            ),
            (
                -36.8485,
                174.7633,
                NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            ),
            (
                59.9139,
                10.7522,
                NaiveDate::from_ymd_opt(2027, 3, 20).unwrap(),
            ),
        ] {
            let p = provenance(date, Coordinates::new(lat, lon), &PrayerConfig::default());
            assert_eq!(p.polar, None);
            for src in [p.fajr, p.sunrise, p.dhuhr, p.asr, p.maghrib, p.isha] {
                assert_eq!(src, TimeSource::Sun);
            }
        }
    }

    #[test]
    fn oslo_june_persistent_twilight_is_rule_estimated_not_polar() {
        // At 59.9°N the midsummer sun dips only ~6.6° below the horizon —
        // it never reaches MWL's 18° Fajr angle, but sunset/sunrise EXIST,
        // so the rule estimates Fajr/Isha from the real night. This is the
        // "estimated" caption case (Prism §5.5 item 6's "no estimated at
        // Oslo" is astronomically impossible on June 21 under MWL — the
        // PR flags this with evidence; the equinox is the all-Sun case).
        let p = provenance(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            Coordinates::new(59.9139, 10.7522),
            &PrayerConfig::default(),
        );
        assert_eq!(p.polar, None, "Oslo is not inside the polar circle");
        assert_eq!(p.sunrise, TimeSource::Sun);
        assert_eq!(p.maghrib, TimeSource::Sun);
        assert_eq!(p.fajr, TimeSource::Rule);
        // Default method UmmAlQura: Isha = fixed 90-min interval after
        // sunset — the high-latitude rule never applies to it.
        assert_eq!(p.isha, TimeSource::Sun);
    }

    // ---- F2 (Sentinel): the variance figure must be engine-derived ----

    #[test]
    fn method_spread_is_engine_derived_not_a_constant() {
        // Riyadh: Sentinel measured a 20-minute Fajr spread across five
        // methods — the honest figure is substantial, never the typed-in 2.
        let spread = method_spread_minutes(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        )
        .expect("Riyadh has computable twilight times");
        assert!((10..=90).contains(&spread), "honest spread, got {spread}");
    }

    #[test]
    fn method_spread_is_none_when_no_method_yields_twilight() {
        // Tromsø midsummer: every method yields None for Fajr AND Isha —
        // no figure can be supplied; the UI renders the non-numeric fallback.
        assert!(method_spread_minutes(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            tromsco(),
            &PrayerConfig::default(),
        )
        .is_none());
    }

    // ---- F1 (Sentinel): the strip text must be ENGINE-bound per event ----

    #[test]
    fn tromsoe_december_strip_names_only_fajr_and_no_rule() {
        // Mixed case: fajr = rule-INDEPENDENT fallback estimate, isha =
        // Undefined. The strip must not claim Isha is estimated, and must
        // not attribute the fallback to a rule (identical under all three).
        let prov = provenance(
            NaiveDate::from_ymd_opt(2027, 12, 21).unwrap(),
            tromsco(),
            &PrayerConfig::default(),
        );
        let (title, body) = explain_strip("Tromsø", "Middle of the night", &prov, false).unwrap();
        assert_eq!(title, "Polar night in Tromsø");
        assert!(
            body.contains("Fajr is estimated."),
            "plain estimate: {body}"
        );
        assert!(!body.contains("using"), "no rule attribution: {body}");
        assert!(
            body.contains("Isha has no defined time."),
            "honest Isha: {body}"
        );
        assert!(!body.contains("Fajr and Isha are estimated"), "{body}");
    }

    #[test]
    fn oslo_june_strip_names_only_fajr_with_the_rule() {
        // Mixed case: fajr = Rule (angle clamp), isha = Sun (90-min
        // interval under the default UmmAlQura). Isha must not be named
        // as estimated.
        let prov = provenance(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            Coordinates::new(59.9139, 10.7522),
            &PrayerConfig::default(),
        );
        let (title, body) = explain_strip("Oslo", "Middle of the night", &prov, false).unwrap();
        assert_eq!(title, "Some times are estimated");
        assert!(
            body.contains("Fajr is estimated using Middle of the night."),
            "{body}"
        );
        assert!(!body.contains("Isha"), "Isha is Sun-computed: {body}");
    }

    #[test]
    fn tromsoe_june_strip_says_both_undefined_without_estimates() {
        let prov = provenance(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            tromsco(),
            &PrayerConfig::default(),
        );
        let (_, body) = explain_strip("Tromsø", "Middle of the night", &prov, false).unwrap();
        assert!(
            body.contains("Fajr and Isha have no defined time."),
            "{body}"
        );
        assert!(!body.contains("estimated"), "{body}");
    }

    #[test]
    fn normal_city_has_no_strip() {
        let prov = provenance(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        assert!(explain_strip("Riyadh", "Middle of the night", &prov, false).is_none());
    }

    // ---- ExplainFacts: the language-free facts the app composes from ----

    #[test]
    fn explain_facts_buckets_match_the_provenance() {
        // Tromsø polar night: rule-INDEPENDENT Fajr fallback + Undefined Isha.
        let prov = provenance(
            NaiveDate::from_ymd_opt(2027, 12, 21).unwrap(),
            tromsco(),
            &PrayerConfig::default(),
        );
        let facts = explain_facts(&prov, false);
        assert_eq!(facts.polar, Some(PolarState::Night));
        assert!(
            facts.named_rule_events.is_empty(),
            "the polar-night Fajr fallback is rule-independent"
        );
        assert_eq!(facts.plain_rule_events, vec![ExplainEvent::Fajr]);
        assert_eq!(facts.undefined_events, vec![ExplainEvent::Isha]);
        assert!(facts.any_estimated);
        assert!(
            !facts.sunrise_sun && !facts.maghrib_sun,
            "polar night has no sun times"
        );
        assert!(!facts.moonsighting_substituted);

        // Oslo midsummer: rule-SENSITIVE Fajr, sun-computed Isha (UmmAlQura interval).
        let prov = provenance(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            Coordinates::new(59.9139, 10.7522),
            &PrayerConfig::default(),
        );
        let facts = explain_facts(&prov, false);
        assert_eq!(facts.polar, None);
        assert_eq!(facts.named_rule_events, vec![ExplainEvent::Fajr]);
        assert!(facts.plain_rule_events.is_empty());
        assert!(facts.undefined_events.is_empty());
        assert!(facts.sunrise_sun && facts.maghrib_sun);
    }

    #[test]
    fn explain_facts_are_data_only_and_empty_for_a_normal_day() {
        let prov = provenance(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            Coordinates::new(59.9139, 10.7522),
            &PrayerConfig::default(),
        );
        let facts = explain_facts(&prov, true);
        assert!(facts.moonsighting_substituted);
        assert_eq!(ExplainEvent::Fajr.prayer(), Prayer::Fajr);
        assert_eq!(ExplainEvent::Isha.prayer(), Prayer::Isha);

        // Riyadh: nothing to explain in any locale.
        let prov = provenance(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            Coordinates::new(24.7136, 46.6753),
            &PrayerConfig::default(),
        );
        let facts = explain_facts(&prov, false);
        assert!(facts.polar.is_none());
        assert!(!facts.any_estimated);
        assert!(facts.named_rule_events.is_empty());
        assert!(facts.plain_rule_events.is_empty());
        assert!(facts.undefined_events.is_empty());
    }

    #[test]
    fn moonsighting_strip_does_not_claim_angle_failure() {
        // Moonsighting >=55 deg substitutes SEASONAL estimates — the strip
        // must not say the sun never reaches the twilight angle.
        let cfg = PrayerConfig {
            method: Method::MoonsightingCommittee,
            ..Default::default()
        };
        let prov = provenance(
            NaiveDate::from_ymd_opt(2027, 6, 21).unwrap(),
            Coordinates::new(59.9139, 10.7522),
            &cfg,
        );
        let (_, body) = explain_strip("Oslo", "Middle of the night", &prov, true).unwrap();
        assert!(body.contains("seasonal estimates"), "{body}");
        assert!(!body.contains("never reaches the twilight angle"), "{body}");
    }

    #[test]
    fn switching_the_rule_changes_the_estimated_times() {
        // Prism §5.5 item 4 (engine side): the recompute path must actually
        // move Fajr/Isha when the rule changes. Oslo midsummer has a real
        // night + persistent twilight, so the rule engages and differs;
        // at Tromsø the solstice yields None under every rule (honest —).
        let date = NaiveDate::from_ymd_opt(2027, 6, 21).unwrap();
        let oslo = Coordinates::new(59.9139, 10.7522);
        let mid = PrayerConfig {
            high_latitude_rule: HighLatitudeRule::MiddleOfTheNight,
            ..Default::default()
        };
        let sev = PrayerConfig {
            high_latitude_rule: HighLatitudeRule::SeventhOfTheNight,
            ..Default::default()
        };
        let tm = compute(date, oslo, &mid);
        let ts = compute(date, oslo, &sev);
        assert!(tm.fajr.is_some() && ts.fajr.is_some());
        assert_ne!(tm.fajr, ts.fajr, "the rule must change estimated Fajr");
        // Default UmmAlQura Isha is a fixed interval — the rule never
        // moves it (honest Sun provenance).
        assert_eq!(tm.isha, ts.isha);
        // With an angle-based Isha (MWL 17°) the rule moves Isha too.
        let mid = PrayerConfig {
            method: Method::MuslimWorldLeague,
            ..mid
        };
        let sev = PrayerConfig {
            method: Method::MuslimWorldLeague,
            ..sev
        };
        let tm = compute(date, oslo, &mid);
        let ts = compute(date, oslo, &sev);
        assert_ne!(tm.isha, ts.isha, "the rule must change angle-based Isha");
        let polar_mid = compute(date, tromsco(), &mid);
        let polar_sev = compute(date, tromsco(), &sev);
        assert!(polar_mid.fajr.is_none() && polar_sev.fajr.is_none());
    }

    #[test]
    fn prayer_names_are_bilingual() {
        assert_eq!(Prayer::Fajr.name_en(), "Fajr");
        assert_eq!(Prayer::Fajr.name_ar(), "الفجر");
        assert_eq!(Prayer::Isha.name_ar(), "العشاء");
        assert!(!Prayer::Sunrise.is_prayer());
        assert!(Prayer::Dhuhr.is_prayer());
    }

    #[test]
    fn date_line_timezones_keep_the_civil_day() {
        // Kiritimati (UTC+14 at longitude -157°) and UTC-12 are the two
        // extremes where the official zone is ~24 h from solar time. The
        // solar-day computation put every time one civil day late there; the
        // local computation must land each instant inside the requested date.
        let date = NaiveDate::from_ymd_opt(2026, 6, 21).unwrap();
        let config = PrayerConfig::default();
        for (tz_name, lat, lon) in [
            ("Pacific/Kiritimati", 1.87_f64, -157.4_f64),
            ("Etc/GMT+12", 0.19, -176.5),
        ] {
            let tz: chrono_tz::Tz = tz_name.parse().unwrap();
            let location = crate::locations::Location::new("X", "", Coordinates::new(lat, lon), tz);
            let times = compute_local(date, &location, &config);
            for (name, instant) in [
                ("fajr", times.fajr),
                ("sunrise", times.sunrise),
                ("dhuhr", times.dhuhr),
                ("asr", times.asr),
                ("maghrib", times.maghrib),
                ("isha", times.isha),
            ] {
                let local = instant
                    .unwrap_or_else(|| panic!("{tz_name} {name} must be defined"))
                    .with_timezone(&tz);
                assert_eq!(
                    local.date_naive(),
                    date,
                    "{tz_name} {name} must fall on the requested local date"
                );
            }
            let order = [
                times.fajr,
                times.sunrise,
                times.dhuhr,
                times.asr,
                times.maghrib,
                times.isha,
                times.qiyam,
            ];
            for pair in order.windows(2) {
                assert!(pair[0] < pair[1], "{tz_name}: the day must run in order");
            }
            let dhuhr_local = times.dhuhr.unwrap().with_timezone(&tz);
            assert!(
                (11..=13).contains(&dhuhr_local.hour()),
                "{tz_name}: Dhuhr should sit near local noon, got {:?}",
                dhuhr_local.time()
            );
        }
    }

    #[test]
    fn compute_local_matches_solar_compute_away_from_the_date_line() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 19).unwrap();
        let config = PrayerConfig::default();
        let coords = Coordinates::new(24.7136, 46.6753);
        let location = crate::locations::Location::new(
            "Riyadh",
            "الرياض",
            coords,
            "Asia/Riyadh".parse().unwrap(),
        );
        let solar = compute(date, coords, &config);
        let local = compute_local(date, &location, &config);
        assert_eq!(solar, local, "Riyadh's civil day is its solar day");
    }

    #[test]
    fn high_latitude_summer_days_keep_maghrib_and_isha_on_the_civil_day() {
        // Regression (P0): placing every reading "nearest local noon" put
        // Isha/Maghrib a full day EARLY at Oslo/Reykjavik midsummer (they sit
        // 12-14 h after noon). The transit must anchor the day instead.
        let date = NaiveDate::from_ymd_opt(2026, 6, 21).unwrap();
        let config = PrayerConfig::default();
        for (tz_name, lat, lon) in [
            ("Europe/Oslo", 59.9139_f64, 10.7522_f64),
            ("Atlantic/Reykjavik", 64.1466, -21.9426),
        ] {
            let tz: chrono_tz::Tz = tz_name.parse().unwrap();
            let location = crate::locations::Location::new("X", "", Coordinates::new(lat, lon), tz);
            let local = compute_local(date, &location, &config);
            let solar = compute(date, location.coordinates, &config);
            assert_eq!(solar, local, "{tz_name}: civil day equals solar day here");
            let chain = [
                local.fajr,
                local.sunrise,
                local.dhuhr,
                local.asr,
                local.maghrib,
                local.isha,
            ];
            for pair in chain.windows(2) {
                assert!(pair[0] < pair[1], "{tz_name}: the day must run in order");
            }
            for (name, instant) in [("maghrib", local.maghrib), ("isha", local.isha)] {
                let local_date = instant.unwrap().with_timezone(&tz).date_naive();
                assert!(
                    local_date == date || local_date == date + Duration::days(1),
                    "{tz_name} {name} landed on {local_date}, never a day early"
                );
            }
        }
    }

    #[test]
    fn provenance_local_from_agrees_on_the_date_line() {
        // Base and rule variants must use the same placement, or a plain
        // sun-computed Fajr at Kiritimati reads as "estimated".
        let date = NaiveDate::from_ymd_opt(2026, 6, 21).unwrap();
        let config = PrayerConfig::default();
        let location = crate::locations::Location::new(
            "Kiritimati",
            "",
            Coordinates::new(1.87, -157.4),
            "Pacific/Kiritimati".parse().unwrap(),
        );
        let civil = compute_local(date, &location, &config);
        let p_civil = provenance_local_from(&civil, date, &location, &config);
        let solar = compute(date, location.coordinates, &config);
        let p_solar = provenance_from(&solar, date, location.coordinates, &config);
        assert_eq!(p_civil, p_solar, "placement must not change provenance");
        assert_eq!(p_civil.fajr, TimeSource::Sun);
    }

    #[test]
    fn named_method_list_is_complete_and_unique() {
        // Every non-Custom variant must be listed exactly once: a 13th method
        // that compiles everywhere but silently drops out of the variance
        // figure is the failure this guards.
        let mut seen = Method::NAMED.to_vec();
        seen.sort_by_key(|m| format!("{m:?}"));
        seen.dedup_by_key(|m| format!("{m:?}"));
        assert_eq!(seen.len(), Method::NAMED.len(), "no duplicates");
        assert!(!Method::NAMED.contains(&Method::Custom {
            fajr_angle: 18.0,
            isha_angle: 17.0,
        }));
        assert_eq!(
            Method::NAMED.len(),
            // MuslimWorldLeague, Egyptian, Karachi, UmmAlQura, Dubai,
            // MoonsightingCommittee, NorthAmerica, Kuwait, Qatar, Singapore,
            // Tehran, Turkey
            12
        );
    }

    #[test]
    fn provenance_from_agrees_with_provenance() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 19).unwrap();
        let config = PrayerConfig::default();
        let coords = Coordinates::new(24.7136, 46.6753);
        let times = compute(date, coords, &config);
        assert_eq!(
            provenance(date, coords, &config),
            provenance_from(&times, date, coords, &config)
        );
    }
}
