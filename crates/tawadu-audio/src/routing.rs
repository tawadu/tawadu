//! Per-event voice routing and mode-override precedence — the routing table
//! the scheduler and the settings UI both read. Pure logic over the installed
//! pack list and the user's [`AudioSettings`]; no IO, no device.
//!
//! Decisions encoded here (PIPELINE.md Phase 3):
//! - 2: default = the marked default pack, else the FIRST installed pack,
//!   else the honest empty state (`None`) — never a guessed pack.
//! - 5: the v1 chime is built-in and licence-free; it is the chime default.
//! - 7: a user mode override wins over the manifest; "Reset to pack default"
//!   exists only while an override exists.

use std::collections::BTreeMap;

use tawadu_core::settings::{AudioSettings, PlaybackMode};

use crate::manifest::{Manifest, Sequence};

/// Event keys, matching `core::notify::NotificationKind::key()` for the four
/// voiced kinds (the `system` kind has no voice).
pub const EVENT_ATHAN: &str = "athan";
pub const EVENT_IQAMAH: &str = "iqamah";
pub const EVENT_ATHKAR: &str = "athkar";
pub const EVENT_CHIME: &str = "chime";

/// The built-in generated chime's voice id (not a pack).
pub const BUILTIN_CHIME_ID: &str = "builtin:chime";

/// An installed pack: its manifest plus the durations PROBED at import
/// (decision 8 — `None` means unknown and renders غير متاح, never a guess).
#[derive(Debug, Clone, PartialEq)]
pub struct InstalledPack {
    pub id: String,
    pub manifest: Manifest,
    /// Per-file probed duration in milliseconds; `None` = probe unknown.
    pub durations_ms: BTreeMap<String, Option<u64>>,
    /// Bundled packs are the offline floor: they cannot be removed.
    pub bundled: bool,
}

/// What actually plays for an event.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedVoice<'a> {
    /// The built-in generated chime (decision 5).
    BuiltinChime,
    /// A pack's clips, in the effective mode.
    Pack {
        pack: &'a InstalledPack,
        mode: PlaybackMode,
    },
}

/// Resolve the voice for one event. `None` is the honest empty state: no
/// pack can voice this event (no packs installed, or the chosen pack has no
/// clips for it). A chosen pack that was removed falls back to the default
/// chain — the UI reports the fallback, never silent.
///
/// The chime and iqamah have a licence-free floor: the built-in generated
/// chime. An iqamah with no explicit pack choice never falls through to an
/// athan pack — that is exactly the mistake that makes iqamah sound like a
/// full athan. An explicit per-event choice still wins.
///
/// This entry point keeps the athan's empty state honest for the settings
/// UI; the player asks for [`resolve_voice_with_floor`] with the chime
/// fallback enabled so a prayer can never fire silently.
pub fn resolve_voice<'a>(
    event: &str,
    audio: &AudioSettings,
    packs: &'a [InstalledPack],
) -> Option<ResolvedVoice<'a>> {
    resolve_voice_with_floor(event, audio, packs, false)
}

