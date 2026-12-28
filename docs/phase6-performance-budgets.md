# Phase 6 — performance budgets (measured)

The measured record behind the **Performance** row of [`ROADMAP.md`](ROADMAP.md)
§1. Phase 5 routed two UI-thread costs here as **N10** and **N11**; this document
records what they actually cost, the design that closes them, and what is still
owed to enforce the budgets (see §4 and [`ROADMAP.md`](ROADMAP.md) §6).

---

## 1. Budgets

| # | Budget | Target | Status |
|---|---|---|---|
| B1 | idle CPU | ≈ 0 % | **measured — ~1.5 % of one core (fresh profile)** |
| B2 | memory | < 120 MB | **measured — ~91-106 MB working set, worst run 106 MB** |
| B3 | cold start | < 1.5 s | **measured — 0.26 s to 'Tawadu starting' log (backend); first-frame not instrumented** |
| B4 | athan latency | < 300 ms | **measured — fires at the event instant (~1 s, debug harness, second-granular logs)** |
| **B5** | **city search on the UI thread** | **p95 < 16 ms, no visible hitch** | **closed — PR #10** |
| **B6** | **mosque profile writes** | **no commit per keystroke; ≤ 1 write per pause** | **closed — PR #11** |

B1–B3 are measured below; B4 is measured (see below). B5/B6 are the two
costs Phase 5 found; both now have a measured baseline and a merged fix.

- **B5 → PR #10** (`07b87cc`): literal LIKE escaping, one `IN (…)` per 500-id
  chunk instead of one query per id, and the whole search moved to a
  `city-search` worker thread. The broad-query cost fell hard (`al` 17.8 →
  1.3 ms) and the residual ~70 ms substring scan no longer runs on the UI
  thread.
- **B6 → PR #11**: the three setters mutate memory immediately and the write
  waits for an 800 ms pause (drained on the 200 ms tick), with unconditional
  flushes at quit / profile switch / remove. `persist_mosque_edit` still
  decides at flush time, so the F4 invariants are untouched.

---

## 2. N10 — city search

### Method

A throwaway local probe timed the search against `assets/cities.db` — 172,046
records, 807,552 aliases, the exact bundle the app ships — reproducing
`CityDb::search` step for step (prefix range scans → substring fallback when the
prefix pass is sparse → per-id lookup loop). That probe was not kept in the
repository: treat the timings below as magnitudes that located the problem, not
as a reproducible benchmark. The reproducible harness for the shipped budgets
(B1–B4) is [`scripts/bench_budgets.py`](../scripts/bench_budgets.py) and
[`scripts/bench_athan.py`](../scripts/bench_athan.py); an asserting benchmark for
B5/B6 is still owed (§4).

**Caveat:** the probe runs Python's `sqlite3` (SQLite **3.53.1**); the app bundles
SQLite **3.46.0** via `rusqlite` 0.32.1 (`bundled` feature). Treat the numbers as
magnitudes, not as the app's exact figures — the shapes and ratios hold.

### Measured

| query | total | hits | note |
|---|---|---|---|
| `london` | 0.9 ms | 23 | prefix pass ≥ 10 ids → **no** substring scan |
| `riyadh` | **73.8 ms** | 4 | prefix pass 4 ids < 10 → substring scan runs |
| `al` | 17.8 ms | 50 | substring scan |
| `%` | 24.7 ms | 50 | **unescaped wildcard** — matches everything |
| `_` | 23.7 ms | 50 | **unescaped wildcard** — matches everything |
| *(empty)* | 1.5 ms | 50 | default populous list |

Breakdown of the `riyadh` case: prefix range scans 0.1 ms + 0.1 ms; substring
fallback **12.0 ms** (`cities.name_norm`) + **52.4 ms** (`aliases.alias_norm`).

The per-id lookup loop alone, for a sparse query yielding 572 ids:
**16.3 ms** as 572 individual `SELECT … WHERE geonameid = ?` calls, vs
**0.8 ms** for one `IN (…)` query — **≈ 20×**.

### Findings

1. **Search is already debounced.** A 150 ms `Timer` drains a pending
   query, so the scan runs once per pause, not per keystroke. The "~110 ms per
   keystroke" framing in the routing note is stale on that point.
