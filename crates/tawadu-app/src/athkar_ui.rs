//! Athkar surfaces: the home card, the start screen, the one-item session,
//! the completion state and the review list (Phase 6.5 §5.4).
//!
//! The session's current item is never stored: it is always
//! `athkar::next_incomplete(...)` over the persisted day progress, so a
//! restart resumes at the first incomplete dhikr honestly. `just_completed`
//! is only a brief visual state while the count sits on the target.

use crate::*;

/// Reload day-scoped progress for the displayed context (honest reset on a
/// new day or context change — yesterday's reads are never today's counts).
pub(crate) fn athkar_reload(state: &AppState, a: &mut AthkarUi) {
    a.done = state
        .storage
        .as_ref()
        .and_then(|s| s.athkar_progress(a.ctx.key(), &a.day).ok())
        .unwrap_or_default();
    a.loaded_ctx = Some(a.ctx);
    a.dirty = true;
}

/// Advance the athkar state to a local moment — the refresh the 1 s home
/// tick drives (Sentinel F1): Auto must re-follow window boundaries and the
/// day rollover while idle, with no user interaction. A manual pick overrides
/// until the user taps Auto. A new day or context reloads the persisted
/// progress — yesterday's reads are never today's counts. Pure state update
/// (no UI, injectable instant) so the tick's refresh path is unit-testable.
pub(crate) fn athkar_tick(
    state: &AppState,
    location: &Location,
    times: &PrayerTimes,
    now: DateTime<Utc>,
) {
    if state.corpus.is_none() {
        return;
    }
    let local = location.local(now);
    let day = local.format("%Y-%m-%d").to_string();
    let mut a = state.athkar.borrow_mut();
    if !a.manual {
        if let (Some(f), Some(d), Some(asr), Some(i)) =
            (times.fajr, times.dhuhr, times.asr, times.isha)
        {
            let ct = ContextTimes {
                fajr: location.local(f).time(),
                dhuhr: location.local(d).time(),
                asr: location.local(asr).time(),
                isha: location.local(i).time(),
            };
            a.ctx = athkar::active_context(local.time(), &ct);
        }
    }
    if a.day != day || a.loaded_ctx != Some(a.ctx) {
        if let Some(prev) = a.loaded_ctx {
            if prev != a.ctx {
                log::info!("athkar context: {} -> {}", prev.key(), a.ctx.key());
            }
        }
        if !a.day.is_empty() && a.day != day {
            log::info!("athkar day rollover: {} -> {}", a.day, day);
        }
        a.day = day;
        athkar_reload(state, &mut a);
        // A new day or context is a fresh session: no pending Done state, no
        // open confirm. A pinned set stays pinned (manual) across the day.
        a.just_completed = None;
        a.advance_at = None;
        a.reset_confirm = false;
        if a.screen == AthkarScreen::Complete {
            a.screen = AthkarScreen::Start;
        }
    }
}

/// The brief "Done" state ends: clear it and let the session render the next
/// incomplete item (which is derived, not stored). Returns true if it moved.
pub(crate) fn athkar_auto_advance(a: &mut AthkarUi, at: Instant) -> bool {
    match a.advance_at {
        Some(due) if at >= due => {
            a.advance_at = None;
            a.just_completed = None;
            a.dirty = true;
            true
        }
        _ => false,
    }
}

