//! Settings surface renderers (settings, audio band, credits) and audio row builders.

use crate::*;

pub(crate) fn option_list(pairs: &[(&str, &str)]) -> Vec<OptionRow> {
    pairs
        .iter()
        .map(|(value, label)| OptionRow {
            value: (*value).into(),
            label: (*label).into(),
        })
        .collect()
}

pub(crate) fn method_rows() -> (Vec<MethodRow>, Vec<MethodRow>) {
    let all: Vec<MethodRow> = METHODS
        .iter()
        .map(|(key, label, label_ar)| MethodRow {
            key: (*key).into(),
            label: (*label).into(),
            label_ar: (*label_ar).into(),
        })
        .collect();
    let half = all.len() / 2;
    (all[..half].to_vec(), all[half..].to_vec())
}

pub(crate) fn apply_settings(ui: &MainWindow, state: &AppState) {
    let settings = &state.settings;
    let location = state.location();

    ui.set_settings_location_name(location.name.clone().into());
    ui.set_settings_location_name_ar(location.name_ar.clone().into());

    let n = &settings.notifications;
    ui.set_notif_pre_alert(n.pre_alert);
    ui.set_notif_athan(n.athan);
    ui.set_notif_iqamah(n.iqamah);
    ui.set_notif_athkar(n.athkar);
    ui.set_notif_system(n.system);
    ui.set_quiet_hours_enabled(n.quiet_hours_enabled);
    ui.set_start_at_login(settings.start_at_login);
    ui.set_quiet_from(
        format_time(
            n.quiet_from,
            settings.time_format,
            settings.language == Language::Arabic,
        )
        .into(),
    );
    ui.set_quiet_to(
        format_time(
            n.quiet_to,
            settings.time_format,
            settings.language == Language::Arabic,
        )
        .into(),
    );
    ui.set_location_query(location.name.clone().into());
    ui.set_settings_location_tz(state.settings.location.timezone.clone().into());
    refresh_mosques_ui(ui, state);

    // Phase 5 §5.1: rule rows with Quill's verified descriptions (verbatim).
    ui.set_high_lat_rules(ModelRc::new(VecModel::from(vec![
        RuleOption {
            key: "middle_of_the_night".into(),
            label: "Middle of the night".into(),
            label_ar: "منتصف الليل".into(),
            desc: "Sets Fajr half the night before sunrise and Isha half the night after sunset, when the sun never reaches the twilight angle.".into(),
            desc_ar: "يقدّر الفجر قبل الشروق بنصف الليل، والعشاء بعد الغروب بنصف الليل، عندما لا تصل الشمس إلى زاوية الشفق.".into(),
        },
        RuleOption {
            key: "seventh_of_the_night".into(),
            label: "Seventh of the night".into(),
            label_ar: "سُبع الليل".into(),
            desc: "Sets Fajr one seventh of the night before sunrise and Isha one seventh of the night after sunset, when the sun never reaches the twilight angle.".into(),
            desc_ar: "يقدّر الفجر قبل الشروق بسُبع الليل، والعشاء بعد الغروب بسُبع الليل، عندما لا تصل الشمس إلى زاوية الشفق.".into(),
        },
        RuleOption {
            key: "twilight_angle".into(),
            label: "Twilight angle".into(),
            label_ar: "زاوية الشفق".into(),
            desc: "Places Fajr and Isha at a fraction of the night set by the method's twilight angles, when the sun never reaches those angles.".into(),
            desc_ar: "يضع الفجر والعشاء عند جزء من الليل تحدده زوايا الشفق للطريقة المختارة، عندما لا تصل الشمس إلى تلك الزوايا.".into(),
        },
    ])));
    ui.set_selected_high_lat_rule(
        match state.settings.config.high_latitude_rule {
            HighLatitudeRule::MiddleOfTheNight => "middle_of_the_night",
            HighLatitudeRule::SeventhOfTheNight => "seventh_of_the_night",
            HighLatitudeRule::TwilightAngle => "twilight_angle",
        }
        .into(),
    );

    // Phase 5 §5.4: fine-tune steppers + the never-invisible adjustment summary.
    let adj = &state.settings.config.adjustments;
    ui.set_fine_tune(ModelRc::new(VecModel::from(vec![
        adj.fajr as i32,
        adj.dhuhr as i32,
        adj.asr as i32,
        adj.maghrib as i32,
        adj.isha as i32,
    ])));
    let parts: Vec<String> = [
        ("Fajr", adj.fajr),
        ("Dhuhr", adj.dhuhr),
        ("Asr", adj.asr),
        ("Maghrib", adj.maghrib),
        ("Isha", adj.isha),
    ]
    .iter()
    .filter(|(_, v)| *v != 0)
    .map(|(n, v)| {
        let name = prayer_name_for_label(&state.i18n, n);
        let abs_v = v.abs();
        let unit = match state.i18n.locale() {
            i18n::Locale::Arabic => match i18n::plural_category(i18n::Locale::Arabic, abs_v) {
                "one" => "دقيقة",
                "two" => "دقيقتان",
                "few" => "دقائق",
                "many" => "دقيقةً",
                _ => "دقيقة",
            },
            _ => "min",
        };
        let sign = if *v > 0 { "+" } else { "-" };
        format!("{name} {sign}{abs_v} {unit}")
    })
    .collect();
    ui.set_fine_tune_summary(parts.join(" · ").into());

    // "How computed" expander: engine values only (Prism §5.4). Labels come
    // from the catalog (phase5-settings-computed-*); values stay Latin per
    // the doc (method names, madhab, adjustments are engine values — the
    // catalog supplies the template and the labels, never the arithmetic).
    let method_label = match state.settings.config.method {
        Method::MuslimWorldLeague => "Muslim World League".to_string(),
        Method::Egyptian => "Egyptian".to_string(),
        Method::Karachi => "Karachi".to_string(),
        Method::UmmAlQura => "Umm al-Qura".to_string(),
        Method::Dubai => "Dubai".to_string(),
        Method::MoonsightingCommittee => "Moonsighting Committee".to_string(),
        Method::NorthAmerica => "North America".to_string(),
        Method::Kuwait => "Kuwait".to_string(),
        Method::Qatar => "Qatar".to_string(),
        Method::Singapore => "Singapore".to_string(),
        Method::Tehran => "Tehran".to_string(),
        Method::Turkey => "Turkey".to_string(),
        Method::Custom { .. } => state
            .i18n
            .tr("phase5-settings-computed-custom", None)
            .unwrap_or_else(|| "Custom angles".to_string()),
    };
    let rule_label = match state.settings.config.high_latitude_rule {
        HighLatitudeRule::MiddleOfTheNight => state
            .i18n
            .tr("phase5-highlat-rule-middle", None)
            .unwrap_or_else(|| "Middle of the night".to_string()),
        HighLatitudeRule::SeventhOfTheNight => state
            .i18n
            .tr("phase5-highlat-rule-seventh", None)
            .unwrap_or_else(|| "Seventh of the night".to_string()),
        HighLatitudeRule::TwilightAngle => state
            .i18n
            .tr("phase5-highlat-rule-angle", None)
            .unwrap_or_else(|| "Twilight angle".to_string()),
    };
    let rounding_label = match state.settings.config.rounding {
        Rounding::Nearest => state
            .i18n
            .tr("phase5-settings-computed-rounding-nearest", None)
            .unwrap_or_else(|| "nearest minute".to_string()),
        Rounding::Up => state
            .i18n
            .tr("phase5-settings-computed-rounding-up", None)
            .unwrap_or_else(|| "up to the minute".to_string()),
        Rounding::None => state
            .i18n
            .tr("phase5-settings-computed-rounding-exact", None)
            .unwrap_or_else(|| "exact".to_string()),
    };
    let madhab_label = match state.settings.config.madhab {
        Madhab::Shafi => "Shafi",
        Madhab::Hanafi => "Hanafi",
    };
    let l_method = state
        .i18n
        .tr("phase5-settings-computed-method", None)
        .unwrap_or_else(|| "Method".to_string());
    let l_madhab = state
        .i18n
        .tr("phase5-settings-computed-madhab", None)
        .unwrap_or_else(|| "Madhab".to_string());
    let l_rule = state
        .i18n
        .tr("phase5-settings-computed-rule", None)
        .unwrap_or_else(|| "High-latitude rule".to_string());
    let l_rounding = state
        .i18n
        .tr("phase5-settings-computed-rounding", None)
        .unwrap_or_else(|| "Rounding".to_string());
    let l_adjustments = state
        .i18n
        .tr("phase5-settings-computed-adjustments", None)
        .unwrap_or_else(|| "Adjustments".to_string());
    let mut summary = format!("{l_method}: {method_label} · {l_madhab}: {madhab_label} · {l_rule}: {rule_label} · {l_rounding}: {rounding_label}");
    if let Some(interval) = state.settings.config.isha_interval {
        let mut args = fluent::FluentArgs::new();
        args.set("minutes", i18n::number_value(interval as i64));
        let interval_text = state
            .i18n
            .tr("phase5-settings-computed-isha-interval", Some(&args))
            .unwrap_or_else(|| format!("{interval} min after Maghrib"));
        summary.push_str(&format!(" · {interval_text}"));
    }
    if !parts.is_empty() {
        summary.push_str(&format!(" · {l_adjustments}: {}", parts.join(", ")));
    }
    ui.set_computed_summary(summary.into());
    ui.set_city_results(ModelRc::new(VecModel::from(Vec::<CityRow>::new())));

    let (left, right) = method_rows();
    ui.set_methods_left(ModelRc::new(VecModel::from(left)));
    ui.set_methods_right(ModelRc::new(VecModel::from(right)));

    ui.set_selected_method(serde_key(&settings.config.method).into());
    ui.set_madhab_options(ModelRc::new(VecModel::from(option_list(&[
        ("shafi", "Shafi"),
        ("hanafi", "Hanafi"),
    ]))));
    ui.set_selected_madhab(
        match settings.config.madhab {
            Madhab::Shafi => "shafi",
            Madhab::Hanafi => "hanafi",
        }
        .into(),
    );
    ui.set_high_latitude_options(ModelRc::new(VecModel::from(option_list(&[
        ("middle_of_the_night", "Middle of night"),
        ("seventh_of_the_night", "Seventh of night"),
        ("twilight_angle", "Twilight angle"),
    ]))));
    ui.set_selected_high_latitude(
        match settings.config.high_latitude_rule {
            HighLatitudeRule::MiddleOfTheNight => "middle_of_the_night",
            HighLatitudeRule::SeventhOfTheNight => "seventh_of_the_night",
            HighLatitudeRule::TwilightAngle => "twilight_angle",
        }
        .into(),
    );
    ui.set_rounding_options(ModelRc::new(VecModel::from(option_list(&[
        ("nearest", "Nearest minute"),
        ("up", "Up"),
        ("none", "Seconds"),
    ]))));
    ui.set_selected_rounding(
        match settings.config.rounding {
            Rounding::Nearest => "nearest",
            Rounding::Up => "up",
            Rounding::None => "none",
        }
        .into(),
    );
    ui.set_theme_options(ModelRc::new(VecModel::from(option_list(&[
        ("plaster", "Plaster"),
        ("ink", "Ink"),
        ("ramadan", "Ramadan"),
    ]))));
    ui.set_selected_theme(
        match effective_theme(settings) {
            Theme::Plaster => "plaster",
            Theme::Ink => "ink",
            Theme::Ramadan => "ramadan",
        }
        .into(),
    );
    ui.set_language_options(ModelRc::new(VecModel::from(option_list(&[
        ("arabic", "العربية"),
        ("english", "English"),
    ]))));
    ui.set_selected_language(
        match settings.language {
            Language::Arabic => "arabic",
            Language::English => "english",
        }
        .into(),
    );
    ui.set_time_format_options(ModelRc::new(VecModel::from(vec![
        OptionRow {
            value: "24".into(),
            label: state
                .i18n
                .tr("phase5-time-24h", None)
                .unwrap_or_else(|| "24-hour".to_string())
                .into(),
        },
        OptionRow {
            value: "12".into(),
            label: state
                .i18n
                .tr("phase5-time-12h", None)
                .unwrap_or_else(|| "12-hour".to_string())
                .into(),
        },
    ])));
    ui.set_selected_time_format(
        match settings.time_format {
            TimeFormat::Hour24 => "24",
            TimeFormat::Hour12 => "12",
        }
        .into(),
    );

    ui.set_pre_alert_minutes(settings.pre_alert_minutes as i32);

    ui.set_status_message(state.status.clone().into());
    apply_audio(ui, state);
}

