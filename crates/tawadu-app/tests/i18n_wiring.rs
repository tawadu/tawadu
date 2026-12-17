//! Regression guard for the i18n apply path.
//!
//! A string can be catalogued, exposed as an `AppI18n` property, and read by
//! the UI while `apply_i18n` never calls its setter — it then silently stays
//! on the English default in the other locale. Check the wiring statically:
//! every property the UI actually reads must have a `set_*` call somewhere in
//! the app crate's `src/` tree (the apply code lives in `i18n_apply.rs`, not
//! necessarily next to the entry point — scan every module, not just main.rs).

use std::collections::BTreeSet;

const SLINT: &str = include_str!("../../../ui/main.slint");

/// Every `.rs` file under `src/`, concatenated — the setter may live in any module.
fn app_sources() -> String {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = String::new();
    let mut stack = vec![dir];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).expect("src dir readable") {
            let path = entry.expect("dir entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push_str(&std::fs::read_to_string(&path).expect("read source"));
                out.push('\n');
            }
        }
    }
    out
}

fn app_i18n_block(src: &str) -> &str {
    const OPEN: &str = "export global AppI18n {";
    let start = src.find(OPEN).expect("AppI18n global not found") + OPEN.len();
    let rest = &src[start..];
    let end = rest
        .find("\n}")
        .expect("AppI18n block closing brace not found");
    &rest[..end]
}

fn string_properties(src: &str) -> BTreeSet<String> {
    app_i18n_block(src)
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let rest = line.strip_prefix("in property <string> ")?;
            let name = rest.split(':').next()?.trim();
            (!name.is_empty()).then(|| name.to_owned())
        })
        .collect()
}

fn ui_reads(slint: &str, known: &BTreeSet<String>) -> BTreeSet<String> {
    const PREFIX: &str = "AppI18n.";
    let mut out = BTreeSet::new();
    let mut idx = 0;
    while let Some(rel) = slint[idx..].find(PREFIX) {
        let start = idx + rel + PREFIX.len();
        let end = slint[start..]
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
            .map(|n| start + n)
            .unwrap_or(slint.len());
        let name = &slint[start..end];
        if known.contains(name) {
            out.insert(name.to_owned());
        }
        idx = end;
    }
    out
}

fn setters(main_rs: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for raw in main_rs.lines() {
        let line = raw.trim();
        if line.starts_with("//") {
            continue;
        }
        let mut rest = line;
        while let Some(pos) = rest.find(".set_") {
            let after = &rest[pos + 5..];
            let name: String = after
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
                .collect();
            if !name.is_empty() {
                out.insert(name.clone());
                rest = &after[name.len()..];
            } else {
                rest = after;
            }
        }
    }
    out
}

fn snake(key: &str) -> String {
    key.replace('-', "_")
}

#[test]
fn every_ui_bound_i18n_property_has_an_apply_setter() {
    let props = string_properties(SLINT);
    let read = ui_reads(SLINT, &props);
    let set = setters(&app_sources());

    let missing: Vec<&str> = read
        .iter()
        .map(String::as_str)
        .filter(|key| !set.contains(&snake(key)))
        .collect();

    assert!(
        missing.is_empty(),
        "These AppI18n properties are read by ui/main.slint but apply_i18n never sets them \
         (they would stay on their English default): {missing:#?}"
    );
}
