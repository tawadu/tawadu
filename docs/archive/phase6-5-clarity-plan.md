# Tawadu — Phase 6.5: clarity, calm athkar, and one source of truth

> **Archived** — land/decision history. Superseded by [CHANGELOG.md](../../CHANGELOG.md) v0.2.0 and [ROADMAP.md](../ROADMAP.md).

**Status:** revision 2 proposal — P0 + Phase 1 landed (`ff4f757`, 2026-12-09);
Phase 2 landed (2026-12-17, see §5.8); Phase 3 landed (2026-12-17, see §5.9);
Phase 4 landed (2026-12-17, see §5.10); Phase 5 (polish/release) landed
2026-12-17 (see §5.11) — **Phase 6.5 complete, released as v0.2.0**.
**Scope:** desktop (Windows first; macOS/Linux inherit). No new runtime dependencies,
no account, no network, no schema-breaking migration.
**Goal:** make the app explain itself. The user should not have to guess what an
alert is relative to, why a mosque is needed when alerts exist, why the athkar
page is a wall of text, or why the voice settings change size when they pick a
voice.

This document is the plan of record for the upgrade. It is deliberately
implementation-light where the product decision is still open, and
implementation-specific where the fix is clear.

---

## 1. What the user reported

1. **Mosques look redundant.** "Why add a mosque when I can do it in the alerts
   section?"
2. **Alerts are ambiguous.** "Does the alert work before prayer or after prayer?"
3. **One time format.** The app only shows 24-hour times; the user wants both
   12-hour and 24-hour.
4. **The athkar tab is congested.** It needs to be easy to read, reachable from
   the main screen, one count at a time, advancing automatically, finishing when
   the day/night set is done, with a quick entry for sleep athkar and the others.
5. **The voice row changes size.** In "Voice per event", clicking Default changes
   the playback area's size/layout.

The common thread is not missing features. It is **unresolved meaning and
competing controls**. The app has two places that can express the same idea
(iqamah offsets), labels that do not state their reference point, a list view
that forces the user to read every item before acting, and an inline-expanding
control that reflows the page.

### 1.1 Follow-up user test (this round)

A second user test produced three findings that change the priority and the
acceptance criteria:

| # | What the user reported | What it means in the product | Plan of record |
|---|---|---|---|
| U1 | When the athan starts, they cannot stop it with one click; they have to wait for the 5-second auto-cut. | The trim/auto-stop is being experienced as the *only* stop. There is no live playback control and no "now playing" state the user can act on. The auto-cut is a safety net, not a control. | New 5.6: immediate stop from the app, the tray, and (where supported) the notification; a global stop hotkey; the trim is relabelled as a maximum, never the only way to stop. **P0.** |
| U2 | "Add mosque" is non-interactive; the values look static and nothing can be changed. | There are real defects that produce exactly that feeling: the Add control is rendered only when the mosque list is empty; an unnamed draft is discarded silently on Done; Done does not flush the pending write; and the inline editor can appear below the fold, so the click looks like it did nothing. | New 5.1 + 5.7: always-visible Add, a dedicated/immediately visible editor, name-required validation, Done flushes and refreshes, live "Saved" state, explicit activation. |
| U3 | The settings page feels confusing and cluttered. | It is one long scroll with seven bands, two columns, a full-width audio band, duplicate iqamah controls, a pre-alert toggle in one place and a stepper in another, and a Save button alongside live edits. Discoverability and the save model are the problem, not just spacing. | New 5.7 + 5.1/5.2: settings IA with a section index/pages, remove duplicates, one save model, progressive disclosure, primary actions visible without scrolling. |

**Acceptance criteria for this round.**

- **U1:** With a 30-second athan playing, one click/keypress on a visible Stop
  control silences it immediately (no wait for the trim). The same is true
  from the tray when the window is hidden. The auto-cut, if enabled, is a
  maximum and is labelled as such.
- **U2:** With zero mosques and with one or more mosques, "Add mosque" is
  visible and usable. The editor is visible without scrolling where possible;
  a name is required; Done saves/flushes and the new mosque appears with its
  values. Changing an offset updates the summary and the next-iqamah preview
  without a refresh. There is no dead or seemingly static control.
- **U3:** A first-time user can complete "set my iqamah" and "change the
  pre-adhan reminder" without help. Duplicate controls are gone; the save
  state is unambiguous; advanced controls are collapsed or on a separate
  page; the primary action for each section is visible without scrolling.

---

## 2. What the code does today (grounded)

### 2.1 Settings

The settings page is one scrolling `Flickable` with two columns plus a
full-width audio band. The relevant bands:

| Band | Current contents |
|---|---|
| Location | Current place, timezone, "City picker" action |
| Mosques | List of profiles; each has name, optional Arabic name, and **five iqamah steppers**; active badge; edit/remove/add |
| Alerts | **Pre-alert minutes stepper + the same five iqamah steppers** |
| Calculation | Method, madhab, high-latitude rule, rounding, optional fine-tune |
| Appearance | Theme, language, start-at-login |
| Notifications | Pre-alert toggle, Athan, Iqamah, Athkar, System toggles, quiet hours |
| Audio (full width) | Voice packs, then "Voice per event" rows with inline-expanding voice lists, then playback (volume, athan trim) |

The same five iqamah values therefore exist twice: once per mosque profile and
once as global `settings.iqamah`. When a mosque is active,
`effective_iqamah` uses the profile and ignores the global values. The global
steppers are still editable, so the user can change numbers that appear to do
nothing. That is the redundancy the user noticed.

The Phase 5 proposal explicitly said: "The five iqamah steppers move here
[mosques] from ALERTS — they belong to a mosque, not to the app." The
implementation left them in both places. This is a missed move, not a new
product debate. The plan closes it.

### 2.2 Alerts and the scheduler

`scheduler::build` produces, per obligatory prayer:

- a **pre-alert** at `prayer_time - pre_alert_minutes` (default 10), when
  `pre_alert_minutes > 0`;
- the **prayer/adhan** event at `prayer_time`;
- an **iqamah** event at `prayer_time + offset`, when the offset is greater
  than zero.

The UI labels only say `Fajr`, `Dhuhr`, etc. There is no visible "before adhan"
or "after adhan" anchor, and no statement that iqamah is the **start** of prayer.
A user can reasonably read "Fajr 10" as "10 minutes after the prayer starts" or
"10 minutes before the prayer", and the app does not correct them.

The notification kinds are `pre_alert`, `athan`, `iqamah`, `athkar`, `system`.
The iqamah notification uses the active mosque's iqamah time; the pre-alert uses
the global pre-alert minutes. Quiet hours suppress non-essential kinds; the
athan is essential.

### 2.3 Mosques and the home card

`MosqueProfile` stores name, optional Arabic name, and five offsets in minutes
after the adhan. `0` means "not set" and produces no iqamah event. The active
profile is referenced by `settings.active_mosque`; removing it falls back to
`settings.iqamah` (legacy), then to no iqamah. The home card shows the next
iqamah time and a caption with the active profile name and an offsets summary
such as `Fajr +15 · Dhuhr +10`. There is no helper explaining what the numbers
mean on the home card, and the empty state is a caption, not an action.

### 2.4 Athkar

The corpus has four contexts:

| Context | Corpus category | Items | Repeats |
|---|---|---:|---:|
| Morning | 27 | 24 | 354 |
| Evening | 27 (separate progress) | 24 | 354 |
| Sleep | 28 | 13 | 15 |
| After prayer | 25 | 8 | 49 |

Morning and evening share the same corpus category but have separate
per-day progress. The current athkar page lists every item in the context, each
with Arabic, translation, optional transliteration, a reference, and a
`done/target` counter. Tapping the counter increments by one. There is no
auto-advance, no completion state beyond all checkmarks, and no session model.
The home card shows the first unread item and `items_done/items_total` (items,
not repeats). The page is dense: 24 cards, each with three text blocks and a
control, all visible in a long scroll.

### 2.5 Sound

The Settings page has a full-width Audio band with a "Voice per event"
section (one row per event `athan`, `iqamah`, `athkar`, `chime`). Each row has:

- a label (English and Arabic runs);
- a voice pill showing the chosen pack or "Default"/"Not set";
- a mode chip (Sequential/Shuffle) that toggles on click;
- an inline-expanding list of voice options when the pill is clicked.

Picking a voice calls `pick-event-voice`, which saves the choice and then sets
`expanded_event` to empty. The row collapses, the card height changes, and the
settings page reflows. That is the "playback size changes" behavior. In
addition, "Default" is just another row in the list, so it is not visually
distinguished from a pack, and iqamah's effective default is the built-in chime
(the UI test asserts this), which is not obvious to the user. The athkar event
can have no clips in a pack; the current empty state says "No voice selected"
rather than explaining that the pack has no athkar clips.

### 2.6 Time format

`hhmm` formats with chrono `%H:%M` everywhere: the home prayer list, the next
iqamah caption, the calendar, the tray tooltip, and the settings previews. There
is no `time_format` setting and no 12-hour path. The countdown is a duration
(`HH:MM:SS`), not a clock, so it is a separate question.

The window is designed at 980×620. The settings page scrolls, but the audio band is
below the fold; the athkar page is a long scroll. Density is a layout problem
as much as a copy problem.

---

## 3. Design principles