/// Resolve the voice for one event, with an EXPLICIT `chime_fallback` flag
/// allowing the built-in chime as the athan's last resort.
///
/// The athan is the one prayer-voiced event whose "no pack" state is
/// legitimate to report (the settings UI says so), yet the scheduler must
/// never fire a prayer silently. The UI calls [`resolve_voice`] (flag off)
/// and shows the empty state; [`crate::engine::plan_for_event`] passes the
/// flag on and plays the chime floor instead of `None`. Chime and iqamah
/// have the floor unconditionally — they can never be unvoiced.
pub fn resolve_voice_with_floor<'a>(
    event: &str,
    audio: &AudioSettings,
    packs: &'a [InstalledPack],
    chime_fallback: bool,
) -> Option<ResolvedVoice<'a>> {
    let raw_choice = audio
        .event_voices
        .get(event)
        .and_then(|voice| voice.pack.as_deref());

    // Resolve the explicit choice against what is actually installed
    // BEFORE the floor rule: a choice naming a removed pack is dropped (it
    // is not a pack the user can have meant), never treated as "the user
    // chose a pack". Otherwise a removed iqamah choice skipped the chime
    // floor and fell through the default chain to an athan pack — a full
    // athan where a calm chime was the floor.
    let choice = match raw_choice {
        Some(id) if id == BUILTIN_CHIME_ID => Some(BUILTIN_CHIME_ID),
        Some(id) if packs.iter().any(|pack| pack.id == id) => Some(id),
        _ => None,
    };

    let floored = event == EVENT_CHIME || event == EVENT_IQAMAH;
    let chime_chosen = choice == Some(BUILTIN_CHIME_ID);
    // The chime and iqamah are voiced by the built-in chime unless a pack
    // is explicitly chosen — the floor IS their default. The athan plays a
    // pack whenever one can voice it; its chime is only the last resort
    // (the explicit `chime_fallback` flag), except when the user picked the
    // built-in chime by id.
    if (floored && (choice.is_none() || chime_chosen))
        || (chime_chosen && chime_fallback && event == EVENT_ATHAN)
    {
        return Some(ResolvedVoice::BuiltinChime);
    }

    // Candidate chain: the explicit per-event choice, then the marked
    // default, then the first installed pack. A removed pack simply falls
    // through to the next candidate — the UI reports the fallback.
    let candidates = [
        choice,
        audio.default_pack.as_deref(),
        packs.first().map(|pack| pack.id.as_str()),
    ];
    for id in candidates.into_iter().flatten() {
        let Some(pack) = packs.iter().find(|pack| pack.id == id) else {
            continue;
        };
        if !pack_has_content(event, pack) {
            continue;
        }
        return Some(ResolvedVoice::Pack {
            pack,
            mode: effective_mode(event, pack, audio),
        });
    }

    // No pack can voice this event. The built-in floor is still available
    // for the chime/iqamah (and the athan when the caller allows it); for
    // athkar this is the honest empty state.
    if floored || (chime_fallback && event == EVENT_ATHAN) {
        return Some(ResolvedVoice::BuiltinChime);
    }
    None
}

/// The ONE content gate for an event: which sequence of a manifest voices
/// it (routing, the playback plan and the manifest mode all read this, so
/// they cannot disagree). The kind gate is strict:
/// - `athkar` voices ONLY the named `athkar` sequence — athkar clips are
///   never borrowed from the athan sequence, nor the athan from athkar;
/// - every prayer-voiced event (athan, iqamah, chime) voices ONLY a prayer
///   sequence through the prayer-only [`Manifest::primary_sequence`].
///
/// `None` means the pack cannot voice this event.
pub fn sequence_for_event<'a>(event: &str, manifest: &'a Manifest) -> Option<&'a Sequence> {
    if event == EVENT_ATHKAR {
        manifest.sequences.get(EVENT_ATHKAR)
    } else {
        manifest.primary_sequence()
    }
}

/// Does the pack carry a sequence that can voice this event kind?
fn pack_has_content(event: &str, pack: &InstalledPack) -> bool {
    sequence_for_event(event, &pack.manifest).is_some()
}

/// The effective playback mode: user override first, then the manifest's
/// sequence default, then sequential.
pub fn effective_mode(event: &str, pack: &InstalledPack, audio: &AudioSettings) -> PlaybackMode {
    if let Some(mode) = audio
        .event_voices
        .get(event)
        .and_then(|voice| voice.mode_override)
    {
        return mode;
    }
    manifest_mode(event, pack)
}

/// The manifest's own default for an event: the mode of the sequence that
/// actually voices it ([`sequence_for_event`]), else sequential.
fn manifest_mode(event: &str, pack: &InstalledPack) -> PlaybackMode {
    sequence_for_event(event, &pack.manifest)
        .map(|sequence| sequence.mode)
        .unwrap_or(PlaybackMode::Sequential)
}

/// True only while a user override exists — the sole condition under which
/// "Reset to pack default" is offered (decision 7).
pub fn has_mode_override(event: &str, audio: &AudioSettings) -> bool {
    audio
        .event_voices
        .get(event)
        .and_then(|voice| voice.mode_override)
        .is_some()
}

/// Drop the user's override; the manifest default applies again.
pub fn reset_mode_override(event: &str, audio: &mut AudioSettings) {
    if let Some(voice) = audio.event_voices.get_mut(event) {
        voice.mode_override = None;
    }
}

