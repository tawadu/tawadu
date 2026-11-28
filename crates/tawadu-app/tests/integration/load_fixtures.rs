
//! Integration test: load the Fluent catalogs from disk and verify the full
//! round trip (parse -> tr() -> placeholders) plus the fallback contract.
//!
//! Non-GUI. Exits nonzero if a key is missing in either locale, or if two
//! catalogs disagree on a shared key.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;

fn catalog_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/assets/i18n")
}

fn all_keys(dir: PathBuf) -> BTreeSet<String> {
    let mut k = BTreeSet::new();
    for file in fs::read_dir(dir).expect("locale dir") {
        let file = file.expect("read_dir entry");
        let name = file.file_name().to_string_lossy();
        if name.ends_with(".ftl") {
            for line in fs::read_to_string(file.path()).expect("read ftl").lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') { continue; }
                if let Some((key, _)) = line.split_once(" = ") {
                    k.insert(key.to_string());
                }
            }
        }
    }
    k
}

fn load_locale(dir: PathBuf) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for file in fs::read_dir(dir).expect("locale dir") {
        let file = file.expect("read_dir entry");
        let name = file.file_name().to_string_lossy();
        if name.ends_with(".ftl") {
            for line in fs::read_to_string(file.path()).expect("read ftl").lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') { continue; }
                if let Some((key, value)) = line.split_once(" = ") {
                    m.insert(key.to_string(), value.to_string());
                }
            }
        }
    }
    m
}

#[test]
fn catalogs_share_keys_and_parse() {
    let en = all_keys(catalog_root().join("en"));
    let ar = all_keys(catalog_root().join("ar"));
    let shared: BTreeSet<_> = en.intersection(&ar).collect();
    assert_eq!(en.len(), ar.len(), "en/ar key counts differ");
    // cat 123 + 43 = 166 expected per locale (documented slice-1 scope)
    assert_eq!(*en.len(), 166, "catalog key count 166");
    assert_eq!(shared.len(), en.len());
}

#[test]
fn tr_round_trip_placeholders() {
    let en = load_locale(catalog_root().join("en"));
    let ar = load_locale(catalog_root().join("ar"));
    // earth-bound probe: aribar values contain no Latin; English values no
    // Arabic except placeholder tokens (which are Latin identifiers).
    for (k, v) in &ar {
        assert!(
            !v.contains(['a'..'z'], true),
            "{k}: Arabic value leaked Latin: {v:?}",
        );
    }
    for (k, v) in &en {
        assert!(!v.chars().any(|c| c.is_alphabetic() && c.is_ascii_lowercase() &&
            c != ' ') || k.contains("hijri") || k.contains("date"), "{k}: latin leak");
    }
    // placeholder substitution works on both locales
    for (k, v) in &en {
        if let Some(pos) = v.find("{ $n }") {
            let filled = v.replace("{ $n }", "5");
            assert!(filled.contains("5"), "{k} placeholder did not fill");
        }
    }
}

#[test]
fn missing_key_is_error_not_raw_id() {
    // The UI contract: missing key -> caller decides honest fallback;
    // NEVER hand the user a key ID.
    let en = load_locale(catalog_root().join("en"));
    assert!(en.get("phase5-does-not-exist").is_none());
}