1. **One source of truth.** If two controls can change the same value, one of
   them will be wrong or ignored. Editable fields belong to the thing they
   describe.
2. **Plain language before precise language.** Say "before the adhan", not
   "pre-alert". Say "prayer begins at iqamah", not just "iqamah".
3. **Show the consequence.** A reminder setting should show the next actual
   reminder time. A mosque setting should show the next iqamah time. A voice
   setting should show what will play.
4. **Calm over dense.** The athkar is a ritual, not a inbox. One item at a time,
   large Arabic, generous space, a quiet completion state.
5. **No layout jumps.** Selecting a value must not resize the page, move the
   controls, or change audio settings. Controls have stable geometry; scrolling
   happens inside a designated region.
6. **Honest defaults and explicit zeros.** `0` means "off/not set", never a
   silent zero-minute reminder. If a pack cannot do something, say so.
7. **Preserve users' data.** Existing settings keep working. Migration is a
   first-class part of the change, with tests.
8. **Accessible and local-first.** Keyboard, screen reader, contrast, 44px
   targets, RTL, English/Arabic, no new network or dependency.
9. **Measure the gate.** Every phase ends with `cargo fmt --check`,
   `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, three-OS CI, and a real desktop visual check.

---

## 4. One mental model for the user

The app currently mixes three ideas. The UI should teach the distinction once,
then use it consistently.

| Idea | Plain definition | Where it lives | What it changes |
|---|---|---|---|
| **Location** | Where you are, so the app can compute prayer times | Settings → Location | Adhan times |
| **Mosque / place** | A place where prayer begins at a slightly different time (iqamah) | Settings → Mosques | Iqamah times, next-iqamah card, iqamah alerts |
| **Reminder / alert** | A notification the app sends you | Settings → Reminders | When you are notified |

And the two prayer anchors:

| Term | What it is | Example |
|---|---|---|
| **Adhan** | The call to prayer | Fajr adhan at 5:12 AM |
| **Iqamah** | The start of prayer, a few minutes after the adhan | Fajr iqamah at 5:30 AM |

Useful copy for the app:

- **Mosques:** "Iqamah is when prayer begins. Add a place to set its iqamah
  times. Alerts are separate — they decide when you are notified."
- **Reminders:** "Before adhan: a reminder before the call to prayer. Iqamah:
  a notification when prayer begins, after the adhan."
- **No mosque:** "No iqamah times are set. Add a mosque to enable iqamah
  alerts. You can still use the app with adhan times only."
- **Time format:** "24-hour or 12-hour. Applies to clock times everywhere.
  The countdown stays a duration."

This is the conceptual fix. Without it, moving fields will not satisfy the user.

---

## 5. Feature specifications

### 5.1 Mosques / places: one owner for iqamah

**Goal.** A mosque profile is the only place where iqamah offsets are edited.
Alerts only decide whether and when to remind.

**Data model (keep compatible).**

- Keep `MosqueProfile` and `settings.active_mosque`.
- Keep `settings.iqamah` as a legacy/default fallback for users who have no
  active mosque. Do not delete it in this pass.
- Add a clear resolution rule:
  1. active mosque found → its offsets;
  2. no active mosque but legacy `settings.iqamah` has any non-zero offset →
     use it, labeled "Default iqamah (saved before mosques)";
  3. otherwise → no iqamah.
- `effective_iqamah` already implements 1 → 2. Add an explicit `has_any_iqamah`
  helper for UI copy and tests. Do not silently reassign a removed active
  profile to another mosque.

**UI.**

- Rename the band's helper, not necessarily the band: **Mosques**.
  Subtitle: "Iqamah is when prayer begins. Set it for the place you pray at."
- The mosque row shows: name (EN + AR runs), active badge, and a readable
  summary. Replace the cryptic `Fajr +15 · Dhuhr +10` with a tooltip/detail:
  "Fajr: 15 min after adhan · Dhuhr: 10 min after adhan". Keep the compact
  summary if space is tight, but add the unit and reference point.
- Edit panel: name, optional Arabic name, five steppers labeled
  "Minutes after adhan" (one shared heading, not five ambiguous labels).
  `0` = no separate iqamah for that prayer. Show a helper: "0 means the iqamah
  alert is off for this prayer; the adhan still sounds."
- Add: inline editor, name required, two-step remove for the active profile.
  Removing the active profile must show a status line and update the home card
  to the explicit no-iqamah state, not a silent fallback.
- Empty state: "No mosques yet. Add the place you pray at to set iqamah times."
  with a primary Add action. If legacy global iqamah exists, show a one-time
  "Save your current iqamah as your default mosque" action.
- Home next-iqamah card: show the active mosque name, the next iqamah time, and
  a one-line offset reference ("Dhuhr +10 min after adhan"). If no iqamah:
  "No iqamah set" with an "Add a mosque" action, not a muted caption.

**Alerts / Reminders.**

- Remove the five iqamah steppers from this band. Keep only the pre-adhan
  reminder there.
- Add a single **Reminders** concept: "Before adhan" toggle + stepper
  (0 = off), and "Iqamah" toggle + a helper that names the active mosque and
  shows the next iqamah time. The iqamah toggle is not an offset editor.
- The Notifications band keeps the other channels (Athan, Athkar, System) and
  quiet hours. Remove the duplicate pre-alert toggle from Notifications; the
  pre-alert toggle lives with the pre-alert schedule.
- If no mosque and the user turns on iqamah alerts: inline message and an
  "Add a mosque" action. Do not silently fall back to zero.

**Migration.**

- Existing users with global iqamah and no mosque: on the Mosques band, show a
  dismissible but persistent card: "You have iqamah times saved but no mosque.
  Use them as your default?" with "Use as default" / "Choose a mosque".
  If they dismiss, keep the fallback and label it.
- Existing users with a mosque: unchanged; the global values become the
  fallback only if the active profile is removed.
- Tests: old settings JSON loads; active mosque wins; no active mosque + legacy
  offsets uses legacy with the right label; removing the active profile falls
  back to legacy, not to another profile; removing the last iqamah disables the
  iqamah alert without crashing.

**Edge cases.**

- All offsets zero: show "No iqamah set" and treat the iqamah alert as off.
- Offset greater than the pre-alert? They are relative to different anchors
  (adhan vs after adhan), so this is not a conflict. Do not "correct" it.
- Multiple mosques: only one active at a time; switching updates the timeline
  and the home card. If the app later adds per-mosque locations, the model
  extends; do not imply per-mosque prayer times now.

---

### 5.2 Reminders: before or after, stated explicitly

**Goal.** The user should be able to answer "before or after?" without reading
code. Show the anchor and a preview.

**Event table (use this in the UI and the docs).**

| Event | Anchor | Example | Control |
|---|---|---|---|
| Before adhan | Before the call | Fajr adhan 5:12 AM, reminder 5:02 AM | Reminders: "Before adhan" + minutes |
| Adhan | The call | 5:12 AM | Notifications: Athan |
| Iqamah | Prayer begins, after the adhan | 5:30 AM | Notifications: Iqamah; uses active mosque |
| Athkar window | Fixed offset after Fajr/Asr/Isha | Fajr + 30 min | Notifications: Athkar |
| System | App/state | As needed | Notifications: System |

**UI.**

- Rename the band **Reminders** (keeping the Fluent key stable or adding a new
  display key). Contents:
  - "Remind me before adhan" toggle + stepper, unit "minutes", helper
    "Sent before the call to prayer. 0 turns it off."
  - "Iqamah alert" toggle + helper "At the start of prayer, after the adhan.
    Uses your active mosque: Al-Noor · Dhuhr 11:54." If no mosque:
    "Add a mosque to set iqamah times." with an action.
  - A compact **next reminders** preview: up to three rows, e.g.
    "Today · Fajr · adhan 5:12 AM · reminder 5:02 AM · iqamah 5:30 AM".
    This is the clearest possible answer to the user's question.
- Notifications band: Athan, Athkar, System, quiet hours. Remove the
  pre-alert and iqamah toggles from here (they are schedule decisions in
  Reminders). Keep quiet hours; note that the athan is never suppressed.
- Quiet hours: use a proper time input that follows the selected time format
  (see 5.3). Do not ask users to type raw `HH:MM` while the rest of the app is
  12-hour.
- Optional follow-up: "Before iqamah" (e.g. 5 minutes) for users who want a
  get-ready nudge. Default off. Do not add it in the first pass unless the user
  confirms they want it; the core ambiguity is the anchor, not a missing offset.

**Copy.**

- "Before adhan" = before the call to prayer.
- "Iqamah" = when prayer begins, after the adhan. Not after the prayer.
- If the user asks why an alert is missing: check the channel toggle, quiet
  hours, and whether a mosque/iqamah time is set. The app should show this in
  a small "Why isn't this firing?" helper, not a generic error.

**Edge cases.**

- Pre-alert 0: off, not "at the same time as adhan".
- Iqamah offset 0: no iqamah event for that prayer; the iqamah alert is off
  for it. Say so in the helper.
- Quiet hours: athan still fires; iqamah/athkar may be suppressed. Show the
  rule in the helper.
- Midnight/high latitude: use the same timeline as the scheduler; do not
  recompute a separate preview with different rules. Reuse `day()` so the
  preview cannot drift from what actually fires.
- Preview should update when the mosque, location, method, or time format
  changes; it is a derived view, not stored state.

**Tests.**

- Pure scheduler tests already cover pre-alert before prayer and iqamah after
  prayer. Add tests for the preview function: next N events, labels, anchors,
  time format, no mosque → iqamah omitted/hidden, quiet hours not part of the
  preview (it is a notification concern).
- UI test: the preview text contains the adhan time and the reminder time; the
  iqamah row names the active mosque.

---

### 5.3 Time format: 12-hour and 24-hour

**Goal.** Respect the user's clock convention everywhere, without touching
astronomical computation.

**Model.**

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeFormat { Hour24, Hour12 }

#[serde(default)]
pub time_format: TimeFormat,
```

