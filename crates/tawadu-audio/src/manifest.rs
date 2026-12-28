//! Voice-pack manifest (`docs/voice-pack-format.md`, format `tawadu-pack/1`).
//!
//! Validation is all-or-nothing: every imported file needs a sha256 AND a
//! licence entry, or the whole pack is rejected. `name_ar` / `reciter_ar`
//! are optional (format addendum; Phase 3 decision 6) — the importer
//! tolerates their absence and falls back to `name` / `reciter`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tawadu_core::settings::PlaybackMode;

use crate::error::ImportError;

/// The only format id this importer understands.
pub const FORMAT_ID: &str = "tawadu-pack/1";

/// The five prayer sequence keys, in prayer order.
pub const PRAYERS: [&str; 5] = ["fajr", "dhuhr", "asr", "maghrib", "isha"];

/// Upper bound for any manifest edit value: 24 hours in milliseconds. A
/// voice clip is seconds-to-minutes; a value past a day is a typo or a
/// hostile manifest, and an unbounded u64 would overflow the renderer's
/// millisecond→frame math (a debug panic would kill the audio thread).
pub const MAX_EDIT_MS: u64 = 24 * 60 * 60 * 1000;

/// One recorded file: its checksum and its licence. Both are mandatory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub sha256: String,
    pub license: String,
}

/// A named playback sequence: an ordered clip list plus its default mode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sequence {
    pub mode: PlaybackMode,
    pub clips: Vec<String>,
}

/// Non-destructive per-file edits, rendered to a cache file on first play.
/// All values milliseconds; 0 = unset. `stop_after_ms` 0 = full recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Edit {
    #[serde(default)]
    pub trim_start_ms: u64,
    #[serde(default)]
    pub trim_end_ms: u64,
    #[serde(default)]
    pub fade_in_ms: u64,
    #[serde(default)]
    pub fade_out_ms: u64,
    #[serde(default)]
    pub stop_after_ms: u64,
}

/// The pack manifest. Unknown fields are tolerated (forward compatibility);
/// unknown folders are ignored by the v1 importer (a `chime/` folder is a
/// future format addendum).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: String,
    pub name: String,
    #[serde(default)]
    pub name_ar: Option<String>,
    pub reciter: String,
    #[serde(default)]
    pub reciter_ar: Option<String>,
    #[serde(default)]
    pub description: String,
    pub license: String,
    #[serde(default)]
    pub attribution: String,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub updated: String,
    pub files: BTreeMap<String, FileEntry>,
    #[serde(default)]
    pub sequences: BTreeMap<String, Sequence>,
    #[serde(default)]
    pub edits: BTreeMap<String, Edit>,
}

impl Manifest {
    /// Parse `manifest.json` text. Unreadable JSON is `ManifestInvalid`.
    pub fn parse(json: &str) -> Result<Manifest, ImportError> {
        serde_json::from_str(json).map_err(|_| ImportError::ManifestInvalid {
            file: "manifest.json".to_string(),
        })
    }

    /// Structural validation. Does NOT touch the filesystem — checksum
    /// verification and duration probing happen in the importer.
    pub fn validate(&self) -> Result<(), ImportError> {
        let invalid = || ImportError::ManifestInvalid {
            file: "manifest.json".to_string(),
        };
        if self.format != FORMAT_ID {
            return Err(invalid());
        }
        if self.name.trim().is_empty() || self.reciter.trim().is_empty() {
            return Err(invalid());
        }
        // The pack-level licence is mandatory: no licence entry → rejected.
        if self.license.trim().is_empty() {
            return Err(ImportError::LicenseMissing {
                file: "manifest.json".to_string(),
            });
        }
        // Path safety: nothing may point outside the pack folder.
        for path in self.files.keys() {
            if !Self::is_safe_rel_path(path) {
                return Err(invalid());
            }
        }
        // Every v1 audio file needs a licence and a recorded checksum.
        // Unknown folders (a future `chime/`) are ignored, not validated.
        for (path, entry) in self.audio_files() {
            if entry.license.trim().is_empty() {
                return Err(ImportError::LicenseMissing {
                    file: path.to_string(),
                });
            }
            if entry.sha256.trim().is_empty() {
                return Err(invalid());
            }
        }
        for sequence in self.sequences.values() {
            // An empty clip list is an explicit rejection, never a silent
            // "plays nothing": the pack cannot voice that sequence at all.
            if sequence.clips.is_empty() {
                return Err(invalid());
            }
            for clip in &sequence.clips {
                if !Self::is_safe_rel_path(clip)
                    || !Self::is_v1_audio_path(clip)
                    || !self.files.contains_key(clip)
                {
                    return Err(invalid());
                }
            }
        }
        for (path, edit) in &self.edits {
            if !Self::is_safe_rel_path(path) || !self.files.contains_key(path) {
                return Err(invalid());
            }
            // Bounded edits: the renderer converts milliseconds to sample
            // frames, so a value past MAX_EDIT_MS is rejected here.
            let values = [
                edit.trim_start_ms,
                edit.trim_end_ms,
                edit.fade_in_ms,
                edit.fade_out_ms,
                edit.stop_after_ms,
            ];
            if values.iter().any(|value| *value > MAX_EDIT_MS) {
                return Err(invalid());
            }
        }
        Ok(())
    }

