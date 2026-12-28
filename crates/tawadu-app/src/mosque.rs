//! App-level mosque state helpers: editor save, legacy-iqamah migration,
//! load-time pruning of unnamed rows.

use crate::*;

/// Why the dedicated editor's commit did not persist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MosqueSaveError {
    /// No storage handle (data directory unavailable).
    Unavailable,
    /// The edited id no longer exists — the caller closes silently, as before.
    NotFound,
    /// The storage write failed; carries the storage error text.
    Storage(String),
}

/// Commits the dedicated mosque editor's fields. Create persists FIRST so a
/// failed write never leaves a phantom profile in memory, and the very first
/// profile becomes the active one; update rolls the in-memory edit back on a
/// failed write. The caller has already trimmed the names and clamped the
/// offsets.
pub(crate) fn save_mosque_editor(
    state: &mut AppState,
    id: &str,
    name: &str,
    name_ar: &str,
    offsets: [i64; 5],
) -> Result<(), MosqueSaveError> {
    if state.storage.is_none() {
        return Err(MosqueSaveError::Unavailable);
    }
    let [fajr, dhuhr, asr, maghrib, isha] = offsets;
    if id.is_empty() {
        let new_id = format!(
            "m{}.{}",
            now()
                .timestamp_nanos_opt()
                .unwrap_or_else(|| now().timestamp_millis()),
            state.mosques.len()
        );
        let mut profile = tawadu_core::mosques::MosqueProfile::new(new_id.clone());
        profile.name = name.to_string();
        profile.name_ar = name_ar.to_string();
        profile.offsets.fajr = fajr;
        profile.offsets.dhuhr = dhuhr;
        profile.offsets.asr = asr;
        profile.offsets.maghrib = maghrib;
        profile.offsets.isha = isha;
        {
            let storage = state.storage.as_ref().expect("storage checked above");
            storage
                .save_mosque(&profile)
                .map_err(|error| MosqueSaveError::Storage(error.to_string()))?;
        }
        state.mosques.push(profile);
        if state.settings.active_mosque.is_none() {
            state.settings.active_mosque = Some(new_id);
        }
        return Ok(());
    }
    let Some(index) = state.mosques.iter().position(|profile| profile.id == id) else {
        return Err(MosqueSaveError::NotFound);
    };
    let mut updated = state.mosques[index].clone();
    updated.name = name.to_string();
    updated.name_ar = name_ar.to_string();
    updated.offsets.fajr = fajr;
    updated.offsets.dhuhr = dhuhr;
    updated.offsets.asr = asr;
    updated.offsets.maghrib = maghrib;
    updated.offsets.isha = isha;
    {
        let storage = state.storage.as_ref().expect("storage checked above");
        // A failed write leaves the in-memory profile untouched.
        storage
            .save_mosque(&updated)
            .map_err(|error| MosqueSaveError::Storage(error.to_string()))?;
    }
    state.mosques[index] = updated;
    Ok(())
}

/// F4 (Sentinel delta), defense in depth at load: unnamed rows an older
/// build's unconditional saves may have persisted are dropped from memory
/// AND deleted from storage; an active pointer at a dropped row is
/// disarmed (None). A pointer already dangling is left alone —
/// `effective_iqamah` falls back honestly.
pub(crate) fn prune_unnamed_mosques(
    storage: Option<&Storage>,
    mosques: Vec<tawadu_core::mosques::MosqueProfile>,
    active_mosque: Option<String>,
) -> (Vec<tawadu_core::mosques::MosqueProfile>, Option<String>) {
    let mut active_mosque = active_mosque;
    for m in mosques.iter().filter(|m| !m.is_named()) {
        if let Some(storage) = storage {
            let _ = storage.delete_mosque(&m.id);
        }
        if active_mosque.as_deref() == Some(m.id.as_str()) {
            active_mosque = None;
        }
    }
    let keep: Vec<tawadu_core::mosques::MosqueProfile> =
        mosques.into_iter().filter(|m| m.is_named()).collect();
    (keep, active_mosque)
}

/// The legacy migration offer: saved global iqamah, no mosque at all, and no
/// active pointer. Derived, never stored — showing the card does not mutate
/// the settings blob.
pub(crate) fn legacy_iqamah_active(state: &AppState) -> bool {
    state.mosques.is_empty()
        && state.settings.active_mosque.is_none()
        && state.settings.iqamah.has_any()
}

pub(crate) fn refresh_mosques_ui(ui: &MainWindow, state: &AppState) {
    ui.set_mosques(mosques_model(state));
    ui.set_mosque_remove_confirm(state.mosque_confirm.borrow().clone().into());
    ui.set_legacy_iqamah_active(legacy_iqamah_active(state));
}

/// Pure state half of the migration: with no mosque at all and non-zero
/// legacy iqamah, save the legacy values as a named default profile and
/// activate it. Never runs when any mosque exists or an active one is already
/// set — no silent reassignment. Returns true when a profile was created.
pub(crate) fn promote_legacy_iqamah_in_state(state: &mut AppState) -> bool {
    if !legacy_iqamah_active(state) {
        return false;
    }
    let id = format!("legacy-{}", now().timestamp_millis());
    let mut profile = tawadu_core::mosques::MosqueProfile::new(id.clone());
    profile.name = state.settings.location.name.clone();
    profile.name_ar = state.settings.location.name_ar.clone();
    profile.offsets = state.settings.iqamah;
    if let Some(storage) = &state.storage {
        if storage.save_mosque(&profile).is_err() {
            return false;
        }
    }
    state.mosques.push(profile);
    state.settings.active_mosque = Some(id);
    state.changed();
    true
}

/// Migration: the explicit user decision ("Use as default mosque"). The
/// legacy `settings.iqamah` blob is kept untouched as a fallback.
pub(crate) fn promote_legacy_iqamah(state: &mut AppState, ui: &MainWindow) {
    if promote_legacy_iqamah_in_state(state) {
        refresh_mosques_ui(ui, state);
        apply_settings(ui, state);
        apply_home(ui, state);
    }
}
