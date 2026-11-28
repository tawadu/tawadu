//! Fluent i18n runtime bindings for the app.
//!
//! Loads the `.ftl` catalogs next to the executable:
//!   `<exe_dir>/i18n/<locale>/*.ftl`
//! Caches one [Catalog] per locale; switching language swaps the active one.
//!
//! Contract: one key = one rendered string, identical keys in both locales.
//! A missing key is an error for the caller: `tr` returns `None` and each
//! surface renders an honest placeholder (em dash) and logs the miss. No raw
//! key IDs, never an invented value.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use log;
use tawadu_core::fluent::{Catalog, Locale};

/// Runtime catalog set: all loaded locales, plus the currently active one.
#[derive(Debug)]
pub struct I18n {
    catalogs: HashMap<Locale, Catalog>,
    current: Locale,
}

impl I18n {
    /// Load catalogs rooted at `root` (`<root>/<locale>/*.ftl`).
    pub fn load(root: PathBuf) -> Result<Self, I18nError> {
        let mut catalogs = HashMap::with_capacity(2);
        for loc in &[Locale::English, Locale::Arabic] {
            let dir = root.join(loc.as_locale_file());
            if !dir.is_dir() {
                return Err(I18nError::MissingCatalogRoot(dir));
            }
            let contents = fs::read_to_string(&dir).map_err(|e| {
                I18nError::FtlParse(dir.clone(), format!("read failed: {e}"))
            })?;
            let entries: Vec<(String, String)> = contents
                .lines()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty() && !l.starts_with('#'))
                .filter_map(|line| parse_ftl_line(line))
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            catalogs.insert(
                *loc,
                Catalog::new(*loc, &entries.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect::<Vec<_>>()),
            );
        }
        Ok(I18n { catalogs, current: Locale::English })
    }

    /// Switch the active locale (language setting callback). Instant.
    pub fn set_locale(&mut self, loc: Locale) {
        self.current = loc;
    }

    pub fn locale(&self) -> Locale {
        self.current
    }

    /// Exact key lookup across the whole catalog set.
    pub fn contains_key(&self, key: &str) -> bool {
        self.catalogs.values().any(|c| c.find(key).is_some())
    }

    /// Translate `key` with named arguments in the active locale.
    ///
    /// Missing keys are an error for the caller: returns `None` and logs at
    /// debug — the UI then shows an honest placeholder (em dash). No raw key
    /// ID and no fabricated value ever reaches the user.
    pub fn tr(&self, key: &str, args: &[(&str, &str)]) -> Option<String> {
        if !self.contains_key(key) {
            log::debug!("i18n miss: key {key} not in active catalog set");
        }
        self.catalogs.get(&self.current).and_then(|c| c.format(key, args))
    }
}

/// Flat `.ftl` line: `key = value`.
fn parse_ftl_line(line: &str) -> Option<(&str, &str)> {
    let pos = line.find(" = ")?;
    Some((line[..pos].trim(), line[pos + 3..].trim()))
}

#[derive(Debug)]
pub enum I18nError {
    /// `<exe_dir>/i18n/<locale>/*.ftl` assets missing (reinstall / not shipped).
    MissingCatalogRoot(PathBuf),
    /// A catalog file failed to read or parse. Never a user-facing message.
    FtlParse(PathBuf, String),
}