- Default: `Hour24` (preserves current behavior; no surprise on upgrade).
- Add to `Settings` with `serde(default)` so old blobs load.
- Formatting belongs at the edge: keep UTC storage and computation as-is;
  convert to local only when formatting.

**Formatting rules.**

- 24-hour: `HH:MM` (zero-padded), as today.
- 12-hour: `h:mm AM/PM` (no leading zero on the hour), with localized
  AM/PM. Cases: `00:05` → `12:05 AM`; `12:00` → `12:00 PM`; `13:05` →
  `1:05 PM`; `23:59` → `11:59 PM`.
- Arabic 12-hour: use localized morning/evening markers (e.g. `ص`/`م`) and
  the app's digit convention. Do not mix Latin "AM/PM" into Arabic prose.
- The countdown remains `HH:MM:SS` (a duration). Do not append AM/PM. Label it
  clearly as time remaining if the format is 12-hour.
- Dates, Hijri dates, and durations are unaffected.

**UI.**

- Appearance band: a `Segmented` control "24-hour / 12-hour" (or a toggle if
  the label fits). Put it near Language/Theme; it is a display preference.
- Apply to every clock surface: home prayer list, next-iqamah card, calendar,
  reminder preview, tray tooltip, quiet-hours display, and any settings
  preview. Keep the computation untouched.
- Quiet-hours entry: replace the two raw text inputs with a small `TimeInput`
  component (hour/minute steppers + AM/PM when 12-hour). This avoids accepting
  two different formats in one text field. Reuse the existing `Stepper`
  primitives; the component is ~40 lines and fully testable.
- If a raw text input must remain for compatibility, accept `HH:MM`,
  `H:MM`, and `H:MM AM/PM`, normalize, and show the parsed value immediately.
  Recommendation: build the `TimeInput`; it is clearer and prevents ambiguity.

**Tests.**

- Pure formatter table with the cases above, including midnight/noon and both
  locales.
- Settings round-trip with the new field; old JSON without it defaults to 24h.
- A UI smoke test with a fixed local time in both formats; screenshot gate.
- Verify the tray tooltip and calendar use the same formatter (one function,
  not copy-paste).

---

### 5.4 Athkar: a calm session, not a list

**Goal.** The user opens athkar, sees a set, reads one dhikr at a time, counts,
and advances automatically. When the set is done, the app says so. Entry is one
click from the main screen, including sleep athkar.

**Entry points.**

1. **Header "Athkar" action** (next to Calendar/Settings). Opens the athkar
   start screen. In RTL, the order mirrors; the label is localized.
2. **Home continue card**: shows the current context, item x/y and repeats
   done/total, and "Open". Tapping resumes that context.
3. **Start screen**: four context cards/sheets — Morning, Evening, After
   prayer, Sleep — each with a short timing label ("After Fajr", "After Isha",
   "After each prayer", "After Isha"), item/repeat counts, and a progress bar.
   Sleep is visually equal, not buried; if the user's current window is sleep,
   mark it "Now" without making it the only option.
4. The old full list becomes a **Review** view, reachable from the session
   ("All athkar") or the start screen ("Browse all"), not the default.

**Start screen layout (980×620).**

```
┌─ Athkar ────────────────────────────────────────────────┐
│ Choose a set. Progress is saved for today.               │
│ ┌───────────────┐ ┌───────────────┐                      │
│ │ Morning       │ │ Evening       │                      │
│ │ After Fajr    │ │ After Asr     │                      │
│ │ 12/24 · 96/354│ │ 0/24 · 0/354  │                      │
│ │ [Start]       │ │ [Start]       │                      │
│ └───────────────┘ └───────────────┘                      │
│ ┌───────────────┐ ┌───────────────┐                      │
│ │ After prayer  │ │ Sleep         │                      │
│ │ After prayer  │ │ After Isha    │                      │
│ │ 0/8 · 0/49    │ │ 0/13 · 0/15   │                      │
│ │ [Start]       │ │ [Start]       │                      │
│ └───────────────┘ └───────────────┘                      │
└─────────────────────────────────────────────────────────┘
```

If a session was already in progress, show a compact "Continue Morning ·
12/24" card above the grid and make "Resume" the primary action.

**Session screen.**

```
┌─ ‹ Back   Morning athkar        Auto ●   Reset ─┐
│ Item 3 of 24            96 / 354                │
│ ▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░░░░░                          │
│                                                 │
│                       اللَّهُ أَكْبَرُ            │
│           Allah is the greatest.                │
│           (transliteration, optional)           │
│                                     Hisn al-Muslim · Morning · #3
│                                                 │
│                         [   3 / 33   ]  ← tap to count
│                                                 │
│                                    ◀  Review  │
└─────────────────────────────────────────────────┘
```

- Arabic primary (Amiri, large), translation secondary, transliteration
  optional/toggle, reference as a small detail row (not a full paragraph).
- One item at a time. The counter is the primary action: a large target
  showing `done / target`. Tap = +1. When it reaches the target, show a
  brief "Done" state, then auto-advance to the next incomplete item.
- Progress: `item x of y` plus `repeats done / total` and a thin bar. Use
  item progress for position and repeat progress for the tasbih; do not show
  only one and pretend it is the whole set.
- Auto vs pinned: the app can follow the prayer window (Auto), but once the
  user starts a specific set from the start screen, pin that set until they
  choose another or tap Auto. Show the state clearly: "Auto" (following the
  window) vs "Morning" (your current set). Do not switch the user's set
  mid-session because Dhuhr arrived; offer a "Switch to After prayer" action.
- Completion: when the last item reaches its target, show a calm completion
  screen after a short transition: "Morning athkar complete", "24 of 24 ·
  354 of 354", and actions "Done" (back to home) and "Review" (see the list).
  No confetti, no fake reward. The next day starts honest (progress is
  day-scoped).
- Reset: keep Reset, but make it a two-step inline confirm
  ("Reset today's morning athkar? The count returns to zero."). Do not reset
  silently.
- Undo: optional. If implemented, an "Undo" chip for the last increment only;
  do not build a full history in this pass.
- Audio: the current page has no per-item play control. If a pack has athkar
  clips, add a per-item play button and a "play next" preference; default to
  off so counting is not interrupted. Do not block the session on audio. This
  is a follow-up, not a prerequisite.

**Core logic (pure, testable).**

- Add `ordered_items(corpus, ctx)` and `next_incomplete(corpus, ctx, done)`
  to `tawadu-core/src/athkar.rs`. Iterate the corpus order; return the first
  item with `done < count`, or `None` when complete.
- Add `context_progress(corpus, ctx, done) -> ContextProgress` with
  `items_total`, `items_done`, `reps_total`, `reps_done`, `complete`.
  Use it for the start screen, home, and session; remove ad-hoc formatting.
- The app keeps a session view model: context, index or current item, done map,
  `just_completed`, `advancing`, `pinned`. Persist only the existing progress;
  on reopen, resume at the first incomplete item.
- On increment: record; if the item completed, set `just_completed`, disable
  the counter for ~400 ms, then advance. If it was the last incomplete item,
  show completion. If the user switches context or resets, cancel pending
  advancement. Ignore rapid duplicate taps during the transition.
- Day rollover: if the local date changes while the session is open, reload
  progress for the new day and show the new set's state; do not carry counts.
- The 1s tick must not rebuild the full list while the user is counting. Update
  the session only on context/day change or explicit user action; the tick can
  update a clock/second display if needed.

**Home summary.**

- Replace the single athkar card's raw `items_done/total` with a compact
  "Today" summary: four context rows or a 2×2 mini-grid, each with progress,
  plus a header "Athkar · 2 of 4 sets complete". Tapping a row opens that set.
  If all four are complete, show "Today's athkar complete" with a calm check.
  Keep the header "Athkar" entry as the primary path; the summary is a door,
  not a second competing list.

**Accessibility and RTL.**

- The counter target is at least 56×56 px (the window is desktop, but the app
  may be used with a trackpad/keyboard; large targets still help).
- Screen-reader label: "Say Fajr dhikr, 3 of 33. Tap to count." Announce the
  item change and completion; do not rely on color alone for complete.
- Keyboard: Space/Enter increments; Escape backs out of the session (with a
  "leave session?" confirm if unsaved? Progress is saved per increment, so no
  data loss; just exit).
- RTL: Arabic is primary; translation below; the counter placement follows
  logical layout; the progress bar direction mirrors if it represents
  sequence. The existing app duplicates LTR/RTL blocks; new components should
  use logical alignment where possible and follow the established pattern
  where not.

**Edge cases.**

- Corpus missing or a context empty: show the existing honest empty state,
  not a blank card.
- All items complete when the session opens: show the completion state, not an
  empty list.
