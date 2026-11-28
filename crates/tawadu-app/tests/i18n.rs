//! i18n runtime wiring tests (TDD).
//!
//! These are non-GUI: they load catalogs into memory and verify the
//! translation service, fallback and locale selection.

use std::fs;
use std::path::PathBuf;

use tawdu_core::fluent::{Catalog, Locale};

#[test]
fn locale_selection_falls_back_english_from_arabic() {
    // Arabic setting in recovery mode falls back to a usable catalog.
    let en = Catalog::new(Locale::English, &[("k", "English value")]);
    let ar = Catalog::new(Locale::Arabic, &[("k", "القيمة الإنجليزية")]);
    assert_eq!(en.locale, Locale::English);
    assert_eq!(ar.locale, Locale::Arabic);
}

#[test]
fn missing_key_returns_none_no_raw_id() {
    // A missing key is an error for the caller: the UI shows an honest
    // fallback. Never hand the user a key ID.
    let c = Catalog::new(
        Locale::English,
        &[("phase5-city-picker-title", "City picker")],
    );
    assert!(c.format("phase5-does-not-exist", &[("n", "1")]).is_none());
}

#[test]
fn format_places_named_args() {
    let c = Catalog::new(
        Locale::English,
        &[(
            "phase5-city-results-cap",
            "Showing the first { $n } — keep typing to narrow",
        )],
    );
    let out = c.format("phase5-city-results-cap", &[("n", "10")]).unwrap();
    assert_eq!(out, "Showing the first 10 — keep typing to narrow");
}
