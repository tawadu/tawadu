//! SQLite schema and migrations. Holds settings, prayer history, athkar
//! progress, voice-pack metadata and mosque profiles.
//!
//! Only settings exist so far; the remaining tables arrive with their features.

use crate::settings::Settings;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};

/// Current schema version. Bump on every migration.
pub const SCHEMA_VERSION: i32 = 5;

/// The result of loading settings, with every case kept distinct.
///
/// Only [`LoadOutcome::Fresh`] justifies falling back to
/// [`Settings::default()`]. A corrupt blob or a database failure must never
/// silently become factory defaults: announcing prayer times for the wrong
/// city with full confidence is worse than showing an error.
#[derive(Debug, Clone, PartialEq)]
// Settings is ~256 bytes, but this enum is built once per load and matched
// immediately; boxing would add an allocation and caller friction for nothing.
#[allow(clippy::large_enum_variant)]
pub enum LoadOutcome {
    /// No settings row exists: a brand-new install. Defaults are correct here.
    Fresh,
    /// A settings row exists and parsed successfully.
    Loaded(Settings),
    /// A row exists but its JSON will not deserialise. Carries the raw JSON
    /// verbatim so the UI can offer a reset (or recovery) instead of guessing.
    Corrupt(String),
    /// SQLite itself failed (I/O, locked database, missing table, …).
    /// Carries the error message for display/logging.
    Failed(String),
}

/// A SQLite-backed store.
pub struct Storage {
    conn: Connection,
}

impl Storage {
    /// The platform's default data directory (`…/tawadu/`), created if
    /// missing. Settings DB, voice-pack library and audio render cache all
    /// live under it.
    pub fn default_data_dir() -> Option<PathBuf> {
        #[cfg(target_os = "windows")]
        let base = PathBuf::from(std::env::var_os("APPDATA")?);
        #[cfg(target_os = "macos")]
        let base = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support");
        #[cfg(all(unix, not(target_os = "macos")))]
        let base = match std::env::var_os("XDG_CONFIG_HOME") {
            Some(dir) => PathBuf::from(dir),
            None => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
        };

        let dir = base.join("tawadu");
        std::fs::create_dir_all(&dir).ok()?;
        Some(dir)
    }

    /// The platform's default database path (`…/tawadu/tawadu.db`).
    pub fn default_db_path() -> Option<PathBuf> {
        Self::default_data_dir().map(|dir| dir.join("tawadu.db"))
    }

    /// Open the default database, or `None` if it cannot be created.
    pub fn open_default() -> Option<Self> {
        Self::default_db_path().and_then(|path| Self::open(&path).ok())
    }

    /// Open (and migrate) a database file.
    pub fn open(path: &Path) -> Result<Self, rusqlite::Error> {
        let conn = Connection::open(path)?;
        let storage = Self { conn };
        storage.migrate()?;
        Ok(storage)
    }

    /// Open an in-memory database (used by tests and the CLI's dry runs).
    pub fn open_in_memory() -> Result<Self, rusqlite::Error> {
        let conn = Connection::open_in_memory()?;
        let storage = Self { conn };
        storage.migrate()?;
        Ok(storage)
    }

