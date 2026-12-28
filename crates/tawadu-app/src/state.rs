//! Shared application state: debounce policy, UI substate, `AppState` and its persistence helpers.

use crate::*;

/// Locks the shared `AppState`, recovering from a poisoned mutex instead of
/// panicking. The mutex is shared by every callback, the scheduler and the
/// ticks: one panicking holder must not brick all of them (`.lock().unwrap()`
/// turns a single panic into a permanently dead app). The state is still
/// readable — a `RefCell` borrow panic unwinds without leaving data half
/// written — so recovering with `into_inner` and an error log is the honest
/// floor. Locks on OTHER mutexes (the pack library, the playback session,
/// the missing-key dedup set) deliberately keep their own handling.
pub(crate) fn state_lock(m: &Mutex<AppState>) -> std::sync::MutexGuard<'_, AppState> {
    m.lock().unwrap_or_else(|poisoned| {
        log::error!(
            "AppState mutex was poisoned by a panicking thread; recovering the shared state"
        );
        poisoned.into_inner()
    })
}

/// Debounce decision for save-on-change: a save is due once `delay` has
/// passed since the LAST change; every change restarts the window. Pure
/// logic (injectable instants) so the policy is unit-testable; the UI thread
/// drains it on a short tick.
#[derive(Debug)]
pub(crate) struct SaveDebounce {
    pub(crate) delay: Duration,
    pub(crate) pending_since: Option<Instant>,
}

impl SaveDebounce {
    pub(crate) fn new(delay: Duration) -> Self {
        Self {
            delay,
            pending_since: None,
        }
    }

    /// A setting changed: (re)start the debounce window.
    pub(crate) fn touch(&mut self, now: Instant) {
        self.pending_since = Some(now);
    }

    /// An immediate save (حفظ) supersedes any pending debounce.
    pub(crate) fn cancel(&mut self) {
        self.pending_since = None;
    }

    /// True while a debounced write is waiting for its window to elapse.
    pub(crate) fn is_pending(&self) -> bool {
        self.pending_since.is_some()
    }

    /// Force the pending write out (quit / hide / exit): true when a save
    /// was pending. Survives abrupt exit before the debounce timer fires.
    pub(crate) fn flush(&mut self) -> bool {
        self.pending_since.take().is_some()
    }

    /// True exactly once when the window has elapsed; clears the pending
    /// save so the next tick does not write again.
    pub(crate) fn take_if_due(&mut self, now: Instant) -> bool {
        match self.pending_since {
            Some(since) if now.duration_since(since) >= self.delay => {
                self.pending_since = None;
                true
            }
            _ => false,
        }
    }
}

/// Everything the interface can change, plus where it is kept.
/// Athkar UI state (Phase 4). RefCell for the same reason as debounce:
/// apply_home takes &AppState; the AppState Mutex serializes access.
/// City-picker UI state (Phase 5). RefCell like debounce/athkar: the
/// AppState Mutex serializes access; callbacks take &AppState.
pub(crate) struct PickerUi {
    pub(crate) pending_query: Option<String>,
    pub(crate) results: Vec<CityHit>,
    pub(crate) highlight: i32,
    /// N10: sequence of the newest search result already rendered. A result
    /// older than this is discarded, so a slow search cannot overwrite a
    /// newer one.
    pub(crate) applied_seq: u64,
}

/// Which athkar surface the Athkar page shows (Phase 6.5 §5.4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum AthkarScreen {
    /// Four context cards with today's progress — the entry screen.
    Start,
    /// One dhikr at a time, big counter, auto-advance.
    Session,
    /// Calm completion state for the context just finished.
    Complete,
    /// The full list (old page) — reachable, never the default.
    Review,
}

pub(crate) struct AthkarUi {
    pub(crate) ctx: Context,
    pub(crate) loaded_ctx: Option<Context>,
    /// True once the user started a specific set (pinned) — Auto un-pins.
    pub(crate) manual: bool,
    pub(crate) day: String,
    pub(crate) done: std::collections::HashMap<(u32, u32), u32>,
    pub(crate) dirty: bool,
    pub(crate) screen: AthkarScreen,
    /// The item key whose final repeat was just counted: a brief "Done"
    /// state during which further taps are ignored. The next item is never
    /// stored — it is derived from `next_incomplete`, so retirement is just
    /// clearing this.
    pub(crate) just_completed: Option<(u32, u32)>,
    /// When the brief Done state ends and the session moves on.
    pub(crate) advance_at: Option<Instant>,
    /// Two-step reset: true while the inline confirm is showing.
    pub(crate) reset_confirm: bool,
}

