//! City picker: bundled city DB lookup, background search worker, location apply.

use crate::*;

pub(crate) fn city_rows(query: &str) -> Vec<CityRow> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    CITIES
        .iter()
        .filter(|city| {
            city.name.to_ascii_lowercase().contains(&needle) || city.name_ar.contains(&needle)
        })
        .take(4)
        .map(|city| CityRow {
            name: city.name.into(),
            name_ar: city.name_ar.into(),
            country: city.country.into(),
        })
        .collect()
}

/// Locate the bundled derived city DB: next to the exe (installed layout,
/// Phase 6 revisits) or the workspace assets dir in dev. Opening is cheap —
/// indexes are PRE-BUILT by scripts/build_city_db.py (the off-UI-thread
/// index condition is satisfied at build time, not startup).
pub(crate) fn city_db_path() -> Option<std::path::PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for cand in [dir.join("assets/cities.db"), dir.join("cities.db")] {
                if cand.exists() {
                    return Some(cand);
                }
            }
        }
    }
    let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/cities.db");
    if dev.exists() {
        return Some(dev);
    }
    None
}

pub(crate) fn recents_model(state: &AppState) -> ModelRc<CityResult> {
    let rows: Vec<CityResult> = state
        .settings
        .recent_cities
        .iter()
        .enumerate()
        .map(|(i, r)| CityResult {
            id: i.to_string().into(),
            name: if r.name.is_empty() {
                format!("{:.4}, {:.4}", r.latitude, r.longitude)
            } else {
                r.name.clone()
            }
            .into(),
            name_ar: r.name_ar.clone().into(),
            country: String::new().into(),
            region_line: r.timezone.clone().into(),
            timezone: r.timezone.clone().into(),
        })
        .collect();
    ModelRc::new(VecModel::from(rows))
}

/// N10: the outcome of one picker search, posted back from the worker thread.
pub(crate) enum PickerSearch {
    Hits(Vec<CityHit>),
    DbMissing,
    Failed,
}

/// N10: the city search runs on its own thread. The substring fallback scans
/// the whole alias table (~70 ms) and must never run on the UI thread. The
/// worker owns a private read-only connection; queries and results carry a
/// sequence number so a slow older search can never overwrite a newer one.
pub(crate) struct CitySearchWorker {
    tx: mpsc::Sender<(u64, String)>,
    rx: mpsc::Receiver<(u64, String, PickerSearch)>,
    next_seq: u64,
}