    fn migrate(&self) -> Result<(), rusqlite::Error> {
        // The meta table first, so the downgrade guard can read the version a
        // newer build recorded BEFORE this build touches anything. Opening a
        // newer database must fail loudly and leave it byte-for-byte alone —
        // silently re-stamping schema_version destroys the only signal.
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS meta (
                 key TEXT PRIMARY KEY,
                 value TEXT NOT NULL
             );",
        )?;
        if let Some(found) = self.read_schema_version()? {
            if found > SCHEMA_VERSION {
                return Err(rusqlite::Error::SqliteFailure(
                    rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ERROR),
                    Some(format!(
                        "database schema version {found} is newer than this build supports \
                         ({SCHEMA_VERSION}); upgrade Tawadu instead of downgrading"
                    )),
                ));
            }
        }
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (
                 id INTEGER PRIMARY KEY CHECK (id = 1),
                 json TEXT NOT NULL,
                 updated_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS fired (
                 kind TEXT NOT NULL,
                 prayer TEXT NOT NULL,
                 at TEXT NOT NULL,
                 PRIMARY KEY (kind, prayer, at)
             );
             CREATE TABLE IF NOT EXISTS athkar_progress (
                 context TEXT NOT NULL,
                 category INTEGER NOT NULL,
                 item INTEGER NOT NULL,
                 day TEXT NOT NULL,
                 done INTEGER NOT NULL,
                 PRIMARY KEY (context, category, item, day)
             );
             CREATE TABLE IF NOT EXISTS mosque_profiles (
                 id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 name_ar TEXT NOT NULL,
                 fajr INTEGER NOT NULL,
                 dhuhr INTEGER NOT NULL,
                 asr INTEGER NOT NULL,
                 maghrib INTEGER NOT NULL,
                 isha INTEGER NOT NULL
             );",
        )?;
        // Older databases were created with `PRIMARY KEY (kind, prayer)`;
        // that silently swallowed every later instant for the same prayer
        // (INSERT OR IGNORE), so a new fire never entered the ledger. The
        // table above is the corrected schema; rebuild any legacy table and
        // preserve its rows. Idempotent.
        self.migrate_legacy_fired()?;
        self.conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES ('schema_version', ?1)",
            [SCHEMA_VERSION.to_string()],
        )?;
        Ok(())
    }

    /// Rebuild a legacy `fired` table that used `PRIMARY KEY (kind, prayer)`
    /// so the exact (kind, prayer, at) triple is the identity. The old table
    /// silently swallowed every new instant for a prayer (INSERT OR IGNORE),
    /// which is why later fires could vanish from the ledger. Copy the old
    /// rows first, then rebuild; idempotent (a correct schema is a no-op).
    fn migrate_legacy_fired(&self) -> Result<(), rusqlite::Error> {
        let sql: Option<String> = self
            .conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'fired'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let Some(sql) = sql else {
            return Ok(());
        };
        if sql.contains("PRIMARY KEY (kind, prayer, at)") {
            return Ok(());
        }

        let tx = self.conn.unchecked_transaction()?;
        tx.execute_batch(
            "CREATE TABLE fired_new (
                         kind TEXT NOT NULL,
                         prayer TEXT NOT NULL,
                         at TEXT NOT NULL,
                         PRIMARY KEY (kind, prayer, at)
                     );
                     INSERT INTO fired_new (kind, prayer, at)
                         SELECT kind, prayer, at FROM fired;
                     DROP TABLE fired;
                     ALTER TABLE fired_new RENAME TO fired;",
        )?;
        tx.commit()?;
        Ok(())
    }

    /// The recorded schema version, or `None` when the row is absent (a brand
    /// new database). A present-but-unparseable value is an error, never `0`:
    /// guessing 0 would make a corrupt marker look like an ancient database.
    fn read_schema_version(&self) -> Result<Option<i32>, rusqlite::Error> {
        let value: Option<String> = self
            .conn
            .query_row(
                "SELECT value FROM meta WHERE key = 'schema_version'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        match value {
            None => Ok(None),
            Some(raw) => raw.trim().parse::<i32>().map(Some).map_err(|_| {
                rusqlite::Error::SqliteFailure(
                    rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_ERROR),
                    Some(format!("schema_version is not an integer: {raw:?}")),
                )
            }),
        }
    }

    /// Schema version recorded in the database (0 when no database exists yet).
    pub fn schema_version(&self) -> Result<i32, rusqlite::Error> {
        Ok(self.read_schema_version()?.unwrap_or(0))
    }

    /// Record that an event was actually announced. Identity is the EXACT
    /// (kind, prayer, scheduled instant) triple — a schedule recomputed to a
    /// different instant (method/location change) is a NEW event, never
    /// suppressed by an older fire. Idempotent insert; growth is a few rows
    /// per day.
    pub fn record_fired(
        &self,
        kind: &str,
        prayer: &str,
        at: DateTime<Utc>,
    ) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT OR IGNORE INTO fired (kind, prayer, at) VALUES (?1, ?2, ?3)",
            params![kind, prayer, at.to_rfc3339()],
        )?;
        Ok(())
    }

    /// Whether this exact event identity was already announced. Existence
    /// only — no range comparison, so a shifted schedule can never be
    /// silently skipped.
    pub fn has_fired(
        &self,
        kind: &str,
        prayer: &str,
        at: DateTime<Utc>,
    ) -> Result<bool, rusqlite::Error> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM fired WHERE kind = ?1 AND prayer = ?2 AND at = ?3",
            params![kind, prayer, at.to_rfc3339()],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    /// Record one recitation of an athkar item. Increments the per-(context,
    /// category, item, day) counter, CAPPED at the item's repeat target —
    /// an honest tasbih: taps past completion never over-count. Returns the
    /// new count. Old days (>30) are pruned opportunistically.
    pub fn record_athkar_repeat(
        &self,
        context: &str,
        category: u32,
        item: u32,
        day: &str,
        target: u32,
    ) -> Result<u32, rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO athkar_progress (context, category, item, day, done)
             VALUES (?1, ?2, ?3, ?4, 1)
             ON CONFLICT(context, category, item, day)
             DO UPDATE SET done = MIN(done + 1, ?5)",
            params![context, category, item, day, target],
        )?;
        let done: u32 = self.conn.query_row(
            "SELECT done FROM athkar_progress
             WHERE context = ?1 AND category = ?2 AND item = ?3 AND day = ?4",
            params![context, category, item, day],
            |row| row.get(0),
        )?;
        // Prune by the CALLER'S local day, never the wall clock: `day` is the
        // civil date the app is working in. `date('now')` is UTC and ignores an
        // injected clock, so it deleted rows written with a fixed or skewed
        // date (and could delete the row just written). A row is kept for 30
        // days after its own day; the day being written is never touched.
        if let Ok(day_date) = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d") {
            let cutoff = (day_date - chrono::Duration::days(30))
                .format("%Y-%m-%d")
                .to_string();
            self.conn
                .execute("DELETE FROM athkar_progress WHERE day < ?1", [cutoff])?;
        }
        Ok(done)
    }

    /// Today's progress for one context: (category, item) -> repeats done.
    /// Day-scoped by design: a new day starts honest, never inheriting
    /// yesterday's counts.
    pub fn athkar_progress(
        &self,
        context: &str,
        day: &str,
    ) -> Result<std::collections::HashMap<(u32, u32), u32>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT category, item, done FROM athkar_progress
             WHERE context = ?1 AND day = ?2",
        )?;
        let rows = stmt.query_map(params![context, day], |row| {
            Ok((
                (row.get::<_, u32>(0)?, row.get::<_, u32>(1)?),
                row.get::<_, u32>(2)?,
            ))
        })?;
        let mut map = std::collections::HashMap::new();
        for row in rows {
            let (key, done) = row?;
            map.insert(key, done);
        }
        Ok(map)
    }

    /// Honest reset: clears ONLY the named context's progress for the day.
    pub fn reset_athkar_context(&self, context: &str, day: &str) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "DELETE FROM athkar_progress WHERE context = ?1 AND day = ?2",
            params![context, day],
        )?;
        Ok(())
    }

    /// Upsert a mosque profile (Phase 5 v1: name + five offsets ONLY —
    /// per-profile location is deferred by Atlas decision; no location
    /// column until the per-profile-timeline engine decision lands).
    pub fn save_mosque(&self, m: &crate::mosques::MosqueProfile) -> Result<(), rusqlite::Error> {
        self.conn.execute(
            "INSERT INTO mosque_profiles (id, name, name_ar, fajr, dhuhr, asr, maghrib, isha)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name, name_ar = excluded.name_ar,
                 fajr = excluded.fajr, dhuhr = excluded.dhuhr, asr = excluded.asr,
                 maghrib = excluded.maghrib, isha = excluded.isha",
            params![
                m.id,
                m.name,
                m.name_ar,
                m.offsets.fajr,
                m.offsets.dhuhr,
                m.offsets.asr,
                m.offsets.maghrib,
                m.offsets.isha
            ],
        )?;
        Ok(())
    }

    /// All mosque profiles, insertion-stable by id.
    pub fn load_mosques(&self) -> Result<Vec<crate::mosques::MosqueProfile>, rusqlite::Error> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, name_ar, fajr, dhuhr, asr, maghrib, isha
             FROM mosque_profiles ORDER BY id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(crate::mosques::MosqueProfile {
                id: r.get(0)?,
                name: r.get(1)?,
                name_ar: r.get(2)?,
                offsets: crate::scheduler::IqamahOffsets {
                    fajr: r.get(3)?,
                    dhuhr: r.get(4)?,
                    asr: r.get(5)?,
                    maghrib: r.get(6)?,
                    isha: r.get(7)?,
                },
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Delete a profile. If it was active, the caller clears
    /// settings.active_mosque — the app falls back to NO active mosque,
    /// never a silent reassignment (Prism §4).
    pub fn delete_mosque(&self, id: &str) -> Result<(), rusqlite::Error> {
        self.conn
            .execute("DELETE FROM mosque_profiles WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Save the settings blob (single row, id = 1).
    pub fn save_settings(&self, settings: &Settings) -> Result<(), rusqlite::Error> {
        let json = serde_json::to_string(settings)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        let updated_at = chrono::Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO settings (id, json, updated_at) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET json = excluded.json, updated_at = excluded.updated_at",
            params![json, updated_at],
        )?;
        Ok(())
    }

    /// Load the settings blob, distinguishing a fresh install (`Fresh`) from
    /// a corrupt blob (`Corrupt`, raw JSON preserved) and a database failure
    /// (`Failed`). Only `Fresh` should fall back to `Settings::default()`.
    pub fn load_settings(&self) -> LoadOutcome {
        let raw = self.read_settings_json();
        match raw {
            Err(e) => LoadOutcome::Failed(e.to_string()),
            Ok(None) => LoadOutcome::Fresh,
            Ok(Some(json)) => match serde_json::from_str::<Settings>(&json) {
                Ok(settings) => LoadOutcome::Loaded(settings),
                // Keep the raw blob: the UI may offer reset/recovery, and a
                // log can show exactly what was on disk.
                Err(_) => LoadOutcome::Corrupt(json),
            },
        }
    }

    /// Fetch the raw settings JSON, or `None` if no row exists. All SQLite
    /// errors (prepare, query, row read) surface here as `Err`.
    fn read_settings_json(&self) -> Result<Option<String>, rusqlite::Error> {
        let mut stmt = self
            .conn
            .prepare("SELECT json FROM settings WHERE id = 1")?;
        let mut rows = stmt.query([])?;
        match rows.next()? {
            Some(row) => Ok(Some(row.get(0)?)),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_database_has_no_settings() {
        let storage = Storage::open_in_memory().unwrap();
        assert_eq!(storage.load_settings(), LoadOutcome::Fresh);
    }

    #[test]
    fn settings_round_trip_through_sqlite() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = Settings::default();
        storage.save_settings(&settings).unwrap();
        assert_eq!(storage.load_settings(), LoadOutcome::Loaded(settings));
    }

    #[test]
    fn saving_twice_updates_the_same_row() {
        let storage = Storage::open_in_memory().unwrap();
        storage.save_settings(&Settings::default()).unwrap();
        let changed = Settings {
            pre_alert_minutes: 25,
            ..Settings::default()
        };
        storage.save_settings(&changed).unwrap();

        let LoadOutcome::Loaded(loaded) = storage.load_settings() else {
            panic!("expected Loaded after saving twice");
        };
        assert_eq!(loaded.pre_alert_minutes, 25);

        let count: i64 = storage
            .conn
            .query_row("SELECT COUNT(*) FROM settings", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    /// Write a raw blob straight into the settings row, bypassing
    /// `save_settings`, to simulate corruption or an old schema on disk.
    fn write_raw_blob(storage: &Storage, json: &str) {
        storage
            .conn
            .execute(
                "INSERT INTO settings (id, json, updated_at) VALUES (1, ?1, 'test')
                 ON CONFLICT(id) DO UPDATE SET json = excluded.json",
                params![json],
            )
            .unwrap();
    }

    #[test]
    fn a_broken_json_blob_is_corrupt_not_fresh() {
        let storage = Storage::open_in_memory().unwrap();
        let broken = "{\"location\": {\"name\": \"Riyadh\", ";
        write_raw_blob(&storage, broken);
        // The raw blob must survive verbatim so the UI can offer a reset.
        assert_eq!(storage.load_settings(), LoadOutcome::Corrupt(broken.into()));
    }

    #[test]
    fn valid_json_of_the_wrong_shape_is_corrupt_too() {
        let storage = Storage::open_in_memory().unwrap();
        // Parses as JSON, but is missing every required Settings field.
        write_raw_blob(&storage, "{}");
        assert_eq!(storage.load_settings(), LoadOutcome::Corrupt("{}".into()));
    }

    #[test]
    fn a_blob_missing_newer_fields_still_loads() {
        let storage = Storage::open_in_memory().unwrap();
        let settings = Settings::default();
        let mut value = serde_json::to_value(&settings).unwrap();
        value.as_object_mut().unwrap().remove("notifications");
        write_raw_blob(&storage, &value.to_string());

        let LoadOutcome::Loaded(loaded) = storage.load_settings() else {
            panic!("a pre-notifications blob must still load");
        };
        assert_eq!(
            loaded.notifications,
            crate::notify::NotificationSettings::default()
        );
        assert_eq!(loaded.location, settings.location);
    }

    #[test]
    fn a_database_failure_is_failed_not_fresh() {
        let storage = Storage::open_in_memory().unwrap();
        // Simulate a real SQLite error: the table itself is gone.
        storage.conn.execute_batch("DROP TABLE settings").unwrap();
        let LoadOutcome::Failed(message) = storage.load_settings() else {
            panic!("a SQLite error must surface as Failed, never Fresh");
        };
        assert!(!message.is_empty());
    }

    #[test]
    fn corrupt_settings_can_be_recovered_by_saving() {
        let storage = Storage::open_in_memory().unwrap();
        write_raw_blob(&storage, "not json at all");
        assert!(matches!(storage.load_settings(), LoadOutcome::Corrupt(_)));
        // The UI's "reset" path: save fresh defaults over the corrupt row.
        storage.save_settings(&Settings::default()).unwrap();
        assert_eq!(
            storage.load_settings(),
            LoadOutcome::Loaded(Settings::default())
        );
    }

    #[test]
    fn records_the_schema_version() {
        let storage = Storage::open_in_memory().unwrap();
        assert_eq!(storage.schema_version().unwrap(), SCHEMA_VERSION);
    }

    fn instant(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    #[test]
    fn ledger_round_trips_a_fired_event() {
        let storage = Storage::open_in_memory().unwrap();
        let at = instant("2026-11-19T01:41:00Z");
        storage.record_fired("pre_alert", "Fajr", at).unwrap();
        assert!(storage.has_fired("pre_alert", "Fajr", at).unwrap());
        // Exact identity: a different instant is a different event.
        assert!(!storage
            .has_fired("pre_alert", "Fajr", at + chrono::Duration::seconds(1))
            .unwrap());
    }

    #[test]
    fn ledger_is_empty_before_any_fire() {
        let storage = Storage::open_in_memory().unwrap();
        let at = instant("2026-11-19T01:41:00Z");
        assert!(!storage.has_fired("prayer", "Fajr", at).unwrap());
    }

    #[test]
    fn ledger_records_each_instant_and_repeats_are_idempotent() {
        let storage = Storage::open_in_memory().unwrap();
        let first = instant("2026-11-19T01:41:00Z");
        let second = instant("2026-11-20T01:42:00Z");
        storage.record_fired("pre_alert", "Fajr", first).unwrap();
        storage.record_fired("pre_alert", "Fajr", first).unwrap();
        storage.record_fired("pre_alert", "Fajr", second).unwrap();
        assert!(storage.has_fired("pre_alert", "Fajr", first).unwrap());
        assert!(storage.has_fired("pre_alert", "Fajr", second).unwrap());
    }

    #[test]
    fn ledger_identities_are_independent() {
        let storage = Storage::open_in_memory().unwrap();
        let at = instant("2026-11-19T01:41:00Z");
        storage.record_fired("pre_alert", "Fajr", at).unwrap();
        // Same prayer, different kind; same kind, different prayer.
        assert!(!storage.has_fired("prayer", "Fajr", at).unwrap());
        assert!(!storage.has_fired("pre_alert", "Dhuhr", at).unwrap());
    }

    #[test]
    fn ledger_schedule_shift_is_a_new_event() {
        // Sentinel's missed-fire path: user switches method/location mid-day
        // and Dhuhr's pre-alert recomputes EARLIER (11:28 -> 11:26 Riyadh).
        // The stored 11:28 must NOT suppress the new 11:26 event.
        let storage = Storage::open_in_memory().unwrap();
        let old = instant("2026-11-19T08:28:00Z");
        storage.record_fired("pre_alert", "Dhuhr", old).unwrap();
        let shifted = instant("2026-11-19T08:26:00Z");
        assert!(storage.has_fired("pre_alert", "Dhuhr", old).unwrap());
        assert!(
            !storage.has_fired("pre_alert", "Dhuhr", shifted).unwrap(),
            "a shifted schedule must read as a NEW event, not be suppressed"
        );
    }

    #[test]
    fn legacy_fired_primary_key_is_rebuilt_without_losing_rows() {
        // An older build created `fired` with PRIMARY KEY (kind, prayer);
        // that made every later instant for the same prayer collide with
        // the stored row, so the ledger silently dropped it. The migration
        // must preserve the old row and allow a new instant.
        let path = std::env::temp_dir().join(format!(
            "tawadu-fired-migration-{}-{}.db",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let _ = std::fs::remove_file(&path);
        {
            let old = Connection::open(&path).unwrap();
            old.execute_batch(
                "CREATE TABLE fired (
                         kind TEXT NOT NULL,
                         prayer TEXT NOT NULL,
                         at TEXT NOT NULL,
                         PRIMARY KEY (kind, prayer)
                     );
                     INSERT INTO fired (kind, prayer, at)
                     VALUES ('iqamah', 'Asr', '2026-11-20T12:03:00+00:00');",
            )
            .unwrap();
        }
        let storage = Storage::open(&path).unwrap();
        assert_eq!(storage.schema_version().unwrap(), SCHEMA_VERSION);
        let old = instant("2026-11-20T12:03:00Z");
        assert!(storage.has_fired("iqamah", "Asr", old).unwrap());

        // The old (kind, prayer) PK would have swallowed these.
        let new_at = instant("2026-12-06T12:04:00Z");
        storage.record_fired("iqamah", "Asr", new_at).unwrap();
        assert!(storage.has_fired("iqamah", "Asr", new_at).unwrap());

        let next_at = instant("2026-12-07T12:04:00Z");
        storage.record_fired("iqamah", "Asr", next_at).unwrap();
        assert!(storage.has_fired("iqamah", "Asr", next_at).unwrap());

        // The old row is still present (the migration copied it).
        assert!(storage.has_fired("iqamah", "Asr", old).unwrap());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn ledger_survives_reopen_and_v1_databases_migrate() {
        // A schema-v1 file (settings only) must gain the ledger on open
        // without losing the saved settings.
        let path = std::env::temp_dir().join(format!(
            "tawadu-ledger-migration-{}-{}.db",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let _ = std::fs::remove_file(&path);
        {
            let old = Connection::open(&path).unwrap();
            old.execute_batch(
                "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 CREATE TABLE settings (
                     id INTEGER PRIMARY KEY CHECK (id = 1),
                     json TEXT NOT NULL,
                     updated_at TEXT NOT NULL
                 );",
            )
            .unwrap();
            old.execute(
                "INSERT INTO meta (key, value) VALUES ('schema_version', '1')",
                [],
            )
            .unwrap();
            let json = serde_json::to_string(&Settings::default()).unwrap();
            old.execute(
                "INSERT INTO settings (id, json, updated_at) VALUES (1, ?1, 'then')",
                params![json],
            )
            .unwrap();
        }
        let storage = Storage::open(&path).unwrap();
        assert_eq!(storage.schema_version().unwrap(), SCHEMA_VERSION);
        assert_eq!(
            storage.load_settings(),
            LoadOutcome::Loaded(Settings::default())
        );
        let at = instant("2026-11-19T01:41:00Z");
        storage.record_fired("prayer", "Fajr", at).unwrap();
        drop(storage);
        let reopened = Storage::open(&path).unwrap();
        assert!(reopened.has_fired("prayer", "Fajr", at).unwrap());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn athkar_retention_is_relative_to_the_supplied_day() {
        let storage = Storage::open_in_memory().unwrap();
        // 31 days before the day being written: pruned on the write below.
        storage
            .record_athkar_repeat("morning", 1, 1, "2024-02-29", 1)
            .unwrap();
        // Exactly 30 days before: kept (the window is inclusive of the edge).
        storage
            .record_athkar_repeat("morning", 1, 1, "2024-03-01", 1)
            .unwrap();
        // The day being written: written and kept — never deleted by the
        // prune that runs in the same call.
        for _ in 0..3 {
            storage
                .record_athkar_repeat("morning", 1, 1, "2024-03-31", 3)
                .unwrap();
        }
        assert!(storage
            .athkar_progress("morning", "2024-02-29")
            .unwrap()
            .is_empty());
        assert!(!storage
            .athkar_progress("morning", "2024-03-01")
            .unwrap()
            .is_empty());
        assert_eq!(
            storage
                .athkar_progress("morning", "2024-03-31")
                .unwrap()
                .get(&(1, 1)),
            Some(&3)
        );
    }

    #[test]
    fn athkar_rows_far_from_the_wall_clock_survive() {
        // Regression: pruning used SQLite's `date('now')`, so any day more
        // than 30 days before the wall clock was deleted right after being
        // written (fixed-date tests went red with no code change, and a
        // skewed device clock lost real progress).
        let storage = Storage::open_in_memory().unwrap();
        for _ in 0..3 {
            storage
                .record_athkar_repeat("morning", 27, 1, "2020-01-01", 3)
                .unwrap();
        }
        assert_eq!(
            storage
                .athkar_progress("morning", "2020-01-01")
                .unwrap()
                .get(&(27, 1)),
            Some(&3)
        );
    }

    #[test]
    fn a_newer_schema_version_is_refused_and_left_untouched() {
        let path = std::env::temp_dir().join(format!(
            "tawadu-newer-schema-{}.db",
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let _ = std::fs::remove_file(&path);
        {
            let old = Connection::open(&path).unwrap();
            old.execute_batch("CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);")
                .unwrap();
            old.execute(
                "INSERT INTO meta (key, value) VALUES ('schema_version', ?1)",
                [((SCHEMA_VERSION + 1).to_string())],
            )
            .unwrap();
        }
        assert!(Storage::open(&path).is_err(), "a newer DB must not open");
        {
            let check = Connection::open(&path).unwrap();
            let version: String = check
                .query_row(
                    "SELECT value FROM meta WHERE key = 'schema_version'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(
                version,
                (SCHEMA_VERSION + 1).to_string(),
                "the newer version marker must be left untouched"
            );
        }
        let _ = std::fs::remove_file(&path);
    }
}