    /// Is this pack-relative path safe to join onto the pack folder? No
    /// `..`, no absolute root, no drive/colon prefix — the same rule the
    /// importer and the engine's clip read both rely on.
    pub fn is_safe_rel_path(path: &str) -> bool {
        !path.contains("..")
            && !path.starts_with('/')
            && !path.starts_with('\\')
            && !path.contains(':')
    }

    /// Is this path one the v1 importer handles (`athan/…` or `athkar/…`)?
    /// Unknown folders are ignored, per the format doc.
    pub fn is_v1_audio_path(path: &str) -> bool {
        (path.starts_with("athan/") || path.starts_with("athkar/"))
            && path.len() > "athan/".len()
            && !path.contains("..")
    }

    /// The files the v1 importer verifies and copies, in stable order.
    pub fn audio_files(&self) -> Vec<(&str, &FileEntry)> {
        self.files
            .iter()
            .filter(|(path, _)| Self::is_v1_audio_path(path))
            .map(|(path, entry)| (path.as_str(), entry))
            .collect()
    }

    /// The pack's primary athan sequence: the first PRAYER sequence (in
    /// prayer order) the pack defines. Prayer-only by construction: a named
    /// non-prayer sequence (`athkar`, …) is never the primary, so an athan
    /// can never be voiced with athkar clips. `None` for a pack with no
    /// prayer sequence.
    pub fn primary_sequence(&self) -> Option<&Sequence> {
        PRAYERS
            .iter()
            .find_map(|prayer| self.sequences.get(*prayer))
    }

    /// Does the pack carry any athkar clips?
    pub fn has_athkar(&self) -> bool {
        self.files.keys().any(|path| path.starts_with("athkar/"))
    }

    /// Arabic display name, falling back to `name` when absent (decision 6).
    pub fn name_ar_or_name(&self) -> &str {
        self.name_ar.as_deref().unwrap_or(&self.name)
    }