/// Record one repeat of an item for the current context/day and apply the
/// session transitions. Returns false when the tap must be ignored: the brief
/// Done state is still showing (rapid taps must not skip an item), the item
/// is unknown, the corpus is missing, or there is no storage.
///
/// Transitions: the item reaching its target in the Session starts the brief
/// Done state (`just_completed` + `advance_at`); the context completing moves
/// to the `Complete` screen. Progress is persisted before the state changes,
/// so a crash mid-transition never loses or invents a count.
pub(crate) fn athkar_record_repeat(state: &AppState, category: u32, item: u32) -> bool {
    let Some(corpus) = state.corpus.as_ref() else {
        return false;
    };
    let Some(target) = corpus
        .category(category)
        .and_then(|c| c.items.iter().find(|i| i.id == item))
        .map(|i| i.count)
    else {
        return false;
    };
    let Some(storage) = &state.storage else {
        return false;
    };
    let mut a = state.athkar.borrow_mut();
    if a.advance_at.is_some() {
        return false;
    }
    match storage.record_athkar_repeat(a.ctx.key(), category, item, &a.day, target) {
        Ok(done) => {
            let key = (category, item);
            a.done.insert(key, done);
            if athkar::context_complete(corpus, a.ctx, &a.done) {
                // Last item reached its target: calm completion state.
                a.screen = AthkarScreen::Complete;
                a.just_completed = None;
                a.advance_at = None;
            } else if a.screen == AthkarScreen::Session && done >= target {
                // Item done: brief check, then the derived next item shows.
                a.just_completed = Some(key);
                a.advance_at = Some(Instant::now() + Duration::from_millis(400));
            }
            a.dirty = true;
            true
        }
        Err(e) => {
            log::error!("athkar repeat write failed: {e}");
            false
        }
    }
}

/// The core is UI-free: its `Context::label()` and `Prayer::name_en()` carry
/// English (and AR) literals only. The app asks the active catalog for the
/// localized label instead of showing an English literal in an Arabic UI.
pub(crate) fn context_from_label(label: &str) -> Option<athkar::Context> {
    athkar::Context::ALL
        .into_iter()
        .find(|c| c.label() == label)
}

/// Localized athkar context label (e.g. "أذكار عقب الصلاة" in AR). Falls back
/// to the core's own label rather than a blank or raw key.
pub(crate) fn localized_context_label(catalog: &i18n::I18n, ctx: athkar::Context) -> String {
    let key = format!("athkar-context-{}", ctx.key().replace('_', "-"));
    catalog
        .tr(&key, None)
        .unwrap_or_else(|| ctx.label().to_string())
}

/// Localized timing hint for a context ("After Fajr" / "بعد الفجر").
pub(crate) fn localized_context_timing(catalog: &i18n::I18n, ctx: athkar::Context) -> String {
    let key = format!("athkar-time-{}", ctx.key().replace('_', "-"));
    catalog.tr(&key, None).unwrap_or_default()
}

/// Localized prayer name for an English core event label ("Fajr" → الفجر/Fajr).
pub(crate) fn prayer_name_for_label(catalog: &i18n::I18n, label: &str) -> String {
    let prayer = match label {
        "Fajr" => Some(Prayer::Fajr),
        "Sunrise" => Some(Prayer::Sunrise),
        "Dhuhr" => Some(Prayer::Dhuhr),
        "Asr" => Some(Prayer::Asr),
        "Maghrib" => Some(Prayer::Maghrib),
        "Isha" => Some(Prayer::Isha),
        _ => None,
    };
    match prayer {
        Some(prayer) => match catalog.locale() {
            i18n::Locale::Arabic => prayer.name_ar().to_owned(),
            i18n::Locale::English => prayer.name_en().to_owned(),
        },
        None => label.to_string(),
    }
}

/// One `AthkarItemView` row for the review list / session.
fn item_view(cat: &athkar::Category, item: &athkar::Item, done: u32) -> AthkarItemView {
    AthkarItemView {
        category: cat.id as i32,
        item_id: item.id as i32,
        arabic: item.arabic.clone().into(),
        translation: item.translation.clone().unwrap_or_default().into(),
        transliteration: item.transliteration.clone().unwrap_or_default().into(),
        reference: cat.reference(item.id).into(),
        counter: format!("{done}/{}", item.count).into(),
        done: done.min(item.count) as i32,
        count: item.count as i32,
        complete: done >= item.count,
    }
}

