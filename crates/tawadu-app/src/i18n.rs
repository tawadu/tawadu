//! Phase 6A — the i18n service, built on the real `fluent` crate.
//!
//! The catalogs in `locales/{en,ar}/*.ftl` are generated from the bilingual
//! string docs by `scripts/gen_locales.py` — do NOT edit them by hand: fix
//! the docs and re-run the generator. `locales/manifest.json` is the key
//! inventory that the parity tests below pin against the shipped files.
//!
//! Contract (docs/archive/phase6-fluent-plan.md):
//! * a missing key, a missing argument, or a failed resolution all yield
//!   `None` — the caller shows an honest fallback and never renders a raw
//!   key id to the user;
//! * a catalog value may contain `{$x}` placeholders but never the other
//!   script — the generator enforces it, the parity tests re-check it.
//!
//! UI wiring (replacing the hardcoded `main.slint` strings) is Phase 6B;
//! this slice ships the service + catalogs + tests.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

/// Dedup set for missing-key warnings: one log line per (locale, key),
/// regardless of how often the UI re-queries the same key.
static MISSING_KEYS: Mutex<Option<HashSet<String>>> = Mutex::new(None);

fn log_missing_key(locale: &Locale, key: &str) {
    let mut guard = MISSING_KEYS
        .lock()
        .expect("missing-key dedup mutex poisoned");
    let set = guard.get_or_insert_with(HashSet::new);
    let dedup = format!("{locale:?}:{key}");
    if set.insert(dedup) {
        log::warn!("i18n: missing key {key:?} (locale {locale:?}); showing honest fallback");
    }
}

use fluent::types::{FluentNumber, FluentNumberOptions};
use fluent::{FluentArgs, FluentError, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

/// Locales Tawadu ships.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    English,
    Arabic,
}

impl Locale {
    fn langid(self) -> LanguageIdentifier {
        match self {
            Locale::English => "en".parse().expect("literal langid"),
            Locale::Arabic => "ar".parse().expect("literal langid"),
        }
    }
}

/// Maps the persisted settings language onto the i18n locale.
impl From<tawadu_core::settings::Language> for Locale {
    fn from(lang: tawadu_core::settings::Language) -> Self {
        match lang {
            tawadu_core::settings::Language::Arabic => Locale::Arabic,
            tawadu_core::settings::Language::English => Locale::English,
        }
    }
}

/// One loaded locale's catalog (all 8 modules merged into one bundle).
/// The *concurrent* specialization: the standard `FluentBundle` memoizer is
/// not `Sync`, which would forbid an `AppState` from crossing into Slint's
/// event-loop closures.
type Bundle = fluent::concurrent::FluentBundle<FluentResource>;

/// What `I18n::load` can fail with. Error payloads are digests, not
/// parser-crate types, so the public API doesn't leak `fluent-syntax`.
// Fields are only read via `Debug` (logged by `load_or_empty`), which the
// dead_code lint intentionally doesn't count.
#[allow(dead_code)]
#[derive(Debug)]
pub enum LoadError {
    /// One of the 18 catalogs is not valid Fluent syntax — a build
    /// invariant, since the catalogs are generated and parse-checked by
    /// the parity tests.
    Parse(String),
    /// A parsed catalog could not be registered in its bundle.
    Bundle(Vec<FluentError>),
}