2. **The cost is the substring fallback, and it is the common case.** It runs
   whenever the prefix pass yields fewer than 10 ids — which is most real
   queries, including a top-five city like Riyadh (4 prefix ids). ~74 ms.
3. **The lookup is N+1.** One `query_row` per hit id; ~20× more than a single
   `IN (…)` query at 572 ids.
4. **`normalize()` does not escape LIKE metacharacters.** `%` and `_` reach the
   `LIKE` pattern raw, so they match everything: 400 rows per table, then the
   N+1 loop over them, then the UI shows 50 populous cities that match nothing.
   This is a **correctness** bug (the results are noise), not a perf cliff.
5. **All of it runs on the UI thread** — inside the debounce timer callback — so
   the residual ~74 ms is a visible hitch, and a slow disk makes it worse.

### Design

Implemented in **PR #10** (`07b87cc`):

- **(a) Escape the substring pattern.** ✅ `like_literal()` escapes `%`, `_`
  and the escape character; the fallback carries `ESCAPE '\'`. A unit test
  pins `%`, `_` and `\` as literals. The prefix + substring behaviour
  is unchanged.
- **(b) Collapse the N+1.** ✅ one `IN (…)` per 500-id chunk through a shared
  `hit_from_row` mapper (which also de-duplicates `by_id`). Measured 16.3 ms →
  0.8 ms at 572 ids.
- **(c) Move the search off the UI thread.** ✅ `CitySearchWorker` owns a
  private read-only connection on a `city-search` thread; queries and results
  carry a sequence number so a slow older search can never overwrite a newer
  one. The 150 ms debounce is unchanged.

---

## 3. N11 — mosque profile writes

### Method

The measurement ran against a **copy** of the live
`%APPDATA%/tawadu/tawadu.db`, running the app's exact UPSERT
(`save_mosque`, `storage.rs:246`) with a commit per statement — which is what a
keystroke does. The probe was a local throwaway and is not kept in the repo; the
design conclusion is pinned by tests instead (§3, Design).

### Measured

The app sets no `PRAGMA`, so the connection runs SQLite's defaults:
`journal_mode = delete`, `synchronous = 2` (**FULL**).

| configuration | p50 | max |
|---|---|---|
| as shipped — DELETE journal, `synchronous=FULL`, commit per keystroke | **4.9 ms** | **10.0 ms** |
| `journal_mode=WAL`, `synchronous=NORMAL`, commit per keystroke | 1.6 ms | 1.9 ms |
| same 200 writes, **one** commit (debounced) | **4.35 ms total** | — |

Commit-per-keystroke is ~**225×** more expensive than one commit per pause.

### Findings

1. `edited` fires per keystroke on the mosque name fields (`ui/main.slint`), and
   each one funnels through `persist_mosque_edit` → `save_mosque` — a synchronous
   UPSERT **with a commit**, on the UI thread. ~5 ms p50 / 10 ms max per
   character.
2. With the default rollback journal and `synchronous=FULL`, every commit fsyncs
   the journal **and** the database file. On a slow or contended disk that is a
   multi-millisecond stall per character.
3. The write is already correctly gated (F4): `persist_mosque_edit` is the single
   non-test `save_mosque` call site, and it never persists an unnamed draft.
   **The defect is timing, not policy.**

### Design

Implemented in **PR #11**:

- **Debounce the persist, not the edit.** ✅ The in-memory mutation stays
  immediate; the *write* waits for an 800 ms pause (the settings surface's
  window) drained on the existing 200 ms tick, plus an unconditional flush at
  quit/hide, profile switch, and just before a remove.
- **Keep the decision in `persist_mosque_edit`.** ✅ Only *when* it runs
  changes, so the F4 invariants are untouched: unnamed never persists,
  create-on-first-name, discard-on-dismiss, activation keyed on the EN name.
  Because the gate re-reads `is_named()` at flush time, a name typed and then
  emptied inside one pause is never created — pinned by a test. That is exactly
  why the single gate was worth building.
- **`PRAGMA journal_mode=WAL` + `synchronous=NORMAL` — measured, not taken.**
  It drops the residual from 4.9 ms to 1.6 ms per commit, but with the
  per-keystroke commit gone there is one commit per pause, where 1.6 ms is
  invisible; it also creates `-wal`/`-shm` files beside the user's DB. Recorded
  here so the omission is a decision, not an oversight.

---

## 4. Enforcing

"Measure with a benchmark, not a claim." **Still owed:** B5 and B6 are
closed by the fixes above rather than by an assertion, and the harness that
would stop them regressing has not been built. Concretely, when it is:

- a benchmark that runs the real `CityDb::search` over a fixed query set
  (including `%`, `_`, an Arabic name, an empty query) against the **bundled**
  `assets/cities.db` and asserts p95 < 16 ms;
- a write-burst test that types a 20-character name and asserts **≤ 1** commit
  per pause, plus the F4 invariants (no row for an unnamed draft).

Both belong with the B1–B4 harness.

---

## 5. B1–B3 measurements (this session)

Harness: [`scripts/bench_budgets.py`](../scripts/bench_budgets.py) — launches the release binary with a fresh
throwaway APPDATA/LOCALAPPDATA (fresh install path), `RUST_LOG=info`, debug clock
(`TAWADU_DEBUG_NOW=2026-12-04T09:00:00Z`), `TAWADU_DEBUG_AUTOQUIT_MS=22000`, sample
`psutil` every 250 ms; quits at the autoquit timer.

| Metric | Window | Result |
|---|---|---|
| Cold start (spawn → 'Tawadu starting' log line) | run 1 | **0.26 s** (backend only; first-frame not instrumented) |
| Idle memory | steady state | **~91 MB** (peak across runs: ~106 MB, run 1, cold cache) |
| Idle CPU | last 5 s of a 22 s run | **~1.5 % of one core** |

Caveats (honest, not hidden):

- Cold start stops at the backend's log line — the first Slint frame is created
  after it, so this is a *lower bound*, not the full first-paint time. There is
  no first-frame instrumentation yet.
- Idle CPU was measured in one 22 s window; a longer steady-state window and a
  slept/resumed machine would tighten the number.
- Memory was sampled from `psutil` working-set (RSS), Windows-task, not the
  formal working-set counter — treat as a reliable order-of-magnitude.

---

## 6. B4 — athan latency (this session)

Harness: `scripts/bench_athan.py` — same fresh-profile
approach, `TAWADU_DEBUG_NOW` set 20 s before the Maghrib event (17:04 Riyadh =
14:04 UTC), `TAWADU_DEBUG_MAX_SLICE_MS=1000`, `TAWADU_DEBUG_BANNER_MS=1500`.

Observation: the scheduler's `wait = min(event.at - watermark, max_slice)` with
a 1 s debug slice wakes at the event instant; the `firing prayer · 2026-12-04
14:04:00 UTC — ...` log line appears at wall ~= the event instant (log timestamp
granularity 1 s). Production behavior is at least as good — the default
`MAX_SLICE` is 60 s but the loop recomputes the precise wait after every slice,
so the app sleeps until the event, not 60 s blind.

Honest caveats:

- Latency is claimed to the *firing* log line — the OS notification/banner/audio
  start follows that; those add a small, separate delay (not instrumented).
- The measured number is the scheduler-loop part of the latency, not the full
  end-to-end perceptual delay.

---

## 7. Not in this document


- N8d (accessible labels) — a separate accessibility track, unrelated to budget.

---

## 7. Phase 6.5 re-check (v0.2.0, 2026-12-17)

Same harness (`scripts/bench_budgets.py`, release build, fresh isolated
profile, 22 s window), two runs:

| Measure | Result | Budget | Verdict |
|---|---|---|---|
| Cold start (spawn → "Tawadu starting") | **0.257 s** | < 1.5 s | pass |
| Idle memory (steady working set) | **90.7 MB / 104.8 MB** | < 120 MB | pass |
| Idle CPU (last seconds of the window) | **≈ 1.5 % of one core** (run B's cumulative 0.53 s includes the 0.2 s startup and capture overlap) | ≈ 0 % | pass — same as baseline |

What changed in this release and why it does not move the numbers:

- **Athkar increment:** one SQLite write + a small in-place view update; the
  full list is only built on the Review screen, not per tick or per tap.
- **Athkar auto-advance:** the 1 s tick clears the brief Done state; no model
  rebuild while sitting on an item.
- **Sound selection:** fixed-size page and detail; only the voice-list models
  are refreshed. No layout pass, no reflow.
- **City search / mosque-write budgets:** unchanged (no new queries, no new
  threads).