/// Push the audio state into the AUDIO band. Lock order: AppState (held by
/// the caller) THEN library — the same order the scheduler uses.
pub(crate) fn apply_audio(ui: &MainWindow, state: &AppState) {
    let Some(library) = &state.library else {
        return;
    };
    let lib = library.lock().unwrap();
    let audio = &state.settings.audio;
    ui.set_audio_packs(ModelRc::new(VecModel::from(pack_rows(
        lib.packs(),
        audio.default_pack.as_deref(),
    ))));
    ui.set_audio_voices(ModelRc::new(VecModel::from(voice_options(
        &state.i18n,
        lib.packs(),
        false,
    ))));
    ui.set_chime_voices(ModelRc::new(VecModel::from(voice_options(
        &state.i18n,
        lib.packs(),
        true,
    ))));
    ui.set_event_voices(ModelRc::new(VecModel::from(event_voice_rows(
        &state.i18n,
        lib.packs(),
        audio,
    ))));
    ui.set_audio_volume((state.settings.athan_volume * 100.0).round() as i32);
    ui.set_athan_stop_after_s(audio.athan_stop_after_s as i32);
    if audio.athan_stop_after_s == 0 {
        // The stepper's zero label carries the "no trim" copy.
        ui.set_trim_unit(SharedString::new());
        ui.set_trim_unit_ar(SharedString::new());
    } else {
        let (unit, unit_ar) = trim_unit_words(audio.athan_stop_after_s);
        ui.set_trim_unit(unit.into());
        ui.set_trim_unit_ar(unit_ar.into());
    }

    // ---- Sound page master-detail (Phase 6.5 phase 4) ----
    // The selected event is UI state only; unknown/missing → Adhan.
    let selected = {
        let current = state.sound_event.borrow().clone();
        if matches!(current.as_str(), "athan" | "iqamah" | "athkar" | "chime") {
            current
        } else {
            "athan".to_string()
        }
    };
    ui.set_sound_event(selected.as_str().into());
    let rows = sound_event_rows(&state.i18n, lib.packs(), audio, &selected);
    let detail = rows
        .iter()
        .find(|row| row.kind.as_str() == selected)
        .map(|row| (row.label.clone(), row.mode.clone()))
        .unwrap_or_default();
    ui.set_sound_detail_title(detail.0);
    ui.set_sound_mode(detail.1);
    ui.set_sound_has_override(routing::has_mode_override(&selected, audio));
    ui.set_sound_warning(sound_warning(&state.i18n, lib.packs(), audio, &selected).into());
    let (voice_en, voice_ar, silent) =
        sound_resolved_voice(&state.i18n, lib.packs(), audio, &selected);
    ui.set_sound_voice_label(voice_en.into());
    ui.set_sound_voice_label_ar(voice_ar.into());
    ui.set_sound_silent(silent);
    ui.set_sound_voices(ModelRc::new(VecModel::from(sound_voice_options(
        &state.i18n,
        lib.packs(),
        audio,
        &selected,
    ))));
    ui.set_sound_events(ModelRc::new(VecModel::from(rows)));
}

