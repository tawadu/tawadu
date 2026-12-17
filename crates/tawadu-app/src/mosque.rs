//! App-level mosque state helpers: drafts, debounced writes, legacy-iqamah migration.

use crate::*;

/// F4: Add creates an in-memory DRAFT only — nothing touches storage until
/// the user gives a name (create-on-first-name). The dedicated editor now
/// validates the name before persisting; these draft helpers remain the
/// model-level gate exercised by the unit tests.
#[cfg(test)]
pub(crate) fn add_mosque_draft(state: &mut AppState) -> String {
    let id = format!("m{}", now().timestamp_millis());
    state
        .mosques
        .push(tawadu_core::mosques::MosqueProfile::new(id.clone()));
    id
}

#[cfg(test)]
pub(crate) fn discard_unnamed_mosque(state: &mut AppState, id: &str) {
    let unnamed = state
        .mosques
        .iter()
        .find(|m| m.id == id)
        .map(|m| !m.is_named())
        .unwrap_or(false);
    if !unnamed {
        return;
    }
    if let Some(storage) = &state.storage {
        // No-op if the draft was never saved; also cleans a profile whose
        // name was later emptied — unnamed never stays persisted.
        let _ = storage.delete_mosque(id);
    }
    // N11: the draft is gone, so a deferred write for it is moot.
    state.mosque_write_pending.borrow_mut().retain(|x| x != id);
    state.mosques.retain(|m| m.id != id);
    if state.settings.active_mosque.as_deref() == Some(id) {
        state.settings.active_mosque = None;
    }
}

/// F4 (Sentinel delta): the persistence gate for the legacy inline editor
/// tests — EN name, AR name, per-prayer offsets. Named → save (create-on-first-
/// name); unnamed → never persisted, and any row a previous keystroke or
/// an older build left behind is deleted. The live UI now commits through the
/// dedicated editor (`on_save_mosque_editor`), which validates the name first;
/// the migration action (`promote_legacy_iqamah_in_state`) also writes a named
/// profile directly.
pub(crate) fn persist_mosque_edit(state: &mut AppState, id: &str) {
    let named = state
        .mosques
        .iter()
        .find(|m| m.id == id)
        .map(|m| m.is_named())
        .unwrap_or(false);
    if let Some(storage) = &state.storage {
        if named {
            if let Some(m) = state.mosques.iter().find(|m| m.id == id) {
                let _ = storage.save_mosque(m);
            }
        } else {
            // Unnamed never STAYS persisted: clear the row an older
            // build's unconditional save may have left behind.
            let _ = storage.delete_mosque(id);
        }
    }
}

/// F4 (Sentinel delta): EN-name edit, funneled through the single gate.
#[cfg(test)]
pub(crate) fn set_mosque_name(state: &mut AppState, id: &str, name: &str) -> bool {
    if let Some(m) = state.mosques.iter_mut().find(|m| m.id == id) {
        m.name = name.to_string();
        schedule_mosque_write(state, id);
        true
    } else {
        false
    }
}

/// F4 (Sentinel delta): AR-name edit — same gate as the EN name. An
/// Arabic name alone does not name a profile (activation keys on the
/// EN name), so it must not persist one either.
#[cfg(test)]
pub(crate) fn set_mosque_name_ar(state: &mut AppState, id: &str, name: &str) -> bool {
    if let Some(m) = state.mosques.iter_mut().find(|m| m.id == id) {
        m.name_ar = name.to_string();
        schedule_mosque_write(state, id);
        true
    } else {
        false
    }
}

/// F4 (Sentinel delta): per-prayer offset edit — same gate; the stepper
/// never persists an unnamed draft.
#[cfg(test)]
pub(crate) fn set_mosque_offset(state: &mut AppState, id: &str, prayer: &str, value: i64) -> bool {
    if let Some(m) = state.mosques.iter_mut().find(|m| m.id == id) {
        match prayer {
            "fajr" => m.offsets.fajr = value.clamp(0, 60),
            "dhuhr" => m.offsets.dhuhr = value.clamp(0, 60),
            "asr" => m.offsets.asr = value.clamp(0, 60),
            "maghrib" => m.offsets.maghrib = value.clamp(0, 60),
            "isha" => m.offsets.isha = value.clamp(0, 60),
            _ => return false,
        }
        schedule_mosque_write(state, id);
        true
    } else {
        false
    }
}

/// N11: an edit landed — (re)start the write pause and remember the profile.
/// Only the timing moves; `persist_mosque_edit` still decides named-vs-unnamed
/// at flush time, so a draft whose name was typed and then emptied within one
/// pause is never created.
#[cfg(test)]
pub(crate) fn schedule_mosque_write(state: &mut AppState, id: &str) {
    state.mosque_debounce.borrow_mut().touch(Instant::now());
    let mut pending = state.mosque_write_pending.borrow_mut();
    if !pending.iter().any(|x| x == id) {
        pending.push(id.to_string());
    }
}

/// N11: write out every pending profile immediately — the explicit flush
/// points (Done / profile switch / quit / remove). Ignores the pause window.
pub(crate) fn flush_mosque_writes(state: &mut AppState) {
    state.mosque_debounce.borrow_mut().cancel();
    let ids: Vec<String> = state.mosque_write_pending.borrow_mut().drain(..).collect();
    for id in ids {
        persist_mosque_edit(state, &id);
    }
}

/// N11: the tick's debounced flush — writes only once the pause elapsed.
pub(crate) fn flush_mosque_writes_if_due(state: &mut AppState) {
    if state
        .mosque_debounce
        .borrow_mut()
        .take_if_due(Instant::now())
    {
        flush_mosque_writes(state);
    }
}

/// F4 (Sentinel delta): starting a new draft first discards any previous
/// UNNAMED draft — Add never orphans an in-flight draft. Named profiles
/// are untouched (they already persisted).
#[cfg(test)]
pub(crate) fn begin_mosque_draft(state: &mut AppState, current_editing: &str) -> String {
    // N11: an edit on the profile we are leaving must not be lost to the
    // write pause — flush before the switch.
    flush_mosque_writes(state);
    if !current_editing.is_empty() {
        discard_unnamed_mosque(state, current_editing);
    }
    add_mosque_draft(state)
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
