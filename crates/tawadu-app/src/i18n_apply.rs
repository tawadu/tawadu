//! Pushes every localized string from Fluent into the `AppI18n` global.

use crate::*;

/// Phase 6B: push every AppI18n string from the active locale, plus the
/// two Rust-composed sentences (city results cap, code licence line).
/// A missing key leaves the baked-in English default in place — never a
/// raw key id, never an empty string.
pub(crate) fn apply_i18n(ui: &MainWindow, state: &AppState) {
    let g = ui.global::<AppI18n>();
    g.set_rtl(matches!(state.i18n.locale(), i18n::Locale::Arabic));
    if let Some(s) = state.i18n.tr("athkar-auto-label", None) {
        g.set_athkar_auto_label(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-corpus-licence", None) {
        g.set_athkar_corpus_licence(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-heading", None) {
        g.set_athkar_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-reset", None) {
        g.set_athkar_reset(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-start-title", None) {
        g.set_athkar_start_title(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-start-body", None) {
        g.set_athkar_start_body(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-start-action", None) {
        g.set_athkar_start_action(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-continue-action", None) {
        g.set_athkar_continue_action(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-review-action", None) {
        g.set_athkar_review_action(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-review-all", None) {
        g.set_athkar_review_all(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-back", None) {
        g.set_athkar_back(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-done-action", None) {
        g.set_athkar_done_action(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-reset-title", None) {
        g.set_athkar_reset_title(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-reset-body", None) {
        g.set_athkar_reset_body(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-tap-to-count", None) {
        g.set_athkar_tap_to_count(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-complete-title", None) {
        g.set_athkar_complete_title(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-complete-body", None) {
        g.set_athkar_complete_body(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-empty-title", None) {
        g.set_athkar_empty_title(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-empty-body", None) {
        g.set_athkar_empty_body(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-error-corpus-missing-title", None) {
        g.set_athkar_error_corpus_missing_title(s.into());
    }
    if let Some(s) = state.i18n.tr("athkar-error-corpus-missing-body", None) {
        g.set_athkar_error_corpus_missing_body(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-title", None) {
        g.set_sound_title(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-back", None) {
        g.set_sound_back(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-event-heading", None) {
        g.set_sound_event_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-voice", None) {
        g.set_sound_voice(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-voice-default", None) {
        g.set_sound_voice_default(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-built-in-chime", None) {
        g.set_sound_built_in_chime(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-no-athkar-clips", None) {
        g.set_sound_no_athkar_clips(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-help", None) {
        g.set_sound_help(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-what-plays", None) {
        g.set_sound_what_plays(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-silent", None) {
        g.set_sound_silent(s.into());
    }
    if let Some(s) = state.i18n.tr("sound-reset-mode", None) {
        g.set_sound_reset_mode(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-add-pack", None) {
        g.set_audio_add_pack(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-cancel", None) {
        g.set_audio_cancel(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-empty-body", None) {
        g.set_audio_empty_body(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-empty-title", None) {
        g.set_audio_empty_title(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-event-iqamah", None) {
        g.set_audio_event_iqamah(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-events-heading", None) {
        g.set_audio_events_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-import-pack", None) {
        g.set_audio_import_pack(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-mode-sequential", None) {
        g.set_audio_mode_sequential(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-mode-shuffle", None) {
        g.set_audio_mode_shuffle(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-pack-duration", None) {
        g.set_audio_pack_duration(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-pack-reciter", None) {
        g.set_audio_pack_reciter(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-packs-heading", None) {
        g.set_audio_packs_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-playback-heading", None) {
        g.set_audio_playback_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-preview", None) {
        g.set_audio_preview(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-remove-pack", None) {
        g.set_audio_remove_pack(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-stop", None) {
        g.set_audio_stop(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-trim", None) {
        g.set_audio_trim(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-trim-none", None) {
        g.set_audio_trim_none(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-trim-hint", None) {
        g.set_audio_trim_hint(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-value-unavailable", None) {
        g.set_audio_value_unavailable(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-voice-default", None) {
        g.set_audio_voice_default(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-voice-empty-body", None) {
        g.set_audio_voice_empty_body(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-voice-empty-title", None) {
        g.set_audio_voice_empty_title(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-voice-unset", None) {
        g.set_audio_voice_unset(s.into());
    }
    if let Some(s) = state.i18n.tr("audio-volume", None) {
        g.set_audio_volume(s.into());
    }
    if let Some(s) = state.i18n.tr("credits-empty", None) {
        g.set_credits_empty(s.into());
    }
    if let Some(s) = state.i18n.tr("credits-fonts-heading", None) {
        g.set_credits_fonts_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("credits-intro", None) {
        g.set_credits_intro(s.into());
    }
    if let Some(s) = state.i18n.tr("credits-libraries-heading", None) {
        g.set_credits_libraries_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("credits-source-label", None) {
        g.set_credits_source_label(s.into());
    }
    if let Some(s) = state.i18n.tr("credits-title", None) {
        g.set_credits_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-cal-back", None) {
        g.set_phase5_cal_back(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-cal-hijri-month-09", None) {
        g.set_phase5_cal_hijri_month_09(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-banner-title", None) {
        g.set_phase5_ramadan_banner_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-cal-primary-gregorian", None) {
        g.set_phase5_cal_primary_gregorian(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-cal-primary-hijri", None) {
        g.set_phase5_cal_primary_hijri(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-cal-primary-label", None) {
        g.set_phase5_cal_primary_label(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-cal-title", None) {
        g.set_phase5_cal_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-cal-today", None) {
        g.set_phase5_cal_today(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-cancel", None) {
        g.set_phase5_cancel(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-attribution-label", None) {
        g.set_phase5_city_attribution_label(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-apply", None) {
        g.set_phase5_city_manual_apply(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-lat", None) {
        g.set_phase5_city_manual_lat(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-lon", None) {
        g.set_phase5_city_manual_lon(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-name", None) {
        g.set_phase5_city_manual_name(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-timezone", None) {
        g.set_phase5_city_manual_timezone(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-manual-title", None) {
        g.set_phase5_city_manual_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-picker-back", None) {
        g.set_phase5_city_picker_back(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-picker-title", None) {
        g.set_phase5_city_picker_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-recent-heading", None) {
        g.set_phase5_city_recent_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-search-offline", None) {
        g.set_phase5_city_search_offline(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-search-placeholder", None) {
        g.set_phase5_city_search_placeholder(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-tz-search-placeholder", None) {
        g.set_phase5_city_tz_search_placeholder(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-use-location", None) {
        g.set_phase5_city_use_location(s.into());
    }
    if let Some(s) = state
        .i18n
        .tr("phase5-city-use-location-confirm-action", None)
    {
        g.set_phase5_city_use_location_confirm_action(s.into());
    }
    if let Some(s) = state
        .i18n
        .tr("phase5-city-use-location-confirm-title", None)
    {
        g.set_phase5_city_use_location_confirm_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-use-location-privacy", None) {
        g.set_phase5_city_use_location_privacy(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-city-use-location-unavailable", None) {
        g.set_phase5_city_use_location_unavailable(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-change-rule", None) {
        g.set_phase5_highlat_change_rule(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-estimated", None) {
        g.set_phase5_highlat_estimated(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-finetune", None) {
        g.set_phase5_highlat_finetune(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-heading", None) {
        g.set_phase5_highlat_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-hide-computed", None) {
        g.set_phase5_highlat_hide_computed(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-hide-finetune", None) {
        g.set_phase5_highlat_hide_finetune(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-how-computed", None) {
        g.set_phase5_highlat_how_computed(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-next-none", None) {
        g.set_phase5_highlat_next_none(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-none-caption", None) {
        g.set_phase5_highlat_none_caption(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-selector-caption", None) {
        g.set_phase5_highlat_selector_caption(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-highlat-why-rules", None) {
        g.set_phase5_highlat_why_rules(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-home-next-iqamah", None) {
        g.set_phase5_home_next_iqamah(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-home-next-prayer", None) {
        g.set_phase5_home_next_prayer(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-home-qibla", None) {
        g.set_phase5_home_qibla(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-home-saved", None) {
        g.set_phase5_home_saved(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-home-settings", None) {
        g.set_phase5_home_settings(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-home-title", None) {
        g.set_phase5_home_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-add", None) {
        g.set_phase5_mosque_add(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-edit", None) {
        g.set_phase5_mosque_edit(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-heading", None) {
        g.set_phase5_mosque_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-intro", None) {
        g.set_phase5_mosque_intro(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-legacy-label", None) {
        g.set_phase5_mosque_legacy_label(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-migrate-body", None) {
        g.set_phase5_mosque_migrate_body(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-migrate-title", None) {
        g.set_phase5_mosque_migrate_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-active-badge", None) {
        g.set_phase5_mosque_active_badge(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-done", None) {
        g.set_phase5_mosque_done(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-empty-body", None) {
        g.set_phase5_mosque_empty_body(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-empty-title", None) {
        g.set_phase5_mosque_empty_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-name", None) {
        g.set_phase5_mosque_name(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-name-ar", None) {
        g.set_phase5_mosque_name_ar(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-name-required", None) {
        g.set_phase5_mosque_name_required(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-no-offsets", None) {
        g.set_phase5_mosque_no_offsets(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-asr", None) {
        g.set_phase5_mosque_offset_asr(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-dhuhr", None) {
        g.set_phase5_mosque_offset_dhuhr(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-fajr", None) {
        g.set_phase5_mosque_offset_fajr(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-isha", None) {
        g.set_phase5_mosque_offset_isha(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-maghrib", None) {
        g.set_phase5_mosque_offset_maghrib(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offsets-heading", None) {
        g.set_phase5_mosque_offsets_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-offset-zero", None) {
        g.set_phase5_mosque_offset_zero(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-remove", None) {
        g.set_phase5_mosque_remove(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-remove-active-note", None) {
        g.set_phase5_mosque_remove_active_note(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-remove-title", None) {
        g.set_phase5_mosque_remove_title(s.into());
    }
    // 6B settings chrome — band headers, row labels and shared footer actions.
    if let Some(s) = state.i18n.tr("phase5-settings-alerts-heading", None) {
        g.set_phase5_settings_alerts_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-appearance-heading", None) {
        g.set_phase5_settings_appearance_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-athan", None) {
        g.set_phase5_settings_athan(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-audio-heading", None) {
        g.set_phase5_settings_audio_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-calculation-heading", None) {
        g.set_phase5_settings_calculation_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-close", None) {
        g.set_phase5_settings_close(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-language", None) {
        g.set_phase5_settings_language(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-time-format", None) {
        g.set_phase5_time_format(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-location-heading", None) {
        g.set_phase5_settings_location_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-madhab", None) {
        g.set_phase5_settings_madhab(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-notifications-heading", None) {
        g.set_phase5_settings_notifications_heading(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-pre-alert", None) {
        g.set_phase5_settings_pre_alert(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-pre-alert-minutes", None) {
        g.set_phase5_settings_pre_alert_minutes(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-pre-alert-helper", None) {
        g.set_phase5_settings_pre_alert_helper(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-reminder-preview", None) {
        g.set_phase5_reminder_preview(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-reminder-none", None) {
        g.set_phase5_reminder_none(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-reminder-iqamah-helper", None) {
        g.set_phase5_reminder_iqamah_helper(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-reminder-iqamah-uses", None) {
        g.set_phase5_reminder_iqamah_uses(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-mosque-default", None) {
        g.set_phase5_mosque_default(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-quiet-hours", None) {
        g.set_phase5_settings_quiet_hours(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-quiet-from", None) {
        g.set_phase5_quiet_from(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-quiet-to", None) {
        g.set_phase5_quiet_to(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-rounding", None) {
        g.set_phase5_settings_rounding(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-saving", None) {
        g.set_phase5_settings_saving(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-start-at-login", None) {
        g.set_phase5_settings_start_at_login(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-system", None) {
        g.set_phase5_settings_system(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-settings-theme", None) {
        g.set_phase5_settings_theme(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-notify-mosque-started", None) {
        g.set_phase5_notify_mosque_started(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-confirm-off-body", None) {
        g.set_phase5_ramadan_confirm_off_body(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-confirm-off-title", None) {
        g.set_phase5_ramadan_confirm_off_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-confirm-on-title", None) {
        g.set_phase5_ramadan_confirm_on_title(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-ended", None) {
        g.set_phase5_ramadan_ended(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-mode", None) {
        g.set_phase5_ramadan_mode(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-mode-desc", None) {
        g.set_phase5_ramadan_mode_desc(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-turn-off", None) {
        g.set_phase5_ramadan_turn_off(s.into());
    }
    if let Some(s) = state.i18n.tr("phase5-ramadan-turn-on", None) {
        g.set_phase5_ramadan_turn_on(s.into());
    }
    // "Showing the first 50 — keep typing to narrow the search."
    {
        let mut args = fluent::FluentArgs::new();
        args.set("n", i18n::number_value(50));
        if let Some(s) = state.i18n.tr("phase5-city-results-cap", Some(&args)) {
            g.set_s_city_results_cap(s.into());
        }
    }
    // "Tawadu is released under the MIT licence."
    {
        let mut args = fluent::FluentArgs::new();
        args.set("license", "MIT");
        if let Some(s) = state.i18n.tr("credits-code-license", Some(&args)) {
            g.set_s_credits_code_sentence(s.into());
        }
    }
}