/// The credits page: one card per installed pack with the EXACT licence
/// file text, plus the font and library entries from docs/attribution.md.
pub(crate) fn apply_credits(ui: &MainWindow, state: &AppState) {
    let packs: Vec<CreditPack> = match &state.library {
        Some(library) => {
            let lib = library.lock().unwrap();
            lib.packs()
                .iter()
                .map(|pack| {
                    let dir = lib.pack_dir(&pack.id).join("licenses");
                    let mut license_text = String::new();
                    if let Ok(entries) = std::fs::read_dir(&dir) {
                        let mut files: Vec<_> = entries
                            .flatten()
                            .map(|entry| entry.path())
                            .filter(|path| path.is_file())
                            .collect();
                        files.sort();
                        for path in files {
                            if let Ok(text) = std::fs::read_to_string(&path) {
                                if !license_text.is_empty() {
                                    license_text.push_str("\n\n");
                                }
                                license_text.push_str(text.trim_end());
                            }
                        }
                    }
                    CreditPack {
                        name: pack.manifest.name.clone().into(),
                        name_ar: pack.manifest.name_ar.clone().unwrap_or_default().into(),
                        reciter: pack.manifest.reciter.clone().into(),
                        source: pack.manifest.source_url.clone().into(),
                        license: pack.manifest.license.clone().into(),
                        attribution: pack.manifest.attribution.clone().into(),
                        license_text: license_text.into(),
                    }
                })
                .collect()
        }
        None => Vec::new(),
    };
    ui.set_credit_packs(ModelRc::new(VecModel::from(packs)));
    ui.set_credit_fonts(ModelRc::new(VecModel::from(vec![
        CreditRow {
            name: "IBM Plex Sans".into(),
            license: "SIL OFL 1.1".into(),
            role: "Latin UI".into(),
        },
        CreditRow {
            name: "IBM Plex Sans Arabic".into(),
            license: "SIL OFL 1.1".into(),
            role: "Arabic UI".into(),
        },
        CreditRow {
            name: "Amiri".into(),
            license: "SIL OFL 1.1".into(),
            role: "Scripture / athkar display".into(),
        },
    ])));
    ui.set_credit_libs(ModelRc::new(VecModel::from(vec![
        CreditRow {
            name: "auto-launch".into(),
            license: "MIT".into(),
            role: "Opt-in start-at-login".into(),
        },
        CreditRow {
            name: "windows-registry".into(),
            license: "MIT OR Apache-2.0".into(),
            role: "Windows Run-key detection".into(),
        },
        CreditRow {
            name: "tray-icon".into(),
            license: "MIT OR Apache-2.0".into(),
            role: "System tray icon".into(),
        },
        CreditRow {
            name: "muda".into(),
            license: "Apache-2.0 OR MIT".into(),
            role: "Tray/app menus".into(),
        },
        CreditRow {
            name: "Hisn al-Muslim · Islamic-Pro-azkar-API".into(),
            license: "MIT".into(),
            role: "Athkar text corpus (pinned d793023e)".into(),
        },
        CreditRow {
            name: "GeoNames Gazetteer · cities1000".into(),
            license: "CC BY 4.0".into(),
            role: "City database (derived; geonames.org, Unxos GmbH)".into(),
        },
        CreditRow {
            name: "ksni".into(),
            license: "Unlicense".into(),
            role: "Linux StatusNotifier tray".into(),
        },
        CreditRow {
            name: "zbus".into(),
            license: "MIT".into(),
            role: "SNI watcher probe (Linux)".into(),
        },
        CreditRow {
            name: "windows".into(),
            license: "MIT OR Apache-2.0".into(),
            role: "AUMID + restore event (Windows)".into(),
        },
        CreditRow {
            name: "single-instance".into(),
            license: "MIT".into(),
            role: "Single-instance lock".into(),
        },
        CreditRow {
            name: "rodio".into(),
            license: "MIT OR Apache-2.0".into(),
            role: "Audio playback".into(),
        },
        CreditRow {
            name: "symphonia".into(),
            license: "MPL-2.0".into(),
            role: "Audio decoding".into(),
        },
        CreditRow {
            name: "hound".into(),
            license: "Apache-2.0".into(),
            role: "WAV render cache".into(),
        },
        CreditRow {
            name: "zip".into(),
            license: "MIT".into(),
            role: ".tawadupack import".into(),
        },
        CreditRow {
            name: "sha2".into(),
            license: "MIT OR Apache-2.0".into(),
            role: "Checksum verification".into(),
        },
        CreditRow {
            name: "rfd".into(),
            license: "MIT".into(),
            role: "Native file pickers".into(),
        },
    ])));
    ui.set_code_license("MIT".into());
}