/// The four context cards (label, timing, items · reps, percent, complete,
/// has-progress) for the current day. Each context's progress is day-scoped
/// and independent: the current context reuses the in-memory map, the others
/// read their own progress from storage. Shared by the start screen and the
/// home "Today" summary so the two can never disagree.
pub(crate) fn athkar_context_cards(
    state: &AppState,
    corpus: &Corpus,
    current: Context,
    current_done: &std::collections::HashMap<(u32, u32), u32>,
    day: &str,
) -> Vec<ContextChip> {
    Context::ALL
        .iter()
        .map(|c| {
            let done = if *c == current {
                current_done.clone()
            } else {
                state
                    .storage
                    .as_ref()
                    .and_then(|s| s.athkar_progress(c.key(), day).ok())
                    .unwrap_or_default()
            };
            let p = athkar::context_progress(corpus, *c, &done);
            ContextChip {
                key: c.key().into(),
                label: localized_context_label(&state.i18n, *c).into(),
                active: *c == current,
                timing: localized_context_timing(&state.i18n, *c).into(),
                progress: format!(
                    "{}/{} · {}/{}",
                    p.items_done, p.items_total, p.reps_done, p.reps_total
                )
                .into(),
                percent: p.fraction(),
                complete: p.complete,
                has_progress: p.reps_done > 0,
            }
        })
        .collect()
}

/// Push the home "Today" summary: header "Athkar · N of 4 sets complete" and
/// the four context rows. Called from `apply_home` after `apply_athkar` (which
/// keeps the current context's day/progress fresh).
pub(crate) fn apply_athkar_summary(ui: &MainWindow, state: &AppState) {
    let Some(corpus) = &state.corpus else {
        return;
    };
    let a = state.athkar.borrow();
    let cards = athkar_context_cards(state, corpus, a.ctx, &a.done, &a.day);
    let complete = cards.iter().filter(|c| c.complete).count();
    let mut args = fluent::FluentArgs::new();
    args.set("done", complete.to_string());
    args.set("total", cards.len().to_string());
    let heading = state
        .i18n
        .tr("athkar-heading", None)
        .unwrap_or_else(|| "Athkar".to_string());
    let sets = state
        .i18n
        .tr("athkar-summary-title", Some(&args))
        .unwrap_or_else(|| format!("{complete} of {} sets complete", cards.len()));
    ui.set_athkar_summary_title(format!("{heading} · {sets}").into());
    ui.set_athkar_summary(ModelRc::new(VecModel::from(cards)));
}

/// Context-aware athkar card + view refresh. Driven by the 1 s home tick
/// (Sentinel F1) AND every user callback: Auto re-follows window boundaries
/// while idle, the day rollover reloads honest counts, and a tray-restored
/// window shows the real current context because the tick runs while hidden.
/// A manual pick overrides until the user taps Auto. Progress is always the
/// persisted truth.
pub(crate) fn apply_athkar(
    ui: &MainWindow,
    state: &AppState,
    location: &Location,
    times: &PrayerTimes,
) {
    let Some(corpus) = &state.corpus else {
        ui.set_athkar_has_corpus(false);
        return;
    };
    athkar_tick(state, location, times, now());
    let mut a = state.athkar.borrow_mut();
    athkar_auto_advance(&mut a, Instant::now());
    // Card: the first UNREAD item of the context (else the first item).
    let mut current: Option<&athkar::Item> = None;
    let mut first: Option<&athkar::Item> = None;
    for id in a.ctx.category_ids() {
        if let Some(cat) = corpus.category(*id) {
            for item in &cat.items {
                if first.is_none() {
                    first = Some(item);
                }
                let done = a.done.get(&(cat.id, item.id)).copied().unwrap_or(0);
                if done < item.count && current.is_none() {
                    current = Some(item);
                }
            }
        }
    }
    let progress = athkar::context_progress(corpus, a.ctx, &a.done);
    // A set that is already fully read opens on the completion state, never
    // on an empty item screen (start on a finished set, or a restart).
    if a.screen == AthkarScreen::Session && progress.complete {
        a.screen = AthkarScreen::Complete;
        a.just_completed = None;
        a.advance_at = None;
        a.dirty = true;
    }
    ui.set_athkar_has_corpus(true);
    ui.set_athkar_label(localized_context_label(&state.i18n, a.ctx).into());
    ui.set_athkar_progress(format!("{}/{}", progress.items_done, progress.items_total).into());
    ui.set_athkar_auto(!a.manual);
    ui.set_athkar_text(
        current
            .or(first)
            .map(|i| i.arabic.clone())
            .unwrap_or_default()
            .into(),
    );
    if ui.get_page() == "athkar" && a.dirty {
        build_athkar_view(ui, state, corpus, &a);
        a.dirty = false;
    }
}