- Target 1: complete on the first tap; auto-advance; no special case.
- Rapid tapping: the counter increments one at a time; do not add a multiplier
  unless explicitly requested. A "×10" quick action is a separate ergonomic
  decision and should not silently over-count.
- App sleep/wake and clock changes: the session is user-driven, not
  time-driven, so it survives; progress is persisted per increment.
- Two contexts share category 27 (morning/evening): progress is keyed by
  context, so completing morning must not complete evening. Existing tests
  cover this; add a session-level test.

**Tests.**

- `next_incomplete` returns the first incomplete, skips complete items, returns
  None at the end, and handles empty contexts.
- `context_progress` counts items and repeats correctly; morning/evening are
  independent; day rollover resets.
- Session transition: increment to target → next item; last target →
  completion; rapid taps do not skip; reset confirms.
- UI screenshot gates for start screen, session mid-count, completion, RTL,
  12/24h (times in the header/progress if shown).

---

### 5.5 Sound per event: master-detail, no reflow

**Goal.** Choose a voice for each event without changing the size of the
playback area. "Default" is explicit. What will play is visible.

**Structure: dedicated Sound page (recommended).**

The audio content is currently a full-width band at the bottom of Settings,
below the fold. That is why the voice controls feel cramped and why expanding
one row moves the page. Give Sound its own page:

- Header: "Sound" + Back.
- Left column (fixed, ~300 px): the four events — Adhan, Iqamah, Athkar,
  Alert chime. Each row: name, current voice (truncated), mode as text.
  Selected row uses accent-soft/accent border. No expanding rows here.
- Right column (fixed, ~620 px): detail for the selected event:
  - event title and a one-line "What plays" summary;
  - **Voice** list: Default first, then packs, with a radio/selection state.
    Each row shows the pack name and reciter; the selected row has a check.
    For Iqamah, the Default row is labeled "Built-in chime" (it is the actual
    floor). For Athkar, if the pack has no athkar clips, show a warning under
    the list: "This pack has no athkar clips. Choose a pack that does."
  - **Playback mode**: Sequential/Shuffle segmented control (not a tiny chip).
  - **Preview** button (and Stop when previewing). Preview is a separate
    action from selecting; it plays the resolved event plan with the current
    master volume.
  - Help text: "Default uses the pack's default for this event. The built-in
    chime is always available for Iqamah."
- Below the detail, a **Playback** card: master volume, athan trim (labeled
  "Adhan only", 0 = no trim). This is global/adhan-specific, not per-event;
  keep it out of the event detail so selecting a voice cannot touch it.
- The page has a fixed overall height. If the pack list is long, it scrolls
  inside the right column's voice list; the page, event list, and playback
  controls do not move. No inline expansion inside a `Flickable`.

**Voice semantics.**

- `Default` (empty pack id) = use the pack/default resolution for that event.
  Do not call it "None". If no pack is assigned, say "No pack set — this event
  will be silent" (or use the built-in floor where one exists).
- Iqamah's effective default is the built-in chime; show it as such, not as a
  mysterious Default. The existing test asserts this; keep it and make the UI
  match.
- Athkar with no clips: show a warning, not "No voice selected" as if the user
  broke something. Explain the pack limitation.
- Removed packs: the existing `forget_removed_pack` fallback should report
  "Using default" in the event row and show a status line; do not leave a
  dangling pack id.

**Layout stability.**

- Selecting a voice updates the event row and the detail's selection/warning
  in place. Do not collapse the detail, reset scroll, or resize the page.
- If the detail can be closed (Done/outside click), keep its state so reopening
  returns to the same event and scroll position. If the design closes it,
  animate a single consistent close; never auto-collapse on selection.
- No volume, trim, mode, or playback change as a side effect of selecting a
  voice. Add a test/assertion: picking Default leaves `athan_volume`,
  `athan_stop_after_s`, and the mode unchanged.
- The event list and detail have fixed min/max heights; the only scroll region
  is the voice list. This is the structural fix for "playback size changes".

**Preview and playback.**

- Add an event-aware preview: resolve the event's chosen voice and play the
  resulting plan. The existing `preview-pack` plays a pack, not an event; use
  the same resolution path the scheduler uses, so preview matches reality.
- A small "Now playing" bar can show the event and a Stop button; keep it
  fixed. If the current engine already stops the previous playback on a new
  request, preserve that; do not queue overlapping previews.
- Trim is athan-only; label it so users do not expect it to affect the chime.
- Volume is master; changing it must not change the selected voice.

**Migration and tests.**

- Existing `event_voices` and `default_pack` load unchanged. Re-map the
  internal `EventVoiceRow` to the new UI without changing the model.
- Tests: Default resolves to the pack default; iqamah resolves to the built-in
  chime; athkar with no clips produces the warning, not a crash; selecting a
  voice does not alter volume/trim/mode; removed pack fallback; preview uses
  the same plan as the event.
- Visual gate: screenshot the Sound page before and after selecting Default;
  the event list positions, page height, and playback card must be identical
  except the selected row and summary text. This directly catches the reported
  regression.

---

### 5.6 Playback: stop immediately, one action

**Goal.** When the athan (or any alert) is playing, the user can silence it
now. The auto-stop/trim is a maximum, not a countdown they must wait out.

**Current gap.** The scheduler plays the engine directly. The engine has
`Engine::stop()`, but no UI/tray/notification path calls it for a live event;
the only Stop is the preview toggle on a pack card. The athan trim
(`athan_stop_after_s`) is what ends playback if the user does nothing. There
is no "now playing" state in the UI, so there is nothing obvious to click.
(The code default is `athan_stop_after_s: 0`, i.e. no auto-stop; the test
build/setting produced a 5-second cap. The exact value matters less than the
control: the cap must never be the only way to stop.)

**Design.**

- **One transport, many doors.** Introduce a small playback-session state
  (`idle` or `playing { event, kind, started_at }`) shared by the scheduler,
  the UI, and the tray. The scheduler records the event around play; Stop
  clears it and calls `engine.stop()`. Do not let the scheduler and the UI
  call the engine independently.
- **In-app:** a persistent "Now playing" bar (bottom of the app, or a small
  always-on-top player window if the app can be behind other windows) showing
  what is playing and a large Stop button. It appears when playback starts
  and disappears when it ends or is stopped. The Stop target is at least
  44×44 and is the primary action, not a small icon.
- **Tray:** when playing, the tray menu includes a "Stop" item (for example
  "Stop adhan"); when idle, it is hidden or disabled. This is the reliable
  path when the window is minimized or the user is in another app.
- **Notification:** add a "Stop" action to the athan/iqamah/athkar notification
  where the platform and notify-rust support notification actions. If they do
  not, the tray/hotkey is the fallback. Do not make notification actions the
  core promise.
- **Global hotkey:** a platform hotkey (user-configurable, with a sensible
  default such as `Ctrl+Shift+.` or a media-key stop if available) that stops
  playback regardless of focus. Implement it behind a small platform
  abstraction; if a platform cannot register a global hotkey, the in-app and
  tray controls still satisfy the requirement.
- **Previews:** the same Stop control stops a preview. The per-card preview
  Stop can remain, but it is not the only way to stop.
- **Semantics:** Stop is immediate and hard (the engine already calls
  `player.stop()`); no fade-out the user can mistake for "still playing". It
  does not reset the fired ledger, advance the schedule, or replay anything.
  The next alert still fires on its own schedule.
- **Copy:** the control says "Stop" (or "Stop adhan" when specific). The trim
  setting says "Auto-stop after" and "0 = no auto-stop"; helper: "This is a
  maximum. Use Stop to silence playback now." Do not present the trim as the
  stop control.
- If the audio device is unavailable, Stop still clears the UI state; playback
  already fails soft.

**Acceptance.**

- Start a 30-second athan; one click on Stop silences it immediately (no wait
  for the trim). Repeat from the tray with the window hidden/minimized.
- Stop works for athan, iqamah, athkar, chime, and previews.
- After Stop, no more audio from that event; the scheduler state and the UI
  agree; the next event is unaffected.
- The trim setting does not delay Stop. If the trim is 5 seconds, the user can
  stop at 0.5 seconds.
- Screen-reader label and keyboard focus work; the control is visible in the
  app and available in the tray.

**Tests.** Engine stop command/state; scheduler publishes a playback session;
UI Stop calls the session and clears it; tray menu reflects playing/idle;
manual 30s/5s/short-clip checks; no regression to preview auto-stop.

---

### 5.7 Settings: one decision per screen, one save model

**Goal.** Settings should be navigable by goal, not by scrolling a wall of
bands. The user test says it feels confusing and cluttered.

**Current problem (beyond the duplicate iqamah).** One long `Flickable`, two
columns, seven bands, a full-width audio band at the bottom, a pre-alert
toggle in Notifications and a pre-alert stepper in Alerts, iqamah steppers in
both Mosques and Alerts, live edits plus a Save button, and most content
below the 620px viewport. The user cannot tell what is editable, what is
saved, or where a setting belongs.

**Proposed IA.** A two-pane Settings:

- **Left:** section list — Location, Mosques, Reminders, Calculation,
  Appearance, Sound, About/Licences. If that feels long, group the three
  daily sections under "My Day"; the point is a short, goal-based list.
- **Right:** the selected section, one or two cards, not a continuation of the
  last. Sticky section title and a "Back to sections" control. The audio band
  becomes its own Sound page.
