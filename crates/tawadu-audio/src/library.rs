//! The installed-pack library: a directory of packs (`pack.json` metadata +
//! the pack's own files) plus a per-pack render-cache directory. Scanning is
//! tolerant — a damaged pack is logged and skipped, never fatal; the app
//! must still start (and the bundled floor is re-materialized).

use std::path::{Path, PathBuf};

use crate::bundled;
use crate::error::ImportError;
use crate::import::{self, PackMeta};
use crate::routing::InstalledPack;

/// The on-disk library and its render cache.
pub struct PackLibrary {
    dir: PathBuf,
    cache: PathBuf,
    packs: Vec<InstalledPack>,
}

impl PackLibrary {
    /// Open (scan) a library directory. Missing dirs are created. Pack
    /// order: bundled first, then imports by install time — "the first
    /// imported pack" (decision 2) is well-defined and stable.
    pub fn open(dir: PathBuf, cache: PathBuf) -> Self {
        if let Err(error) = std::fs::create_dir_all(&dir) {
            log::warn!("could not create pack library dir: {error}");
        }
        if let Err(error) = std::fs::create_dir_all(&cache) {
            log::warn!("could not create audio cache dir: {error}");
        }
        let mut library = Self {
            dir,
            cache,
            packs: Vec::new(),
        };
        // Sweep the render cache to its quota on every open: a killed
        // render, a bumped format version or a year of stop-cap steps must
        // not leave gigabytes on disk. Eviction is oldest-first.
        let evicted =
            crate::render::enforce_quota(&library.cache, crate::render::cache_quota_bytes(), None);
        if evicted > 0 {
            log::info!("evicted {evicted} render-cache file(s) over quota");
        }
        library.reload();
        library
    }

    pub fn packs(&self) -> &[InstalledPack] {
        &self.packs
    }

    /// The library root (pack dirs live directly under it).
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The render-cache root (one subdir per pack, deleted with the pack).
    pub fn cache_root(&self) -> &Path {
        &self.cache
    }

    pub fn pack_dir(&self, id: &str) -> PathBuf {
        self.dir.join(id)
    }

    /// The render-cache directory for one pack (deleted with the pack).
    fn cache_dir_for(&self, pack_id: &str) -> PathBuf {
        self.cache.join(pack_id)
    }

