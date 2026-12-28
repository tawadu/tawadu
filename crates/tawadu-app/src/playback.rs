//! Playback session helpers shared by the scheduler, previews, the in-app bar and the tray.

use crate::*;

/// Which preview surface the shared playback session is currently feeding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PreviewFlag {
    /// Pack-card preview: the pack id whose card shows the Stop state.
    Pack(String),
    /// Sound-page preview of the selected event (`AppState::sound_event`).
    Sound,
}

/// Ties a preview's Stop-state flag to the playback generation that started
/// it, so cleanup keys on the generation and never on elapsed time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PreviewHandle {
    pub(crate) playback_id: u64,
    pub(crate) flag: PreviewFlag,
}

/// True while `handle` still names the audible playback session.
pub(crate) fn preview_still_live(handle: &PreviewHandle, active_playback_id: Option<u64>) -> bool {
    active_playback_id == Some(handle.playback_id)
}

/// True when the tracked preview is `flag` AND its playback is still the
/// active session — the exact condition a second press means "stop".
pub(crate) fn preview_live_for(
    handle: Option<&PreviewHandle>,
    active_playback_id: Option<u64>,
    flag: &PreviewFlag,
) -> bool {
    matches!(
        handle,
        Some(handle) if &handle.flag == flag && preview_still_live(handle, active_playback_id)
    )
}

/// The preview flag the 1 s tick must clear: its playback ended (`None`) or a
/// newer playback (scheduler or another preview) took over the session.
/// `None` means the tracked preview is live, or there is nothing to clear.
pub(crate) fn stale_preview_flag(
    handle: Option<&PreviewHandle>,
    active_playback_id: Option<u64>,
) -> Option<PreviewFlag> {
    match handle {
        Some(handle) if !preview_still_live(handle, active_playback_id) => {
            Some(handle.flag.clone())
        }
        _ => None,
    }
}

/// Localised label for the playback bar/tray. The audio event keys are the
/// same ones the voice picker uses, so the bar never says a prayer is the
/// alert chime or vice versa.
pub(crate) fn playback_label(catalog: &i18n::I18n, kind: EventKind) -> (String, String) {
    let key = match kind {
        EventKind::Prayer => "audio-event-athan",
        EventKind::Iqamah => "audio-event-iqamah",
        EventKind::AthkarWindow => "audio-event-athkar",
        EventKind::PreAlert => "audio-event-chime",
    };
    catalog
        .tr_both(key, None)
        .unwrap_or_else(|| (key.to_string(), key.to_string()))
}

/// Publishes a new playback generation and spawns the single end timer that
/// clears it if it is still current. Returns the generation id.
pub(crate) fn begin_playback(
    playback: &Arc<Mutex<Option<PlaybackSession>>>,
    seq: &Arc<AtomicU64>,
    label: (String, String),
    plan: &PlaybackPlan,
    packs: &[InstalledPack],
) -> u64 {
    // The plan's probed length is the honest "until"; if a clip is not
    // probed yet, five minutes is a visible bound, not a hidden one. Stop is
    // always available and never depends on this guess.
    let duration_ms = preview_duration_ms(plan, packs).unwrap_or(300_000);
    let id = seq.fetch_add(1, Ordering::Relaxed) + 1;
    {
        let mut guard = playback.lock().unwrap();
        *guard = Some(PlaybackSession {
            id,
            label: label.0,
            label_ar: label.1,
        });
    }
    let playback = Arc::clone(playback);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(duration_ms));
        let mut guard = playback.lock().unwrap();
        if guard.as_ref().map(|session| session.id) == Some(id) {
            *guard = None;
        }
    });
    id
}

/// Stops whatever is audible NOW; the caller holds the state lock. Clears the
/// shared playback session, the tracked preview and every preview flag, and
/// makes the bar agree immediately.
pub(crate) fn end_playback(ui: &MainWindow, state: &mut AppState) {
    if let Some(engine) = &state.engine {
        engine.stop();
    }
    *state.playback.lock().unwrap() = None;
    *state.preview.borrow_mut() = None;
    ui.set_playback_visible(false);
    ui.set_playback_label(SharedString::new());
    ui.set_playback_label_ar(SharedString::new());
    ui.set_previewing_pack_id(SharedString::new());
    ui.set_sound_previewing(false);
}

/// Hard-stop whatever the engine is playing (event, preview or a stale
/// plan), clear the playback session, and make the bar/tray agree. Lock
/// order is state → playback everywhere; this is the only other lock.
pub(crate) fn stop_playback(ui: &MainWindow, state: &Arc<Mutex<AppState>>) {
    let mut guard = state_lock(state);
    end_playback(ui, &mut guard);
}
