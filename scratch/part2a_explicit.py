# ---------------------------------------------------------------------------
# Page-level explicit edits (part 2).
# ---------------------------------------------------------------------------

# City picker: results-cap line (composed in Rust with {$count}).
add(
    '                    text: "Showing the first 50 — keep typing to narrow the search.";\n',
    "                    text: AppI18n.s_city_results_cap;\n",
)

# High-lat: fine-tune action label (chrome "Hide fine-tune" stays literal).
add(
    '                    label: fine_tune_open ? "Hide fine-tune" : (fine_tune_summary == "" ? "Fine-tune times" : "Fine-tune times · " + fine_tune_summary);\n',
    "                    label: fine_tune_open ? \"Hide fine-tune\" : (fine_tune_summary == \"\" ? AppI18n.phase5_highlat_finetune : AppI18n.phase5_highlat_finetune + \" · \" + fine_tune_summary);\n",
)

# City picker: attribution — label from the catalog, credit stays literal.
add(
    "                HorizontalLayout {\n"
    "                    spacing: 4px;\n"
    '                    Text { text: "City data:"; font-size: 11px; color: Palette.ink-muted; }\n'
    '                    Text { text: "GeoNames (CC BY 4.0) · geonames.org"; font-size: 11px; color: Palette.ink-muted; }\n'
    "                }\n",
    "                HorizontalLayout {\n"
    "                    spacing: 4px;\n"
    "                    RowText { text: AppI18n.phase5_city_attribution_label; font-size: 11px; color: Palette.ink-muted; }\n"
    '                    Text { text: "GeoNames (CC BY 4.0) · geonames.org"; font-size: 11px; color: Palette.ink-muted; }\n'
    "                }\n",
)

# City picker: drop the always-visible AR title block (locale-driven title).
add(
    '                Text {\n'
    '                    text: "اختيار المدينة";\n'
    "                    font-size: 20px;\n"
    "                    color: Palette.ink;\n"
    "                    wrap: word-wrap;\n"
    "                    horizontal-alignment: right;\n"
    "                }\n",
    "",
)

# Credits: the EN sentence runs + AR sentence runs become one bound Text
# (Rust pushes tr("credits-code-license", {license}) for the active locale).
add(
    "                HorizontalLayout {\n"
    "                    spacing: 0px;\n"
    '                    Text { text: "Tawadu is released under the "; font-size: 12px; color: Palette.ink; }\n'
    "                    Text { text: code_license; font-size: 12px; font-weight: 600; color: Palette.ink; }\n"
    '                    Text { text: " licence."; font-size: 12px; color: Palette.ink; }\n'
    "                }\n"
    "                // RTL reading order via reversed runs (see audio strip).\n"
    "                HorizontalLayout {\n"
    "                    spacing: 0px;\n"
    '                    Text { text: "."; font-size: 12px; color: Palette.ink; }\n'
    "                    Text { text: code_license; font-size: 12px; font-weight: 600; color: Palette.ink; }\n"
    '                    Text { text: "يُصدر تطبيق تواضع وفق ترخيص "; font-size: 12px; color: Palette.ink; }\n'
    "                }\n",
    "                Text {\n"
    "                    text: AppI18n.s_credits_code_sentence;\n"
    "                    font-size: 12px;\n"
    "                    color: Palette.ink;\n"
    "                    wrap: word-wrap;\n"
    "                }\n",
)
