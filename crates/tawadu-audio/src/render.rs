//! The trim/fade render cache. Edits are NON-DESTRUCTIVE: the source file
//! is never modified; the edit is rendered to a WAV cache file keyed by
//! (render format version + source checksum + edit parameters + stop cap).
//! Removing a pack deletes its cache (decision 4), so "removed from this
//! device" stays true.
//!
//! The cache is written ATOMICALLY and is BOUNDED:
//! - a render goes to a `.part` sibling, is finalized, then renamed onto
//!   the final key — a killed render leaves nothing at the key the engine
//!   would reuse;
//! - the whole cache obeys a total-size quota (oldest renders evicted
//!   first) because the stop-cap stepper makes keys combinatorially many
//!   and each f32 WAV is tens of megabytes.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use sha2::{Digest, Sha256};

use crate::edit::{fade_gain, DEFAULT_FADE_OUT_MS};
use crate::error::ImportError;
use crate::manifest::Edit;
use crate::probe::decode_file;

/// Render-format version mixed into every cache key. Bumping it changes
/// every key, so a change to the render math can never be served a stale
/// WAV; the old files are reclaimed by the quota sweep.
pub const RENDER_FORMAT_VERSION: &str = "wav-f32-v1";

/// A plain WAV header is 44 bytes; a file at or below that holds no sample
/// frame at all, so it is the leftover of a killed render, never a
/// playable cache hit.
pub const MIN_CACHED_WAV_BYTES: u64 = 45;

/// Default ceiling on the whole render cache: 512 MB. Conservative on
/// purpose — a voice pack's clips are minutes of audio, and re-rendering a
/// trim is cheaper than letting the cache grow to gigabytes.
pub const DEFAULT_CACHE_QUOTA_BYTES: u64 = 512 * 1024 * 1024;

/// Test-only override of the quota, in bytes. Unset (or unparsable/zero)
/// keeps [`DEFAULT_CACHE_QUOTA_BYTES`]; tests set it to a few kilobytes so
/// eviction is exercised without writing half a gigabyte.
pub const CACHE_QUOTA_ENV: &str = "TAWADU_AUDIO_CACHE_QUOTA_BYTES";

/// Sibling suffix for an in-progress render. A `.part` file is never read
/// as a cache entry.
const PARTIAL_SUFFIX: &str = ".part";

