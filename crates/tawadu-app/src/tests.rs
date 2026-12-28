//! Unit tests for the desktop shell. Kept out of `main.rs` so the binary entry stays boot-only.

use crate::*;

#[cfg(test)]
mod iqamah_tests {
    use super::*;

    #[test]
    fn next_iqamah_rolls_to_tomorrow_when_today_has_passed() {
        let mut settings = Settings::default();
        let mut mosque = tawadu_core::mosques::MosqueProfile::new("m1".into());
        mosque.name = "Test".into();
        mosque.offsets.fajr = 10;
        settings.active_mosque = Some("m1".into());
        settings.time_format = TimeFormat::Hour12;
        settings.language = Language::English;
        let mosques = vec![mosque];
        let location = settings.location.resolve();
        let today = location.local(Utc::now()).date_naive();
        let today_times = prayer::compute_local(today, &location, &settings.config);
        let isha = today_times.isha.expect("today's Isha");
        let now = isha + chrono::Duration::hours(1);
        let i18n = i18n::I18n::load().expect("catalogs load");
        let text = next_iqamah_text(&location, &settings, &mosques, now, &i18n, &today_times)
            .expect("a future iqamah is required");
        assert!(text.contains("Fajr"), "got {text}");
        assert!(text.contains(' ') && text.contains("AM"), "got {text}");
    }
}

mod behaviour_tests {
    use super::*;

    #[test]
    fn slice_override_defaults_to_production_sixty_seconds() {
        assert_eq!(parse_slice_ms(None), Duration::from_secs(60));
    }

    #[test]
    fn slice_override_accepts_milliseconds() {
        assert_eq!(parse_slice_ms(Some("5000")), Duration::from_secs(5));
        assert_eq!(parse_slice_ms(Some("250")), Duration::from_millis(250));
    }

    #[test]
    fn slice_override_rejects_garbage_and_zero() {
        assert_eq!(parse_slice_ms(Some("garbage")), Duration::from_secs(60));
        assert_eq!(parse_slice_ms(Some("")), Duration::from_secs(60));
        // A zero slice would busy-loop the scheduler thread.
        assert_eq!(parse_slice_ms(Some("0")), Duration::from_secs(60));
    }

    fn riyadh() -> tawadu_core::locations::Location {
        find_city("Riyadh").expect("Riyadh in the city DB")
    }

    fn pre_alert(at: DateTime<Utc>) -> scheduler::Event {
        scheduler::Event {
            kind: EventKind::PreAlert,
            label: "Fajr",
            at,
        }
    }

