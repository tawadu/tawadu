/// Phase 6B: push every AppI18n string from the active locale, plus the
/// two Rust-composed sentences (city results cap, code licence line).
/// A missing key leaves the baked-in English default in place — never a
/// raw key id, never an empty string.
fn apply_i18n(ui: &MainWindow, state: &AppState) {
    let g = ui.global::<AppI18n>();
    g.set_rtl(matches!(state.i18n.locale(), i18n::Locale::Arabic));
    if let Some(s) = state.i18n.tr("athkar-corpus-licence", None) {
        g.set_athkar_corpus_licence(s);
    }
    if let Some(s) = state.i18n.tr("athkar-heading", None) {
        g.set_athkar_heading(s);
    }
    if let Some(s) = state.i18n.tr("athkar-reset", None) {
        g.set_athkar_reset(s);
    }
    if let Some(s) = state.i18n.tr("audio-add-pack", None) {
        g.set_audio_add_pack(s);
    }
    if let Some(s) = state.i18n.tr("audio-cancel", None) {
        g.set_audio_cancel(s);
    }
    if let Some(s) = state.i18n.tr("audio-empty-body", None) {
        g.set_audio_empty_body(s);
    }
    if let Some(s) = state.i18n.tr("audio-empty-title", None) {
        g.set_audio_empty_title(s);
    }
    if let Some(s) = state.i18n.tr("audio-event-iqamah", None) {
        g.set_audio_event_iqamah(s);
    }
    if let Some(s) = state.i18n.tr("audio-events-heading", None) {
        g.set_audio_events_heading(s);
    }
    if let Some(s) = state.i18n.tr("audio-import-pack", None) {
        g.set_audio_import_pack(s);
    }
    if let Some(s) = state.i18n.tr("audio-mode-sequential", None) {
        g.set_audio_mode_sequential(s);
    }
    if let Some(s) = state.i18n.tr("audio-mode-shuffle", None) {
        g.set_audio_mode_shuffle(s);
    }
    if let Some(s) = state.i18n.tr("audio-pack-duration", None) {
        g.set_audio_pack_duration(s);
    }
    if let Some(s) = state.i18n.tr("audio-pack-reciter", None) {
        g.set_audio_pack_reciter(s);
    }
    if let Some(s) = state.i18n.tr("audio-packs-heading", None) {
        g.set_audio_packs_heading(s);
    }
    if let Some(s) = state.i18n.tr("audio-playback-heading", None) {
        g.set_audio_playback_heading(s);
    }
    if let Some(s) = state.i18n.tr("audio-preview", None) {
        g.set_audio_preview(s);
    }
    if let Some(s) = state.i18n.tr("audio-remove-pack", None) {
        g.set_audio_remove_pack(s);
    }
    if let Some(s) = state.i18n.tr("audio-stop", None) {
        g.set_audio_stop(s);
    }
    if let Some(s) = state.i18n.tr("audio-trim", None) {
        g.set_audio_trim(s);
    }
    if let Some(s) = state.i18n.tr("audio-trim-none", None) {
        g.set_audio_trim_none(s);
    }
    if let Some(s) = state.i18n.tr("audio-value-unavailable", None) {
        g.set_audio_value_unavailable(s);
    }
    if let Some(s) = state.i18n.tr("audio-voice-default", None) {
        g.set_audio_voice_default(s);
    }
    if let Some(s) = state.i18n.tr("audio-voice-empty-body", None) {
        g.set_audio_voice_empty_body(s);
    }
    if let Some(s) = state.i18n.tr("audio-voice-empty-title", None) {
        g.set_audio_voice_empty_title(s);
    }
    if let Some(s) = state.i18n.tr("audio-voice-unset", None) {
        g.set_audio_voice_unset(s);
    }
    if let Some(s) = state.i18n.tr("audio-volume", None) {
        g.set_audio_volume(s);
    }
    if let Some(s) = state.i18n.tr("credits-empty", None) {
        g.set_credits_empty(s);
    }
    if let Some(s) = state.i18n.tr("credits-fonts-heading", None) {
        g.set_credits_fonts_heading(s);
    }
    if let Some(s) = state.i18n.tr("credits-intro", None) {
        g.set_credits_intro(s);
    }
    if let Some(s) = state.i18n.tr("credits-libraries-heading", None) {
        g.set_credits_libraries_heading(s);
    }
    if let Some(s) = state.i18n.tr("credits-source-label", None) {
        g.set_credits_source_label(s);
    }
    if let Some(s) = state.i18n.tr("credits-title", None) {
        g.set_credits_title(s);
    }
    if let Some(s) = state.i18n.tr("phase5-cal-hijri-month-09", None) {
        g.set_phase5_cal_hijri_month_09(s);
    }
    if let Some(s) = state.i18n.tr("phase5-cal-primary-gregorian", None) {
        g.set_phase5_cal_primary_gregorian(s);
    }
    if let Some(s) = state.i18n.tr("phase5-cal-primary-hijri", None) {
        g.set_phase5_cal_primary_hijri(s);
    }
    if let Some(s) = state.i18n.tr("phase5-cal-title", None) {
        g.set_phase5_cal_title(s);
    }
    if let Some(s) = state.i18n.tr("phase5-cal-today", None) {
        g.set_phase5_cal_today(s);
    }
    if let Some(s) = state.i18n.tr("phase5-cancel", None) {
        g.set_phase5_cancel(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-attribution-label", None) {
        g.set_phase5_city_attribution_label(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-apply", None) {
        g.set_phase5_city_manual_apply(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-lat", None) {
        g.set_phase5_city_manual_lat(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-lon", None) {
        g.set_phase5_city_manual_lon(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-name", None) {
        g.set_phase5_city_manual_name(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-timezone", None) {
        g.set_phase5_city_manual_timezone(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-title", None) {
        g.set_phase5_city_manual_title(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-picker-back", None) {
        g.set_phase5_city_picker_back(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-picker-title", None) {
        g.set_phase5_city_picker_title(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-recent-heading", None) {
        g.set_phase5_city_recent_heading(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-search-offline", None) {
        g.set_phase5_city_search_offline(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-search-placeholder", None) {
        g.set_phase5_city_search_placeholder(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-tz-search-placeholder", None) {
        g.set_phase5_city_tz_search_placeholder(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-use-location", None) {
        g.set_phase5_city_use_location(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-use-location-confirm-action", None) {
        g.set_phase5_city_use_location_confirm_action(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-use-location-confirm-title", None) {
        g.set_phase5_city_use_location_confirm_title(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-use-location-privacy", None) {
        g.set_phase5_city_use_location_privacy(s);
    }
    if let Some(s) = state.i18n.tr("phase5-city-use-location-unavailable", None) {
        g.set_phase5_city_use_location_unavailable(s);
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-change-rule", None) {
        g.set_phase5_highlat_change_rule(s);
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-estimated", None) {
        g.set_phase5_highlat_estimated(s);
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-finetune", None) {
        g.set_phase5_highlat_finetune(s);
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-heading", None) {
        g.set_phase5_highlat_heading(s);
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-how-computed", None) {
        g.set_phase5_highlat_how_computed(s);
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-next-none", None) {
        g.set_phase5_highlat_next_none(s);
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-none-caption", None) {
        g.set_phase5_highlat_none_caption(s);
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-selector-caption", None) {
        g.set_phase5_highlat_selector_caption(s);
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-why-rules", None) {
        g.set_phase5_highlat_why_rules(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-active-badge", None) {
        g.set_phase5_mosque_active_badge(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-done", None) {
        g.set_phase5_mosque_done(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-empty-body", None) {
        g.set_phase5_mosque_empty_body(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-empty-title", None) {
        g.set_phase5_mosque_empty_title(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-name", None) {
        g.set_phase5_mosque_name(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-name-ar", None) {
        g.set_phase5_mosque_name_ar(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-name-required", None) {
        g.set_phase5_mosque_name_required(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-no-offsets", None) {
        g.set_phase5_mosque_no_offsets(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-asr", None) {
        g.set_phase5_mosque_offset_asr(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-dhuhr", None) {
        g.set_phase5_mosque_offset_dhuhr(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-fajr", None) {
        g.set_phase5_mosque_offset_fajr(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-isha", None) {
        g.set_phase5_mosque_offset_isha(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-maghrib", None) {
        g.set_phase5_mosque_offset_maghrib(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offsets-heading", None) {
        g.set_phase5_mosque_offsets_heading(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-remove-active-note", None) {
        g.set_phase5_mosque_remove_active_note(s);
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-remove-title", None) {
        g.set_phase5_mosque_remove_title(s);
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-confirm-off-body", None) {
        g.set_phase5_ramadan_confirm_off_body(s);
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-confirm-off-title", None) {
        g.set_phase5_ramadan_confirm_off_title(s);
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-confirm-on-title", None) {
        g.set_phase5_ramadan_confirm_on_title(s);
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-ended", None) {
        g.set_phase5_ramadan_ended(s);
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-mode", None) {
        g.set_phase5_ramadan_mode(s);
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-mode-desc", None) {
        g.set_phase5_ramadan_mode_desc(s);
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-turn-off", None) {
        g.set_phase5_ramadan_turn_off(s);
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-turn-on", None) {
        g.set_phase5_ramadan_turn_on(s);
    }
    // "Showing the first 50 — keep typing to narrow the search."
    {
        let mut args = fluent::FluentArgs::new();
        args.insert("n", i18n::number_value(50));
        if let Some(s) = state.i18n.tr("phase5-city-results-cap", Some(&args)) {
            g.set_s_city_results_cap(s);
        }
    }
    // "Tawadu is released under the MIT licence."
    {
        let mut args = fluent::FluentArgs::new();
        args.insert("license", fluent::FluentValue::String("MIT"));
        if let Some(s) = state.i18n.tr("credits-code-license", Some(&args)) {
            g.set_s_credits_code_sentence(s);
        }
    }
}