/// Rebuild the athkar view model from the corpus + persisted progress.
pub(crate) fn build_athkar_view(ui: &MainWindow, state: &AppState, corpus: &Corpus, a: &AthkarUi) {
    // ---- review list ----
    let mut items = Vec::new();
    for id in a.ctx.category_ids() {
        if let Some(cat) = corpus.category(*id) {
            for item in &cat.items {
                let done = a.done.get(&(cat.id, item.id)).copied().unwrap_or(0);
                items.push(item_view(cat, item, done));
            }
        }
    }
    ui.set_athkar_items(ModelRc::new(VecModel::from(items)));

    // ---- start screen: four context cards with today's honest progress ----
    let chips = athkar_context_cards(state, corpus, a.ctx, &a.done, &a.day);
    ui.set_athkar_contexts(ModelRc::new(VecModel::from(chips)));
    ui.set_athkar_context_key(a.ctx.key().into());

    // ---- session: one item, derived from `next_incomplete` ----
    let ordered = athkar::ordered_items(corpus, a.ctx);
    let progress = athkar::context_progress(corpus, a.ctx, &a.done);
    let next = athkar::next_incomplete(corpus, a.ctx, &a.done);
    let (position, current_view) = match next {
        Some((cat_id, item)) => {
            let pos = ordered
                .iter()
                .position(|(c, i)| *c == cat_id && i.id == item.id)
                .map(|p| p + 1)
                .unwrap_or(1);
            let mut args = fluent::FluentArgs::new();
            args.set("done", pos.to_string());
            args.set("total", progress.items_total.to_string());
            let position = state
                .i18n
                .tr("athkar-item-position", Some(&args))
                .unwrap_or_else(|| format!("Item {pos} of {}", progress.items_total));
            let done = a.done.get(&(cat_id, item.id)).copied().unwrap_or(0);
            let mut view = item_view(corpus.category(cat_id).unwrap(), item, done);
            if a.just_completed == Some((cat_id, item.id)) {
                // Brief Done state: the counter shows the check, not a number.
                view.complete = true;
                view.counter = "✓".into();
            }
            (position, view)
        }
        None => (String::new(), AthkarItemView::default()),
    };
    ui.set_athkar_item_position(position.into());
    ui.set_athkar_current(current_view);
    ui.set_athkar_reps_progress(format!("{} / {}", progress.reps_done, progress.reps_total).into());
    ui.set_athkar_percent(progress.fraction());
    ui.set_athkar_just_completed(a.just_completed.is_some());
    ui.set_athkar_reset_confirm(a.reset_confirm);
    ui.set_athkar_screen(
        match a.screen {
            AthkarScreen::Start => "start",
            AthkarScreen::Session => "session",
            AthkarScreen::Complete => "complete",
            AthkarScreen::Review => "review",
        }
        .into(),
    );
    // Completion copy: the context's localized label inside the heading.
    let mut args = fluent::FluentArgs::new();
    let label = localized_context_label(&state.i18n, a.ctx);
    args.set("context", label.as_str());
    let heading = state
        .i18n
        .tr("athkar-complete-heading", Some(&args))
        .unwrap_or_else(|| format!("{label} — complete"));
    ui.set_athkar_complete_heading(heading.into());
    // "24 of 24 · 354 of 354" via the existing progress keys.
    let items_line = {
        let mut a2 = fluent::FluentArgs::new();
        a2.set("done", progress.items_done.to_string());
        a2.set("total", progress.items_total.to_string());
        state
            .i18n
            .tr("athkar-progress-items", Some(&a2))
            .unwrap_or_else(|| format!("{} of {}", progress.items_done, progress.items_total))
    };
    let reps_line = {
        let mut a2 = fluent::FluentArgs::new();
        a2.set("done", progress.reps_done.to_string());
        a2.set("total", progress.reps_total.to_string());
        state
            .i18n
            .tr("athkar-progress-reps", Some(&a2))
            .unwrap_or_else(|| format!("{} of {}", progress.reps_done, progress.reps_total))
    };
    ui.set_athkar_complete_counts(format!("{items_line} · {reps_line}").into());
}