/// The 18 embedded catalogs (plan §2 layout; 6B adds a home module). Embedded
/// at compile time so the app needs no filesystem access for its strings.
static CATALOGS: &[(Locale, &str)] = &[
    (
        Locale::English,
        include_str!("../../../locales/en/common.ftl"),
    ),
    (
        Locale::English,
        include_str!("../../../locales/en/audio.ftl"),
    ),
    (
        Locale::English,
        include_str!("../../../locales/en/athkar.ftl"),
    ),
    (
        Locale::English,
        include_str!("../../../locales/en/city.ftl"),
    ),
    (
        Locale::English,
        include_str!("../../../locales/en/highlat.ftl"),
    ),
    (
        Locale::English,
        include_str!("../../../locales/en/mosque.ftl"),
    ),
    (
        Locale::English,
        include_str!("../../../locales/en/calendar.ftl"),
    ),
    (
        Locale::English,
        include_str!("../../../locales/en/credits.ftl"),
    ),
    (
        Locale::English,
        include_str!("../../../locales/en/home.ftl"),
    ),
    (
        Locale::Arabic,
        include_str!("../../../locales/ar/common.ftl"),
    ),
    (
        Locale::Arabic,
        include_str!("../../../locales/ar/audio.ftl"),
    ),
    (
        Locale::Arabic,
        include_str!("../../../locales/ar/athkar.ftl"),
    ),
    (Locale::Arabic, include_str!("../../../locales/ar/city.ftl")),
    (
        Locale::Arabic,
        include_str!("../../../locales/ar/highlat.ftl"),
    ),
    (
        Locale::Arabic,
        include_str!("../../../locales/ar/mosque.ftl"),
    ),
    (
        Locale::Arabic,
        include_str!("../../../locales/ar/calendar.ftl"),
    ),
    (
        Locale::Arabic,
        include_str!("../../../locales/ar/credits.ftl"),
    ),
    (Locale::Arabic, include_str!("../../../locales/ar/home.ftl")),
];

/// Both loaded catalogs plus the active locale.
#[derive(Clone)]
pub struct I18n {
    en: Arc<Bundle>,
    ar: Arc<Bundle>,
    locale: Locale,
}

impl I18n {
    /// Loads both catalogs. Fails only if a catalog holds invalid Fluent
    /// syntax — the catalogs are generated and parse-checked (parity
    /// tests), so this is a build invariant, not a runtime condition.
    pub fn load() -> Result<Self, LoadError> {
        let mut en = Bundle::new_concurrent(vec![Locale::English.langid()]);
        let mut ar = Bundle::new_concurrent(vec![Locale::Arabic.langid()]);
        for (locale, source) in CATALOGS {
            // try_new reports parse errors as (partial resource, errors);
            // the partial resource is unusable, so only the errors propagate.
            let resource = match FluentResource::try_new(source.to_string()) {
                Ok(resource) => resource,
                Err((_failed, errors)) => {
                    let digest = errors
                        .iter()
                        .map(|e| format!("{e:?}"))
                        .collect::<Vec<_>>()
                        .join("; ");
                    return Err(LoadError::Parse(digest));
                }
            };
            match locale {
                Locale::English => en.add_resource(resource).map_err(LoadError::Bundle)?,
                Locale::Arabic => ar.add_resource(resource).map_err(LoadError::Bundle)?,
            }
        }
        Ok(Self {
            en: Arc::new(en),
            ar: Arc::new(ar),
            locale: Locale::English,
        })
    }

    /// Fail-soft load: on catalog failure, empty bundles — every `tr`
    /// returns `None` and the UI shows its honest fallback (the same
    /// behavior the app uses for an unavailable city DB or corpus).
    pub fn load_or_empty() -> Self {
        Self::load().unwrap_or_else(|error| {
            log::error!("i18n: catalogs failed to load: {error:?}; running with empty bundles");
            Self {
                en: Arc::new(Bundle::new_concurrent(vec![Locale::English.langid()])),
                ar: Arc::new(Bundle::new_concurrent(vec![Locale::Arabic.langid()])),
                locale: Locale::English,
            }
        })
    }

    /// Switches the active locale (language-picker callback).
    pub fn set_locale(&mut self, locale: Locale) {
        self.locale = locale;
    }

    /// The active locale.
    #[allow(dead_code)] // consumed by the UI layer in Phase 6B
    pub fn locale(&self) -> Locale {
        self.locale
    }

    fn bundle(&self) -> &Bundle {
        match self.locale {
            Locale::English => self.en.as_ref(),
            Locale::Arabic => self.ar.as_ref(),
        }
    }

