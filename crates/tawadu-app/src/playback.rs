//! Playback session helpers shared by the scheduler, previews, the in-app bar and the tray.

use crate::*;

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

pub(crate) fn begin_playback(
    playback: &Arc<Mutex<Option<PlaybackSession>>>,
    seq: &Arc<AtomicU64>,
    label: (String, String),
    plan: &PlaybackPlan,
    packs: &[InstalledPack],
) {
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
}

/// Hard-stop whatever the engine is playing (event, preview or a stale
/// plan), clear the playback session, and make the bar/tray agree. Lock
/// order is state → playback everywhere; this is the only other lock.
pub(crate) fn stop_playback(ui: &MainWindow, state: &Arc<Mutex<AppState>>) {
    let guard = state.lock().unwrap();
    if let Some(engine) = &guard.engine {
        engine.stop();
    }
    *guard.playback.lock().unwrap() = None;
    ui.set_playback_visible(false);
    ui.set_playback_label(SharedString::new());
    ui.set_playback_label_ar(SharedString::new());
    ui.set_previewing_pack_id(SharedString::new());
}
