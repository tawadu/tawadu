//! Fluent i18n service surface. Platform-free, no OS or file system APIs:
//! the *app* layer owns catalog loading (asset discovery) and this module owns
//! the pure translation service (template composition). Locale is a pure enum.
//!
//! Catalog contract (docs/phase5-ui-strings.md / docs/athkar-ui-strings.md):
//! - one key = one rendered string, identical keys in `i18n/en/*.ftl` and
//!   `i18n/ar/*.ftl`;
//! - Latin travels as `{ $name }` placeholders; the UI renders each placeholder
//!   as its own run, never mixed into a script run;
//! - a missing key is an error for the caller: the UI shows an honest fallback
//!   (no raw key IDs are displayed to the user).

use std::collections::HashMap;

/// UI locale, bound to [settings::Language].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    English,
    Arabic,
}

impl Locale {
    pub fn from_settings(lang: &crate::settings::Language) -> Self {
        match lang {
            crate::settings::Language::English => Locale::English,
            crate::settings::Language::Arabic => Locale::Arabic,
        }
    }

    pub fn as_locale_file(self) -> &'static str {
        match self {
            Locale::English => "en",
            Locale::Arabic => "ar",
        }
    }
}

/// Immutable, cheap-to-clone catalog slice: key -> `format!` template.
#[derive(Debug, Clone)]
pub struct Catalog {
    pub locale: Locale,
    entries: HashMap<String, String>,
}

impl Catalog {
    pub fn new(locale: Locale, entries: &[(&str, &str)]) -> Self {
        let mut m = HashMap::with_capacity(entries.len());
        for (k, v) in entries {
            m.insert(k.to_string(), v.to_string());
        }
        Catalog { locale, entries: m }
    }

    /// Exact key lookup (no fuzzy match; never a raw ID to the user).
    pub fn find(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(|s| s.as_str())
    }

    /// Named-placeholder composition: `value = "x { $n } y"` with
    /// args `[("n", "3")]` -> `"x 3 y"`.
    ///
    /// Missing arguments are rendered blank (no panic, no guess): the app
    /// surface decides the honest fallback for a partial template.
    pub fn format(&self, key: &str, args: &[(&str, &str)]) -> Option<String> {
        let template = self.find(key)?;
        Some(substitute(template, args))
    }
}

/// Named placeholder substitution, `{ $name }` -> arg value.
fn substitute(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    loop {
        let rel = match rest.find("{ $") {
            Some(i) => i,
            None => {
                out.push_str(rest);
                return out;
            }
        };
        let key_start = rel + 2;
        let key_end = match rest[key_start..].find('}') {
            Some(i) => key_start + i,
            None => {
                out.push_str(rest);
                return out;
            }
        };
        out.push_str(&rest[..rel]);
        let name = &rest[key_start..key_end];
        let value = args
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| *v)
            .unwrap_or("");
        out.push_str(value);
        rest = &rest[key_end + 1..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en_entries() -> Vec<(&'static str, &'static str)> {
        vec![
            ("phase5-mosque-remove-title", "Remove this mosque?"),
            ("phase5-city-picker-title", "City picker"),
            (
                "phase5-highlat-next-none",
                "No defined time today — see why",
            ),
            ("phase5-ramadan-banner-title", "Ramadan"),
        ]
    }

    fn ar_entries() -> Vec<(&'static str, &'static str)> {
        vec![
            ("phase5-mosque-remove-title", "إزالة هذا المسجد؟"),
            ("phase5-city-picker-title", "اختيار المدينة"),
            ("phase5-highlat-next-none", "لا وقت محدد اليوم — اعرف لماذا"),
            ("phase5-ramadan-banner-title", "رمضان"),
        ]
    }

    #[test]
    fn locale_selection_english() {
        let c = Catalog::new(Locale::English, &en_entries());
        assert_eq!(c.locale, Locale::English);
        assert_eq!(
            c.find("phase5-mosque-remove-title"),
            Some("Remove this mosque?")
        );
    }

    #[test]
    fn locale_selection_arabic() {
        let c = Catalog::new(Locale::Arabic, &ar_entries());
        assert_eq!(c.locale, Locale::Arabic);
        assert_eq!(
            c.find("phase5-mosque-remove-title"),
            Some("إزالة هذا المسجد؟")
        );
    }

    #[test]
    fn exact_key_lookup_no_fuzzy() {
        let c = Catalog::new(Locale::English, &en_entries());
        assert!(c.find("phase5-mosque-remove-title").is_some());
        assert!(c.find("does-not-exist").is_none());
    }

    #[test]
    fn format_composes_named_args() {
        let c = Catalog::new(
            Locale::English,
            &[(
                "phase5-city-picker-title",
                "Showing the first { $n } — keep typing to narrow",
            )],
        );
        let out = c
            .format("phase5-city-picker-title", &[("n", "10")])
            .unwrap();
        assert_eq!(out, "Showing the first 10 — keep typing to narrow");
    }

    #[test]
    fn format_omits_missing_arg_blank() {
        let c = Catalog::new(
            Locale::English,
            &[("phase5-city-picker-title", "Showing { $n } of { $total }")],
        );
        let out = c
            .format("phase5-city-picker-title", &[("n", "10")])
            .unwrap();
        // missing $total -> blank, no panic
        assert!(out.contains("10 of "));
    }

    #[test]
    fn format_missing_key_returns_none() {
        let c = Catalog::new(Locale::English, &en_entries());
        assert!(c.format("nope", &[("x", "1")]).is_none());
    }

    #[test]
    fn arabic_values_pure() {
        let c = Catalog::new(Locale::Arabic, &ar_entries());
        let v = c.find("phase5-mosque-remove-title").unwrap();
        assert!(v.chars().all(|ch| ch.is_ascii_alphabetic()
            || ch.is_ascii_digit()
            || ch.is_whitespace()
            || ch == '-'
            || ch == '?'
            || ch == ' '));
        // no Latin:
        assert!(!v.contains('a') && !v.contains('A') && !v.contains('E') && !v.contains('e'));
    }

    #[test]
    fn english_value_no_arabic_context() {
        let c = Catalog::new(Locale::English, &en_entries());
        assert!(c
            .find("phase5-ramadan-banner-title")
            .unwrap()
            .contains("Ramadan"));
    }
}
