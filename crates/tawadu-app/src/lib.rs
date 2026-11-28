//! Tawadu app — library target (enables integration tests; the `tawadu-app`
//! binary remains the GUI entry point.
//!
//! Public surface: [fluent] module (translation service) + [i18n] runtime
//! bindings (catalog loading, language switching).

/// Runtime i18n bindings: loads `.ftl` catalogs shipped next to the executable
/// (`<exe_dir>/i18n/<locale>/*.ftl`), serves translations and lets the UI
/// switch language at runtime (persisted in settings).
pub mod i18n;

#[test]
fn fluent_service_units() {
    // locale selection
    assert_eq!(tawadu_core::fluent::Locale::English, tawadu_core::fluent::Locale::English);
    assert_ne!(tawadu_core::fluent::Locale::English, tawadu_core::fluent::Locale::Arabic);
    // catalog semantics: exact key lookup, named args
    let en = tawadu_core::fluent::Catalog::new(
        tawadu_core::fluent::Locale::English,
        &[
            ("phase5-city-picker-title", "City picker"),
            ("phase5-city-results-cap", "Showing the first { $n }",),
        ],
    );
    assert_eq!(en.find("phase5-city-picker-title"), Some("City picker"));
    assert_eq!(
        en.format("phase5-city-results-cap", &[("n", "7")]),
        Some("Showing the first 7".to_string())
    );
    // missing key -> None, never a raw id
    assert!(en.find("phase5-does-not-exist").is_none());
}

#[test]
fn i18n_fallback_is_honest() {
    // the app translates with the *loaded* catalog; a missing key is an error
    // for the caller and must never surface a raw key id or a fabricated value
    let en = tawadu_core::fluent::Catalog::new(
        tawadu_core::fluent::Locale::English,
        &[("phase5-city-results-cap", "Showing the first { $n }")],
    );
    assert_eq!(
        en.format("phase5-city-results-cap", &[("n", "7")]),
        Some("Showing the first 7".to_string())
    );
    assert!(en.find("phase5-does-not-exist").is_none());
}