/// Splits the ftl value around its `{$name}` placeholder by rendering it with a
/// sentinel name, then stripping the sentinel back out. Produces the (prefix,
/// suffix) pair the Slint audio-message runs need so each script gets its own
/// run — one script per run (no mixed Latin/Arabic in a single run).
pub(crate) fn split_arg_around_name(
    catalog: &i18n::I18n,
    key: &str,
    name: &str,
) -> (String, String) {
    // Unprintable sentinels: cannot collide with real pack names.
    const SENTINEL: &str = "\u{E000}__NAME__\u{E001}";
    let mut args = fluent::FluentArgs::new();
    args.set("name", SENTINEL);
    let rendered = catalog
        .tr(key, Some(&args))
        .unwrap_or_else(|| format!("\u{201C}{name}\u{201D} was added."));
    match rendered.find(SENTINEL) {
        Some(start) => {
            let end = start + SENTINEL.len();
            let prefix = rendered[..start].trim().to_string();
            let suffix = rendered[end..].trim().to_string();
            (prefix, suffix)
        }
        None => (rendered, String::new()),
    }
}

/// Import on a background thread: the picker AND the validation/probe/copy
/// never block the UI. Results return through the event loop.
pub(crate) fn spawn_import(
    state: Arc<Mutex<AppState>>,
    weak: slint::Weak<MainWindow>,
    folder: bool,
) {
    std::thread::spawn(move || {
        let picked = if folder {
            rfd::FileDialog::new().pick_folder()
        } else {
            rfd::FileDialog::new()
                .add_filter("Tawadu voice pack", &["tawadupack"])
                .pick_file()
        };
        let Some(path) = picked else {
            // Quill audio-import-cancelled — catalog in both locales.
            let i18n = state_lock(&state).i18n.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    let msg = i18n
                        .tr("audio-import-cancelled", None)
                        .unwrap_or_else(|| "Import cancelled.".to_string());
                    ui.set_audio_message(msg.clone().into());
                    ui.set_audio_message_ar(msg.into());
                    ui.set_audio_message_arg(SharedString::new());
                    ui.set_audio_message_ar_after(SharedString::new());
                }
            });
            return;
        };
        // Clone the library handle OUT of the state lock: the import's IO
        // and probing must not hold the AppState mutex.
        let library = state_lock(&state).library.clone();
        let result = library.map(|library| library.lock().unwrap().import(&path));
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let mut state = state_lock(&state);
            match result {
                Some(Ok(pack)) => {
                    {
                        let mut args = fluent::FluentArgs::new();
                        args.set("name", pack.manifest.name.as_str());
                        state.status = state
                            .i18n
                            .tr("phase5-home-added-pack", Some(&args))
                            .unwrap_or_else(|| format!("Added pack: {}", pack.manifest.name));
                    }
                    state.changed();
                    apply_audio(&ui, &state);
                    ui.set_status_message(state.status.clone().into());
                    // Quill audio-import-success: EN in one run; AR split
                    // around the name so Arabic and Latin each get their own
                    // run (one script per run). The sentinel name renders
                    // inside the ftl value, then is stripped back out.
                    let mut args = fluent::FluentArgs::new();
                    args.set("name", pack.manifest.name.as_str());
                    let en = state
                        .i18n
                        .tr("audio-import-success", Some(&args))
                        .unwrap_or_else(|| {
                            format!("\u{201C}{}\u{201D} was added.", pack.manifest.name)
                        });
                    let (ar_prefix, ar_suffix) = split_arg_around_name(
                        &state.i18n,
                        "audio-import-success",
                        pack.manifest.name.as_str(),
                    );
                    ui.set_audio_message(en.into());
                    ui.set_audio_message_ar(ar_prefix.into());
                    ui.set_audio_message_arg(pack.manifest.name.clone().into());
                    ui.set_audio_message_ar_after(ar_suffix.into());
                }
                Some(Err(error)) => {
                    // The validator's exact reason, Arabic pre-split so the
                    // offending path renders as its own run (Quill §2).
                    let message = error.message();
                    ui.set_audio_message(message.body_en.into());
                    ui.set_audio_message_ar(message.body_ar_before.into());
                    ui.set_audio_message_arg(message.arg.into());
                    ui.set_audio_message_ar_after(message.body_ar_after.into());
                }
                None => {}
            }
        });
    });
}