    /// Translates `key` with the given `args`.
    ///
    /// Returns `None` when the key is absent from the active catalog, an
    /// argument the message needs is missing, or resolution fails — the
    /// caller must then show an honest fallback and never a raw key id.
    /// (No cross-locale fallback: parity guarantees both catalogs carry
    /// every key, so falling back would hide catalog drift.)
    pub fn tr(&self, key: &str, args: Option<&FluentArgs>) -> Option<String> {
        let bundle = self.bundle();
        let Some(message) = bundle.get_message(key) else {
            log_missing_key(&self.locale, key);
            return None;
        };
        let Some(pattern) = message.value() else {
            log_missing_key(&self.locale, key);
            return None;
        };
        let mut errors = Vec::new();
        let rendered = bundle.format_pattern(pattern, args, &mut errors);
        if errors.is_empty() {
            Some(strip_bidi_isolates(rendered))
        } else {
            None
        }
    }

    /// Translates `key` in BOTH locales: (English, Arabic). For model rows,
    /// which carry one label per script so the UI can pick by direction.
    /// Arms on the same `tr` failure semantics as `tr`.
    pub fn tr_both(&self, key: &str, args: Option<&FluentArgs>) -> Option<(String, String)> {
        let mut en_view = self.clone();
        en_view.set_locale(Locale::English);
        let mut ar_view = self.clone();
        ar_view.set_locale(Locale::Arabic);
        let en = en_view.tr(key, args)?;
        let ar = ar_view.tr(key, args)?;
        Some((en, ar))
    }
}

/// Drops the directional-isolate marks fluent-bundle inserts around
/// placeable values (U+2066–U+2069). They are invisible and correct in a
/// browser, but Slint shapes text with rustybuzz and applies RTL via the
/// element's `direction`, so leaving the control characters in risks
/// no-op or artifact rendering. Stripping them yields exactly the
/// documented copy.
fn strip_bidi_isolates(s: std::borrow::Cow<'_, str>) -> String {
    s.chars()
        .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
        .collect()
}

/// Builds a numeric argument value for `{$n}` slots and select expressions.
#[allow(dead_code)] // unit tests + Phase 6B callers
pub fn number_value(n: i64) -> FluentValue<'static> {
    FluentValue::Number(FluentNumber::new(n as f64, FluentNumberOptions::default()))
}