impl CitySearchWorker {
    pub(crate) fn spawn() -> Option<Self> {
        let path = city_db_path()?;
        let (q_tx, q_rx) = mpsc::channel::<(u64, String)>();
        let (r_tx, r_rx) = mpsc::channel::<(u64, String, PickerSearch)>();
        std::thread::Builder::new()
            .name("city-search".into())
            .spawn(move || {
                let db = match CityDb::open(&path) {
                    Ok(db) => db,
                    Err(e) => {
                        log::error!("city search worker: cannot open the DB: {e}");
                        // Fail-soft forever: answer every query honestly
                        // rather than leaving the picker blank.
                        while let Ok((seq, q)) = q_rx.recv() {
                            if r_tx.send((seq, q, PickerSearch::DbMissing)).is_err() {
                                break;
                            }
                        }
                        return;
                    }
                };
                while let Ok((seq, q)) = q_rx.recv() {
                    let out = match db.search(&q, 50) {
                        Ok(h) => PickerSearch::Hits(h),
                        Err(e) => {
                            log::error!("city search failed: {e}");
                            PickerSearch::Failed
                        }
                    };
                    if r_tx.send((seq, q, out)).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self {
            tx: q_tx,
            rx: r_rx,
            next_seq: 0,
        })
    }

    pub(crate) fn submit(&mut self, query: String) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        let _ = self.tx.send((seq, query));
    }

    /// Newest result posted so far, if any.
    pub(crate) fn poll(&self) -> Option<(u64, String, PickerSearch)> {
        let mut latest = None;
        while let Ok(msg) = self.rx.try_recv() {
            latest = Some(msg);
        }
        latest
    }
}

/// Render one picker search outcome: prefix (+substring fallback) hits,
/// population-ranked, capped 50 with the honest cap caption; duplicate
/// names get the disambiguation caption; every row carries country +
/// admin1 · IANA zone (Rust-composed runs, never Slint arithmetic).
pub(crate) fn apply_picker_results(
    ui: &MainWindow,
    state: &AppState,
    query: &str,
    outcome: PickerSearch,
) {
    let hits = match outcome {
        PickerSearch::DbMissing => {
            ui.set_picker_db_available(false);
            // N2: Quill phase5-error-db-missing-title/body verbatim.
            let title = state
                .i18n
                .tr("phase5-error-db-missing-title", None)
                .unwrap_or_else(|| "City database not found".to_string());
            let body = state
                .i18n
                .tr("phase5-error-db-missing-body", None)
                .unwrap_or_else(|| "The app could not read its bundled city database. Reinstall the app to restore it.".to_string());
            ui.set_picker_message(title.into());
            ui.set_picker_message_body(body.into());
            return;
        }
        // N2: a DB ERROR is not "no results" — honest generic error copy.
        PickerSearch::Failed => {
            ui.set_picker_db_available(true);
            let title = state
                .i18n
                .tr("phase5-error-generic-title", None)
                .unwrap_or_else(|| "Something went wrong".to_string());
            let body = state
                .i18n
                .tr("phase5-error-generic-body", None)
                .unwrap_or_else(|| {
                    "Try again; if it keeps happening, reinstall the app.".to_string()
                });
            ui.set_picker_message(title.into());
            ui.set_picker_message_body(body.into());
            return;
        }
        PickerSearch::Hits(hits) => hits,
    };
    ui.set_picker_db_available(true);
    let disamb = if hits.len() > 1 {
        let name = hits[0].name.to_lowercase();
        let n = hits
            .iter()
            .filter(|h| h.name.to_lowercase() == name)
            .count();
        if n > 1 {
            let mut args = fluent::FluentArgs::new();
            args.set("n", i18n::number_value(n as i64));
            state
                .i18n
                .tr("phase5-city-disambiguation", Some(&args))
                .unwrap_or_else(|| {
                    format!("{n} places share this name — choose by region and country.")
                })
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    let rows: Vec<CityResult> = hits
        .iter()
        .map(|h| CityResult {
            id: h.geonameid.to_string().into(),
            name: h.name.clone().into(),
            name_ar: h.name_ar.clone().into(),
            country: h.country.clone().into(),
            region_line: format!("{} · {}", h.admin1, h.timezone.name()).into(),
            timezone: h.timezone.name().into(),
        })
        .collect();
    let capped = hits.len() >= 50;
    let empty = hits.is_empty();
    let mut p = state.picker.borrow_mut();
    p.results = hits;
    p.highlight = if empty { -1 } else { 0 };
    ui.set_highlighted_result(p.highlight);
    drop(p);
    ui.set_picker_results(ModelRc::new(VecModel::from(rows)));
    ui.set_city_cap_visible(capped);
    ui.set_city_disambiguation(disamb.into());
    if empty && !query.trim().is_empty() {
        let mut args = fluent::FluentArgs::new();
        args.set("query", query.trim());
        let title = state
            .i18n
            .tr("phase5-city-no-results-title", Some(&args))
            .unwrap_or_else(|| format!("No matches for “{}”.", query.trim()));
        let body = state
            .i18n
            .tr("phase5-city-no-results-body", None)
            .unwrap_or_else(|| {
                "Try the Arabic name, enter coordinates manually, or use your location.".to_string()
            });
        ui.set_picker_message(title.into());
        ui.set_picker_message_body(body.into());
    } else {
        ui.set_picker_message("".into());
        ui.set_picker_message_body("".into());
    }
}

/// Apply a chosen place: settings + recents ride the debounced save path;
/// the scheduler wakes; the status line confirms (Quill selected-message).
pub(crate) fn apply_location(
    ui: &MainWindow,
    state: &mut AppState,
    loc: tawadu_core::locations::Location,
) {
    let stored = tawadu_core::settings::StoredLocation::from_location(&loc);
    let label = if loc.name.is_empty() {
        format!(
            "{:.4}, {:.4}",
            loc.coordinates.latitude, loc.coordinates.longitude
        )
    } else {
        loc.name.clone()
    };
    state.settings.location = stored.clone();
    push_recent(&mut state.settings.recent_cities, stored);
    {
        let mut args = fluent::FluentArgs::new();
        args.set("label", label.as_str());
        state.status = state
            .i18n
            .tr("phase5-home-location-set", Some(&args))
            .unwrap_or_else(|| format!("Location set to {label}."));
    }
    state.changed();
    if let Some(wake) = &state.wake {
        let _ = wake.send(());
    }
    apply_home(ui, state);
    apply_settings(ui, state);
}