    /// Arabic reciter, falling back to `reciter` when absent (decision 6).
    pub fn reciter_ar_or_reciter(&self) -> &str {
        self.reciter_ar.as_deref().unwrap_or(&self.reciter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal valid manifest: one athan clip, one sequence, full licence.
    fn valid_json() -> String {
        r#"{
            "format": "tawadu-pack/1",
            "name": "Test Pack",
            "reciter": "A Reciter",
            "license": "CC0-1.0",
            "attribution": "Recorded by A Reciter",
            "files": {
                "athan/fajr.mp3": { "sha256": "ab12", "license": "CC0-1.0" }
            },
            "sequences": {
                "fajr": { "mode": "sequential", "clips": ["athan/fajr.mp3"] }
            }
        }"#
        .to_string()
    }

    fn manifest_from(json: &str) -> Manifest {
        Manifest::parse(json).expect("valid manifest must parse")
    }

    #[test]
    fn a_valid_manifest_parses_and_validates() {
        let m = manifest_from(&valid_json());
        assert_eq!(m.format, FORMAT_ID);
        assert_eq!(m.name, "Test Pack");
        assert!(m.validate().is_ok());
    }

    #[test]
    fn optional_arabic_fields_are_tolerated_and_fall_back() {
        let m = manifest_from(&valid_json());
        assert_eq!(m.name_ar, None);
        assert_eq!(m.reciter_ar, None);
        assert_eq!(m.name_ar_or_name(), "Test Pack");
        assert_eq!(m.reciter_ar_or_reciter(), "A Reciter");

        let with_ar = valid_json().replace(
            "\"name\": \"Test Pack\",",
            "\"name\": \"Test Pack\", \"name_ar\": \"حزمة اختبار\", \"reciter_ar\": \"قارئ\",",
        );
        let m = manifest_from(&with_ar);
        assert_eq!(m.name_ar_or_name(), "حزمة اختبار");
        assert_eq!(m.reciter_ar_or_reciter(), "قارئ");
        assert!(m.validate().is_ok());
    }

    #[test]
    fn broken_json_is_manifest_invalid() {
        let err = Manifest::parse("{ not json").unwrap_err();
        assert!(matches!(err, ImportError::ManifestInvalid { .. }));
    }

    #[test]
    fn a_foreign_format_id_is_rejected() {
        let json = valid_json().replace("tawadu-pack/1", "tawadu-pack/99");
        let m = manifest_from(&json);
        assert!(matches!(
            m.validate(),
            Err(ImportError::ManifestInvalid { .. })
        ));
    }

    #[test]
    fn a_missing_pack_licence_is_rejected_with_the_honest_error() {
        let json = valid_json().replace("\"license\": \"CC0-1.0\",", "\"license\": \"\",");
        let m = manifest_from(&json);
        match m.validate() {
            Err(ImportError::LicenseMissing { file }) => assert_eq!(file, "manifest.json"),
            other => panic!("expected LicenseMissing, got {other:?}"),
        }
    }

    #[test]
    fn a_file_without_a_licence_rejects_the_whole_pack() {
        let json = valid_json().replace(
            "{ \"sha256\": \"ab12\", \"license\": \"CC0-1.0\" }",
            "{ \"sha256\": \"ab12\", \"license\": \"\" }",
        );
        let m = manifest_from(&json);
        match m.validate() {
            Err(ImportError::LicenseMissing { file }) => assert_eq!(file, "athan/fajr.mp3"),
            other => panic!("expected LicenseMissing for the clip, got {other:?}"),
        }
    }

    #[test]
    fn a_file_without_a_sha256_is_invalid() {
        let json = valid_json().replace(
            "{ \"sha256\": \"ab12\", \"license\": \"CC0-1.0\" }",
            "{ \"license\": \"CC0-1.0\" }",
        );
        // Missing mandatory field: the manifest itself is invalid.
        assert!(
            Manifest::parse(&json).is_err() || {
                let m = manifest_from(&json);
                matches!(m.validate(), Err(ImportError::ManifestInvalid { .. }))
            }
        );
    }

    #[test]
    fn a_sequence_referencing_an_unlisted_clip_is_invalid() {
        let json = valid_json().replace(
            "\"clips\": [\"athan/fajr.mp3\"]",
            "\"clips\": [\"athan/ghost.mp3\"]",
        );
        let m = manifest_from(&json);
        assert!(matches!(
            m.validate(),
            Err(ImportError::ManifestInvalid { .. })
        ));
    }

    #[test]
    fn an_edit_referencing_an_unlisted_file_is_invalid() {
        let json = valid_json().replace(
            "\"sequences\": {",
            "\"edits\": { \"athan/ghost.mp3\": { \"fade_out_ms\": 400 } }, \"sequences\": {",
        );
        let m = manifest_from(&json);
        assert!(matches!(
            m.validate(),
            Err(ImportError::ManifestInvalid { .. })
        ));
    }

    #[test]
    fn path_traversal_is_invalid() {
        let json = valid_json().replace("athan/fajr.mp3", "../evil.mp3");
        // Either parse-level or validate-level rejection is fine; the pack
        // must never import a path outside itself.
        let rejected = match Manifest::parse(&json) {
            Err(_) => true,
            Ok(m) => m.validate().is_err(),
        };
        assert!(rejected);
    }

    #[test]
    fn unknown_folders_are_ignored_not_imported() {
        let json = valid_json().replace(
            "\"athan/fajr.mp3\": { \"sha256\": \"ab12\", \"license\": \"CC0-1.0\" }",
            "\"athan/fajr.mp3\": { \"sha256\": \"ab12\", \"license\": \"CC0-1.0\" },\n\
             \"chime/ding.ogg\": { \"sha256\": \"cd34\", \"license\": \"\" }",
        );
        let m = manifest_from(&json);
        // The chime/ entry has no licence, but v1 ignores unknown folders —
        // the pack still validates, and the chime file is not imported.
        assert!(m.validate().is_ok());
        let paths: Vec<_> = m.audio_files().iter().map(|(p, _)| *p).collect();
        assert_eq!(paths, ["athan/fajr.mp3"]);
    }

    #[test]
    fn primary_sequence_follows_prayer_order() {
        let json = valid_json().replace(
            "\"fajr\": { \"mode\": \"sequential\", \"clips\": [\"athan/fajr.mp3\"] }",
            "\"isha\": { \"mode\": \"shuffle\", \"clips\": [\"athan/fajr.mp3\"] },\n\
             \"asr\": { \"mode\": \"sequential\", \"clips\": [\"athan/fajr.mp3\"] }",
        );
        let m = manifest_from(&json);
        let seq = m.primary_sequence().expect("a primary sequence");
        assert_eq!(seq.mode, PlaybackMode::Sequential); // asr before isha
    }

    #[test]
    fn a_named_non_prayer_sequence_is_never_the_primary() {
        // AUD-01: a pack whose only sequence is `athkar` (alphabetically
        // first) has NO primary athan sequence — it must not lend its
        // athkar clips to the athan.
        let json = valid_json().replace(
            "\"fajr\": { \"mode\": \"sequential\", \"clips\": [\"athan/fajr.mp3\"] }",
            "\"athkar\": { \"mode\": \"shuffle\", \"clips\": [\"athan/fajr.mp3\"] }",
        );
        let m = manifest_from(&json);
        assert!(m.primary_sequence().is_none());
    }

    #[test]
    fn an_empty_clip_list_is_rejected_explicitly() {
        let json = valid_json().replace("\"clips\": [\"athan/fajr.mp3\"]", "\"clips\": []");
        let m = manifest_from(&json);
        assert!(matches!(
            m.validate(),
            Err(ImportError::ManifestInvalid { .. })
        ));
    }

    #[test]
    fn edits_past_the_bound_are_rejected() {
        for field in [
            "trim_start_ms",
            "trim_end_ms",
            "fade_in_ms",
            "fade_out_ms",
            "stop_after_ms",
        ] {
            let json = valid_json().replace(
                "\"sequences\": {",
                &format!(
                    "\"edits\": {{ \"athan/fajr.mp3\": {{ \"{field}\": {} }} }}, \"sequences\": {{",
                    MAX_EDIT_MS + 1
                ),
            );
            let m = manifest_from(&json);
            assert!(
                matches!(m.validate(), Err(ImportError::ManifestInvalid { .. })),
                "{field} past MAX_EDIT_MS must be rejected"
            );
        }
        // At the bound is still a valid (if silly) edit.
        let json = valid_json().replace(
            "\"sequences\": {",
            &format!(
                "\"edits\": {{ \"athan/fajr.mp3\": {{ \"stop_after_ms\": {MAX_EDIT_MS} }} }}, \"sequences\": {{"
            ),
        );
        assert!(manifest_from(&json).validate().is_ok());
    }

    #[test]
    fn backslash_and_absolute_paths_are_not_safe_relative_paths() {
        assert!(Manifest::is_safe_rel_path("athan/fajr.mp3"));
        assert!(!Manifest::is_safe_rel_path("../escape.mp3"));
        assert!(!Manifest::is_safe_rel_path("athan/../../escape.mp3"));
        assert!(!Manifest::is_safe_rel_path("/abs.mp3"));
        assert!(!Manifest::is_safe_rel_path("C:/win.mp3"));
        assert!(!Manifest::is_safe_rel_path("\\root.mp3"));
    }

    #[test]
    fn athkar_presence_tracks_athkar_files() {
        let m = manifest_from(&valid_json());
        assert!(!m.has_athkar());
        let json = valid_json().replace(
            "\"athan/fajr.mp3\": { \"sha256\": \"ab12\", \"license\": \"CC0-1.0\" }",
            "\"athan/fajr.mp3\": { \"sha256\": \"ab12\", \"license\": \"CC0-1.0\" },\n\
             \"athkar/morning_01.mp3\": { \"sha256\": \"ef56\", \"license\": \"CC0-1.0\" }",
        );
        let m = manifest_from(&json);
        assert!(m.has_athkar());
    }

    #[test]
    fn edits_parse_with_defaults() {
        let json = valid_json().replace(
            "\"sequences\": {",
            "\"edits\": { \"athan/fajr.mp3\": { \"fade_out_ms\": 400 } }, \"sequences\": {",
        );
        let m = manifest_from(&json);
        let edit = m.edits.get("athan/fajr.mp3").expect("edit present");
        assert_eq!(edit.fade_out_ms, 400);
        assert_eq!(edit.trim_start_ms, 0);
        assert_eq!(edit.stop_after_ms, 0);
        assert!(m.validate().is_ok());
    }
}