    fn en() -> &'static i18n::I18n {
        static EN: OnceLock<i18n::I18n> = OnceLock::new();
        EN.get_or_init(|| i18n::I18n::load().expect("catalogs"))
    }

    fn ar() -> &'static i18n::I18n {
        static AR: OnceLock<i18n::I18n> = OnceLock::new();
        AR.get_or_init(|| {
            let mut catalog = i18n::I18n::load().expect("catalogs");
            catalog.set_locale(i18n::Locale::Arabic);
            catalog
        })
    }

    #[test]
    fn pre_alert_body_shows_the_prayer_time_not_the_alert_time() {
        let settings = Settings::default(); // pre_alert_minutes = 10
        let event = pre_alert("2026-11-19T01:41:00Z".parse().unwrap());
        let (_, body) = announce(en(), &event, &riyadh(), &settings, event.at).expect("announced");
        // The prayer is 01:51Z = 04:51 Riyadh; the alert itself is 04:41.
        assert_eq!(body, "Fajr at 04:51 · Riyadh");
    }

    #[test]
    fn pre_alert_headline_floors_the_live_remaining_minutes() {
        let settings = Settings::default();
        let event = pre_alert("2026-11-19T01:41:00Z".parse().unwrap());
        // Fired 90 s late: 8 min 30 s remain, not the static "10 min".
        let now = event.at + chrono::Duration::seconds(90);
        let (title, _) = announce(en(), &event, &riyadh(), &settings, now).expect("announced");
        assert_eq!(title, "Fajr in 8 min");
    }

    #[test]
    fn pre_alert_headline_says_now_when_under_a_minute_remains() {
        let settings = Settings::default();
        let event = pre_alert("2026-11-19T01:41:00Z".parse().unwrap());
        let now = event.at + chrono::Duration::seconds(9 * 60 + 30);
        let (title, _) = announce(en(), &event, &riyadh(), &settings, now).expect("announced");
        assert_eq!(title, "Fajr now");
    }

    #[test]
    fn athan_copy_names_the_prayer_and_its_time() {
        let settings = Settings::default();
        let event = scheduler::Event {
            kind: EventKind::Prayer,
            label: "Fajr",
            at: "2026-11-19T01:51:00Z".parse().unwrap(),
        };
        let (title, body) =
            announce(en(), &event, &riyadh(), &settings, event.at).expect("announced");
        assert_eq!(title, "Athan · Fajr");
        assert_eq!(body, "It is time for Fajr prayer · 04:51");
    }

    #[test]
    fn arabic_notifications_use_arabic_prayer_names_and_copy() {
        let settings = Settings::default();
        let pre = pre_alert("2026-11-19T01:41:00Z".parse().unwrap());
        let (_, body) = announce(ar(), &pre, &riyadh(), &settings, pre.at).expect("announced");
        assert_eq!(body, "الفجر عند 04:51 · Riyadh");

        let athan = scheduler::Event {
            kind: EventKind::Prayer,
            label: "Fajr",
            at: "2026-11-19T01:51:00Z".parse().unwrap(),
        };
        let (title, body) =
            announce(ar(), &athan, &riyadh(), &settings, athan.at).expect("announced");
        assert_eq!(title, "الأذان · الفجر");
        assert_eq!(body, "حان وقت صلاة الفجر · 04:51");

        let iqamah = scheduler::Event {
            kind: EventKind::Iqamah,
            label: "Fajr",
            at: athan.at,
        };
        let (title, body) =
            announce(ar(), &iqamah, &riyadh(), &settings, iqamah.at).expect("announced");
        assert_eq!(title, "الإقامة · الفجر");
        assert_eq!(body, "بدأت الصلاة في المسجد");
    }

    #[test]
    fn arabic_ramadan_pre_alert_uses_suhur_prefix() {
        let settings = Settings {
            ramadan_mode: true,
            ..Default::default()
        };
        let event = pre_alert("2026-11-19T01:41:00Z".parse().unwrap());
        let (title, _) = announce(ar(), &event, &riyadh(), &settings, event.at).expect("announced");
        assert!(title.starts_with("تذكير بالسحور ·"), "got {title:?}");
        assert!(title.contains("الفجر"), "got {title:?}");
    }

    fn quiet_settings() -> Settings {
        let mut settings = Settings::default();
        settings.notifications.quiet_hours_enabled = true;
        settings.notifications.quiet_from = "22:00".parse().unwrap();
        settings.notifications.quiet_to = "06:00".parse().unwrap();
        settings
    }

    #[test]
    fn quiet_hours_judged_at_event_time_suppress_a_late_fire() {
        // Event 23:00 Riyadh (inside quiet); fires 06:30 Riyadh (outside,
        // e.g. after sleep). Judging at fire time would wrongly notify.
        let event = pre_alert("2026-11-19T20:00:00Z".parse().unwrap());
        let fire = "2026-11-20T03:30:00Z".parse().unwrap();
        assert!(announce(en(), &event, &riyadh(), &quiet_settings(), fire).is_none());
    }

    #[test]
    fn quiet_hours_judged_at_event_time_notify_when_the_event_was_outside() {
        // Event 07:00 Riyadh (outside quiet); fires 23:30 Riyadh (inside).
        // Judging at fire time would wrongly silence it.
        let event = pre_alert("2026-11-19T04:00:00Z".parse().unwrap());
        let fire = "2026-11-19T20:30:00Z".parse().unwrap();
        assert!(announce(en(), &event, &riyadh(), &quiet_settings(), fire).is_some());
    }

    #[test]
    fn athan_is_never_suppressed_even_inside_quiet_hours() {
        let event = scheduler::Event {
            kind: EventKind::Prayer,
            label: "Fajr",
            at: "2026-11-19T20:00:00Z".parse().unwrap(), // 23:00 Riyadh
        };
        assert!(
            announce(en(), &event, &riyadh(), &quiet_settings(), event.at).is_some(),
            "the athan is essential and bypasses quiet hours"
        );
    }

    #[test]
    fn every_event_kind_maps_to_its_voice_event() {
        assert_eq!(voice_event(EventKind::PreAlert), routing::EVENT_CHIME);
        assert_eq!(voice_event(EventKind::Prayer), routing::EVENT_ATHAN);
        assert_eq!(voice_event(EventKind::Iqamah), routing::EVENT_IQAMAH);
        assert_eq!(voice_event(EventKind::AthkarWindow), routing::EVENT_ATHKAR);
    }

    // ---- audio UI row builders ----

    fn ui_pack(id: &str, name_ar: Option<&str>, duration: Option<u64>) -> InstalledPack {
        let ar = name_ar
            .map(|ar| format!(", \"name_ar\": \"{ar}\""))
            .unwrap_or_default();
        let json = format!(
            r#"{{
                "format": "tawadu-pack/1",
                "name": "{id}",
                "reciter": "A Reciter"{ar},
                "license": "CC0-1.0",
                "files": {{ "athan/a.ogg": {{ "sha256": "aa", "license": "CC0-1.0" }} }},
                "sequences": {{ "fajr": {{ "mode": "sequential", "clips": ["athan/a.ogg"] }} }}
            }}"#
        );
        let manifest = tawadu_audio::manifest::Manifest::parse(&json).expect("manifest");
        let mut durations_ms = std::collections::BTreeMap::new();
        durations_ms.insert("athan/a.ogg".to_string(), duration);
        InstalledPack {
            id: id.into(),
            manifest,
            durations_ms,
            bundled: false,
        }
    }

    #[test]
    fn trim_plural_follows_cldr_arabic_categories() {
        assert_eq!(trim_unit_words(1), ("second", "ثانية"));
        assert_eq!(trim_unit_words(2), ("seconds", "ثانيتان"));
        assert_eq!(trim_unit_words(5), ("seconds", "ثوانٍ")); // few: 3..10
        assert_eq!(trim_unit_words(10), ("seconds", "ثوانٍ"));
        assert_eq!(trim_unit_words(15), ("seconds", "ثانيةً")); // many: 11..99
        assert_eq!(trim_unit_words(95), ("seconds", "ثانيةً"));
        assert_eq!(trim_unit_words(100), ("seconds", "ثانية")); // other
        assert_eq!(trim_unit_words(105), ("seconds", "ثوانٍ")); // 105 % 100 = 5
        assert_eq!(trim_unit_words(0), ("seconds", "ثانية"));
    }

    #[test]
    fn pack_rows_show_probed_duration_or_nothing() {
        let packs = [
            ui_pack("known", None, Some(154_018)),
            ui_pack("unknown", None, None),
        ];
        let rows = pack_rows(&packs, None);
        assert_eq!(rows[0].duration.as_str(), "2:34");
        assert_eq!(rows[1].duration.as_str(), "", "unknown is never a guess");
        assert_eq!(rows[0].name_ar.as_str(), "", "no machine translation");
    }

    #[test]
    fn pack_rows_select_the_marked_default_else_the_first() {
        let packs = [
            ui_pack("first", None, Some(1000)),
            ui_pack("second", None, Some(1000)),
        ];
        let rows = pack_rows(&packs, None);
        assert!(rows[0].is_selected);
        assert!(!rows[1].is_selected);
        let rows = pack_rows(&packs, Some("second"));
        assert!(!rows[0].is_selected);
        assert!(rows[1].is_selected);
        // A marked default that no longer exists falls back to the first.
        let rows = pack_rows(&packs, Some("gone"));
        assert!(rows[0].is_selected);
    }

    #[test]
    fn voice_options_start_with_default_and_keep_scripts_separate() {
        let packs = [
            ui_pack("latin-only", None, Some(1000)),
            ui_pack("bilingual", Some("حزمة"), Some(1000)),
        ];
        let options = voice_options(en(), &packs, false);
        assert_eq!(options[0].id.as_str(), "");
        assert_eq!(options[0].label.as_str(), "Default");
        assert_eq!(options[0].label_ar.as_str(), "الافتراضي");
        assert_eq!(
            options[1].label_ar.as_str(),
            "",
            "Latin never leaks into the Arabic run"
        );
        assert_eq!(options[2].label_ar.as_str(), "حزمة");
        assert!(!options
            .iter()
            .any(|o| o.id.as_str() == routing::BUILTIN_CHIME_ID));
        let chime = voice_options(en(), &packs, true);
        assert!(chime
            .iter()
            .any(|o| o.id.as_str() == routing::BUILTIN_CHIME_ID));
    }

    #[test]
    fn event_rows_report_choice_mode_override_and_empty_state() {
        let packs = [ui_pack("p", None, Some(1000))];
        let mut audio = AudioSettings::default();
        let rows = event_voice_rows(en(), &packs, &audio);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].voice_label.as_str(), "Default");
        assert!(rows[0].has_voice);
        // Athkar: the pack has no athkar clips → honest empty state.
        let athkar = rows.iter().find(|r| r.kind.as_str() == "athkar").unwrap();
        assert!(!athkar.has_voice);
        // The chime always has the built-in floor.
        let chime = rows.iter().find(|r| r.kind.as_str() == "chime").unwrap();
        assert!(chime.has_voice);

        audio.event_voices.insert(
            "athan".into(),
            EventVoice {
                pack: Some("p".into()),
                mode_override: Some(PlaybackMode::Shuffle),
            },
        );
        let rows = event_voice_rows(en(), &packs, &audio);
        let athan = &rows[0];
        assert_eq!(athan.voice_id.as_str(), "p");
        assert_eq!(athan.voice_label.as_str(), "p");
        assert_eq!(athan.mode.as_str(), "shuffle");
        assert!(athan.has_override);

        // A removed choice reports the fallback honestly: Default.
        audio.event_voices.insert(
            "athan".into(),
            EventVoice {
                pack: Some("gone".into()),
                mode_override: None,
            },
        );
        let rows = event_voice_rows(en(), &packs, &audio);
        assert_eq!(rows[0].voice_label.as_str(), "Default");
        assert_eq!(rows[0].voice_id.as_str(), "");
    }

    #[test]
    fn iqamah_defaults_to_the_builtin_chime_in_the_ui() {
        let packs = [ui_pack("p", None, Some(1000))];
        let audio = AudioSettings::default();
        let rows = event_voice_rows(en(), &packs, &audio);
        let iqamah = rows.iter().find(|r| r.kind.as_str() == "iqamah").unwrap();
        assert_eq!(iqamah.voice_id.as_str(), routing::BUILTIN_CHIME_ID);
        let (builtin_en, builtin_ar) = en()
            .tr_both("sound-built-in-chime", None)
            .unwrap_or_else(|| ("Built-in chime".to_string(), "النغمة المدمجة".to_string()));
        assert_eq!(iqamah.voice_label.as_str(), builtin_en);
        assert_eq!(iqamah.voice_label_ar.as_str(), builtin_ar);
        assert!(iqamah.has_voice);

        // An explicit iqamah pack still wins over the built-in floor.
        let mut audio = audio;
        audio.event_voices.insert(
            "iqamah".into(),
            EventVoice {
                pack: Some("p".into()),
                mode_override: None,
            },
        );
        let rows = event_voice_rows(en(), &packs, &audio);
        let iqamah = rows.iter().find(|r| r.kind.as_str() == "iqamah").unwrap();
        assert_eq!(iqamah.voice_id.as_str(), "p");
        assert_eq!(iqamah.voice_label.as_str(), "p");
        assert!(iqamah.has_voice);
    }

    #[test]
    fn removing_a_pack_drops_its_settings_references() {
        // Sentinel N3: a re-import landing on the same slug id must not
        // resurrect a stale assignment — removal cleans both fields.
        let mut audio = AudioSettings {
            default_pack: Some("gone".into()),
            ..AudioSettings::default()
        };
        audio.event_voices.insert(
            "athan".into(),
            EventVoice {
                pack: Some("gone".into()),
                mode_override: None,
            },
        );
        audio.event_voices.insert(
            "iqamah".into(),
            EventVoice {
                pack: Some("gone".into()),
                mode_override: Some(PlaybackMode::Shuffle),
            },
        );
        audio.event_voices.insert(
            "athkar".into(),
            EventVoice {
                pack: Some("keep".into()),
                mode_override: None,
            },
        );
        audio.event_voices.insert(
            "chime".into(),
            EventVoice {
                pack: None,
                mode_override: Some(PlaybackMode::Sequential),
            },
        );

        // References existed → the "assigned events fall back" branch.
        assert!(forget_removed_pack(&mut audio, "gone"));
        assert_eq!(audio.default_pack, None);
        assert!(!audio.event_voices.contains_key("athan"));
        assert!(!audio.event_voices.contains_key("iqamah"));
        assert!(audio
            .event_voices
            .values()
            .all(|voice| voice.pack.as_deref() != Some("gone")));
        // Unrelated choices survive untouched (incl. a Default + override).
        assert_eq!(audio.event_voices["athkar"].pack.as_deref(), Some("keep"));
        assert_eq!(
            audio.event_voices["chime"].mode_override,
            Some(PlaybackMode::Sequential)
        );

        // The fallback still behaves: routing resolves to the remaining
        // pack and the UI row reports Default honestly.
        let packs = [ui_pack("keep", None, Some(1000))];
        match routing::resolve_voice(routing::EVENT_ATHAN, &audio, &packs) {
            Some(ResolvedVoice::Pack { pack, .. }) => assert_eq!(pack.id, "keep"),
            other => panic!("expected fallback to the remaining pack, got {other:?}"),
        }
        let rows = event_voice_rows(en(), &packs, &audio);
        assert_eq!(rows[0].voice_label.as_str(), "Default");
        assert_eq!(rows[0].voice_id.as_str(), "");

        // Nothing left to drop → the plain "Removed {name}." branch.
        assert!(!forget_removed_pack(&mut audio, "gone"));
        assert_eq!(
            remove_status(en(), "Gone Pack", true),
            "Removed Gone Pack. Assigned events fall back to the default voice."
        );
        assert_eq!(
            remove_status(en(), "Gone Pack", false),
            "Removed Gone Pack."
        );
    }

    #[test]
    fn preview_duration_is_known_only_when_every_clip_is_known() {
        let packs = [ui_pack("p", None, Some(60_000))];
        let audio = AudioSettings {
            athan_stop_after_s: 30,
            ..AudioSettings::default()
        };
        let plan = engine::plan_for_event(routing::EVENT_ATHAN, &audio, &packs).unwrap();
        assert_eq!(preview_duration_ms(&plan, &packs), Some(30_000));
        assert_eq!(
            preview_duration_ms(&PlaybackPlan::Chime, &packs),
            Some(1_600)
        );
        let unknown = [ui_pack("p", None, None)];
        let plan = engine::plan_for_event(routing::EVENT_ATHAN, &audio, &unknown).unwrap();
        assert_eq!(preview_duration_ms(&plan, &unknown), None);
    }

    #[test]
    fn debounce_is_not_due_before_the_delay() {
        let mut d = SaveDebounce::new(Duration::from_millis(800));
        let t0 = Instant::now();
        d.touch(t0);
        assert!(!d.take_if_due(t0 + Duration::from_millis(799)));
    }

    #[test]
    fn debounce_is_due_after_the_delay_and_fires_once() {
        let mut d = SaveDebounce::new(Duration::from_millis(800));
        let t0 = Instant::now();
        d.touch(t0);
        assert!(d.take_if_due(t0 + Duration::from_millis(800)));
        // Cleared: the next tick must not write again.
        assert!(!d.take_if_due(t0 + Duration::from_millis(2000)));
    }

    #[test]
    fn debounce_restarts_on_every_change() {
        let mut d = SaveDebounce::new(Duration::from_millis(800));
        let t0 = Instant::now();
        d.touch(t0);
        d.touch(t0 + Duration::from_millis(600));
        // 800 ms after the FIRST touch, but only 200 after the last.
        assert!(!d.take_if_due(t0 + Duration::from_millis(800)));
        assert!(d.take_if_due(t0 + Duration::from_millis(1400)));
    }

    #[test]
    fn debounce_cancel_supersedes_pending_save() {
        let mut d = SaveDebounce::new(Duration::from_millis(800));
        let t0 = Instant::now();
        d.touch(t0);
        d.cancel();
        assert!(!d.take_if_due(t0 + Duration::from_millis(5000)));
    }

    #[test]
    fn debounce_flush_forces_the_pending_write_once() {
        let mut d = SaveDebounce::new(Duration::from_millis(800));
        d.touch(Instant::now());
        assert!(d.flush());
        assert!(!d.flush());
        assert!(!d.take_if_due(Instant::now() + Duration::from_secs(5)));
    }

    #[test]
    fn debounce_without_changes_never_fires() {
        let mut d = SaveDebounce::new(Duration::from_millis(800));
        assert!(!d.take_if_due(Instant::now() + Duration::from_secs(60)));
    }

    #[test]
    fn debounce_pending_flag_tracks_changes_until_due() {
        let mut d = SaveDebounce::new(Duration::from_millis(800));
        let t0 = Instant::now();
        assert!(!d.is_pending());
        d.touch(t0);
        assert!(d.is_pending(), "the footer can show Saving…");
        assert!(!d.take_if_due(t0 + Duration::from_millis(100)));
        assert!(d.is_pending(), "still inside the quiet window");
        assert!(d.take_if_due(t0 + Duration::from_millis(900)));
        assert!(!d.is_pending(), "the write landed");
    }

    // ---- athkar tick refresh (Sentinel F1: idle boundary-cross + day rollover) ----

    // ---- F4 (Sentinel): unnamed mosque drafts never persist ----

    #[test]
    fn add_then_dismiss_leaves_no_persisted_unnamed_profile() {
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let id = add_mosque_draft(&mut s);
        assert_eq!(s.mosques.len(), 1, "draft visible for editing");
        assert!(
            s.storage
                .as_ref()
                .unwrap()
                .load_mosques()
                .unwrap()
                .is_empty(),
            "unnamed draft must NOT be persisted"
        );
        discard_unnamed_mosque(&mut s, &id);
        assert!(s.mosques.is_empty(), "dismiss discards the draft");
        assert!(s
            .storage
            .as_ref()
            .unwrap()
            .load_mosques()
            .unwrap()
            .is_empty());
    }

    #[test]
    fn named_profile_persists_and_survives_dismiss() {
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let id = add_mosque_draft(&mut s);
        if let Some(m) = s.mosques.iter_mut().find(|m| m.id == id) {
            m.name = "Al-Noor".into();
            if let Some(storage) = &s.storage {
                storage.save_mosque(m).unwrap();
            }
        }
        discard_unnamed_mosque(&mut s, &id);
        assert_eq!(s.mosques.len(), 1, "named profile stays");
        assert_eq!(s.storage.as_ref().unwrap().load_mosques().unwrap().len(), 1);
    }

    // ---- F4 delta (Sentinel): every mosque edit path is gated ----

    #[test]
    fn offset_edit_on_unnamed_draft_never_persists() {
        // Sentinel F4 delta: the offset stepper must not persist an
        // unnamed draft, and the edit stays live in memory.
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let id = add_mosque_draft(&mut s);
        assert!(set_mosque_offset(&mut s, &id, "fajr", 15), "edit applies");
        assert!(
            s.mosques.iter().any(|m| m.id == id && m.offsets.fajr == 15),
            "the edit is live in memory"
        );
        flush_mosque_writes(&mut s);
        assert!(
            s.storage
                .as_ref()
                .unwrap()
                .load_mosques()
                .unwrap()
                .is_empty(),
            "an unnamed draft must NOT reach storage via the offset stepper"
        );
    }

    #[test]
    fn ar_name_edit_on_unnamed_draft_never_persists() {
        // Sentinel F4 delta: an Arabic name alone does not name a
        // profile (activation keys on the EN name), so it must not
        // persist either.
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let id = add_mosque_draft(&mut s);
        assert!(
            set_mosque_name_ar(&mut s, &id, "مسجد النور"),
            "edit applies"
        );
        assert!(
            s.mosques
                .iter()
                .any(|m| m.id == id && m.name_ar == "مسجد النور"),
            "the edit is live in memory"
        );
        flush_mosque_writes(&mut s);
        assert!(
            s.storage
                .as_ref()
                .unwrap()
                .load_mosques()
                .unwrap()
                .is_empty(),
            "an unnamed draft must NOT reach storage via the Arabic name"
        );
    }

    #[test]
    fn named_profile_survives_ar_and_offset_edits() {
        // Positive control: the gate must not over-block a real profile —
        // every edit path persists once the EN name is set.
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let id = add_mosque_draft(&mut s);
        assert!(set_mosque_name(&mut s, &id, "Al-Noor"));
        assert!(set_mosque_name_ar(&mut s, &id, "مسجد النور"));
        assert!(set_mosque_offset(&mut s, &id, "fajr", 15));
        flush_mosque_writes(&mut s);
        let rows = s.storage.as_ref().unwrap().load_mosques().unwrap();
        assert_eq!(rows.len(), 1, "named profile persists");
        assert_eq!(rows[0].name, "Al-Noor");
        assert_eq!(rows[0].name_ar, "مسجد النور");
        assert_eq!(rows[0].offsets.fajr, 15);
    }

    #[test]
    fn emptying_the_name_removes_the_row_again() {
        // Sentinel invariant: unnamed never STAYS persisted — a profile
        // whose name is emptied after being saved is deleted, not saved.
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let id = add_mosque_draft(&mut s);
        assert!(set_mosque_name(&mut s, &id, "Al-Noor"));
        flush_mosque_writes(&mut s);
        assert_eq!(s.storage.as_ref().unwrap().load_mosques().unwrap().len(), 1);
        assert!(set_mosque_name(&mut s, &id, ""));
        flush_mosque_writes(&mut s);
        assert!(
            s.storage
                .as_ref()
                .unwrap()
                .load_mosques()
                .unwrap()
                .is_empty(),
            "emptying the name deletes the persisted row"
        );
    }

    #[test]
    fn legacy_unnamed_rows_are_pruned_from_storage_on_load() {
        // Sentinel F4 delta, defense in depth: a row an older build's
        // unconditional save persisted unnamed is dropped from memory AND
        // storage at load, and an active pointer at it is disarmed.
        let storage = Storage::open_in_memory().unwrap();
        let legacy = tawadu_core::mosques::MosqueProfile::new("legacy-unnamed".into());
        storage.save_mosque(&legacy).unwrap();
        let mut named = tawadu_core::mosques::MosqueProfile::new("m1".into());
        named.name = "Al-Noor".into();
        storage.save_mosque(&named).unwrap();
        assert_eq!(
            storage.load_mosques().unwrap().len(),
            2,
            "fixture: both rows persisted"
        );

        let (keep, active) = prune_unnamed_mosques(
            Some(&storage),
            storage.load_mosques().unwrap(),
            Some("legacy-unnamed".into()),
        );
        assert_eq!(keep.len(), 1, "named rows survive the prune");
        assert_eq!(keep[0].id, "m1");
        assert!(
            storage.load_mosques().unwrap().iter().all(|m| m.id == "m1"),
            "the unnamed row is deleted from storage"
        );
        assert!(active.is_none(), "active at a dropped row is disarmed");

        // Active at the NAMED row survives the prune.
        let (_, active2) = prune_unnamed_mosques(
            Some(&storage),
            storage.load_mosques().unwrap(),
            Some("m1".into()),
        );
        assert_eq!(active2.as_deref(), Some("m1"));
    }

    #[test]
    fn add_discards_the_previous_unnamed_draft() {
        // Sentinel F4 delta: Add never orphans an in-flight unnamed draft.
        // The old draft carries an AR-name marker, so the survivor being
        // FRESH proves discard+re-add even if both drafts land on the same
        // millisecond id (ids are timestamp-based).
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let a = begin_mosque_draft(&mut s, "");
        assert!(s.mosques.iter().any(|m| m.id == a), "first draft is live");
        set_mosque_name_ar(&mut s, &a, "مسجد تجريبي");
        let b = begin_mosque_draft(&mut s, &a);
        assert_eq!(s.mosques.len(), 1, "exactly one draft survives");
        assert_eq!(s.mosques[0].id, b, "the survivor is the new draft");
        assert!(
            s.mosques[0].name_ar.is_empty(),
            "the survivor is FRESH — the marked old draft was discarded"
        );
        flush_mosque_writes(&mut s);
        assert!(s
            .storage
            .as_ref()
            .unwrap()
            .load_mosques()
            .unwrap()
            .is_empty());
    }

    #[test]
    fn add_keeps_a_named_profile_and_starts_a_new_draft() {
        // The draft discard must not touch a persisted named profile.
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let a = begin_mosque_draft(&mut s, "");
        set_mosque_name(&mut s, &a, "Al-Noor");
        let b = begin_mosque_draft(&mut s, &a);
        assert!(
            s.mosques.iter().any(|m| m.name == "Al-Noor"),
            "named profile untouched"
        );
        assert!(
            s.mosques.iter().any(|m| m.id == b && !m.is_named()),
            "a fresh unnamed draft is live"
        );
        flush_mosque_writes(&mut s);
        assert_eq!(s.storage.as_ref().unwrap().load_mosques().unwrap().len(), 1);
    }

    // ---- N11: writes are debounced, decisions are not ----

    #[test]
    fn mosque_edits_are_debounced_not_per_keystroke() {
        // N11: the edit is live in memory immediately, but three edits inside
        // one pause must produce ONE write, not three.
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let id = add_mosque_draft(&mut s);
        assert!(set_mosque_name(&mut s, &id, "Al-Noor"));
        assert!(set_mosque_name(&mut s, &id, "Al-Noor Al-Jadeed"));
        assert!(set_mosque_offset(&mut s, &id, "fajr", 15));
        assert!(
            s.mosques
                .iter()
                .any(|m| m.id == id && m.name == "Al-Noor Al-Jadeed" && m.offsets.fajr == 15),
            "every edit is live in memory immediately"
        );
        assert!(
            s.storage
                .as_ref()
                .unwrap()
                .load_mosques()
                .unwrap()
                .is_empty(),
            "three edits in one pause commit nothing"
        );
        flush_mosque_writes(&mut s);
        let rows = s.storage.as_ref().unwrap().load_mosques().unwrap();
        assert_eq!(rows.len(), 1, "the pause flushes exactly one row");
        assert_eq!(rows[0].name, "Al-Noor Al-Jadeed");
        assert_eq!(rows[0].offsets.fajr, 15);
    }

    #[test]
    fn a_name_typed_then_emptied_within_the_pause_is_never_created() {
        // N11: `persist_mosque_edit` still DECIDES at flush time, so the F4
        // invariant survives the debounce — an edit that ends unnamed leaves
        // no row behind.
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        let id = add_mosque_draft(&mut s);
        assert!(set_mosque_name(&mut s, &id, "Al-Noor"));
        assert!(set_mosque_name(&mut s, &id, ""));
        flush_mosque_writes(&mut s);
        assert!(
            s.storage
                .as_ref()
                .unwrap()
                .load_mosques()
                .unwrap()
                .is_empty(),
            "unnamed never persists, even through a deferred write"
        );
    }

    /// An AppState with the real bundled corpus + an in-memory store, parked
    /// at a known context/day — the wiring-level fixture for the tick refresh.
    fn athkar_fixture(day: &str, ctx: Context, manual: bool) -> AppState {
        AppState {
            settings: Settings::default(),
            storage: Some(Storage::open_in_memory().unwrap()),
            status: String::new(),
            wake: None,
            debounce: std::cell::RefCell::new(SaveDebounce::new(Duration::from_millis(800))),
            mosque_debounce: std::cell::RefCell::new(SaveDebounce::new(Duration::from_millis(800))),
            mosque_write_pending: std::cell::RefCell::new(Vec::new()),
            library: None,
            engine: None,
            playback: Arc::new(Mutex::new(None)),
            playback_id: Arc::new(AtomicU64::new(0)),
            corpus: Some(Corpus::bundled().unwrap()),
            city_db: None,
            city_search: None,
            picker: std::cell::RefCell::new(PickerUi {
                pending_query: None,
                results: Vec::new(),
                highlight: -1,
                applied_seq: 0,
            }),
            mosques: Vec::new(),
            mosque_confirm: std::cell::RefCell::new(String::new()),
            ramadan_confirm: std::cell::RefCell::new(0),
            calendar: std::cell::RefCell::new(CalendarUi {
                anchor: Utc::now().date_naive(),
                selected: None,
            }),
            sound_event: std::cell::RefCell::new("athan".to_string()),
            i18n: i18n::I18n::load_or_empty(),
            tray_refresh: Arc::new(AtomicBool::new(false)),
            athkar: std::cell::RefCell::new(AthkarUi {
                ctx,
                loaded_ctx: Some(ctx),
                manual,
                day: day.to_string(),
                done: std::collections::HashMap::new(),
                dirty: false,
                screen: AthkarScreen::Start,
                just_completed: None,
                advance_at: None,
                reset_confirm: false,
            }),
        }
    }

    #[test]
    fn tick_refollows_the_window_boundary_while_idle() {
        // The Dhuhr Morning→AfterPrayer boundary has NO scheduler event —
        // only the 1 s tick can re-follow Auto while the app is idle.
        let state = athkar_fixture("2026-11-19", Context::Morning, false);
        let location = state.location();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 11, 19).unwrap();
        let times = prayer::compute_local(date, &location, &state.settings.config);
        let dhuhr = times.dhuhr.expect("Riyadh Dhuhr is always defined");
        let storage = state.storage.as_ref().unwrap();
        storage
            .record_athkar_repeat("morning", 27, 1, "2026-11-19", 1)
            .unwrap();
        for _ in 0..3 {
            storage
                .record_athkar_repeat("after_prayer", 25, 4, "2026-11-19", 33)
                .unwrap();
        }
        // The UI loaded the morning window's counts at startup.
        state.athkar.borrow_mut().done = storage.athkar_progress("morning", "2026-11-19").unwrap();

        // One second before the boundary: still Morning — no premature switch.
        athkar_tick(
            &state,
            &location,
            &times,
            dhuhr - chrono::Duration::seconds(1),
        );
        assert_eq!(state.athkar.borrow().ctx, Context::Morning);

        // The boundary itself, with NO user interaction: Auto re-follows and
        // the progress becomes the NEW window's persisted truth.
        athkar_tick(&state, &location, &times, dhuhr);
        let a = state.athkar.borrow();
        assert_eq!(a.ctx, Context::AfterPrayer);
        assert_eq!(a.loaded_ctx, Some(Context::AfterPrayer));
        assert_eq!(a.day, "2026-11-19");
        assert_eq!(a.done.get(&(25, 4)), Some(&3));
        assert!(
            !a.done.contains_key(&(27, 1)),
            "morning counts never leak across contexts"
        );
        assert!(a.dirty, "the view must rebuild for the new context");
    }

    #[test]
    fn tick_never_clobbers_a_manual_pick() {
        let state = athkar_fixture("2026-11-19", Context::Sleep, true);
        let location = state.location();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 11, 19).unwrap();
        let times = prayer::compute_local(date, &location, &state.settings.config);
        let dhuhr = times.dhuhr.unwrap();
        // The user picked Sleep mid-morning and is mid-count.
        state.athkar.borrow_mut().done.insert((28, 1), 2);

        athkar_tick(&state, &location, &times, dhuhr);
        {
            let a = state.athkar.borrow();
            assert_eq!(
                a.ctx,
                Context::Sleep,
                "the user's override wins over the window"
            );
            assert_eq!(
                a.done.get(&(28, 1)),
                Some(&2),
                "in-flight counts survive the tick"
            );
            assert_eq!(a.loaded_ctx, Some(Context::Sleep));
            assert!(!a.dirty, "no reload churn while the override holds");
        }

        // Tapping Auto (on_athkar_follow_window semantics) re-follows on the
        // very next tick — the override lasts only until the user re-follows.
        {
            let mut a = state.athkar.borrow_mut();
            a.manual = false;
            a.loaded_ctx = None;
        }
        athkar_tick(&state, &location, &times, dhuhr);
        let a = state.athkar.borrow();
        assert_eq!(a.ctx, Context::AfterPrayer);
        assert_eq!(a.loaded_ctx, Some(Context::AfterPrayer));
    }

    #[test]
    fn tick_rolls_the_day_over_without_interaction() {
        use chrono::TimeZone;
        let state = athkar_fixture("2026-11-19", Context::Sleep, false);
        let location = state.location();
        let storage = state.storage.as_ref().unwrap();
        // Yesterday's read is persisted AND loaded; a read already recorded
        // for the new day exists too (the user read past midnight).
        storage
            .record_athkar_repeat("sleep", 28, 1, "2026-11-19", 3)
            .unwrap();
        storage
            .record_athkar_repeat("sleep", 28, 2, "2026-11-20", 1)
            .unwrap();
        state.athkar.borrow_mut().done = storage.athkar_progress("sleep", "2026-11-19").unwrap();

        // 00:00:30 local on the 20th: still the Sleep window (Isha→Fajr spans
        // midnight), so ONLY the day changes. The tick computes the NEW day's
        // times, exactly as the wired 1 s tick does.
        let date20 = chrono::NaiveDate::from_ymd_opt(2026, 11, 20).unwrap();
        let times20 = prayer::compute_local(date20, &location, &state.settings.config);
        let just_after_midnight = location
            .timezone
            .with_ymd_and_hms(2026, 11, 20, 0, 0, 30)
            .unwrap();
        athkar_tick(
            &state,
            &location,
            &times20,
            just_after_midnight.with_timezone(&Utc),
        );

        let a = state.athkar.borrow();
        assert_eq!(
            a.ctx,
            Context::Sleep,
            "the window itself does not change at midnight"
        );
        assert_eq!(a.day, "2026-11-20");
        assert_eq!(a.loaded_ctx, Some(Context::Sleep));
        assert!(
            !a.done.contains_key(&(28, 1)),
            "yesterday's reads are never today's counts"
        );
        assert_eq!(
            a.done.get(&(28, 2)),
            Some(&1),
            "the new day's persisted truth is loaded, not a fabricated zero"
        );
        assert!(a.dirty);
    }

    #[test]
    fn tick_is_a_no_op_when_nothing_changed() {
        let state = athkar_fixture("2026-11-19", Context::Morning, false);
        let location = state.location();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 11, 19).unwrap();
        let times = prayer::compute_local(date, &location, &state.settings.config);
        let fajr = times.fajr.unwrap();
        let storage = state.storage.as_ref().unwrap();
        storage
            .record_athkar_repeat("morning", 27, 3, "2026-11-19", 1)
            .unwrap();
        state.athkar.borrow_mut().done.insert((27, 3), 1);

        // Mid-window, same day, same context: the tick must not reload or
        // mark the view dirty — no churn, and in-flight counts are untouched.
        athkar_tick(&state, &location, &times, fajr + chrono::Duration::hours(1));
        let a = state.athkar.borrow();
        assert_eq!(a.ctx, Context::Morning);
        assert_eq!(a.day, "2026-11-19");
        assert_eq!(a.done.get(&(27, 3)), Some(&1));
        assert!(!a.dirty, "an unchanged tick never rebuilds the view");
    }

    // ---- Phase 6.5: legacy iqamah migration, reminder preview, iqamah helper ----

    fn riyadh_noon_local() -> (Location, DateTime<Utc>) {
        use chrono::TimeZone;
        let location = riyadh();
        let now = location
            .timezone
            .with_ymd_and_hms(2026, 11, 19, 0, 0, 5)
            .unwrap()
            .with_timezone(&Utc);
        (location, now)
    }

    #[test]
    fn legacy_iqamah_offers_migration_without_mutating_the_blob() {
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        s.settings.iqamah.fajr = 15;
        s.settings.iqamah.isha = 20;
        let legacy = s.settings.iqamah;

        // Showing the card is derived: nothing is written and no profile exists.
        assert!(legacy_iqamah_active(&s), "the migration card is offered");
        assert_eq!(s.settings.iqamah, legacy, "offer never mutates the blob");
        assert!(s.mosques.is_empty());
        assert_eq!(s.settings.active_mosque, None);
        assert!(s
            .storage
            .as_ref()
            .unwrap()
            .load_mosques()
            .unwrap()
            .is_empty());

        // Only the explicit choice commits the legacy values as a profile.
        assert!(promote_legacy_iqamah_in_state(&mut s));
        assert!(!legacy_iqamah_active(&s), "card disappears once migrated");
        assert_eq!(s.mosques.len(), 1);
        let profile = &s.mosques[0];
        assert_eq!(profile.name, s.settings.location.name);
        assert_eq!(profile.name_ar, s.settings.location.name_ar);
        assert_eq!(profile.offsets, legacy);
        assert_eq!(
            s.settings.active_mosque.as_deref(),
            Some(profile.id.as_str())
        );
        assert_eq!(
            s.settings.iqamah, legacy,
            "legacy blob is preserved untouched as fallback"
        );
        let stored = s.storage.as_ref().unwrap().load_mosques().unwrap();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].id, profile.id);
        assert_eq!(stored[0].offsets, legacy);

        // A second activation never duplicates the profile.
        assert!(!promote_legacy_iqamah_in_state(&mut s));
        assert_eq!(s.mosques.len(), 1);
    }

    #[test]
    fn legacy_migration_is_not_offered_when_a_mosque_exists() {
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        s.settings.iqamah.fajr = 15;
        let mut existing = tawadu_core::mosques::MosqueProfile::new("m1".into());
        existing.name = "Existing".into();
        s.mosques.push(existing);

        assert!(!legacy_iqamah_active(&s));
        assert!(!promote_legacy_iqamah_in_state(&mut s));
        assert_eq!(s.mosques.len(), 1);
        assert_eq!(
            s.settings.active_mosque, None,
            "never silently activates an existing profile"
        );
    }

    #[test]
    fn reminder_preview_lists_anchor_then_pre_adhan_then_iqamah() {
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        s.settings.iqamah.fajr = 15;
        s.settings.pre_alert_minutes = 10;
        s.settings.notifications.pre_alert = true;
        s.settings.notifications.iqamah = true;
        s.settings.language = Language::English;
        s.settings.time_format = TimeFormat::Hour24;
        let (location, now) = riyadh_noon_local();
        let fajr = prayer::compute_local(
            chrono::NaiveDate::from_ymd_opt(2026, 11, 19).unwrap(),
            &location,
            &s.settings.config,
        )
        .fajr
        .expect("Fajr");

        let preview = reminder_preview(&location, &s.settings, &s.mosques, now, en());
        let first = preview.lines().next().expect("a upcoming row");
        let expected = format!(
            "{} · Athan {} · Before adhan {} · Iqamah {}",
            Prayer::Fajr.name_en(),
            hhmm(&location, fajr, TimeFormat::Hour24, false),
            hhmm(
                &location,
                fajr - chrono::Duration::minutes(10),
                TimeFormat::Hour24,
                false
            ),
            hhmm(
                &location,
                fajr + chrono::Duration::minutes(15),
                TimeFormat::Hour24,
                false
            ),
        );
        assert_eq!(first, expected, "same timeline as the scheduler");
    }

    #[test]
    fn reminder_preview_follows_format_language_and_channel_toggles() {
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        s.settings.iqamah.fajr = 15;
        s.settings.pre_alert_minutes = 10;
        s.settings.language = Language::English;
        let (location, now) = riyadh_noon_local();

        // 12-hour format reaches the preview.
        s.settings.time_format = TimeFormat::Hour12;
        let twelve = reminder_preview(&location, &s.settings, &s.mosques, now, en());
        let first = twelve.lines().next().expect("a row");
        assert!(first.contains(" AM"), "12h marker missing: {first}");

        // Arabic locale uses Arabic labels and prayer names, not Latin ones.
        s.settings.language = Language::Arabic;
        let arabic = reminder_preview(&location, &s.settings, &s.mosques, now, ar());
        let first_ar = arabic.lines().next().expect("a row");
        assert!(
            first_ar.starts_with(Prayer::Fajr.name_ar()),
            "Arabic prayer name missing: {first_ar}"
        );
        assert!(
            !first_ar.contains("Athan"),
            "Latin label leaked: {first_ar}"
        );
        assert!(
            !first_ar.contains("Before adhan"),
            "Latin label leaked: {first_ar}"
        );

        // Turning iqamah off drops its time; turning pre-alert off too hides
        // the whole preview (nothing will fire).
        s.settings.language = Language::English;
        s.settings.notifications.iqamah = false;
        let no_iqamah = reminder_preview(&location, &s.settings, &s.mosques, now, en());
        assert!(!no_iqamah.contains("Iqamah"), "got {no_iqamah}");
        assert!(no_iqamah.contains("Before adhan"), "got {no_iqamah}");

        s.settings.notifications.pre_alert = false;
        assert_eq!(
            reminder_preview(&location, &s.settings, &s.mosques, now, en()),
            ""
        );

        // Pre-alert minutes = 0 also hides the pre-adhan bit.
        s.settings.notifications.pre_alert = true;
        s.settings.pre_alert_minutes = 0;
        let no_pre = reminder_preview(&location, &s.settings, &s.mosques, now, en());
        assert!(!no_pre.contains("Before adhan"), "got {no_pre}");
    }

    #[test]
    fn iqamah_helper_names_no_offsets_legacy_or_the_active_mosque() {
        let mut s = athkar_fixture("2026-11-19", Context::Morning, false);
        s.settings.language = Language::English;
        s.settings.notifications.iqamah = true;
        let (location, now) = riyadh_noon_local();

        // Nothing set anywhere: honest empty state.
        assert_eq!(
            iqamah_helper(&location, &s.settings, &s.mosques, now, en()),
            "No offsets set"
        );

        // Legacy offsets with no mosque: say they are the legacy values and
        // show the next iqamah — never claim there is no mosque to add.
        s.settings.iqamah.fajr = 15;
        let legacy = iqamah_helper(&location, &s.settings, &s.mosques, now, en());
        assert!(
            legacy.contains("Default iqamah (saved before mosques)"),
            "got {legacy}"
        );
        assert!(legacy.contains("Fajr"), "next iqamah missing: {legacy}");
        assert!(!legacy.contains("Add your mosque"), "got {legacy}");

        // Active mosque with offsets: name it and show its next iqamah.
        let mut mosque = tawadu_core::mosques::MosqueProfile::new("m1".into());
        mosque.name = "Al-Noor".into();
        mosque.offsets.fajr = 20;
        s.mosques.push(mosque);
        s.settings.active_mosque = Some("m1".into());
        let active = iqamah_helper(&location, &s.settings, &s.mosques, now, en());
        assert!(active.contains("Uses the active mosque"), "got {active}");
        assert!(active.contains("Al-Noor"), "got {active}");
        assert!(
            !active.contains("saved before mosques"),
            "legacy label must not appear once a mosque is active: {active}"
        );
        let expected_next = next_iqamah_text(
            &location,
            &s.settings,
            &s.mosques,
            now,
            en(),
            &prayer::compute_local(
                chrono::NaiveDate::from_ymd_opt(2026, 11, 19).unwrap(),
                &location,
                &s.settings.config,
            ),
        )
        .expect("a future iqamah");
        assert!(active.contains(&expected_next), "got {active}");

        // Channel off: just the explanation, no computed state.
        s.settings.notifications.iqamah = false;
        assert_eq!(
            iqamah_helper(&location, &s.settings, &s.mosques, now, en()),
            "At the start of prayer, after the adhan."
        );
    }

    #[test]
    fn offsets_summary_is_readable_and_localized() {
        let mut mosque = tawadu_core::mosques::MosqueProfile::new("m1".into());
        mosque.name = "Al-Noor".into();
        assert_eq!(
            offsets_summary_localized(en(), &mosque),
            "",
            "all-zero summary stays empty so the UI can show No offsets set"
        );
        mosque.offsets.fajr = 15;
        mosque.offsets.dhuhr = 10;
        assert_eq!(
            offsets_summary_localized(en(), &mosque),
            "Fajr: 15 min after adhan · Dhuhr: 10 min after adhan"
        );
        let arabic = offsets_summary_localized(ar(), &mosque);
        assert!(
            arabic.starts_with(Prayer::Fajr.name_ar()),
            "Arabic prayer name missing: {arabic}"
        );
        assert!(
            !arabic.contains("Fajr") && !arabic.contains("after adhan"),
            "Latin summary leaked into Arabic: {arabic}"
        );
        assert!(arabic.contains("15"), "minutes missing: {arabic}");
    }

    #[test]
    fn home_caption_names_active_mosque_legacy_or_nothing() {
        let mut settings = Settings {
            language: Language::English,
            ..Settings::default()
        };
        let (caption, caption_ar) = home_iqamah_caption(en(), &settings, &[]);
        assert_eq!(caption, "", "no iqamah → no caption, Add action shows");
        assert_eq!(caption_ar, "");

        // Legacy offsets only: labeled, never silently reassigned.
        settings.iqamah.fajr = 15;
        let (caption, caption_ar) = home_iqamah_caption(en(), &settings, &[]);
        assert_eq!(caption, "Default iqamah (saved before mosques)");
        assert_eq!(caption_ar, "");
        let (arabic, _) = home_iqamah_caption(ar(), &settings, &[]);
        assert!(
            !arabic.contains("Default") && !arabic.is_empty(),
            "legacy caption must be Arabic, got: {arabic}"
        );

        // Active mosque wins over the legacy offsets and carries its AR run.
        let mut mosque = tawadu_core::mosques::MosqueProfile::new("m1".into());
        mosque.name = "Al-Noor".into();
        mosque.name_ar = "مسجد النور".into();
        mosque.offsets.fajr = 15;
        settings.active_mosque = Some("m1".into());
        let (caption, caption_ar) = home_iqamah_caption(en(), &settings, &[mosque]);
        assert_eq!(caption, "Al-Noor · Fajr: 15 min after adhan");
        assert_eq!(caption_ar, "مسجد النور");
    }

    // ---- Phase 6.5 phase 3: athkar session ----

    fn sleep_targets(state: &AppState) -> Vec<(u32, u32, u32)> {
        let corpus = state.corpus.as_ref().unwrap();
        athkar::ordered_items(corpus, Context::Sleep)
            .into_iter()
            .map(|(cat, item)| (cat, item.id, item.count))
            .collect()
    }

    #[test]
    fn session_counts_one_at_a_time_and_ignores_taps_during_done() {
        let state = athkar_fixture("2026-11-19", Context::Sleep, true);
        state.athkar.borrow_mut().screen = AthkarScreen::Session;
        let targets = sleep_targets(&state);
        let (cat, id, target) = targets[0];
        assert!(target > 1, "fixture expects a repeated dhikr");
        for n in 1..target {
            assert!(athkar_record_repeat(&state, cat, id));
            let a = state.athkar.borrow();
            assert_eq!(a.done.get(&(cat, id)), Some(&n));
            assert!(a.advance_at.is_none(), "not done yet at {n}/{target}");
            assert_eq!(a.screen, AthkarScreen::Session);
        }
        // Final repeat: the brief Done state starts; a rapid extra tap is ignored.
        assert!(athkar_record_repeat(&state, cat, id));
        {
            let a = state.athkar.borrow();
            assert_eq!(a.done.get(&(cat, id)), Some(&target));
            assert_eq!(a.just_completed, Some((cat, id)));
            assert!(a.advance_at.is_some());
            assert_eq!(a.screen, AthkarScreen::Session);
        }
        assert!(
            !athkar_record_repeat(&state, cat, id),
            "a tap during Done must be ignored, never over-count"
        );
        assert_eq!(state.athkar.borrow().done.get(&(cat, id)), Some(&target));
        // The Done state ends on time and the next item is the derived next incomplete.
        let due = state.athkar.borrow().advance_at.unwrap();
        let mut a = state.athkar.borrow_mut();
        assert!(athkar_auto_advance(&mut a, due));
        assert!(a.just_completed.is_none() && a.advance_at.is_none());
        let corpus = state.corpus.as_ref().unwrap();
        let next = athkar::next_incomplete(corpus, Context::Sleep, &a.done).unwrap();
        assert_eq!((next.0, next.1.id), (targets[1].0, targets[1].1));
    }

    #[test]
    fn session_completes_calmly_when_the_last_item_reaches_its_target() {
        let state = athkar_fixture("2026-11-19", Context::Sleep, true);
        let targets = sleep_targets(&state);
        {
            let mut a = state.athkar.borrow_mut();
            a.screen = AthkarScreen::Session;
            for &(cat, id, count) in &targets[..targets.len() - 1] {
                a.done.insert((cat, id), count);
            }
        }
        let (cat, id, target) = *targets.last().unwrap();
        for _ in 1..target {
            assert!(athkar_record_repeat(&state, cat, id));
            assert_eq!(state.athkar.borrow().screen, AthkarScreen::Session);
        }
        assert!(athkar_record_repeat(&state, cat, id));
        let a = state.athkar.borrow();
        assert_eq!(a.screen, AthkarScreen::Complete);
        assert!(a.just_completed.is_none() && a.advance_at.is_none());
        let corpus = state.corpus.as_ref().unwrap();
        assert!(athkar::context_complete(corpus, Context::Sleep, &a.done));
        assert!(a.dirty, "the completion screen must render");
    }

    #[test]
    fn morning_completion_does_not_complete_or_start_evening() {
        let state = athkar_fixture("2026-11-19", Context::Morning, true);
        let corpus = state.corpus.as_ref().unwrap();
        let targets: Vec<(u32, u32, u32)> = athkar::ordered_items(corpus, Context::Morning)
            .into_iter()
            .map(|(cat, item)| (cat, item.id, item.count))
            .collect();
        state.athkar.borrow_mut().screen = AthkarScreen::Session;
        for (cat, id, target) in &targets {
            for _ in 0..*target {
                // Clear the brief Done state between items like the tick does.
                {
                    let mut a = state.athkar.borrow_mut();
                    if let Some(due) = a.advance_at.take() {
                        let _ = athkar_auto_advance(&mut a, due);
                    }
                }
                assert!(athkar_record_repeat(&state, *cat, *id));
            }
        }
        assert_eq!(state.athkar.borrow().screen, AthkarScreen::Complete);

        // Switch to Evening: same category, different (empty) progress.
        {
            let mut a = state.athkar.borrow_mut();
            a.ctx = Context::Evening;
            a.screen = AthkarScreen::Session;
            athkar_reload(&state, &mut a);
        }
        let a = state.athkar.borrow();
        assert!(a.done.is_empty(), "evening started empty after morning");
        let corpus = state.corpus.as_ref().unwrap();
        let next = athkar::next_incomplete(corpus, Context::Evening, &a.done).unwrap();
        assert_eq!(next.1.id, corpus.category(27).unwrap().items[0].id);
    }

    #[test]
    fn athkar_repeat_ignores_unknown_items_and_missing_storage() {
        let state = athkar_fixture("2026-11-19", Context::Sleep, true);
        assert!(!athkar_record_repeat(&state, 27, 999));
        assert!(state.athkar.borrow().done.is_empty());

        let mut no_storage = athkar_fixture("2026-11-19", Context::Sleep, true);
        no_storage.storage = None;
        let (cat, id, _) = sleep_targets(&no_storage)[0];
        assert!(!athkar_record_repeat(&no_storage, cat, id));
        assert!(no_storage.athkar.borrow().done.is_empty());
    }

    #[test]
    fn summary_cards_report_independent_context_progress() {
        let state = athkar_fixture("2026-11-19", Context::Morning, false);
        let corpus = state.corpus.as_ref().unwrap();
        let cards = {
            let a = state.athkar.borrow();
            athkar_context_cards(&state, corpus, a.ctx, &a.done, &a.day)
        };
        assert_eq!(cards.len(), 4);
        assert!(cards.iter().all(|c| !c.complete && !c.has_progress));
        assert_eq!(
            cards.iter().filter(|c| c.active).count(),
            1,
            "exactly the current context is marked active"
        );

        // Complete the Sleep set in today's storage; only Sleep moves.
        for (cat, item) in athkar::ordered_items(corpus, Context::Sleep) {
            for _ in 0..item.count {
                state
                    .storage
                    .as_ref()
                    .unwrap()
                    .record_athkar_repeat("sleep", cat, item.id, "2026-11-19", item.count)
                    .unwrap();
            }
        }
        let cards = {
            let a = state.athkar.borrow();
            athkar_context_cards(&state, corpus, a.ctx, &a.done, &a.day)
        };
        let sleep = cards.iter().find(|c| c.key.as_str() == "sleep").unwrap();
        assert!(sleep.complete && sleep.has_progress);
        let morning = cards.iter().find(|c| c.key.as_str() == "morning").unwrap();
        assert!(!morning.complete && !morning.has_progress);
        assert_eq!(cards.iter().filter(|c| c.complete).count(), 1);
    }

    // ---- Phase 6.5 phase 4: sound master-detail ----

    #[test]
    fn sound_event_rows_mark_exactly_the_selected_event() {
        let packs = [ui_pack("p", None, Some(1000))];
        let audio = AudioSettings::default();
        let rows = sound_event_rows(en(), &packs, &audio, "athkar");
        assert_eq!(rows.len(), 4);
        assert_eq!(rows.iter().filter(|r| r.selected).count(), 1);
        assert!(
            rows.iter()
                .find(|r| r.kind.as_str() == "athkar")
                .unwrap()
                .selected
        );
        // Unknown selection → nothing selected (the page clamps to Adhan in apply_audio).
        let rows = sound_event_rows(en(), &packs, &audio, "nope");
        assert_eq!(rows.iter().filter(|r| r.selected).count(), 0);
    }

    #[test]
    fn sound_voice_options_first_row_is_default_or_builtin_chime() {
        let packs = [
            ui_pack("a", Some("حزمة ألف"), Some(1000)),
            ui_pack("b", None, Some(2000)),
        ];
        let audio = AudioSettings::default();

        // Adhan: Default — pack default is first and selected.
        let opts = sound_voice_options(en(), &packs, &audio, routing::EVENT_ATHAN);
        assert_eq!(opts.len(), 3);
        assert!(opts[0].is_default && opts[0].selected);
        assert_eq!(opts[0].label.as_str(), "Default — pack default");
        assert_eq!(opts[0].id.as_str(), "");
        assert!(!opts[1].selected && !opts[2].selected);
        assert_eq!(opts[1].detail.as_str(), "A Reciter");
        assert_eq!(opts[1].label_ar.as_str(), "حزمة ألف");

        // Iqamah: the first row IS the built-in chime and it is selected.
        let opts = sound_voice_options(en(), &packs, &audio, routing::EVENT_IQAMAH);
        assert!(opts[0].is_default && opts[0].selected);
        assert_eq!(opts[0].label.as_str(), "Built-in chime");
        assert_eq!(opts[0].label_ar.as_str(), "النغمة المدمجة");

        // Explicit iqamah pack moves the selection (and only that row).
        let mut audio = audio;
        set_event_voice(&mut audio, routing::EVENT_IQAMAH, "b");
        let opts = sound_voice_options(en(), &packs, &audio, routing::EVENT_IQAMAH);
        assert!(!opts[0].selected);
        assert!(opts.iter().find(|o| o.id.as_str() == "b").unwrap().selected);
        assert_eq!(opts.iter().filter(|o| o.selected).count(), 1);

        // A removed pack falls back to the Default row, honestly.
        let mut audio = AudioSettings::default();
        set_event_voice(&mut audio, routing::EVENT_ATHAN, "gone");
        let opts = sound_voice_options(en(), &packs, &audio, routing::EVENT_ATHAN);
        assert!(opts[0].selected, "removed pack → Default selected");
        assert_eq!(opts.iter().filter(|o| o.selected).count(), 1);
    }

    #[test]
    fn sound_warning_warns_only_when_athkar_has_no_clips() {
        let packs = [ui_pack("p", None, Some(1000))]; // primary sequence only
        let audio = AudioSettings::default();
        // Athkar cannot be voiced by this pack → the honest warning.
        assert!(routing::resolve_voice(routing::EVENT_ATHKAR, &audio, &packs).is_none());
        assert_eq!(
            sound_warning(en(), &packs, &audio, routing::EVENT_ATHKAR),
            "This pack has no athkar clips. Choose a pack that does."
        );
        assert!(sound_resolved_voice(en(), &packs, &audio, routing::EVENT_ATHKAR).2);
        // Other events are not warned about athkar clips.
        assert_eq!(
            sound_warning(en(), &packs, &audio, routing::EVENT_ATHAN),
            ""
        );
        // No packs at all is the empty state, not the no-clips warning.
        let none: [InstalledPack; 0] = [];
        assert_eq!(
            sound_warning(en(), &none, &audio, routing::EVENT_ATHKAR),
            ""
        );
        let (label, _, silent) = sound_resolved_voice(en(), &none, &audio, routing::EVENT_ATHKAR);
        assert!(silent && label.is_empty());
    }

    #[test]
    fn selecting_default_never_touches_volume_trim_or_mode() {
        let mut audio = AudioSettings {
            athan_stop_after_s: 30,
            ..AudioSettings::default()
        };
        set_event_voice(&mut audio, routing::EVENT_ATHAN, "p");
        audio
            .event_voices
            .get_mut(routing::EVENT_ATHAN)
            .unwrap()
            .mode_override = Some(PlaybackMode::Shuffle);
        let before_trim = audio.athan_stop_after_s;
        let before_mode = audio
            .event_voices
            .get(routing::EVENT_ATHAN)
            .unwrap()
            .mode_override;

        // Pick Default (empty id).
        set_event_voice(&mut audio, routing::EVENT_ATHAN, "");
        assert_eq!(
            audio.event_voices.get(routing::EVENT_ATHAN).unwrap().pack,
            None
        );
        assert_eq!(audio.athan_stop_after_s, before_trim, "trim unchanged");
        assert_eq!(
            audio
                .event_voices
                .get(routing::EVENT_ATHAN)
                .unwrap()
                .mode_override,
            before_mode,
            "mode override unchanged"
        );
        assert!(routing::has_mode_override(routing::EVENT_ATHAN, &audio));

        // Selecting a pack likewise leaves trim/mode alone.
        set_event_voice(&mut audio, routing::EVENT_ATHAN, "other");
        assert_eq!(audio.athan_stop_after_s, before_trim);
        assert_eq!(
            audio
                .event_voices
                .get(routing::EVENT_ATHAN)
                .unwrap()
                .mode_override,
            before_mode
        );
    }

    #[test]
    fn resolved_voice_names_the_builtin_chime_and_the_pack() {
        let packs = [ui_pack("p", Some("حزمة"), Some(1000))];
        let audio = AudioSettings::default();
        let (label, _, silent) = sound_resolved_voice(en(), &packs, &audio, routing::EVENT_IQAMAH);
        assert!(!silent);
        assert_eq!(label, "Built-in chime");
        let (label, label_ar, silent) =
            sound_resolved_voice(en(), &packs, &audio, routing::EVENT_ATHAN);
        assert!(!silent);
        assert_eq!(label, "p");
        assert_eq!(label_ar, "حزمة");
    }
}