pub(crate) struct AppState {
    pub(crate) settings: Settings,
    pub(crate) storage: Option<Storage>,
    pub(crate) status: String,
    /// Tells the scheduler to recompute now rather than at the end of its slice.
    pub(crate) wake: Option<Arc<mpsc::Sender<()>>>,
    /// Save-on-change debounce (800 ms after the last mutation). RefCell so
    /// `changed(&self)` can mark it without widening every call site; the
    /// AppState Mutex already serializes access.
    pub(crate) debounce: std::cell::RefCell<SaveDebounce>,
    /// The installed voice-pack library (shared with the scheduler thread).
    pub(crate) library: Option<Arc<Mutex<PackLibrary>>>,
    /// The background playback engine (fail-soft when no audio device).
    pub(crate) engine: Option<AudioEngine>,
    /// What is audible right now, published by the scheduler and previews.
    pub(crate) playback: Arc<Mutex<Option<PlaybackSession>>>,
    pub(crate) playback_id: Arc<AtomicU64>,
    /// Bundled athkar corpus (Phase 4). None only if parsing fails (logged).
    pub(crate) corpus: Option<Corpus>,
    /// Athkar context/progress UI state.
    pub(crate) athkar: std::cell::RefCell<AthkarUi>,
    /// Bundled GeoNames city DB (Phase 5). None = fail-soft: the picker
    /// says so honestly and manual coordinates still work.
    pub(crate) city_db: Option<CityDb>,
    /// N10: the off-thread search worker (owns its own DB connection). None
    /// only if the bundled DB path cannot be resolved at all.
    pub(crate) city_search: Option<CitySearchWorker>,
    pub(crate) picker: std::cell::RefCell<PickerUi>,
    /// Mosque profiles (Phase 5 v1: name + offsets; storage v4 is the
    /// source of truth, this is the UI/scheduler cache).
    pub(crate) mosques: Vec<tawadu_core::mosques::MosqueProfile>,
    /// Two-step remove confirm: the id awaiting confirmation ("" = none).
    pub(crate) mosque_confirm: std::cell::RefCell<String>,
    /// N11: deferred mosque writes. The in-memory edit is immediate; the
    /// SQLite write waits for a pause (800 ms, drained on the 200 ms tick) or
    /// an explicit flush, so typing does not commit a transaction per
    /// keystroke. The write DECISION still lives in `persist_mosque_edit`, so
    /// the F4 invariants hold whenever the flush happens.
    pub(crate) mosque_debounce: std::cell::RefCell<SaveDebounce>,
    pub(crate) mosque_write_pending: std::cell::RefCell<Vec<String>>,
    /// N7: 0 = no confirm card, 1 = turn-on confirm, 2 = turn-off confirm.
    /// The mode is applied only after the user confirms (Prism §6.2).
    pub(crate) ramadan_confirm: std::cell::RefCell<u8>,
    /// Calendar view state (Phase 5): the viewed month + selected day.
    pub(crate) calendar: std::cell::RefCell<CalendarUi>,
    /// Sound page: the event whose detail is shown (Phase 6.5 phase 4).
    /// UI selection only — never persisted; defaults to Adhan.
    pub(crate) sound_event: std::cell::RefCell<String>,
    /// Phase 6A: the i18n service (real `fluent` crate). Follows
    /// `settings.language`; `tr` returns None on any failure so the UI can
    /// show an honest fallback. Replacing the hardcoded `main.slint` strings
    /// is Phase 6B.
    pub(crate) i18n: i18n::I18n,
    /// Set by `on_set_language`: the tray's menu labels and tooltip are in
    /// the old language and must be rebuilt. `Tray` is `!Send` (it owns the
    /// platform icon), so it stays on the UI thread in `main()`; the 1 s tick
    /// there swaps this flag and relabels.
    pub(crate) tray_refresh: Arc<AtomicBool>,
}

pub(crate) struct CalendarUi {
    pub(crate) anchor: NaiveDate,
    pub(crate) selected: Option<NaiveDate>,
}

/// What is audible right now, shared by the scheduler, previews, the app bar
/// and the tray. The ID makes end-of-plan cleanup a no-op after a Stop or a
/// newer playback, and the timer is only a bound — Stop never waits for it.
#[derive(Clone)]
pub(crate) struct PlaybackSession {
    pub(crate) id: u64,
    pub(crate) label: String,
    pub(crate) label_ar: String,
}

impl AppState {
    /// The active location. The STORED coordinates/timezone are the single
    /// source of truth: resolving by name against the legacy 28-city table
    /// silently turned a GeoNames pick like "Paris, TX" into Paris, France.
    pub(crate) fn location(&self) -> Location {
        self.settings.location.resolve()
    }

    /// Persist the settings; records whether it worked.
    pub(crate) fn save(&mut self) {
        let mut args = fluent::FluentArgs::new();
        self.status = match &self.storage {
            Some(storage) => match storage.save_settings(&self.settings) {
                Ok(()) => {
                    let mut s = self
                        .i18n
                        .tr("phase5-home-saved", None)
                        .unwrap_or_else(|| "Saved".to_string());
                    s.push(' ');
                    s.push('✓');
                    s
                }
                Err(error) => {
                    args.set("error", error.to_string());
                    self.i18n
                        .tr("phase5-home-save-failed", Some(&args))
                        .unwrap_or_else(|| format!("Could not save: {error}"))
                }
            },
            None => self
                .i18n
                .tr("phase5-home-save-unavailable", None)
                .unwrap_or_else(|| "Saving is unavailable".to_string()),
        };
    }

    /// Flush a pending debounced save immediately (quit / hide / exit), so
    /// the trailing write survives an abrupt exit mid-debounce.
    pub(crate) fn flush_save(&mut self) {
        // N11: a pending mosque write is flushed unconditionally here — this
        // is the quit/hide path, so the pause must not gate it.
        flush_mosque_writes(self);
        if self.debounce.borrow_mut().flush() {
            self.save();
        }
    }

    /// A setting changed: wake the scheduler (the timeline may have changed)
    /// and (re)start the debounced save-on-change window.
    pub(crate) fn changed(&self) {
        if let Some(wake) = &self.wake {
            let _ = wake.send(());
        }
        self.debounce.borrow_mut().touch(Instant::now());
    }
}
