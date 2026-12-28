//! Regression guard for the i18n apply path.
//!
//! A string can be catalogued, exposed as an `AppI18n` property, and read by
//! the UI while `apply_i18n` never calls its setter — it then silently stays
//! on the English default in the other locale. Check the wiring statically:
//!
//! 1. **read → set.** Every `AppI18n.<name>` property read by `ui/*.slint`
//!    must be set by `apply_i18n`. The setter must be a real call on the
//!    `AppI18n` global — `g.set_<name>(…)` in `src/i18n_apply.rs` (where
//!    `let g = ui.global::<AppI18n>()`) — NOT any `.set_<name>` text that
//!    happens to appear elsewhere in `src/`: a string scanner that accepts
//!    `ui.set_audio_volume(…)` as the setter for `AppI18n.audio-volume`
//!    false-passes on exactly the bug it is meant to catch.
//! 2. **set → declared.** Every `g.set_<name>` in the apply path must target a
//!    property that is declared in the `AppI18n` block (any type: `rtl` is a
//!    bool). A setter whose property was renamed or removed in the Slint
//!    global otherwise silently stops updating the property the UI reads.
//!
//! Together the two directions close the loop `read ⊆ set ⊆ declared`: a
//! property is only "checked" when it is declared AND really set. Properties
//! that are declared but not read yet (the UI has not adopted them) and
//! properties that are read but not declared do not exist by construction —
//! the reverse check reports the second, the forward check the first. Pruning
//! unused declared properties is a separate pass.

use std::collections::BTreeSet;

const SLINT: &str = include_str!("../../../ui/main.slint");
const TYPES: &str = include_str!("../../../ui/types.slint");
const APPLY: &str = include_str!("../src/i18n_apply.rs");

fn app_i18n_block(src: &str) -> &str {
    const OPEN: &str = "export global AppI18n {";
    let start = src.find(OPEN).expect("AppI18n global not found") + OPEN.len();
    let rest = &src[start..];
    let end = rest
        .find("\n}")
        .expect("AppI18n block closing brace not found");
    &rest[..end]
}

/// Every `in property <type> name` declared on the `AppI18n` global, whatever
/// its type (string properties plus the `rtl` bool).
fn declared_properties(src: &str) -> BTreeSet<String> {
    app_i18n_block(src)
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("in property <")?;
            let after_type = &rest[rest.find('>')? + 1..];
            let name = after_type.split(':').next()?.trim();
            (!name.is_empty()).then(|| name.to_owned())
        })
        .collect()
}

/// Just the string properties — the set the UI's text bindings read.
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

/// `AppI18n.<name>` reads anywhere in the Slint sources.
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

/// The property names actually SET on the `AppI18n` global: `g.set_<name>(`
/// calls in `i18n_apply.rs` (a call, not a mention — `g.set_x` is only a
/// setter when it is followed by `(`). Comment lines are skipped so a comment
/// that spells out a setter cannot satisfy the check.
fn apply_setters(src: &str) -> BTreeSet<String> {
    const PREFIX: &str = "g.set_";
    let mut out = BTreeSet::new();
    for raw in src.lines() {
        let line = raw.trim();
        if line.starts_with("//") {
            continue;
        }
        // Drop a trailing `// …` comment so text inside it is not scanned.
        let code = match line.find("//") {
            Some(at) => &line[..at],
            None => line,
        };
        let mut idx = 0;
        while let Some(rel) = code[idx..].find(PREFIX) {
            let start = idx + rel + PREFIX.len();
            let end = code[start..]
                .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
                .map(|n| start + n)
                .unwrap_or(code.len());
            let name = &code[start..end];
            // Continuation lines of a multi-line call still see their own
            // `g.set_<name>(` head: the name is only a setter if this same
            // line opens the call.
            if !name.is_empty() && code[end..].trim_start().starts_with('(') {
                out.insert(name.to_owned());
            }
            idx = end;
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
    let read = ui_reads(&format!("{SLINT}\n{TYPES}"), &props);
    let set = apply_setters(APPLY);

    // A scanner that silently finds nothing would pass every check below.
    assert!(
        read.len() > 100,
        "the UI read scan found only {} AppI18n reads — the scanner is broken",
        read.len()
    );
    assert!(
        set.len() > 100,
        "the apply scan found only {} g.set_* calls — the scanner is broken",
        set.len()
    );

    let missing: Vec<&str> = read
        .iter()
        .map(String::as_str)
        .filter(|key| !set.contains(&snake(key)))
        .collect();

    assert!(
        missing.is_empty(),
        "These AppI18n properties are read by ui/*.slint but apply_i18n never sets them \
         (no g.set_* call in src/i18n_apply.rs — they would stay on their English default): \
         {missing:#?}"
    );
}

#[test]
fn every_apply_setter_targets_a_declared_app_i18n_property() {
    // Slint properties are kebab-case, the generated setters snake_case.
    let declared: BTreeSet<String> = declared_properties(SLINT)
        .iter()
        .map(|p| snake(p))
        .collect();
    let set = apply_setters(APPLY);

    assert!(
        set.len() > 100,
        "the apply scan found only {} g.set_* calls — the scanner is broken",
        set.len()
    );

    let undeclared: Vec<&str> = set
        .iter()
        .map(String::as_str)
        .filter(|name| !declared.contains(*name))
        .collect();

    assert!(
        undeclared.is_empty(),
        "These g.set_* calls in src/i18n_apply.rs target properties that are not declared \
         in the AppI18n block of ui/main.slint (a renamed/removed property would silently \
         keep its English default): {undeclared:#?}"
    );
}

#[test]
fn setter_scan_only_accepts_calls_on_the_app_i18n_global() {
    // The scanner that let `ui.set_audio_volume` count as the setter for
    // `AppI18n.audio-volume` is exactly the false-pass being fixed: only
    // `g.set_*` calls (and not commented-out ones) are setters.
    let sample = "    ui.set_audio_volume(50);\n\
                  \x20   // g.set_rtl(true);\n\
                  \x20   if let Some(s) = i18n { g.set_phase5_cal_back(s.into()); }\n";
    let found: Vec<String> = apply_setters(sample).into_iter().collect();
    assert_eq!(found, vec!["phase5_cal_back".to_string()]);
}