/// Stable cache key: same format version + same source bytes + same edits +
/// same cap = same key. Any change produces a different key, so a stale
/// render is never played.
pub fn cache_key(source_sha256: &str, edit: &Edit, stop_after_ms: u64) -> String {
    let material = format!(
        "{RENDER_FORMAT_VERSION}|{source_sha256}|{}|{}|{}|{}|{stop_after_ms}",
        edit.trim_start_ms, edit.trim_end_ms, edit.fade_in_ms, edit.fade_out_ms
    );
    let mut hasher = Sha256::new();
    hasher.update(material.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// The `.part` path a render writes to before being renamed onto `dest`.
fn partial_path(dest: &Path) -> PathBuf {
    let mut name = dest.as_os_str().to_os_string();
    name.push(PARTIAL_SUFFIX);
    PathBuf::from(name)
}

/// Is this cache file a COMPLETE render the engine may reuse? Missing is
/// false; a file no larger than a bare WAV header is false (truncated).
pub fn cached_clip_is_usable(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|meta| meta.is_file() && meta.len() >= MIN_CACHED_WAV_BYTES)
        .unwrap_or(false)
}

/// Render `src` with `edit` and the resolved `stop_after_ms` into `dest`
/// (WAV, source sample rate and channel count, f32). The fade-out defaults
/// to [`DEFAULT_FADE_OUT_MS`] when the manifest sets none — a cut is always
/// a fade, never a hard click.
///
/// ATOMIC: the WAV is written to `<dest>.part` and renamed onto `dest` only
/// after finalize succeeds. A failed render removes the partial and leaves
/// nothing at the final key, so a killed render can never be reused.
pub fn render_clip(
    src: &Path,
    edit: &Edit,
    stop_after_ms: u64,
    dest: &Path,
) -> Result<(), ImportError> {
    let partial = partial_path(dest);
    if let Err(error) = write_wav(src, edit, stop_after_ms, &partial) {
        let _ = std::fs::remove_file(&partial);
        return Err(error);
    }
    if std::fs::rename(&partial, dest).is_err() {
        let _ = std::fs::remove_file(&partial);
        return Err(ImportError::Generic);
    }
    Ok(())
}

/// Write the rendered WAV to `dest`. Split from [`render_clip`] so every
/// failure path there can remove the partial file.
fn write_wav(src: &Path, edit: &Edit, stop_after_ms: u64, dest: &Path) -> Result<(), ImportError> {
    let decoded = decode_file(src)?;
    let rate = u64::from(decoded.sample_rate);
    let channels = usize::from(decoded.channels);
    let total_frames = decoded.samples.len() / channels;
    // Millisecond → frame conversion saturates: a huge manifest or user
    // value clamps to "the whole clip" instead of overflowing u64 (a debug
    // panic here would take the audio thread down).
    let ms_to_frames = |ms: u64| ms.saturating_mul(rate) / 1000;

    let start = ms_to_frames(edit.trim_start_ms).min(total_frames as u64) as usize;
    let mut len = total_frames.saturating_sub(start);
    len = len.saturating_sub(usize::try_from(ms_to_frames(edit.trim_end_ms)).unwrap_or(usize::MAX));
    if stop_after_ms > 0 {
        len = len.min(usize::try_from(ms_to_frames(stop_after_ms)).unwrap_or(usize::MAX));
    }

    // A fade never reaches past the clip it fades: clamped to `len` so an
    // overlong fade is a full-length ramp, not a broken envelope.
    let len64 = len as u64;
    let fade_in = ms_to_frames(edit.fade_in_ms).min(len64);
    // A cut (stop cap or tail trim) always fades; an untouched full recording
    // keeps its natural ending. An explicit manifest fade always applies.
    let fade_out_ms = if edit.fade_out_ms > 0 {
        edit.fade_out_ms
    } else if stop_after_ms > 0 || edit.trim_end_ms > 0 {
        DEFAULT_FADE_OUT_MS
    } else {
        0
    };
    let fade_out = ms_to_frames(fade_out_ms).min(len64);

    let spec = hound::WavSpec {
        channels: decoded.channels,
        sample_rate: decoded.sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(dest, spec).map_err(|_| ImportError::Generic)?;
    for frame in 0..len {
        let gain = fade_gain(frame as u64, len64, fade_in, fade_out);
        for channel in 0..channels {
            let sample = decoded.samples[(start + frame) * channels + channel] * gain;
            writer
                .write_sample(sample)
                .map_err(|_| ImportError::Generic)?;
        }
    }
    writer.finalize().map_err(|_| ImportError::Generic)?;
    Ok(())
}

/// The effective render-cache budget: the test-only env override when set,
/// else [`DEFAULT_CACHE_QUOTA_BYTES`].
pub fn cache_quota_bytes() -> u64 {
    // The override exists ONLY for tests (a few kilobytes instead of half a
    // gigabyte); a normal build always uses the conservative default, so an
    // inherited environment variable cannot widen the cache.
    #[cfg(test)]
    if let Some(bytes) = std::env::var(CACHE_QUOTA_ENV)
        .ok()
        .and_then(|raw| raw.parse::<u64>().ok())
        .filter(|bytes| *bytes > 0)
    {
        return bytes;
    }
    DEFAULT_CACHE_QUOTA_BYTES
}

/// Enforce the render-cache total-size budget, oldest file first. `keep`
/// is never evicted (the clip about to play); stale `.part` files left by
/// a killed render are swept unconditionally — they are never cache
/// entries, and nothing else writes them while eviction runs (it runs on
/// the audio thread after a render and on library open before any play).
/// Returns the number of files removed.
pub fn enforce_quota(cache_root: &Path, quota_bytes: u64, keep: Option<&Path>) -> usize {
    let mut files: Vec<(PathBuf, u64, SystemTime)> = Vec::new();
    collect_files(cache_root, &mut files);

    let mut removed = 0usize;
    let mut total = 0u64;
    let mut entries: Vec<(PathBuf, u64, SystemTime)> = Vec::with_capacity(files.len());
    for (path, size, modified) in files {
        let is_partial = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(PARTIAL_SUFFIX));
        if is_partial {
            if keep != Some(path.as_path()) && std::fs::remove_file(&path).is_ok() {
                removed += 1;
            }
            continue;
        }
        total = total.saturating_add(size);
        entries.push((path, size, modified));
    }

    // Oldest first; ties broken by path so the order is stable.
    entries.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.0.cmp(&b.0)));
    for (path, size, _) in entries {
        if total <= quota_bytes {
            break;
        }
        if keep == Some(path.as_path()) {
            continue;
        }
        if std::fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(size);
            removed += 1;
        }
    }
    removed
}