    /// Materialize the bundled starter packs if absent (the offline floor).
    ///
    /// The library is reloaded when the guard drops, whatever the outcome
    /// (Ok, Err or unwind): a materialization that installed one pack before
    /// failing must be scanned now — the old code only reloaded on `Ok`, so
    /// a partial floor stayed invisible until restart.
    pub fn install_bundled(&mut self) {
        struct ReloadOnDrop<'a>(&'a mut PackLibrary);
        impl Drop for ReloadOnDrop<'_> {
            fn drop(&mut self) {
                self.0.reload();
            }
        }
        let dir = self.dir.clone();
        let _guard = ReloadOnDrop(self);
        if let Err(error) = bundled::materialize(&dir) {
            // Fail-soft: a broken floor must never stop the app starting.
            log::warn!("could not materialize bundled packs: {error}");
        }
    }

    /// Import a local folder or `.tawadupack` file. All-or-nothing: a
    /// rejected pack leaves the library untouched.
    pub fn import(&mut self, src: &Path) -> Result<InstalledPack, ImportError> {
        let meta = if src.is_file() {
            import::import_pack_file(src, &self.dir)?
        } else {
            import::import_folder(src, &self.dir)?
        };
        self.reload();
        Ok(Self::to_installed(meta))
    }

    /// Remove an installed pack AND its render cache (decision 4). Bundled
    /// packs cannot be removed — returns `Ok(false)`. Unknown id: `Ok(false)`.
    pub fn remove(&mut self, id: &str) -> Result<bool, ImportError> {
        let Some(pack) = self.packs.iter().find(|pack| pack.id == id) else {
            return Ok(false);
        };
        if pack.bundled {
            return Ok(false);
        }
        std::fs::remove_dir_all(self.pack_dir(id)).map_err(|_| ImportError::Generic)?;
        let cache = self.cache_dir_for(id);
        if cache.exists() {
            std::fs::remove_dir_all(&cache).map_err(|_| ImportError::Generic)?;
        }
        self.reload();
        Ok(true)
    }

    fn reload(&mut self) {
        let mut metas: Vec<PackMeta> = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let parsed = std::fs::read_to_string(path.join("pack.json"))
                    .map_err(|error| error.to_string())
                    .and_then(|json| {
                        serde_json::from_str::<PackMeta>(&json).map_err(|error| error.to_string())
                    })
                    // VALIDATE on reload, not only at import: `pack.json`
                    // sits on disk and can be edited or damaged later. An
                    // unvalidated pack would reach the engine with a missing
                    // sha256 (keyed as ""), a `../` clip path or an empty
                    // clip list (silent), none of which the engine checks.
                    .and_then(|meta: PackMeta| {
                        meta.manifest
                            .validate()
                            .map(|()| meta)
                            .map_err(|error| error.to_string())
                    });
                match parsed {
                    Ok(meta) => metas.push(meta),
                    // Tolerant scan: a damaged/invalid pack is logged and
                    // dropped, never fatal — and never half-trusted.
                    Err(error) => {
                        log::warn!("skipping invalid pack {}: {error}", path.display());
                    }
                }
            }
        }
        // Bundled first in the stable starter order (A1 before A2), then
        // imports by install time — RFC 3339 UTC sorts lexicographically.
        metas.sort_by(|a, b| match (a.bundled, b.bundled) {
            (true, true) => bundled::rank(&a.id).cmp(&bundled::rank(&b.id)),
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => a.installed_at.cmp(&b.installed_at).then(a.id.cmp(&b.id)),
        });
        self.packs = metas.into_iter().map(Self::to_installed).collect();
    }

    fn to_installed(meta: PackMeta) -> InstalledPack {
        InstalledPack {
            id: meta.id,
            manifest: meta.manifest,
            durations_ms: meta.durations_ms,
            bundled: meta.bundled,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{build_pack, temp_dir};

    fn library(dir: &Path) -> PackLibrary {
        PackLibrary::open(dir.join("packs"), dir.join("cache"))
    }

    #[test]
    fn an_empty_library_has_no_packs() {
        let dir = temp_dir("lib-empty");
        let lib = library(&dir);
        assert!(lib.packs().is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn bundled_packs_install_first_and_survive_reopen() {
        let dir = temp_dir("lib-bundled");
        let mut lib = library(&dir);
        lib.install_bundled();
        assert_eq!(lib.packs().len(), 2);
        assert!(lib.packs().iter().all(|p| p.bundled));
        // Reopen: the scan finds them again, in the same order.
        let reopened = library(&dir);
        assert_eq!(reopened.packs().len(), 2);
        assert_eq!(reopened.packs()[0].id, lib.packs()[0].id);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn an_imported_pack_lands_after_the_bundled_ones() {
        let dir = temp_dir("lib-import");
        let mut lib = library(&dir);
        lib.install_bundled();
        let src = build_pack(&dir);
        let installed = lib.import(&src).expect("import");
        assert!(!installed.bundled);
        assert_eq!(lib.packs().len(), 3);
        assert_eq!(lib.packs()[2].id, installed.id);
        assert_eq!(
            lib.packs()[2].durations_ms.get("athan/tone.wav"),
            Some(&Some(1_500))
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_rejected_import_leaves_the_library_untouched() {
        let dir = temp_dir("lib-reject");
        let mut lib = library(&dir);
        lib.install_bundled();
        let src = build_pack(&dir);
        // Tamper: checksum mismatch.
        let mut bytes = std::fs::read(src.join("athan/tone.wav")).unwrap();
        bytes.push(0);
        std::fs::write(src.join("athan/tone.wav"), bytes).unwrap();
        assert!(lib.import(&src).is_err());
        assert_eq!(lib.packs().len(), 2);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn remove_deletes_the_pack_and_its_cache() {
        let dir = temp_dir("lib-remove");
        let mut lib = library(&dir);
        lib.install_bundled();
        let src = build_pack(&dir);
        let installed = lib.import(&src).expect("import");
        // Simulate a render cache for the pack.
        let cache = lib.cache_dir_for(&installed.id);
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("render.wav"), b"cached").unwrap();

        assert!(lib.remove(&installed.id).unwrap());
        assert!(!lib.pack_dir(&installed.id).exists());
        assert!(!cache.exists(), "remove must delete the render cache");
        assert_eq!(lib.packs().len(), 2);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn bundled_packs_cannot_be_removed() {
        let dir = temp_dir("lib-bundled-remove");
        let mut lib = library(&dir);
        lib.install_bundled();
        let id = lib.packs()[0].id.clone();
        assert!(!lib.remove(&id).unwrap());
        assert_eq!(lib.packs().len(), 2);
        assert!(lib.pack_dir(&id).exists());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn removing_an_unknown_id_is_a_noop() {
        let dir = temp_dir("lib-unknown");
        let mut lib = library(&dir);
        assert!(!lib.remove("ghost").unwrap());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_damaged_pack_is_skipped_not_fatal() {
        let dir = temp_dir("lib-damaged");
        let mut lib = library(&dir);
        lib.install_bundled();
        // Corrupt one pack.json on disk, then reopen.
        let id = lib.packs()[0].id.clone();
        std::fs::write(lib.pack_dir(&id).join("pack.json"), b"{ broken").unwrap();
        let reopened = library(&dir);
        assert_eq!(reopened.packs().len(), 1);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn reload_drops_packs_whose_pack_json_fails_validation() {
        // AUD-07: reload used to accept ANY parsable pack.json, so a later
        // edit or corruption could hand the engine a missing sha, a `../`
        // clip path or an empty clip list.
        let dir = temp_dir("lib-validate");
        let mut lib = library(&dir);
        let src = build_pack(&dir);
        let installed = lib.import(&src).expect("import");
        let pack_json = lib.pack_dir(&installed.id).join("pack.json");
        let clean = std::fs::read_to_string(&pack_json).unwrap();

        type Mutation = (&'static str, fn(&mut serde_json::Value));
        let cases: [Mutation; 4] = [
            ("empty clip list", |v| {
                v["manifest"]["sequences"]["fajr"]["clips"] = serde_json::json!([]);
            }),
            ("missing sha256", |v| {
                v["manifest"]["files"]["athan/tone.wav"]["sha256"] = serde_json::json!("");
            }),
            ("path escape", |v| {
                v["manifest"]["sequences"]["fajr"]["clips"] =
                    serde_json::json!(["athan/../../escape.wav"]);
            }),
            ("unbounded edit", |v| {
                v["manifest"]["edits"] = serde_json::json!({
                    "athan/tone.wav": { "stop_after_ms": u64::MAX }
                });
            }),
        ];
        for (name, mutate) in cases {
            let mut value: serde_json::Value = serde_json::from_str(&clean).unwrap();
            mutate(&mut value);
            std::fs::write(&pack_json, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
            let reopened = library(&dir);
            assert!(
                reopened.packs().iter().all(|pack| pack.id != installed.id),
                "a pack with {name} must be dropped on reload"
            );
        }

        // The untampered pack.json still loads (the test is not trivial).
        std::fs::write(&pack_json, &clean).unwrap();
        let reopened = library(&dir);
        assert_eq!(reopened.packs().len(), 1);
        assert_eq!(reopened.packs()[0].id, installed.id);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn install_bundled_reloads_even_when_materialization_fails() {
        // AUD-05: A1 materializes, A2 fails (a file sits at its pack id
        // path). The library must still be reloaded so A1 is visible now,
        // not only after a restart.
        let dir = temp_dir("lib-floor-partial");
        let mut lib = library(&dir);
        std::fs::write(lib.pack_dir(bundled::ADHAN_ANNOUNCEMENT_ID), b"blocker").unwrap();
        lib.install_bundled();
        assert_eq!(lib.packs().len(), 1, "the pack that landed must be visible");
        assert_eq!(lib.packs()[0].id, bundled::BEAUTIFUL_ADHAN_ID);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn open_evicts_the_oldest_render_cache_files_over_the_quota() {
        // AUD-03: the quota is enforced when the library opens. The env
        // override exists only so this test can shrink the 512 MB budget.
        struct Restore(Option<String>);
        impl Drop for Restore {
            fn drop(&mut self) {
                match &self.0 {
                    Some(value) => std::env::set_var(crate::render::CACHE_QUOTA_ENV, value),
                    None => std::env::remove_var(crate::render::CACHE_QUOTA_ENV),
                }
            }
        }
        let restore = Restore(std::env::var(crate::render::CACHE_QUOTA_ENV).ok());

        let dir = temp_dir("lib-cache-quota");
        let cache = dir.join("cache");
        std::fs::create_dir_all(cache.join("pack")).unwrap();
        let old = cache.join("pack/old.wav");
        let new = cache.join("pack/new.wav");
        std::fs::write(&old, vec![0u8; 100]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(40));
        std::fs::write(&new, vec![0u8; 100]).unwrap();

        std::env::set_var(crate::render::CACHE_QUOTA_ENV, "150");
        let _lib = PackLibrary::open(dir.join("packs"), cache.clone());
        drop(restore);

        assert!(!old.exists(), "the oldest render is evicted on open");
        assert!(new.exists(), "the newest render survives");
        std::fs::remove_dir_all(&dir).ok();
    }
}