/// The pack card's duration: total playing time of the PRIMARY athan
/// sequence (decision 1). If any clip's probed duration is unknown the
/// total is unknown — `None`, rendered غير متاح, never a partial guess.
pub fn pack_duration_ms(pack: &InstalledPack) -> Option<u64> {
    let sequence = pack.manifest.primary_sequence()?;
    let mut total = 0u64;
    for clip in &sequence.clips {
        total = total.checked_add(pack.durations_ms.get(clip).copied().flatten()?)?;
    }
    Some(total)
}

/// `m:ss` for a known duration (Western numerals, Quill §2 rule 3).
pub fn format_duration_ms(ms: u64) -> String {
    let seconds = ms / 1000;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{FileEntry, Sequence};
    use tawadu_core::settings::EventVoice;

    fn pack(id: &str, mode: PlaybackMode, with_athkar: bool) -> InstalledPack {
        let mut files = BTreeMap::new();
        files.insert(
            "athan/full.ogg".to_string(),
            FileEntry {
                sha256: "aa".into(),
                license: "CC0-1.0".into(),
            },
        );
        let mut sequences = BTreeMap::new();
        for prayer in crate::manifest::PRAYERS {
            sequences.insert(
                prayer.to_string(),
                Sequence {
                    mode,
                    clips: vec!["athan/full.ogg".into()],
                },
            );
        }
        let mut durations_ms = BTreeMap::new();
        durations_ms.insert("athan/full.ogg".to_string(), Some(154_018));
        if with_athkar {
            files.insert(
                "athkar/morning.ogg".to_string(),
                FileEntry {
                    sha256: "bb".into(),
                    license: "CC0-1.0".into(),
                },
            );
            sequences.insert(
                EVENT_ATHKAR.to_string(),
                Sequence {
                    mode: PlaybackMode::Sequential,
                    clips: vec!["athkar/morning.ogg".into()],
                },
            );
            durations_ms.insert("athkar/morning.ogg".to_string(), Some(60_000));
        }
        InstalledPack {
            id: id.into(),
            manifest: Manifest {
                format: crate::manifest::FORMAT_ID.into(),
                name: id.into(),
                name_ar: None,
                reciter: "Reciter".into(),
                reciter_ar: None,
                description: String::new(),
                license: "CC0-1.0".into(),
                attribution: String::new(),
                source_url: String::new(),
                version: String::new(),
                updated: String::new(),
                files,
                sequences,
                edits: BTreeMap::new(),
            },
            durations_ms,
            bundled: false,
        }
    }

    fn audio_with(event: &str, choice: Option<&str>, mode: Option<PlaybackMode>) -> AudioSettings {
        let mut audio = AudioSettings::default();
        audio.event_voices.insert(
            event.into(),
            tawadu_core::settings::EventVoice {
                pack: choice.map(str::to_string),
                mode_override: mode,
            },
        );
        audio
    }

    // ---- the routing table ----

    #[test]
    fn no_packs_means_no_pack_voice_but_iqamah_and_chime_have_the_builtin_floor() {
        let audio = AudioSettings::default();
        assert!(resolve_voice(EVENT_ATHAN, &audio, &[]).is_none());
        assert!(matches!(
            resolve_voice(EVENT_IQAMAH, &audio, &[]),
            Some(ResolvedVoice::BuiltinChime)
        ));
        assert!(resolve_voice(EVENT_ATHKAR, &audio, &[]).is_none());
        assert!(matches!(
            resolve_voice(EVENT_CHIME, &audio, &[]),
            Some(ResolvedVoice::BuiltinChime)
        ));
    }

    #[test]
    fn iqamah_defaults_to_the_builtin_chime_even_with_athan_packs() {
        let packs = [pack("athan-only", PlaybackMode::Sequential, false)];
        let audio = AudioSettings::default();
        assert!(matches!(
            resolve_voice(EVENT_IQAMAH, &audio, &packs),
            Some(ResolvedVoice::BuiltinChime)
        ));

        // An explicit iqamah choice still wins over the built-in floor.
        let mut audio = audio;
        audio.event_voices.insert(
            EVENT_IQAMAH.to_string(),
            EventVoice {
                pack: Some("athan-only".into()),
                mode_override: None,
            },
        );
        match resolve_voice(EVENT_IQAMAH, &audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "athan-only"),
            other => panic!("expected the explicit iqamah pack, got {other:?}"),
        }
    }

    #[test]
    fn the_builtin_chime_needs_no_pack() {
        let audio = AudioSettings::default();
        assert_eq!(
            resolve_voice(EVENT_CHIME, &audio, &[]),
            Some(ResolvedVoice::BuiltinChime)
        );
        assert_eq!(
            resolve_voice(EVENT_IQAMAH, &audio, &[]),
            Some(ResolvedVoice::BuiltinChime)
        );
    }

    #[test]
    fn default_is_the_first_installed_pack_when_none_marked() {
        let packs = [
            pack("first", PlaybackMode::Sequential, false),
            pack("second", PlaybackMode::Sequential, false),
        ];
        let audio = AudioSettings::default();
        match resolve_voice(EVENT_ATHAN, &audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "first"),
            other => panic!("expected the first pack, got {other:?}"),
        }
    }

    #[test]
    fn a_marked_default_wins_over_install_order() {
        let packs = [
            pack("first", PlaybackMode::Sequential, false),
            pack("second", PlaybackMode::Sequential, false),
        ];
        let audio = AudioSettings {
            default_pack: Some("second".into()),
            ..AudioSettings::default()
        };
        match resolve_voice(EVENT_ATHAN, &audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "second"),
            other => panic!("expected the marked default, got {other:?}"),
        }
    }

    #[test]
    fn a_per_event_choice_wins_over_the_default() {
        let packs = [
            pack("first", PlaybackMode::Sequential, false),
            pack("second", PlaybackMode::Sequential, false),
        ];
        let mut audio = audio_with(EVENT_ATHAN, Some("second"), None);
        audio.default_pack = Some("first".into());
        match resolve_voice(EVENT_ATHAN, &audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "second"),
            other => panic!("expected the per-event choice, got {other:?}"),
        }
        // Other events still use the default — but iqamah defaults to the
        // built-in calm chime, not the athan pack.
        match resolve_voice(EVENT_IQAMAH, &audio, &packs) {
            Some(ResolvedVoice::BuiltinChime) => {}
            other => panic!("expected the built-in iqamah chime, got {other:?}"),
        }
        // An explicit iqamah choice still wins.
        let mut iq_audio = audio.clone();
        iq_audio.event_voices.insert(
            EVENT_IQAMAH.to_string(),
            EventVoice {
                pack: Some("second".into()),
                mode_override: None,
            },
        );
        match resolve_voice(EVENT_IQAMAH, &iq_audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "second"),
            other => panic!("expected the explicit iqamah pack, got {other:?}"),
        }
    }

    #[test]
    fn a_removed_choice_falls_back_to_the_default_chain() {
        let packs = [pack("first", PlaybackMode::Sequential, false)];
        let audio = audio_with(EVENT_ATHAN, Some("gone"), None);
        match resolve_voice(EVENT_ATHAN, &audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "first"),
            other => panic!("expected fallback to the first pack, got {other:?}"),
        }
    }

    #[test]
    fn a_marked_default_that_was_removed_falls_back_to_the_first_pack() {
        let packs = [pack("first", PlaybackMode::Sequential, false)];
        let audio = AudioSettings {
            default_pack: Some("gone".into()),
            ..AudioSettings::default()
        };
        match resolve_voice(EVENT_ATHAN, &audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "first"),
            other => panic!("expected fallback, got {other:?}"),
        }
    }

    #[test]
    fn the_chime_can_be_given_a_pack_voice() {
        let packs = [pack("announce", PlaybackMode::Sequential, false)];
        let audio = audio_with(EVENT_CHIME, Some("announce"), None);
        match resolve_voice(EVENT_CHIME, &audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "announce"),
            other => panic!("expected the chosen pack for the chime, got {other:?}"),
        }
    }

    #[test]
    fn the_explicit_builtin_chime_id_resolves_without_packs() {
        let audio = audio_with(EVENT_CHIME, Some(BUILTIN_CHIME_ID), None);
        assert_eq!(
            resolve_voice(EVENT_CHIME, &audio, &[]),
            Some(ResolvedVoice::BuiltinChime)
        );
    }

    #[test]
    fn athkar_needs_athkar_clips() {
        let packs = [pack("athan-only", PlaybackMode::Sequential, false)];
        let audio = AudioSettings::default();
        assert!(resolve_voice(EVENT_ATHKAR, &audio, &packs).is_none());

        let packs = [pack("with-athkar", PlaybackMode::Sequential, true)];
        assert!(matches!(
            resolve_voice(EVENT_ATHKAR, &audio, &packs),
            Some(ResolvedVoice::Pack { .. })
        ));
    }

    // ---- AUD-01: one sequence gate for routing, plan and manifest mode ----

    #[test]
    fn athkar_files_without_an_athkar_sequence_cannot_voice_athkar() {
        // Mismatch 1: `has_athkar()` said yes while the plan fell back to
        // the primary (athan) sequence, so athkar sounded like the athan.
        let mut p = pack("athkar-files-only", PlaybackMode::Sequential, true);
        p.manifest.sequences.remove(EVENT_ATHKAR);
        assert!(p.manifest.has_athkar(), "athkar files are still listed");
        let audio = AudioSettings::default();
        assert!(sequence_for_event(EVENT_ATHKAR, &p.manifest).is_none());
        assert!(resolve_voice(EVENT_ATHKAR, &audio, std::slice::from_ref(&p)).is_none());
        // The manifest mode for athkar is the neutral default, never the
        // athan sequence's mode.
        assert_eq!(
            effective_mode(EVENT_ATHKAR, &p, &audio),
            PlaybackMode::Sequential
        );
    }

    #[test]
    fn an_athkar_only_pack_cannot_voice_the_athan() {
        // Mismatch 2: `primary_sequence()` fell back to the alphabetically
        // first key (`athkar`), so an athkar-only pack voiced the athan
        // with the athkar clips.
        let mut p = pack("athkar-only", PlaybackMode::Sequential, true);
        p.manifest.sequences.retain(|key, _| key == EVENT_ATHKAR);
        p.manifest.sequences.get_mut(EVENT_ATHKAR).unwrap().mode = PlaybackMode::Shuffle;
        assert!(p.manifest.primary_sequence().is_none());
        let audio = AudioSettings::default();
        assert!(sequence_for_event(EVENT_ATHAN, &p.manifest).is_none());
        assert!(resolve_voice(EVENT_ATHAN, &audio, std::slice::from_ref(&p)).is_none());
        assert!(sequence_for_event(EVENT_IQAMAH, &p.manifest).is_none());
        assert!(sequence_for_event(EVENT_CHIME, &p.manifest).is_none());
        // The athkar sequence itself still resolves, with its own mode.
        assert!(sequence_for_event(EVENT_ATHKAR, &p.manifest).is_some());
        assert_eq!(
            effective_mode(EVENT_ATHKAR, &p, &audio),
            PlaybackMode::Shuffle
        );
        // The athan's manifest default is the neutral fallback mode, not
        // the athkar sequence's shuffle.
        assert_eq!(
            effective_mode(EVENT_ATHAN, &p, &audio),
            PlaybackMode::Sequential
        );
    }

    #[test]
    fn a_removed_iqamah_choice_still_falls_to_the_builtin_chime() {
        // AUD-16: Some("gone") used to skip the chime floor and fall through
        // the default chain to the athan pack — a full athan for iqamah.
        let packs = [
            pack("athan-pack", PlaybackMode::Sequential, false),
            pack("other-pack", PlaybackMode::Sequential, false),
        ];
        let mut audio = audio_with(EVENT_IQAMAH, Some("gone"), None);
        audio.default_pack = Some("athan-pack".into());
        assert_eq!(
            resolve_voice(EVENT_IQAMAH, &audio, &packs),
            Some(ResolvedVoice::BuiltinChime)
        );
        // Same for the chime event with a removed explicit choice.
        let chime_audio = audio_with(EVENT_CHIME, Some("gone"), None);
        assert_eq!(
            resolve_voice(EVENT_CHIME, &chime_audio, &packs),
            Some(ResolvedVoice::BuiltinChime)
        );
        // An installed iqamah choice still wins over the floor.
        let audio = audio_with(EVENT_IQAMAH, Some("other-pack"), None);
        match resolve_voice(EVENT_IQAMAH, &audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "other-pack"),
            other => panic!("expected the explicit iqamah pack, got {other:?}"),
        }
    }

    #[test]
    fn the_athan_chime_floor_is_an_explicit_fallback_flag() {
        let packs = [pack("athan-pack", PlaybackMode::Sequential, false)];
        let audio = AudioSettings::default();
        // UI path (flag off): the athan's empty state stays honest.
        assert!(resolve_voice(EVENT_ATHAN, &audio, &[]).is_none());
        // Player path (flag on): no pack → the built-in chime floor.
        assert_eq!(
            resolve_voice_with_floor(EVENT_ATHAN, &audio, &[], true),
            Some(ResolvedVoice::BuiltinChime)
        );
        // A pack that can voice the athan still wins over the floor.
        match resolve_voice_with_floor(EVENT_ATHAN, &audio, &packs, true) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "athan-pack"),
            other => panic!("expected the pack, got {other:?}"),
        }
        // Athkar has no floor: the flag changes nothing there.
        assert!(resolve_voice_with_floor(EVENT_ATHKAR, &audio, &[], true).is_none());
    }

    // ---- mode-override precedence (decision 7) ----

    #[test]
    fn the_manifest_mode_applies_without_an_override() {
        let packs = [pack("shuffler", PlaybackMode::Shuffle, false)];
        let audio = AudioSettings::default();
        assert_eq!(
            effective_mode(EVENT_ATHAN, &packs[0], &audio),
            PlaybackMode::Shuffle
        );
        assert!(!has_mode_override(EVENT_ATHAN, &audio));
    }

    #[test]
    fn a_user_override_wins_over_the_manifest() {
        let packs = [pack("shuffler", PlaybackMode::Shuffle, false)];
        let audio = audio_with(EVENT_ATHAN, None, Some(PlaybackMode::Sequential));
        assert_eq!(
            effective_mode(EVENT_ATHAN, &packs[0], &audio),
            PlaybackMode::Sequential
        );
        assert!(has_mode_override(EVENT_ATHAN, &audio));
    }

    #[test]
    fn reset_removes_the_override_and_the_manifest_default_returns() {
        let packs = [pack("shuffler", PlaybackMode::Shuffle, false)];
        let mut audio = audio_with(EVENT_ATHAN, None, Some(PlaybackMode::Sequential));
        assert!(has_mode_override(EVENT_ATHAN, &audio));
        reset_mode_override(EVENT_ATHAN, &mut audio);
        assert!(!has_mode_override(EVENT_ATHAN, &audio));
        assert_eq!(
            effective_mode(EVENT_ATHAN, &packs[0], &audio),
            PlaybackMode::Shuffle
        );
    }

    #[test]
    fn an_override_on_one_event_does_not_leak_to_another() {
        let packs = [pack("p", PlaybackMode::Sequential, false)];
        let audio = audio_with(EVENT_ATHAN, None, Some(PlaybackMode::Shuffle));
        assert!(has_mode_override(EVENT_ATHAN, &audio));
        assert!(!has_mode_override(EVENT_IQAMAH, &audio));
        assert_eq!(
            effective_mode(EVENT_IQAMAH, &packs[0], &audio),
            PlaybackMode::Sequential
        );
    }

    // ---- duration (decisions 1 + 8) ----

    #[test]
    fn pack_duration_is_the_primary_sequence_total() {
        let p = pack("p", PlaybackMode::Sequential, true);
        // Primary athan sequence = one 154.018 s clip; the athkar clip is
        // NOT part of the athan total.
        assert_eq!(pack_duration_ms(&p), Some(154_018));
    }

    #[test]
    fn an_unknown_clip_duration_makes_the_total_unknown() {
        let mut p = pack("p", PlaybackMode::Sequential, false);
        p.durations_ms.insert("athan/full.ogg".into(), None);
        assert_eq!(pack_duration_ms(&p), None);
    }

    #[test]
    fn durations_format_as_m_ss() {
        assert_eq!(format_duration_ms(154_018), "2:34");
        assert_eq!(format_duration_ms(42_098), "0:42");
        assert_eq!(format_duration_ms(0), "0:00");
        assert_eq!(format_duration_ms(61_000), "1:01");
    }
}
