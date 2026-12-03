# T2 — Phase 6C packaging: Windows installer first, macOS/Linux flagged or CI-packaged

**Goal:** an installable Windows installer built by a committed, reproducible
script (with evidence), plus an honest status for macOS `.app` and Linux
AppImage — built-and-flagged, or CI-packaged — never claimed unverified.
Do this **after T1 has merged 6B into main** (work on a fresh branch off main).

## What exists today (verified 2026-12-03 — all UNTRACKED)

- `packaging/tawadu_installer.nsi` — NSIS MUI2 script. **Broken references:**
  its header says "Build: Run `packaging\build_windows.ps1`" — **that script
  does not exist**. Version is hardcoded `0.1.0` (must come from
  `cargo metadata`).
- `packaging/build_windows.xml` — a WiX project. The approved plan
  (`docs/phase6-packaging-sources.md`, `docs/ROADMAP.md`) is **NSIS only** —
  decide: delete it, or archive it with a one-line note. Don't ship two
  installers.
- `packaging/scripts/build_macos_app.sh` — references
  `packaging/templates/Info.plist`, **which does not exist**. Never run on
  this machine.
- `packaging/scripts/build_appimage.sh` — never run on this machine.
- `packaging/assets/` — an 80 MB **staging copy** (fonts, cities.db, athkar
  JSON, voices, licences, plus a built `tawadu-app.exe`). **Must not be
  committed** — only `*.exe` is gitignored; the `.db`/`.ttf`/`.ogg` copies
  would bloat the repo. Add a `packaging/.gitignore` (or root entry) covering
  the staging, and have the build script **regenerate staging from
  `assets/` at build time** instead of keeping a committed copy.

## What the packaged app actually needs at runtime (verified)

- **`cities.db` is the ONLY runtime asset.** It is loaded from
  `assets/cities.db` or `cities.db` beside the exe (`main.rs` ≈ line 1007,
  dev fallback ≈ line 1014). Everything else is **embedded at compile time**:
  fonts (`fontique` include-bytes in `ui`/`main.rs`), athkar corpus
  (`Corpus::bundled()`), starter voice packs (`crates/tawadu-audio/src/bundled.rs`
  includes the ogg + manifest + licence). So the installer ships:
  **exe + cities.db** (optionally a `LICENSES`/credits file for the About page).
- If you change where assets are read from, update this section — the whole
  packaging design hangs off it.

## Steps — Windows (the verifiable part)

1. Branch off `main` (post-T1), e.g. `feat/phase6c-windows-packaging`.
2. Write `packaging/build_windows.ps1`:
   - `cargo build --release`
   - stage dir (e.g. `packaging/stage/`, gitignored): copy
     `target/release/tawadu-app.exe`, `assets/cities.db`, licence files.
   - read version from `cargo metadata --no-deps` (pass into NSIS via
     `/D APP_VERSION=…` or define injection).
   - run `makensis packaging/tawadu_installer.nsi` (NSIS must be installed;
     note the install step in the script header).
3. Fix the NSIS script accordingly (version, staged paths, output to `dist/`).
4. Decide the WiX XML's fate (delete + note in PR is fine).
5. **Build and install-verify on this machine:** install to a clean state,
   confirm files land where the app reads them (`cities.db` beside exe or in
   `assets/`), launch, verify prayer times render **and city search works**
   (city search = proof cities.db was found), play an adhan (embedded voice —
   works without the staging), then uninstall and confirm removal.
   (Per-machine install into `$PROGRAMFILES64` needs admin — the script
   currently assumes it; keep that choice but document it, or switch to
   per-user if the gate/pragmatics prefer no-UAC first run — record the
   decision in the PR.)
6. **Evidence for the PR:** build log tail, installer filename + size,
   installed-file list, a screenshot of the running installed app. Commit
   only scripts + `.nsi` (+ `.gitignore`) — **no binaries, no staging**.
7. PR → CI ×3 green (CI has no packaging job; the installer is not built in
   CI — that's expected and noted) → merge.

## Steps — macOS and Linux (not verifiable here)

No macOS or Linux machine exists on this host, so pick one honest path per
platform and record it:

- **Option A (cheap, recommended first):** make the scripts correct and
  self-contained (`packaging/templates/Info.plist` for macOS; review
  `build_appimage.sh` deps), mark both **unverified** in the PR + ROADMAP,
  verify later on real hardware.
- **Option B (stronger):** add a **packaging job to CI**
  (`.github/workflows/ci.yml`): a `macos` runner executes
  `build_macos_app.sh` and uploads `tawadu.app` as an artifact; an `ubuntu`
  runner executes `build_appimage.sh` and uploads the AppImage. CI build
  success is build-evidence only — install-verification on real hardware
  stays a flag.
- Either way: **never claim macOS/Linux packaging works without evidence.**

## Done-when

- `dist/` contains a working Windows installer produced by a committed script
  with evidence in the merged PR.
- `packaging/` is committed as **scripts + config only** (staging gitignored,
  regenerated at build time).
- macOS/Linux status is explicit in `docs/ROADMAP.md` (built-in-CI /
  unverified-flagged) — not silently absent.

## Pitfalls

- 80 MB staging in a commit = repo death. Check `git status` before
  committing; `git check-ignore` anything you're unsure about.
- NSIS version hardcoded vs Cargo version drift → installer/About page
  mismatch.
- Don't move `cities.db` loading around "to make packaging easier" — that
  touches app behaviour; if it becomes necessary, it's its own PR with tests.
- The app is single-instance by design; an installer that launches the app
  post-install is fine, but test the "second copy" path once.