/// The serde key for a method, for highlighting the current row.
pub(crate) fn serde_key(method: &Method) -> String {
    serde_json::to_value(method)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

// ---- audio UI row builders (pure; the Slint surface only renders these) ----

/// Quill's `audio-trim-seconds` plural (CLDR Arabic categories), as two
/// separate runs — the numeral stays in the stepper, never in the word.
pub(crate) fn trim_unit_words(n: u32) -> (&'static str, &'static str) {
    let en = if n == 1 { "second" } else { "seconds" };
    let ar = match n {
        1 => "ثانية",
        2 => "ثانيتان",
        _ => {
            let hundred = n % 100;
            if (3..=10).contains(&hundred) {
                "ثوانٍ" // few
            } else if (11..=99).contains(&hundred) {
                "ثانيةً" // many
            } else {
                "ثانية" // zero / other
            }
        }
    };
    (en, ar)
}

/// Pack cards: probed duration (unknown → "" → غير متاح), the selected
/// (default) pack, Arabic name only when the manifest actually carries one.
pub(crate) fn pack_rows(packs: &[InstalledPack], default_pack: Option<&str>) -> Vec<PackRow> {
    let selected = default_pack
        .filter(|id| packs.iter().any(|pack| pack.id == *id))
        .or_else(|| packs.first().map(|pack| pack.id.as_str()));
    packs
        .iter()
        .map(|pack| PackRow {
            id: pack.id.clone().into(),
            name: pack.manifest.name.clone().into(),
            name_ar: pack.manifest.name_ar.clone().unwrap_or_default().into(),
            reciter: pack.manifest.reciter.clone().into(),
            license: pack.manifest.license.clone().into(),
            duration: routing::pack_duration_ms(pack)
                .map(routing::format_duration_ms)
                .unwrap_or_default()
                .into(),
            is_bundled: pack.bundled,
            is_selected: selected == Some(pack.id.as_str()),
        })
        .collect()
}

/// The voice picker options: Default first, then every installed pack.
/// The built-in chime appears in the chime and iqamah pickers. An Arabic label
/// never carries Latin text — absent name_ar means an empty Arabic run.
pub(crate) fn voice_options(
    catalog: &i18n::I18n,
    packs: &[InstalledPack],
    include_builtin_chime: bool,
) -> Vec<VoiceOption> {
    let (default_en, default_ar) = catalog
        .tr_both("audio-voice-default", None)
        .unwrap_or_else(|| ("Default".to_string(), "الافتراضي".to_string()));
    let mut options = vec![VoiceOption {
        id: SharedString::new(),
        label: default_en.into(),
        label_ar: default_ar.into(),
        pack_name: SharedString::new(),
    }];
    if include_builtin_chime {
        let (chime_en, chime_ar) = catalog
            .tr_both("audio-event-chime", None)
            .unwrap_or_else(|| ("Alert chime".to_string(), "نغمة التنبيه".to_string()));
        options.push(VoiceOption {
            id: routing::BUILTIN_CHIME_ID.into(),
            label: chime_en.into(),
            label_ar: chime_ar.into(),
            pack_name: SharedString::new(),
        });
    }
    for pack in packs {
        options.push(VoiceOption {
            id: pack.id.clone().into(),
            label: pack.manifest.name.clone().into(),
            label_ar: pack.manifest.name_ar.clone().unwrap_or_default().into(),
            pack_name: pack.manifest.reciter.clone().into(),
        });
    }
    options
}

/// One row per voiced event: the explicit choice (or Default), the
/// effective mode, whether an override exists, and whether any voice can
/// actually sound (the honest empty state).
pub(crate) fn event_voice_rows(
    catalog: &i18n::I18n,
    packs: &[InstalledPack],
    audio: &AudioSettings,
) -> Vec<EventVoiceRow> {
    const EVENTS: [(&str, &str); 4] = [
        (routing::EVENT_ATHAN, "audio-event-athan"),
        (routing::EVENT_IQAMAH, "audio-event-iqamah"),
        (routing::EVENT_ATHKAR, "audio-event-athkar"),
        (routing::EVENT_CHIME, "audio-event-chime"),
    ];
    let (default_en, default_ar) = catalog
        .tr_both("audio-voice-default", None)
        .unwrap_or_else(|| ("Default".to_string(), "الافتراضي".to_string()));
    let (chime_en, chime_ar) = catalog
        .tr_both("audio-event-chime", None)
        .unwrap_or_else(|| ("Alert chime".to_string(), "نغمة التنبيه".to_string()));
    // The Iqamah floor is the built-in chime — name it as the Sound page does,
    // so the master row and the detail's first voice row never disagree.
    let (builtin_en, builtin_ar) = catalog
        .tr_both("sound-built-in-chime", None)
        .unwrap_or_else(|| ("Built-in chime".to_string(), "النغمة المدمجة".to_string()));
    EVENTS
        .iter()
        .map(|(kind, key)| {
            let (label, label_ar) = catalog
                .tr_both(key, None)
                .unwrap_or_else(|| (kind.to_string(), kind.to_string()));
            let choice = audio
                .event_voices
                .get(*kind)
                .and_then(|voice| voice.pack.clone());
            let resolved = routing::resolve_voice(kind, audio, packs);
            // The pill names the explicit choice; a choice whose pack was
            // removed reports the fallback honestly (Default), never silent.
            let mut voice_id = choice.clone().unwrap_or_default();
            let (voice_label, voice_label_ar) = match choice.as_deref() {
                Some(routing::BUILTIN_CHIME_ID) if *kind == routing::EVENT_IQAMAH => {
                    (builtin_en.clone(), builtin_ar.clone())
                }
                Some(routing::BUILTIN_CHIME_ID) => (chime_en.clone(), chime_ar.clone()),
                Some(id) => match packs.iter().find(|pack| pack.id == id) {
                    Some(pack) => (
                        pack.manifest.name.clone(),
                        pack.manifest.name_ar.clone().unwrap_or_default(),
                    ),
                    None => {
                        voice_id = String::new();
                        (default_en.clone(), default_ar.clone())
                    }
                },
                None if *kind == routing::EVENT_IQAMAH
                    && matches!(resolved, Some(ResolvedVoice::BuiltinChime)) =>
                {
                    // An unchosen iqamah is the built-in chime, not the athan
                    // default. Name it honestly so the picker highlights the
                    // built-in option instead of pretending it is "Default".
                    voice_id = routing::BUILTIN_CHIME_ID.to_string();
                    (builtin_en.clone(), builtin_ar.clone())
                }
                None => (default_en.clone(), default_ar.clone()),
            };
            let mode = match &resolved {
                Some(ResolvedVoice::Pack { mode, .. }) => *mode,
                _ => PlaybackMode::Sequential,
            };
            EventVoiceRow {
                kind: (*kind).into(),
                label: label.into(),
                label_ar: label_ar.into(),
                voice_id: voice_id.into(),
                voice_label: voice_label.into(),
                voice_label_ar: voice_label_ar.into(),
                mode: match mode {
                    PlaybackMode::Sequential => "sequential",
                    PlaybackMode::Shuffle => "shuffle",
                }
                .into(),
                has_override: routing::has_mode_override(kind, audio),
                has_voice: resolved.is_some(),
            }
        })
        .collect()
}

/// Apply a voice choice for one event (`""` = Default). Touches ONLY the pack
/// choice — master volume, the athan trim and the mode override are never
/// side effects of picking a voice (§5.5).
pub(crate) fn set_event_voice(audio: &mut AudioSettings, kind: &str, id: &str) {
    let voice = audio.event_voices.entry(kind.to_string()).or_default();
    voice.pack = if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    };
}