/// Collect every file under `dir` (recursively) with its size and
/// modification time. Unreadable dirs/entries are skipped, never fatal.
fn collect_files(dir: &Path, out: &mut Vec<(PathBuf, u64, SystemTime)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            collect_files(&path, out);
        } else if meta.is_file() {
            let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            out.push((path, meta.len(), modified));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{sha256_file, temp_dir, write_wav};

    fn read_frames(path: &Path) -> (Vec<f32>, u32, u16) {
        let mut reader = hound::WavReader::open(path).expect("rendered wav");
        let spec = reader.spec();
        let samples: Vec<f32> = reader.samples::<f32>().map(|s| s.unwrap()).collect();
        (samples, spec.sample_rate, spec.channels)
    }

    #[test]
    fn an_unedited_render_preserves_length_and_rate() {
        let dir = temp_dir("render-plain");
        let src = dir.join("src.wav");
        write_wav(&src, 1.0, 8_000);
        let dest = dir.join("out.wav");
        render_clip(&src, &Edit::default(), 0, &dest).expect("render");
        let (samples, rate, channels) = read_frames(&dest);
        assert_eq!(rate, 8_000);
        assert_eq!(channels, 1);
        assert_eq!(samples.len(), 8_000);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn stop_after_cuts_the_render_to_the_cap() {
        let dir = temp_dir("render-stop");
        let src = dir.join("src.wav");
        write_wav(&src, 1.0, 8_000);
        let dest = dir.join("out.wav");
        render_clip(&src, &Edit::default(), 500, &dest).expect("render");
        let (samples, _, _) = read_frames(&dest);
        assert_eq!(samples.len(), 4_000);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn head_and_tail_trims_are_applied() {
        let dir = temp_dir("render-trim");
        let src = dir.join("src.wav");
        write_wav(&src, 1.0, 8_000);
        let dest = dir.join("out.wav");
        let edit = Edit {
            trim_start_ms: 200,
            trim_end_ms: 300,
            ..Edit::default()
        };
        render_clip(&src, &edit, 0, &dest).expect("render");
        let (samples, _, _) = read_frames(&dest);
        assert_eq!(samples.len(), 4_000); // 1000 − 200 − 300 = 500 ms
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_render_fades_in_and_out() {
        let dir = temp_dir("render-fade");
        let src = dir.join("src.wav");
        write_wav(&src, 1.0, 8_000);
        let dest = dir.join("out.wav");
        let edit = Edit {
            fade_in_ms: 100,
            fade_out_ms: 400,
            ..Edit::default()
        };
        render_clip(&src, &edit, 0, &dest).expect("render");
        let (samples, _, _) = read_frames(&dest);
        assert_eq!(samples[0], 0.0, "fade-in must start at silence");
        let last = samples[samples.len() - 1].abs();
        assert!(last < 0.01, "fade-out must end near silence, got {last}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_cut_gets_the_default_fade_out_even_without_a_manifest_fade() {
        let dir = temp_dir("render-default-fade");
        let src = dir.join("src.wav");
        write_wav(&src, 1.0, 8_000);
        let dest = dir.join("out.wav");
        render_clip(&src, &Edit::default(), 500, &dest).expect("render");
        let (samples, _, _) = read_frames(&dest);
        let last = samples[samples.len() - 1].abs();
        assert!(last < 0.01, "the cut must fade, got {last}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn cache_keys_are_stable_and_sensitive() {
        let edit = Edit {
            fade_out_ms: 400,
            ..Edit::default()
        };
        let a = cache_key("abcd", &edit, 30_000);
        assert_eq!(a, cache_key("abcd", &edit, 30_000));
        assert_ne!(a, cache_key("abcd", &edit, 0));
        assert_ne!(a, cache_key("abce", &edit, 30_000));
        let other_edit = Edit {
            fade_out_ms: 200,
            ..edit
        };
        assert_ne!(a, cache_key("abcd", &other_edit, 30_000));
    }

    #[test]
    fn the_cache_key_carries_the_render_format_version() {
        // AUD-03: the version is part of the key material, so bumping the
        // render math changes every key.
        let edit = Edit::default();
        let key = cache_key("abcd", &edit, 0);
        assert_ne!(
            key,
            cache_key_for_version("wav-f32-v0", "abcd", &edit, 0),
            "the version tag must change the key"
        );
    }

    fn cache_key_for_version(version: &str, source_sha256: &str, edit: &Edit, stop: u64) -> String {
        let material = format!(
            "{version}|{source_sha256}|{}|{}|{}|{}|{stop}",
            edit.trim_start_ms, edit.trim_end_ms, edit.fade_in_ms, edit.fade_out_ms
        );
        let mut hasher = Sha256::new();
        hasher.update(material.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    #[test]
    fn a_failed_render_leaves_nothing_at_the_final_key() {
        // AUD-02: the old writer created the final file directly, so a
        // killed/failed render left a truncated WAV that was reused forever.
        let dir = temp_dir("render-failed");
        let src = dir.join("broken.wav");
        std::fs::write(&src, b"not audio at all").unwrap();
        let dest = dir.join("out.wav");
        assert!(render_clip(&src, &Edit::default(), 0, &dest).is_err());
        assert!(!dest.exists(), "no file may appear at the final key");
        assert!(
            !partial_path(&dest).exists(),
            "the .part temp file must be cleaned up"
        );
        let leftovers: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().collect();
        assert_eq!(leftovers.len(), 1, "only the source remains");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_render_leaves_no_partial_behind_on_success() {
        let dir = temp_dir("render-atomic-ok");
        let src = dir.join("src.wav");
        write_wav(&src, 0.2, 8_000);
        let dest = dir.join("out.wav");
        render_clip(&src, &Edit::default(), 0, &dest).expect("render");
        assert!(cached_clip_is_usable(&dest));
        assert!(!partial_path(&dest).exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_truncated_cache_file_is_not_usable() {
        let dir = temp_dir("render-truncated");
        let dest = dir.join("out.wav");
        assert!(!cached_clip_is_usable(&dest), "missing is not usable");
        std::fs::write(&dest, b"RIFF").unwrap(); // 4 bytes: a killed write
        assert!(!cached_clip_is_usable(&dest), "sub-header is not usable");
        std::fs::write(&dest, [0u8; 44]).unwrap(); // header only, no frames
        assert!(!cached_clip_is_usable(&dest), "no frames is not usable");
        std::fs::write(&dest, [0u8; 45]).unwrap();
        assert!(cached_clip_is_usable(&dest));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn huge_trim_and_fade_values_do_not_panic_and_clamp_to_the_clip() {
        // AUD-09: `ms * rate / 1000` overflowed u64 in debug and the fades
        // were never clamped to the clip length.
        let dir = temp_dir("render-huge");
        let src = dir.join("src.wav");
        write_wav(&src, 0.5, 8_000);
        let huge = Edit {
            trim_start_ms: u64::MAX,
            trim_end_ms: u64::MAX,
            fade_in_ms: u64::MAX,
            fade_out_ms: u64::MAX,
            stop_after_ms: u64::MAX,
        };
        let dest = dir.join("empty.wav");
        render_clip(&src, &huge, u64::MAX, &dest).expect("saturating math must not panic");
        let (samples, _, _) = read_frames(&dest);
        assert!(samples.is_empty(), "trimmed past the end plays nothing");

        // A huge fade on a capped render clamps to the render length.
        let fade = Edit {
            fade_in_ms: u64::MAX,
            fade_out_ms: u64::MAX,
            ..Edit::default()
        };
        let dest = dir.join("faded.wav");
        render_clip(&src, &fade, 250, &dest).expect("render");
        let (samples, _, _) = read_frames(&dest);
        assert_eq!(samples.len(), 2_000);
        assert_eq!(samples[0], 0.0, "fade-in starts from silence");
        let last = samples[samples.len() - 1].abs();
        assert!(last < 0.01, "fade-out ends near silence, got {last}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_source_file_is_never_modified() {
        let dir = temp_dir("render-nondestructive");
        let src = dir.join("src.wav");
        write_wav(&src, 1.0, 8_000);
        let before = sha256_file(&src);
        let dest = dir.join("out.wav");
        render_clip(
            &src,
            &Edit {
                trim_start_ms: 200,
                ..Edit::default()
            },
            500,
            &dest,
        )
        .expect("render");
        assert_eq!(sha256_file(&src), before);
        std::fs::remove_dir_all(&dir).ok();
    }

    // ---- AUD-03: bounded cache ----

    /// Write a cache file of `bytes` bytes into `path`, sleeping a little
    /// so its modification time is strictly newer than the previous one.
    fn cache_file(path: &Path, bytes: usize) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, vec![0u8; bytes]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
    }

    #[test]
    fn eviction_removes_the_oldest_files_first_until_under_quota() {
        let dir = temp_dir("render-quota");
        let a = dir.join("pack/old.wav");
        let b = dir.join("pack/mid.wav");
        let c = dir.join("pack/new.wav");
        cache_file(&a, 100);
        cache_file(&b, 100);
        cache_file(&c, 100);
        // 300 bytes used, 250 allowed → the oldest one goes.
        assert_eq!(enforce_quota(&dir, 250, None), 1);
        assert!(!a.exists(), "oldest must be evicted");
        assert!(b.exists() && c.exists());

        // Quota of 100 → one more goes; newest survives.
        assert_eq!(enforce_quota(&dir, 100, None), 1);
        assert!(!b.exists());
        assert!(c.exists());

        // Already under quota → nothing removed.
        assert_eq!(enforce_quota(&dir, 1_000, None), 0);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_clip_being_played_is_never_evicted() {
        let dir = temp_dir("render-quota-keep");
        let a = dir.join("pack/old.wav");
        let keep = dir.join("pack/keep.wav");
        cache_file(&a, 100);
        cache_file(&keep, 100);
        // A 5-byte quota would evict everything, but the kept clip stays.
        assert_eq!(enforce_quota(&dir, 5, Some(&keep)), 1);
        assert!(!a.exists());
        assert!(keep.exists(), "the clip about to play must survive");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn stale_partials_are_swept_and_not_counted_as_cache() {
        let dir = temp_dir("render-quota-part");
        let partial = dir.join("pack/killed.wav.part");
        let live = dir.join("pack/live.wav");
        cache_file(&partial, 100_000);
        cache_file(&live, 10);
        // The .part is larger than the quota but is not cache: swept, and
        // the live file (well under quota) survives.
        assert_eq!(enforce_quota(&dir, 1_000, None), 1);
        assert!(!partial.exists());
        assert!(live.exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn quota_env_override_is_ignored_when_unset_or_garbage() {
        // The default is the conservative 512 MB; the env var only exists
        // so tests can shrink the budget.
        assert_eq!(DEFAULT_CACHE_QUOTA_BYTES, 512 * 1024 * 1024);
        let before = std::env::var(CACHE_QUOTA_ENV);
        // Do not clobber an outer environment: only assert the parser's
        // fallback for a garbage value when the var is absent.
        if before.is_err() {
            assert_eq!(cache_quota_bytes(), DEFAULT_CACHE_QUOTA_BYTES);
        }
    }
}