/// CLDR plural category for a count, per locale.
///
/// For `ar` this mirrors docs/athkar-ui-strings.md §6 (CLDR `ar`):
/// `one` = n%10=1 and n%100≠11, `two` = n%10=2 and n%100≠12, `few` =
/// n%100 in 3..=10, `many` = n%100 in 11..=99, `zero` = 0, `other` = the
/// rest (100 and up). The `ar` catalogs deliberately carry no `[zero]`
/// variant — 0 falls through to `*[other]`, and the UI hides the target
/// line entirely when a count is 0 rather than rendering "0 مرة".
#[allow(dead_code)] // unit tests + Phase 6B callers
pub fn plural_category(locale: Locale, n: i64) -> &'static str {
    if n < 0 {
        return "other";
    }
    let m10 = (n % 10) as i32;
    let m100 = (n % 100) as i32;
    match locale {
        Locale::English => {
            if n == 1 {
                "one"
            } else {
                "other"
            }
        }
        Locale::Arabic => {
            if n == 0 {
                "zero"
            } else if m10 == 1 && m100 != 11 {
                "one"
            } else if m10 == 2 && m100 != 12 {
                "two"
            } else if (3..=10).contains(&m100) {
                "few"
            } else if (11..=99).contains(&m100) {
                "many"
            } else {
                "other"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn i18n(locale: Locale) -> I18n {
        let mut i = I18n::load().expect("catalogs load (build invariant)");
        i.set_locale(locale);
        i
    }

    fn n_arg(n: i64) -> FluentArgs<'static> {
        let mut args = FluentArgs::new();
        args.set("n", number_value(n));
        args
    }

    #[test]
    fn load_succeeds() {
        I18n::load().expect("both catalogs load");
    }

    #[test]
    fn locale_selection_renders_active_catalog() {
        assert_eq!(
            i18n(Locale::English).tr("audio-title", None),
            Some("Audio".to_string())
        );
        assert_eq!(
            i18n(Locale::Arabic).tr("audio-title", None),
            Some("الصوت".to_string())
        );
        // Switching the locale at runtime flips which bundle answers.
        let mut i = i18n(Locale::English);
        i.set_locale(Locale::Arabic);
        assert_eq!(i.tr("audio-title", None), Some("الصوت".to_string()));
    }

    #[test]
    fn missing_key_returns_none_in_both_locales() {
        assert_eq!(
            i18n(Locale::English).tr("no-such-key", None),
            None,
            "en: missing key must be an error, never a raw id"
        );
        assert_eq!(
            i18n(Locale::Arabic).tr("no-such-key", None),
            None,
            "ar: missing key must be an error, never a raw id"
        );
    }

    #[test]
    fn retired_key_was_not_migrated() {
        assert_eq!(
            i18n(Locale::English).tr("phase5-ramadan-restore-theme", None),
            None
        );
        assert_eq!(
            i18n(Locale::Arabic).tr("phase5-ramadan-restore-theme", None),
            None
        );
    }

    #[test]
    fn missing_argument_is_an_error_not_a_blank() {
        // phase5-mosque-minutes-unit needs {$n}; none supplied → honest None.
        assert_eq!(
            i18n(Locale::English).tr("phase5-mosque-minutes-unit", None),
            None
        );
        assert_eq!(
            i18n(Locale::Arabic).tr("phase5-mosque-minutes-unit", None),
            None
        );
    }

    #[test]
    fn en_counted_noun_renders() {
        let i = i18n(Locale::English);
        assert_eq!(
            i.tr("phase5-mosque-minutes-unit", Some(&n_arg(1))),
            Some("1 min".to_string())
        );
        assert_eq!(
            i.tr("phase5-mosque-minutes-unit", Some(&n_arg(2))),
            Some("2 min".to_string())
        );
        assert_eq!(
            i.tr("phase5-mosque-minutes-unit", Some(&n_arg(52))),
            Some("52 min".to_string())
        );
    }

    #[test]
    fn ar_counted_noun_renders_documented_variants() {
        // docs/athkar-ui-strings.md §6: the numeral is dropped for one/two.
        let i = i18n(Locale::Arabic);
        assert_eq!(
            i.tr("phase5-mosque-minutes-unit", Some(&n_arg(1))),
            Some("دقيقة".to_string())
        );
        assert_eq!(
            i.tr("phase5-mosque-minutes-unit", Some(&n_arg(2))),
            Some("دقيقتان".to_string())
        );
        assert_eq!(
            i.tr("phase5-mosque-minutes-unit", Some(&n_arg(3))),
            Some("3 دقائق".to_string())
        );
        assert_eq!(
            i.tr("phase5-mosque-minutes-unit", Some(&n_arg(11))),
            Some("11 دقيقةً".to_string())
        );
        // 100 is `other`, not `many` (docs §6: many = 11–99).
        assert_eq!(
            i.tr("phase5-mosque-minutes-unit", Some(&n_arg(100))),
            Some("100 دقيقة".to_string())
        );
    }

    #[test]
    fn plural_category_matches_documented_table() {
        for (n, expected) in [
            (0, "zero"),
            (1, "one"),
            (2, "two"),
            (3, "few"),
            (10, "few"),
            (11, "many"),
            (99, "many"),
            (100, "other"),
            (101, "one"),
            (102, "two"),
            (110, "few"),
            (111, "many"),
            (200, "other"),
        ] {
            assert_eq!(plural_category(Locale::Arabic, n), expected, "ar n={n}");
        }
        for (n, expected) in [(0, "other"), (1, "one"), (2, "other"), (5, "other")] {
            assert_eq!(plural_category(Locale::English, n), expected, "en n={n}");
        }
    }

    #[test]
    fn select_expression_branches_on_count_in_en() {
        let i = i18n(Locale::English);
        let mut args = FluentArgs::new();
        args.set("count", number_value(1));
        args.set("events", "1 time");
        assert_eq!(
            i.tr("phase5-highlat-strip-plain-estimated", Some(&args)),
            Some("1 time is estimated.".to_string())
        );
        let mut args = FluentArgs::new();
        args.set("count", number_value(2));
        args.set("events", "2 times");
        assert_eq!(
            i.tr("phase5-highlat-strip-plain-estimated", Some(&args)),
            Some("2 times are estimated.".to_string())
        );
    }

    #[test]
    fn select_key_is_a_single_string_in_ar() {
        // The Arabic side of the N6 keys is one string; the copula choice
        // is the caller's (docs/phase5-ui-strings.md §6).
        let i = i18n(Locale::Arabic);
        let mut args = FluentArgs::new();
        args.set("count", number_value(1));
        args.set("events", "الوقت");
        assert_eq!(
            i.tr("phase5-highlat-strip-plain-estimated", Some(&args)),
            Some("يُقدَّر الوقت.".to_string())
        );
    }

    #[test]
    fn undefined_time_is_an_em_dash_not_a_fake_time() {
        // Phase 5 contract: undefined times stay `Option` upstream and
        // render as an em dash, never "00:00".
        assert_eq!(
            i18n(Locale::English).tr("phase5-highlat-none", None),
            Some("—".to_string())
        );
        assert_eq!(
            i18n(Locale::Arabic).tr("phase5-highlat-none", None),
            Some("—".to_string())
        );
    }

    #[test]
    fn corpus_credit_is_a_latin_pass_through_in_both_locales() {
        // The licence text is legal copy: it passes through untranslated in
        // BOTH locales (a variable value, so it is not catalog copy).
        let i = i18n(Locale::Arabic);
        let mut args = FluentArgs::new();
        args.set("credit", "MIT — Azkar API (pass-through)");
        assert_eq!(
            i.tr("athkar-corpus-credit", Some(&args)),
            Some("MIT — Azkar API (pass-through)".to_string())
        );
    }

    #[test]
    fn settings_language_maps_onto_locale() {
        use tawadu_core::settings::Language;
        assert_eq!(Locale::from(Language::Arabic), Locale::Arabic);
        assert_eq!(Locale::from(Language::English), Locale::English);
    }
}

#[cfg(test)]
mod parity {
    //! Programmatic parity gate (plan §7): set-diff between
    //! `locales/manifest.json` (the doc key inventory produced by
    //! `scripts/gen_locales.py`) and the shipped en/ar catalogs, plus the
    //! one-script-per-locale rule. A set-diff, not a hand count.
    use std::collections::BTreeSet;

    use fluent_syntax::ast;

    use super::{Locale, CATALOGS};

    const MANIFEST: &str = include_str!("../../../locales/manifest.json");

    /// Total active keys (the manifest's single inventory; 383 active, retired excluded).
    const ACTIVE_KEY_COUNT: usize = 383;

    fn parse_all() -> Vec<(Locale, ast::Resource<&'static str>)> {
        CATALOGS
            .iter()
            .map(|(locale, source)| {
                let resource =
                    fluent_syntax::parser::parse(*source).unwrap_or_else(|(_, errors)| {
                        panic!("catalog fails to parse as Fluent:\n{errors:?}")
                    });
                (*locale, resource)
            })
            .collect()
    }

    fn key_names(resource: &ast::Resource<&'static str>) -> BTreeSet<&'static str> {
        resource
            .body
            .iter()
            .filter_map(|entry| match entry {
                ast::Entry::Message(message) => Some(message.id.name),
                ast::Entry::Term(_)
                | ast::Entry::Comment(_)
                | ast::Entry::GroupComment(_)
                | ast::Entry::ResourceComment(_)
                | ast::Entry::Junk { .. } => None,
            })
            .collect()
    }

    /// Collects every piece of rendered copy (text runs + literal values);
    /// variable/term/function names are scaffolding and excluded.
    fn collect_expression<'a>(expression: &'a ast::Expression<&'a str>, out: &mut Vec<&'a str>) {
        match expression {
            ast::Expression::Select { variants, .. } => {
                for variant in variants {
                    collect_pattern(&variant.value, out);
                }
            }
            ast::Expression::Inline(inline) => collect_inline(inline, out),
        }
    }

    fn collect_inline<'a>(inline: &'a ast::InlineExpression<&'a str>, out: &mut Vec<&'a str>) {
        match inline {
            ast::InlineExpression::StringLiteral { value, .. } => out.push(value),
            ast::InlineExpression::NumberLiteral { value, .. } => out.push(value),
            _ => {}
        }
    }

    fn collect_pattern<'a>(pattern: &'a ast::Pattern<&'a str>, out: &mut Vec<&'a str>) {
        for element in &pattern.elements {
            match element {
                ast::PatternElement::TextElement { value } => out.push(value),
                ast::PatternElement::Placeable { expression } => {
                    collect_expression(expression, out)
                }
            }
        }
    }

    fn text_runs<'a>(resource: &'a ast::Resource<&'a str>) -> Vec<&'a str> {
        let mut out = Vec::new();
        for entry in &resource.body {
            if let ast::Entry::Message(message) = entry {
                if let Some(pattern) = &message.value {
                    collect_pattern(pattern, &mut out);
                }
            }
        }
        out
    }

    fn split_by_locale(
        resources: Vec<(Locale, ast::Resource<&'static str>)>,
    ) -> (BTreeSet<&'static str>, BTreeSet<&'static str>) {
        let mut en = BTreeSet::new();
        let mut ar = BTreeSet::new();
        for (locale, resource) in resources {
            match locale {
                Locale::English => en.extend(key_names(&resource)),
                Locale::Arabic => ar.extend(key_names(&resource)),
            }
        }
        (en, ar)
    }

    #[test]
    fn all_eighteen_catalogs_parse_with_no_junk() {
        let resources = parse_all();
        assert_eq!(resources.len(), 18, "plan §2 layout: 9 modules × 2 locales");
        for (locale, resource) in resources {
            let junk = resource
                .body
                .iter()
                .filter(|entry| matches!(entry, ast::Entry::Junk { .. }))
                .count();
            assert_eq!(junk, 0, "{locale:?} contains junk entries");
        }
    }

    #[test]
    fn en_and_ar_key_sets_are_identical() {
        let (en, ar) = split_by_locale(parse_all());
        assert_eq!(
            en, ar,
            "en/ar key set difference (mechanical, not hand-counted)"
        );
    }

    #[test]
    fn key_sets_match_the_manifest_inventory() {
        let manifest: serde_json::Value =
            serde_json::from_str(MANIFEST).expect("manifest.json parses");
        let inventory: BTreeSet<&str> = manifest["keys"]
            .as_array()
            .expect("manifest has a keys array")
            .iter()
            .map(|value| value.as_str().expect("manifest keys are strings"))
            .collect();
        let (en, ar) = split_by_locale(parse_all());
        assert_eq!(en, inventory, "en catalog ≠ manifest inventory");
        assert_eq!(ar, inventory, "ar catalog ≠ manifest inventory");
    }

    #[test]
    fn active_key_count_and_retired_key_exclusion() {
        let (en, ar) = split_by_locale(parse_all());
        assert_eq!(en.len(), ACTIVE_KEY_COUNT, "en active key count");
        assert_eq!(ar.len(), ACTIVE_KEY_COUNT, "ar active key count");
        assert!(
            !en.contains("phase5-ramadan-restore-theme"),
            "retired key must not be migrated"
        );
        assert!(
            !ar.contains("phase5-ramadan-restore-theme"),
            "retired key must not be migrated"
        );
    }

    #[test]
    fn one_script_per_rendered_run() {
        // Plan §3.5: a catalog value may contain {$x} placeholders but no
        // letters of the other script — each rendered Text run is one
        // script, and placeholder values carry data, not copy.
        for (locale, resource) in parse_all() {
            for run in text_runs(&resource) {
                let other_script = match locale {
                    Locale::Arabic => run.chars().any(|c| c.is_ascii_alphabetic()),
                    Locale::English => run.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)),
                };
                assert!(
                    !other_script,
                    "{locale:?}: rendered run {run:?} carries the other script"
                );
            }
        }
    }
}