- **Calculation** keeps its honesty content but gets a summary at the top
  ("Riyadh · Umm al-Qura · Shafi · nearest minute") and a "How these times
  are computed" link, so the advanced controls do not overwhelm.
- **Mosques** and **Reminders** are separate sections. That removes the
  visual duplication and makes the concept split obvious.
- If a full sidebar is too much for the window, use a sticky section index at
  the top of the scroll with the same targets; but the sidebar is the clearer
  fix for a settings page the user already finds cluttered.

**One save model.** Choose auto-save for local settings (the app already
debounces writes) and remove the explicit Save button, replacing it with a
"Done"/close action and a subtle "Saving… / Saved / Couldn't save" status.
Rationale: a Save button next to live edits implies the edits are not applied
until Save, which is exactly the confusion. If the team prefers explicit
save, then every control must be disabled until Save and the button must be
the only commit point; do not mix the two. Recommended: auto-save, explicit
status, no Save button.

**Progressive disclosure and density.**

- Basic first: location, mosque, reminders, theme/language/time format.
- Advanced: high-latitude fine-tune, rounding edge cases, shuffle, athan
  trim, per-event voice details. Collapsed or on the Sound/Calculation pages.
- One control per row; units and reference points visible; no repeated
  steppers for the same concept.
- Short headers and one-line helper text, not paragraphs.
- Keep "How these times are computed" and "Why these rules?" reachable from
  Calculation, not buried.
- The audio band's pack cards and voice rows should not live in the same
  scroll as prayer calculation; Sound is its own page.

**Mosque-specific clarity.**

- Add Mosque is always visible (empty state and with existing profiles).
- The editor opens in a dedicated panel/modal, or auto-scrolls and focuses
  the name field, so the user sees that the click did something.
- Name required; Done is disabled or inline-errors until a name exists; Done
  flushes and refreshes; show "Saved" after the flush.
- Activation is explicit: click the name/Active area or an "Active" button;
  do not make the whole row a hidden button that competes with Edit/Remove.
- Show the effect: "Dhuhr iqamah 11:54" or "No iqamah set" next to the
  summary.

**Code-grounded causes to fix.**

- `ui/main.slint`: the Add action is `primary: mosques.length == 0`, so with
  any existing mosque there is no Add control at all.
- `main.rs` `on_done_editing`: an unnamed draft is discarded; the named branch
  does not call `flush_mosque_writes`, so a brand-new mosque can remain in the
  debounce instead of being committed on Done.
- The inline editor sits at the bottom of the Mosques card in the settings
  scroll; a click can appear to do nothing if the editor lands below the
  visible fold. Open it in a dedicated panel or focus/scroll it into view.
- The row has a card-level activation TouchArea; keep activation explicit and
  separate from Edit/Remove so the controls do not feel dead.

**Acceptance.**

- A first-time user can find Add Mosque with an existing mosque and complete
  an add/edit without unexpected scrolling; the editor is visible.
- Changing an offset updates the summary and the home/preview immediately;
  Done persists (verify by restart).
- No duplicate editable iqamah/pre-alert controls; the save state is
  unambiguous; no Save button if auto-save is chosen.
- Settings usability test: three tasks (add mosque, change pre-adhan, change
  time format) completed without help; record time/clicks and confusion.

### 5.8 Phase 2 implementation notes (as landed, 2026-12-17)

Decisions and deviations from §5.1, §5.2 and §5.7:

- **Dedicated modal editor, not inline.** `mosque-editor-open` /
  `save-mosque-editor` / `cancel-mosque-editor` own the only edit path; the
  legacy inline editor and its callbacks were removed. Name is required
  inline; offsets clamp to 0–60; a failed write rolls back the in-memory
  profile (add persists before pushing; edit restores the original).
- **Add is always visible** with zero and with N mosques. The first profile
  added when `active_mosque` is `None` becomes active (nothing is reassigned);
  later adds never steal activation.
- **Editor save flushes immediately** so Done persists the row and the active
  pointer before the 800 ms debounce, and the footer shows the committed
  status rather than the "Saving…" state.
- **Migration card has no dismiss action.** It stays until the user chooses
  "Use as default mosque" or adds/activates a mosque; the legacy blob is never
  mutated by the card itself (`promote_legacy_iqamah_in_state` is the only
  write). "Use as default mosque" is also the explicit per-row activation
  action.
- **Reminder preview follows the effective source.** When no mosque is active
  but legacy `settings.iqamah` has non-zero offsets, the preview still shows
  iqamah rows: §5.1's legacy fallback rule wins over §5.2's "no mosque →
  iqamah omitted". If neither source has offsets, iqamah rows are omitted.
- **Pre-alert keys redefined in place** (no rename): `phase5-settings-pre-alert`
  is now the "Remind me before adhan" toggle, `phase5-settings-pre-alert-minutes`
  is the "Before adhan" stepper label and preview label, and its helper reads
  "In minutes, before the call to prayer. 0 turns it off."
- **Legacy label lives in the helper.** `iqamah_helper()` names the active
  mosque, or the legacy default ("Default iqamah (saved before mosques)"), or
  says offsets are not set; the migration card is driven by
  `legacy_iqamah_active()`.
- **Readable offset summaries.** Rows and the home caption use
  `phase5-mosque-offset-summary` + the localized `phase5-mosque-minutes-unit`
  plural ("Fajr: 15 min after adhan · Dhuhr: 10 min after adhan"); all-zero
  keeps "No offsets set". No Latin leaks in Arabic.
- **One save model.** Save button and `on_save_settings` are gone. The footer
  shows `Saving…` while `SaveDebounce::is_pending()`, then the committed
  status (`Saved` / `Couldn't save: …`); Done calls `flush_save()` before
  returning home. Opening Settings is read-only (no debounce touched).
- **Settings sections:** Location, Mosques, Reminders, Notifications,
  Calculation, Appearance, Sound, plus Credits (opens the credits page).
  Nav sits before the content pane in LTR and after it in RTL.
- **Deviation from the proposed sidebar wording:** "Sound" keeps the existing
  audio band's contents for now; the master-detail split is Phase 4.
- **QA knob:** `TAWADU_DEBUG_SETTINGS_SECTION` opens a named section when
  `TAWADU_DEBUG_VIEW=settings` (used by screenshot captures).
- **Still manual:** the three-task usability session (§5.7 acceptance) and
  restart-persistence confirmation were not run as a facilitated user test;
  persistence is covered by unit tests (`flush_save`, migration, editor
  upsert) and en/ar captures of Mosques and Reminders at 980×620.

---

### 5.9 Phase 3 implementation notes (as landed, 2026-12-17)

Decisions and deviations from §5.4:

- **The session's current item is never stored.** It is always
  `athkar::next_incomplete(corpus, ctx, done)` over the persisted day progress
  (`ordered_items` gives the corpus order). A restart resumes at the first
  incomplete dhikr honestly and there is no index to desynchronise.
- **Core additions:** `ordered_items`, `next_incomplete`, `ContextProgress`
  (+ `ContextProgress::fraction`) and `context_progress` in
  `tawadu-core/src/athkar.rs` — one source for items/repeats/completion, used by
  the start cards, the session header, the completion state and the home card.
- **Auto-advance** is a brief Done state: the final repeat sets
  `just_completed` + `advance_at = now + 400 ms`; taps during that window are
  ignored (`athkar_record_repeat` returns false — this is what prevents a rapid
  double-tap from skipping the next item). The 1 s tick clears the state, so
  the next item appears within ~1 s. The last item completing the context moves
  straight to the Complete screen (no Done delay).
- **Screens:** `Start` (four stacked context cards: label, timing, `items ·
  reps` progress, thin bar, Start / Continue / Review action, plus "Browse
  all"), `Session` (fixed-height scrollable dhikr card so a long sleep dhikr
  never pushes the counter off-screen; 78 px counter target; Auto chip un-pins;
  Reset opens the inline confirm), `Complete` (heading, counts, "You have
  completed this set.", Done / Review), `Review` (the old list with context
  chips, never the default).
- **Deviation from the wireframe:** the start cards are four stacked rows, not
  a 2×2 grid — it fits 980×620 without clipping and reads calmly; the 2×2 grid
  is not needed for four items.
- **Reset is two-step:** the header Reset (Session/Review) only shows the
  inline confirm (`athkar_reset_confirm`); `athkar-reset-yes` performs
  `reset_athkar_context` for the current context/day and returns a Complete
  screen to the Session; `athkar-reset-no` cancels. No silent reset.
- **No new schema or settings fields.** Day-scoped progress is the existing
  athkar table; morning/evening remain independent because each loads its own
  context map (`morning_completion_does_not_complete_or_start_evening` test).
- **QA knobs:** `TAWADU_DEBUG_ATHKAR_CTX` and `TAWADU_DEBUG_ATHKAR_SCREEN`
  (start/session/complete/review) under `TAWADU_DEBUG_VIEW=athkar`; the
  Complete capture fills an in-memory-only done map so it reads honestly
  (never persisted). Captures: `docs/archive/screenshots/phase6-5/athkar-*.png`.
- **Home "Today" summary (landed 2026-12-17):** the home athkar card is now
  the compact summary from §5.4 — header `Athkar · N of 4 sets complete` and
  four context rows (label + `items · reps`, complete rows accent-soft),
  tapping a row opens that set straight into the session
  (`athkar-open-set`), tapping the header opens the start screen. Shared
  `athkar_context_cards` feeds both the start screen and the summary so they
  cannot disagree. Captures: `docs/archive/screenshots/phase6-5/home-athkar-summary-*.png`.