/// The four events for the Sound page master list. Built from
/// `event_voice_rows` so the master list and the detail can never disagree
/// about the current voice, mode or honest empty state.
pub(crate) fn sound_event_rows(
    catalog: &i18n::I18n,
    packs: &[InstalledPack],
    audio: &AudioSettings,
    selected: &str,
) -> Vec<SoundEventRow> {
    let arabic = catalog.locale() == i18n::Locale::Arabic;
    event_voice_rows(catalog, packs, audio)
        .into_iter()
        .map(|row| SoundEventRow {
            selected: row.kind.as_str() == selected,
            kind: row.kind,
            // The master list is one localized run: Arabic name in Arabic UI.
            label: if arabic && !row.label_ar.is_empty() {
                row.label_ar
            } else {
                row.label
            },
            voice_label: row.voice_label,
            voice_label_ar: row.voice_label_ar,
            mode: row.mode,
            has_voice: row.has_voice,
        })
        .collect()
}

/// The normalized explicit voice id for an event, matching
/// `event_voice_rows`: "" = Default (or the built-in floor for Iqamah),
/// `builtin:chime` = chime, a pack id = that pack, removed pack → "".
fn normalized_voice_id(kind: &str, audio: &AudioSettings, packs: &[InstalledPack]) -> String {
    let choice = audio
        .event_voices
        .get(kind)
        .and_then(|voice| voice.pack.as_deref());
    match choice {
        Some(routing::BUILTIN_CHIME_ID) => {
            if kind == routing::EVENT_IQAMAH {
                String::new()
            } else {
                routing::BUILTIN_CHIME_ID.to_string()
            }
        }
        Some(id) if packs.iter().any(|pack| pack.id == id) => id.to_string(),
        Some(_) => String::new(),
        None if kind == routing::EVENT_IQAMAH
            && matches!(
                routing::resolve_voice(kind, audio, packs),
                Some(ResolvedVoice::BuiltinChime)
            ) =>
        {
            String::new()
        }
        None => String::new(),
    }
}

