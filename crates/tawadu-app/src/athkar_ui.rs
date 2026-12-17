//! Athkar home card and view refresh helpers.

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
        return;
    };
    athkar_tick(state, location, times, now());
    let mut a = state.athkar.borrow_mut();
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
    let (items_total, _) = athkar::context_totals(corpus, a.ctx);
    let (items_done, _) = athkar::context_done(corpus, a.ctx, &a.done);
    ui.set_athkar_label(localized_context_label(&state.i18n, a.ctx).into());
    ui.set_athkar_progress(format!("{items_done}/{items_total}").into());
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
    let mut items = Vec::new();
    for id in a.ctx.category_ids() {
        if let Some(cat) = corpus.category(*id) {
            for item in &cat.items {
                let done = a.done.get(&(cat.id, item.id)).copied().unwrap_or(0);
                items.push(AthkarItemView {
                    category: cat.id as i32,
                    item_id: item.id as i32,
                    arabic: item.arabic.clone().into(),
                    translation: item.translation.clone().unwrap_or_default().into(),
                    transliteration: item.transliteration.clone().unwrap_or_default().into(),
                    reference: cat.reference(item.id).into(),
                    counter: format!("{done}/{}", item.count).into(),
                    done: done as i32,
                    count: item.count as i32,
                    complete: done >= item.count,
                });
            }
        }
    }
    ui.set_athkar_items(ModelRc::new(VecModel::from(items)));
    let chips: Vec<ContextChip> = Context::ALL
        .iter()
        .map(|c| ContextChip {
            key: c.key().into(),
            label: localized_context_label(&state.i18n, *c).into(),
            active: *c == a.ctx,
        })
        .collect();
    ui.set_athkar_contexts(ModelRc::new(VecModel::from(chips)));
    ui.set_athkar_context_key(a.ctx.key().into());
}