- **Still open from §5.4:** a played-through manual session with real
  clicks/audio is still a human check (the state transitions are covered by
  unit tests, the layout by the captures).

### 5.10 Phase 4 implementation notes (as landed, 2026-12-17)

Decisions and deviations from §5.5:

- **Dedicated `page == "sound"`.** The Settings nav "Sound" item now calls
  `open-sound()` and opens the Sound page; the old inline audio band and the
  `VoiceRow` component were removed from Settings (the reflow bug's root is
  gone, not patched). Back returns to Settings (Appearance section).
- **Master-detail.** Left column (292 px): four event rows — localized name,
  current voice, effective mode as text, selected row accent-soft/accent —
  and the Playback card (master volume, athan trim, "Maximum length" hint).
  Right column: event title, "What plays" resolved voice (or the silent
  line), the voice list, a warning line, the mode chips (Sequential/Shuffle
  + "Reset to pack default" only while an override exists), Preview and Stop,
  and the help line.
- **Only the voice list scrolls.** Its container is the single stretch region
  inside a fixed page; the event list, playback card and detail never change
  size. The page's height is fixed by layout (`vertical-stretch`), so selecting
  a voice changes only the selected row, the check mark and "What plays".
- **Selection is pure.** `set_event_voice(audio, kind, id)` touches only the
  pack choice. Volume, trim and mode override are untouched — covered by
  `selecting_default_never_touches_volume_trim_or_mode`. The callback no longer
  collapses anything (the `expanded_event` reset is gone from the path).
- **Voice semantics.** `sound_voice_options` makes the first row the Default
  row; for Iqamah that row is **"Built-in chime"** (the actual floor) and is
  selected when no pack is chosen. `event_voice_rows` now names the iqamah
  floor "Built-in chime" too, so the master row and the detail agree (test
  `iqamah_defaults_to_the_builtin_chime_in_the_ui` updated). A choice whose
  pack was removed falls back to the selected Default row; the removal status
  line still reports the fallback.
- **Athkar warning.** Shown only when packs exist and the selected event
  resolves to nothing (`sound-no-athkar-clips`); no packs at all stays the
  honest empty state ("No pack set — this event will be silent").
- **Preview is event-aware.** `sound-preview` uses the same
  `engine::plan_for_event(event, audio, packs)` path the scheduler uses, plays
  with the master volume, publishes the shared playback session (in-app bar),
  and auto-clears the Stop state after the probed length; Stop hard-stops via
  `stop_playback`. Switching events stops a running preview so audio is never
  labelled as the wrong event.