/// Voice choices for the selected event: the Default row first — for Iqamah
/// that row IS the built-in chime (the actual floor, §5.5) — then every pack
/// with its reciter. Selection mirrors the detail exactly.
pub(crate) fn sound_voice_options(
    catalog: &i18n::I18n,
    packs: &[InstalledPack],
    audio: &AudioSettings,
    kind: &str,
) -> Vec<SoundVoiceOption> {
    let (default_en, default_ar) =
        catalog
            .tr_both("sound-voice-default", None)
            .unwrap_or_else(|| {
                (
                    "Default — pack default".to_string(),
                    "الافتراضي — افتراضي الحزمة".to_string(),
                )
            });
    let (chime_en, chime_ar) = catalog
        .tr_both("sound-built-in-chime", None)
        .unwrap_or_else(|| ("Built-in chime".to_string(), "النغمة المدمجة".to_string()));
    let selected = normalized_voice_id(kind, audio, packs);
    let is_iqamah = kind == routing::EVENT_IQAMAH;
    let mut out = vec![SoundVoiceOption {
        id: SharedString::new(),
        label: if is_iqamah { chime_en } else { default_en }.into(),
        label_ar: if is_iqamah { chime_ar } else { default_ar }.into(),
        detail: SharedString::new(),
        detail_ar: SharedString::new(),
        selected: selected.is_empty(),
        is_default: true,
    }];
    for pack in packs {
        out.push(SoundVoiceOption {
            id: pack.id.clone().into(),
            label: pack.manifest.name.clone().into(),
            label_ar: pack.manifest.name_ar.clone().unwrap_or_default().into(),
            detail: pack.manifest.reciter.clone().into(),
            detail_ar: pack.manifest.reciter_ar.clone().unwrap_or_default().into(),
            selected: selected == pack.id,
            is_default: false,
        });
    }
    out
}