- **Voice packs manager** is a sub-view of the Sound page (header "Voice
  packs" action): the existing PackCards (preview / remove / attribution),
  import from file/folder, and status message — no inline expansion.
- **Label fix:** the `Stepper` gained `label-width` (default 84 px); the trim
  stepper uses 96 px so "Auto-stop after" is not clipped.
- **QA knobs:** `TAWADU_DEBUG_VIEW=sound`, `TAWADU_DEBUG_SOUND_EVENT=<kind>`,
  `TAWADU_DEBUG_SOUND_PACKS=1` (packs sub-view). Captures in
  `docs/archive/screenshots/phase6-5/sound-*.png` (EN Adhan/Athkar/packs, AR Iqamah Ink).
- **Still manual:** listening check of Preview/Stop on a real audio device and
  a human click-through — layout, selection, warning, chime label and no-reflow
  are covered by tests + captures; the engine itself is unchanged.

### 5.11 Phase 5 implementation notes (release v0.2.0, 2026-12-17)

- **Version:** workspace `Cargo.toml` 0.1.2 → **0.2.0** (`tawadu --version`
  prints `tawadu 0.2.0`); the NSIS script reads the version from Cargo.toml.
  Release build verified (`cargo build --release -p tawadu-app`, 37 MB exe).
- **Release notes:** new [`CHANGELOG.md`](../../CHANGELOG.md) — explains the
  concepts plainly (adhan vs iqamah, alerts vs mosques), lists Added / Changed
  / Fixed / Documentation & QA, and the v0.1.x upgrade notes (settings additive;
  legacy iqamah migration card).
- **Screenshots:** the README gallery now shows the v0.2.0 surfaces — home
  Today summary, athkar start/session/complete, Sound master-detail (EN + AR
  Ink), Reminders, mosque editor — instead of the old congested list view.
  New captures committed in `docs/archive/screenshots/phase6-5/`; the Phase 6 set stays for
  calendar / city picker / Ramadan / high-latitude.
- **Copy review:** scanned `ui/main.slint` for literal visible strings — only
  symbols (`+`, `−`, `✓`) remain; every word is an `AppI18n` key; en/ar parity
  343 keys each (i18n parity + wiring guards green). New `sound-*` keys are
  mapped to the audio module in `scripts/gen_locales.py`.
- **Performance re-check** (release build, fresh profile, `scripts/bench_budgets.py`):
  cold start **0.26 s**, steady memory **~91–105 MB**, idle CPU **≈ 1.5 % of
  one core** over the 22 s window — same as the Phase 6 baseline
  (`docs/phase6-performance-budgets.md` §7). No change to the city-search or
  mosque-write budgets; the athkar increment is one DB write + a small view
  update (no 24-item rebuild) and Sound selection re-renders fixed-size models
  only (no reflow).
- **QA hooks:** `TAWADU_DEBUG_OPEN_MOSQUE_EDITOR_MS` added for the editor
  capture; the debug-view/section/sound/athkar knobs documented in
  `docs/development.md`.
- **Still a manual gate (not automated):** the §8.2 human checklists —
  listening to Preview/Stop on a real audio device, tray/Stop under a hidden
  window, and the three-task usability session. State transitions, honesty
  rules, label fixes and layouts are covered by the 345 tests and the
  captures.

## 6. Design system decisions

- **Tone.** Calm, precise, warm. The app is not a productivity dashboard.
  Athkar uses Amiri for Arabic and generous whitespace; settings use the
  existing IBM Plex Sans and card language.
- **Hierarchy.** One primary action per view. In the athkar session, the
  counter is primary; Reset/Review are secondary. In Sound, the event list is
  navigation; the voice list is the task.
- **Controls.** Steppers always show a unit and a reference point
  ("minutes after adhan"). Toggles say what they enable. Chips that act are
  buttons; chips that display are text. No tiny hit targets.
- **Progress.** Use a thin bar for set progress and a large numeral for the
  current count. Do not use both as the only signal; use text plus bar.
- **Completion.** Calm checkmark, summary, and a next action. No celebrations
  that interrupt a prayer or a recording.
- **Color.** Existing Plaster/Ink/Ramadan tokens. Gold remains the athkar
  marker; accent is primary; danger is destructive only. Contrast AA.
- **Typography.** Session Arabic 28–32 px, translation 14–16 px, metadata
  10–11 px. Settings labels 13 px, values 15 px semibold. Keep the existing
  scale; do not introduce a fourth font.
- **Motion.** 150–250 ms fade/slide for athkar advancement and voice
  selection. No bounce. If the platform or user preference prefers reduced
  motion, keep a cross-fade.
- **RTL.** Separate English/Arabic runs; no Latin inside Arabic strings; mirror
  progress and navigation. The codebase's duplicated LTR/RTL blocks are a
  maintenance cost; new components should be written RTL-aware from the start.
- **Density.** The settings page is still dense. Add a slim sticky section
  index (Location · Mosques · Reminders · Calculation · Appearance · Sound)
  if the bands remain below the fold. This is a jump-nav, not tabs: it does
  hide content, and it respects the Phase 5 decision to keep the honesty
  controls visible. Sound moving to its own page removes the largest block.

---

## 7. Implementation plan

### 7.1 Phases (each a green gate)

| Phase | Deliverable | Key files | Exit criteria |
|---|---|---|---|
| P0 — Reliability hotfixes | Immediate playback stop (app/tray/hotkey; trim relabeled as a maximum) and the mosque Add/edit defects (always-visible Add, visible editor, name-required, Done flushes/refreshes) | `main.rs`, `tray.rs`, audio engine/session, `ui/main.slint`, locales | 30s athan stops on one click; tray stop works with window hidden; Add works with 0 and N mosques; Done survives restart; no dead controls |
| 0 — Decide | Confirm defaults: 24h default, 0 = off, keep "Mosques" name, dedicated Sound page, no per-prayer offsets in v1, auto-save vs explicit save | — | Written decisions; no code |
| 1 — Time format | `TimeFormat` setting, formatter, Appearance control, quiet-hours input, apply to all clock surfaces | `tawadu-core/settings.rs`, new `time.rs`/formatter, `ui/main.slint`, locales | Formatter table; old JSON loads; all times consistent; CI |
| 2 — Places, Reminders & settings IA — **landed 2026-12-17** (see §5.8) | Remove iqamah steppers from Alerts; add Reminders helper/preview; two-pane settings IA; one save model; mosque editor clarity; migration/default mosque; home empty state | `main.rs`, `ui/main.slint`, `mosques.rs`, `scheduler.rs` copy, locales | No duplicate editable iqamah; migration tests; preview correct; settings tasks pass without help; visual gate — **automated + en/ar visual gate done; facilitated three-task session still open** |
| 3 — Athkar session — **landed 2026-12-17** (see §5.9) | Start screen, session, auto-advance, completion, reset confirm, core `next_incomplete`/`context_progress`, header entry, home summary | `athkar.rs`, `athkar_ui.rs`, `callbacks.rs`, `ui/main.slint`, `types.slint`, locales | Auto-advance and completion tests; no full-list rebuild per tick; RTL/visual gate — **automated + en/ar visual gate done (incl. home Today summary)** |
| 4 — Sound master-detail — **landed 2026-12-17** (see §5.10) | Dedicated Sound page, event list + detail, voice list, Default/chime semantics, event preview, fixed layout | `settings_ui.rs` audio, `callbacks.rs` `wire_audio`, `debug_hooks.rs`, `ui/main.slint`, `types.slint`, locales | Selecting Default does not resize; preview matches event; iqamah chime label; athkar warning — **automated + en/ar visual gate done** |
| 5 — Polish & release — **landed 2026-12-17** (see §5.11) | RTL/a11y pass, copy review, performance checks, screenshots, README/roadmap update, v0.2.0 | docs, locales, packaging | Full gate; manual checklist; release notes — **gate green, CHANGELOG + README gallery + release build + perf re-check done; human manual checklist remains a manual gate** |

### 7.2 Suggested sequence

1. **P0 reliability first** — the athan stop and the mosque Add/edit defects.
   Both are user-facing blockers in the current build, and the stop is part of
   the core prayer promise. They are smaller than the redesign and should not
   wait for it.
2. **Time format next** because it is small, testable, and changes every
   screen. It also gives the reminder preview a real format.
3. **Places, Reminders & settings IA** because it removes the reported
   redundancy and the migration is the risk. Do it before the athkar work so
   the settings mental model is settled.
4. **Athkar session** is the largest UX change; keep the existing list as
   Review while building the session, so there is always a working path.
5. **Sound master-detail** last among features because it is localized to one
   page, but do it before release; the layout-stability test is the point.
6. Polish and release together; do not stack a visual overhaul on top of
   unfinished behavior.

### 7.3 Data and migration notes

- No SQLite schema change is required for this plan. Athkar progress is
  already per context/day; the new logic derives state from it. If a
  `last_session` field is added, keep it optional and non-critical; losing it
  must not lose counts.
- Settings JSON gains `time_format` (default 24h) and possibly a
  `reminders` view flag; both `serde(default)`. Do not rename existing keys.
- The mosque/legacy-iqamah migration is the only data-adjacent risk. Write a
  test that loads a pre-change settings blob with non-zero global iqamah and
  no active mosque, and asserts the UI offers the default-mosque action
  without mutating the blob until the user chooses.
- Keep the fired-event ledger and athkar progress untouched. A new UI must not
  re-fire notifications or reset counts.

### 7.4 Risks

| Risk | Impact | Mitigation |
|---|---|---|
| Removing Alerts iqamah steppers strands users who only set global iqamah | Medium | Legacy fallback + explicit "save as default mosque" action; tests |
| Stop control is missed when the window is minimized or behind another app | High (prayer moment) | In-app now-playing bar + tray Stop + global hotkey; acceptance requires tray stop with window hidden |
| Add Mosque is still missed or looks static because the editor is below the fold | High (blocks iqamah setup) | Always-visible Add; dedicated/immediately focused editor; name-required; Done flushes/refreshes; manual add test with 0 and N mosques |
| Auto-save vs explicit Save is implemented half-way, recreating the confusion | Medium | One save model only; recommended auto-save with explicit status; no mixed Save button |
| Tray menu does not update when playback starts/stops | Medium | Single playback-session state; rebuild/enable tray item on transitions; test |
| Auto-advance skips an item or double-advances on rapid taps | Medium | Pure `next_incomplete`, UI lock during transition, tests |
| Completion shows but progress is wrong (items vs repeats) | Medium | One `context_progress` source; tests for both |
| Sound master-detail is a large UI rewrite | Medium | Keep the audio model and callbacks; incremental page; visual diff |
| 12-hour formatting changes every surface at once | Medium | One formatter, tests, screenshots; computation untouched |
| RTL regressions from new components | Medium | New components RTL-aware; en/ar visual gate |
| 980×620 window cannot fit new content | Low–Medium | Design to the window; inner scroll regions; consider resize later |
| Scope creep: per-prayer alerts, per-mosque locations, athkar audio | High | Explicitly out of scope for v1; follow-up list |

---

## 8. Testing and QA

### 8.1 Automated

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, CI on ubuntu/windows/macos.
- New unit tests:
  - time formatter: 24h/12h, midnight/noon, both locales, settings migration;
  - scheduler/preview: pre-adhan before adhan, iqamah after adhan, active
    mosque wins, no mosque hides iqamah, preview uses the same timeline;
  - athkar: `next_incomplete`, `context_progress`, completion, morning/evening
    independence, day rollover, rapid-increment state transitions;
  - settings: old JSON loads, new fields default, mosque fallback resolution;
  - audio: Default resolution, iqamah chime, athkar no-clips warning, removed
    pack fallback, no volume/trim side effects.
- Add pure tests before UI tests where possible. The repo has no Slint UI test
  harness; use the existing visual-capture scripts and a manual gate for
  layout. If a harness is added, target the session and Sound page.

### 8.2 Manual checklists

**Time format**
- [ ] Home list, next prayer, next iqamah, calendar, tray tooltip, reminder
      preview, quiet hours all match the selected format.
- [ ] Countdown is still a duration; no AM/PM on it.
- [ ] 00:00/12:00/13:00 cases look right; Arabic 12h markers correct.
- [ ] Changing the format updates without recomputing prayer times.

**Mosques / Reminders**
- [ ] No iqamah steppers in Alerts/Reminders.
- [ ] Editing a mosque updates the next-iqamah card and the reminder preview.
- [ ] Removing the active mosque shows the fallback/no-iqamah state explicitly.
- [ ] Legacy global iqamah offers "save as default mosque" and preserves data.
- [ ] Pre-adhan helper says "before adhan"; iqamah helper says "start of prayer,
      after adhan"; preview shows both times.
- [ ] Quiet hours respect the time format and do not suppress the athan.
- [ ] Add Mosque is visible with zero and with one or more mosques.
- [ ] Add opens an editor that is visible without unexpected scrolling; name
      is required; Done persists (verify by restart).
- [ ] Changing an offset updates the row summary and next-iqamah immediately.
- [ ] Activation is explicit and does not fight Edit/Remove.

**Playback stop**
- [ ] 30-second athan: one click on Stop silences immediately, before any trim.
- [ ] Same with the window minimized/hidden, from the tray.
- [ ] Stop works for iqamah, athkar, chime, and previews.
- [ ] After Stop, the next prayer still fires on schedule; no replay.
- [ ] The trim/auto-stop setting is labelled as a maximum, not the stop.

**Athkar**
- [ ] Header Athkar opens the start screen; all four contexts reachable,
      including Sleep.
- [ ] Starting a set shows one item; counting advances; last item completes.
- [ ] Auto-advance does not skip or repeat; rapid taps are safe.
- [ ] Completion shows items and repeats; Reset requires confirmation.
- [ ] Reopen resumes at the first incomplete; day rollover resets.
- [ ] Morning and evening progress do not leak.
- [ ] The 1s tick does not rebuild the list or jump the card.
- [ ] RTL and 12/24h (if times shown) look right.

**Sound**
- [ ] Four events listed; selecting one shows its detail.
- [ ] Default is distinct; iqamah shows built-in chime; athkar no-clips warns.
- [ ] Selecting Default does not change page height, row positions, volume,
      trim, or mode.
- [ ] Preview plays the selected event and can be stopped; no overlap.
- [ ] Removed pack falls back honestly; status line is clear.
- [ ] Voice list scrolls without moving the page.

### 8.3 Performance

- Settings recompute stays cheap; the 1s tick does no athkar list rebuild.
- Increment path: one DB write, one small view update, no full 24-item rebuild.
- Sound page: fixed layout; voice list scrolls independently.
- Keep the existing performance budgets for city search and mosque writes;
  add a note for the athkar increment and Sound selection (no regressions).

---

## 9. Rollout and release

- **Version:** v0.2.0 feature release (or the next minor), with a changelog that
  explains the concepts: adhan vs iqamah, alerts vs mosques, and the new
  athkar session.
- **Compatibility:** settings JSON is additive; no destructive migration.
  Keep the old settings blob readable; log and surface load failures as today.
- **Docs:** update `README.md` feature bullets, `docs/ROADMAP.md` (add Phase
  6.5 or renumber mobile), and the relevant string docs. Regenerate locales
  with `python3 scripts/gen_locales.py`; run the locale parity test.
- **Screenshots:** capture the new home/start/session/completion, Reminders,
  Mosque editor, Sound master-detail in Plaster and Ink, EN and AR. Replace or
  add to the gallery; do not let the README show the congested list view as
  the default.
- **Rollback:** settings are additive; a downgrade reads the new field as the
  default and ignores unknown fields only if the serializer allows it. Test
  downgrade with a v0.1.x settings blob. Keep the build artifacts for one
  minor release.

---

## 10. Open decisions

1. **Default time format:** 24h (recommended, preserves behavior) or detect
   the system locale? Recommendation: 24h default with an explicit choice;
   add system detection only if users ask.
2. **0 iqamah:** keep "off" (recommended) or mean "same as adhan"? The current
   code and the Phase 5 doc treat 0 as not set. Keep off; document it. If
   users need "at adhan", that is a separate value.
3. **Band name:** keep "Mosques" or rename to "Iqamah / Places"? Recommendation:
   keep "Mosques" for continuity, with a helper that explains iqamah. Rename
   only if the app later supports multiple locations.
4. **Sound page:** dedicated page (recommended) vs a well-spaced section.
   A dedicated page fixes the density and the reflow; it is more files but
   clearer.
5. **Per-prayer pre-alert offsets:** out of scope for v1. A single "before
   adhan" value is enough to resolve the ambiguity. Follow-up if users ask.
6. **Athkar audio:** optional per-item recitation later. Do not make it part
   of v1; the corpus has no word timestamps and the counting flow should work
   silently.
7. **Window resizing:** keep 980×620 for v1; design to it. Consider resizable
   after the layout is stable, especially if the settings index is added.

---

## 11. Success metrics

- A first-time user can answer "before or after prayer?" from the Reminders
  screen without help; the preview shows the actual times.
- A 30-second athan stops on one click/keypress immediately, and the same is
  true from the tray with the window hidden.
- Add Mosque works with zero and with existing mosques; the editor is visible;
  values persist after restart; no dead or seemingly static control.
- A first-time user can complete add-mosque, change-pre-adhan, and change-time-
  format tasks without help; duplicate editable controls are gone.
- No editable iqamah fields outside a mosque profile; a code review finds one
  source of truth.
- A user can complete a sleep athkar set in one sitting with automatic
  advancement and sees a clear completion state; no manual scrolling between
  items.
- Selecting Default in Voice per event produces no layout change (visual diff).
- 12-hour and 24-hour are consistent across all clock surfaces in a screenshot
  audit.
- Existing notification, tray, audio-pack, calendar, and high-latitude
  behavior still passes its tests and manual checks.

---

## Appendix A — Wireframes

### A.1 Reminders (after cleanup)

```
┌─ Reminders ──────────────────────────────────────────────┐
│ ☐ Remind me before adhan        [10] min                  │
│    Sent before the call to prayer. 0 = off.               │
│ ☐ Iqamah alert                                        │
│    At the start of prayer, after the adhan.               │
│    Active: Al-Noor · Dhuhr 11:54      [Add a mosque]      │
│                                                          │
│ Next reminders                                           │
│ Today · Fajr    adhan 5:12 AM · reminder 5:02 AM          │
│ Today · Fajr    iqamah 5:30 AM                            │
│ Today · Dhuhr   adhan 12:10 PM · reminder 1:00 PM         │
│                                                          │
│ Notifications: Athan ✓ · Athkar ✓ · System ✓              │
│ Quiet hours: 10:00 PM – 6:00 AM   [edit]                  │
└──────────────────────────────────────────────────────────┘
```

### A.2 Athkar start

```
┌─ Athkar ─────────────────────────────────────────────────┐
│ Choose a set. Progress is saved for today.                │
│ ┌─────────────────────┐ ┌─────────────────────┐          │
│ │ ☀ Morning           │ │ ☾ Evening           │          │
│ │ After Fajr          │ │ After Asr           │          │
│ │ 12/24 · 96/354      │ │ 0/24 · 0/354        │          │
│ │ [ Start ]           │ │ [ Start ]           │          │
│ └─────────────────────┘ └─────────────────────┘          │
│ ┌─────────────────────┐ ┌─────────────────────┐          │
│ │ 🕌 After prayer      │ │ 🌙 Sleep            │          │
│ │ After each prayer   │ │ After Isha          │          │
│ │ 0/8 · 0/49          │ │ 0/13 · 0/15         │          │
│ │ [ Start ]           │ │ [ Start ]           │          │
│ └─────────────────────┘ └─────────────────────┘          │
│ [ Browse all ]                                            │
└──────────────────────────────────────────────────────────┘
```

### A.3 Athkar session

```
┌─ ‹ Back   Morning athkar        Auto ●   Reset ──────────┐
│ Item 3 of 24                  96 / 354                   │
│ ▓▓▓▓▓▓▓▓▓▓▓▓░░░░░░░░░░░░░░░░░░░░                         │
│                                                          │
│                                                اللَّهُ أَكْبَرُ │
│                                                Allah is the greatest. │
│                                                (transliteration)      │
│                                                Hisn al-Muslim · #3     │
│                                                          │
│                                            [   3 / 33   ] │
│                                                          │
│                                            ◀  Review    │
└──────────────────────────────────────────────────────────┘
```

### A.4 Sound master-detail

```
┌─ Sound ───────────────────────────────────────────────────┐
│ ┌ Event ─────────┐ ┌ Adhan ─────────────────────────────┐ │
│ │ ● Adhan        │ │ Voice                                      │ │
│ │   Iqamah       │ │ (•) Default — pack default                 │ │
│ │   Athkar       │ │ ( ) Al-Noor · Reciter A                    │ │
│ │   Alert chime  │ │ ( ) Beautiful Adhan                       │ │
│ │                │ │                                           │ │
│ │ Al-Noor        │ │ Playback   [Sequential] [Shuffle]          │ │
│ │ Beautiful      │ │ [ Preview ]              [Stop]            │ │
│ │ Adhan          │ │                                           │ │
│ │                │ │ This pack has no adhan clips.              │ │
│ │                │ │                                           │ │
│ │ Playback       │ │ Volume [────●──] 80%                       │ │
│ │ Volume …       │ │ Adhan stop after [0] s (none)              │ │
│ └────────────────┘ └────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────┘
```

---

## Appendix B — Copy deck (new keys, examples)

Key names are proposals; the string docs and generator remain the source of
truth. English/Arabic values are starting points for review, not final copy.

| Key | English | Arabic (draft) |
|---|---|---|
| `reminders-heading` | Reminders | التذكيرات |
| `reminders-before-adhan` | Remind me before adhan | تذكير قبل الأذان |
| `reminders-before-adhan-help` | Sent before the call to prayer. 0 turns it off. | يُرسل قبل الأذان. اضبطه على صفر لإيقافه. |
| `reminders-iqamah` | Iqamah alert | تنبيه الإقامة |
| `reminders-iqamah-help` | At the start of prayer, after the adhan. Uses your active mosque. | عند بداية الصلاة بعد الأذان. يستخدم مسجدك النشط. |
| `reminders-no-mosque` | No iqamah times set. Add a mosque to enable iqamah alerts. | لم تُضِف أوقات الإقامة. أضف مسجدًا لتفعيل تنبيهات الإقامة. |
| `reminders-next` | Next reminders | التذكيرات القادمة |
| `mosque-help` | Iqamah is when prayer begins. Add a place to set its iqamah times. | الإقامة هي وقت بداية الصلاة. أضف مكانة لضبط أوقات الإقامة. |
| `mosque-offsets-help` | Minutes after the adhan. 0 means no separate iqamah for this prayer. | الدقائق بعد الأذان. صفر يعني عدم وجود إقامة منفصلة لهذه الصلاة. |
| `time-format` | Time format | صيغة الساعة |
| `time-24h` | 24-hour | 24-hour |
| `time-12h` | 12-hour | 12-hour |
| `athkar-start-title` | Choose a set | اختر مجموعة الأذكار |
| `athkar-start-body` | Progress is saved for today. | تُحفظ التقدم لليوم. |
| `athkar-item-progress` | Item { $done } of { $total } | مجموع { $done } من { $total } |
| `athkar-reps-progress` | { $done } of { $total } | { $done } من { $total } |
| `athkar-complete-title` | { $context } complete | اكتملت { $context } |
| `athkar-complete-body` | { $items } of { $items } · { $reps } of { $reps } | { $items } من { $items } · { $reps } من { $reps } |
| `athkar-reset-title` | Reset today's set? | إعادة ضبط اليوم؟ |
| `athkar-reset-body` | The count will return to zero. | سيُعاد العد إلى الصفر. |
| `sound-events` | Events | الأحداث |
| `sound-voice` | Voice | الصوت |
| `sound-voice-default` | Default — pack default | الافتراضي — افتراضي الحزمة |
| `sound-built-in-chime` | Built-in chime | النغمة المدمجة |
| `sound-no-athkar-clips` | This pack has no athkar clips. Choose a pack that does. | هذه الحزمة لا تحتوي على أذكار. اختر حزمة تحتوي عليها. |
| `sound-preview` | Preview | معاينة |

---

## Appendix C — Test matrix (summary)

| Area | Cases |
|---|---|
| Time format | 00:00, 00:05, 09:05, 12:00, 12:05, 13:00, 23:59; EN/AR; 24/12; old settings |
| Mosques | no mosque; active; legacy only; remove active; all zero; Arabic name; remove last |
| Reminders | pre-adhan 0/off; iqamah on/off; no mosque; quiet hours; preview anchors |
| Athkar | empty; partial; complete; last item; rapid taps; day rollover; morning/evening isolation; reset confirm; RTL |
| Sound | default; explicit pack; iqamah chime; athkar no clips; removed pack; select does not resize; preview; volume/trim unchanged |
| Regression | notifications, tray, scheduler, calendar, city picker, high-latitude, audio packs |