/// The honest pack warning for the selected event: an Athkar selection whose
/// resolved voice has no athkar clips says so instead of looking broken.
pub(crate) fn sound_warning(
    catalog: &i18n::I18n,
    packs: &[InstalledPack],
    audio: &AudioSettings,
    kind: &str,
) -> String {
    if kind == routing::EVENT_ATHKAR
        && !packs.is_empty()
        && routing::resolve_voice(kind, audio, packs).is_none()
    {
        catalog
            .tr("sound-no-athkar-clips", None)
            .unwrap_or_else(|| {
                "This pack has no athkar clips. Choose a pack that does.".to_string()
            })
    } else {
        String::new()
    }
}

/// What will actually play for the selected event: the resolved voice name
/// (built-in chime, a pack's name) or "" when nothing can sound.
pub(crate) fn sound_resolved_voice(
    catalog: &i18n::I18n,
    packs: &[InstalledPack],
    audio: &AudioSettings,
    kind: &str,
) -> (String, String, bool) {
    // Same resolution the player uses (chime floor ON): the Sound page must
    // not say the Adhan "will be silent" while the scheduler plays the chime.
    match routing::resolve_voice_with_floor(kind, audio, packs, true) {
        None => (String::new(), String::new(), true),
        Some(ResolvedVoice::BuiltinChime) => {
            let (en, ar) = catalog
                .tr_both("sound-built-in-chime", None)
                .unwrap_or_else(|| ("Built-in chime".to_string(), "النغمة المدمجة".to_string()));
            (en, ar, false)
        }
        Some(ResolvedVoice::Pack { pack, .. }) => (
            pack.manifest.name.clone(),
            pack.manifest.name_ar.clone().unwrap_or_default(),
            false,
        ),
    }
}

/// How long a preview will play, when every clip's probed duration is
/// known — `None` means no auto-stop guess is possible (honest).
pub(crate) fn preview_duration_ms(plan: &PlaybackPlan, packs: &[InstalledPack]) -> Option<u64> {
    match plan {
        PlaybackPlan::Chime => Some((tawadu_audio::chime::CHIME_SECONDS * 1000.0) as u64),
        PlaybackPlan::Clips(clips) => {
            let mut total = 0u64;
            for clip in clips {
                let pack = packs.iter().find(|pack| pack.id == clip.pack_id)?;
                let duration = pack.durations_ms.get(&clip.rel).copied().flatten()?;
                total = total.checked_add(playable_ms(duration, &clip.edit, clip.stop_after_ms))?;
            }
            Some(total)
        }
    }
}

/// Drop every settings reference to a removed pack (Sentinel N3): a
/// re-import landing on the same slug id must not resurrect a stale
/// assignment. Returns true when anything referenced the pack — the
/// remove handler's "assigned events fall back" status condition.
pub(crate) fn forget_removed_pack(audio: &mut AudioSettings, id: &str) -> bool {
    let mut affected = audio.default_pack.as_deref() == Some(id);
    if affected {
        audio.default_pack = None;
    }
    audio.event_voices.retain(|_, voice| {
        let references = voice.pack.as_deref() == Some(id);
        affected |= references;
        !references
    });
    affected
}

/// The remove handler's status line (Prism §3: never silent).
pub(crate) fn remove_status(catalog: &i18n::I18n, name: &str, affected: bool) -> String {
    let key = if affected {
        "phase5-home-removed-status-affected"
    } else {
        "phase5-home-removed-status"
    };
    let mut args = fluent::FluentArgs::new();
    args.set("name", name);
    catalog.tr(key, Some(&args)).unwrap_or_else(|| {
        if affected {
            format!("Removed {name}. Assigned events fall back to the default voice.")
        } else {
            format!("Removed {name}.")
        }
    })
}
