# Attribution & licences

Tawadu's code is MIT. Everything bundled besides the code keeps its own licence.
**Every bundled file needs an entry here and a licence file in `assets/licenses/`.**

## Status (2026-12-28)

**Bundled** means the bytes ship inside the app today. **Not bundled** is a candidate
that is recorded for a future pack and is not in the repository.

| Source | Contents | Licence | Bundled | Evidence / status |
|---|---|---|---|---|
| Wikimedia Commons — *Beautiful adhan* (Adam-synagda) | `assets/voices/starter-beautiful-adhan` — 2:34 full adhan, all five prayers | CC0-1.0 (`assets/licenses/commons-beautiful-adhan.txt`) | **Bundled (starter voice pack)** | manifest attribution + source URL + SHA-256 pinned in the pack manifest; `scripts/verify_audio_sources.py` |
| Wikimedia Commons — *Adhan* (Aishatu98) | `assets/voices/starter-adhan-announcement` — 0:42 short announcement, suited to pre-alerts / iqamah | CC0-1.0 (`assets/licenses/commons-adhan-short.txt`) | **Bundled (starter voice pack)** | same as above |
| Wikimedia Commons (other recordings: Makkah, Madinah, Malmö, …) | Adhan recordings | CC0 / CC BY 3.0 / CC BY-SA 4.0 | Not bundled | usable with attribution if a pack is added; per-file ledger in [`audio-sources.md`](audio-sources.md) |
| Ministry of Islamic Affairs (MoIA) | Adhan + athkar recordings | Permission via ministry contact (verbal) | Not bundled | cleared to use; keep the written/email record. No MoIA recording ships in the repo |
| `YousefAsalya/Islamic-Pro-azkar-API` | Hisn al-Muslim TEXT: 132 categories / 267 items, AR/EN | MIT (`assets/licenses/azkar-api-mit.txt`) | **Bundled (text only)** | pinned `d793023e`; per-file SHA-256 + `scripts/verify_athkar_corpus.py`; ledger [`athkar-corpus.md`](athkar-corpus.md). Recitation MP3s are **not** bundled (third-party performance rights, separate check) |
| OpenDua dataset (Human Development Fund) | Adhkar text | CC BY 4.0 | Not bundled | documented fallback only; usable with attribution |
| GeoNames `cities1000.zip` | Derived city DB: 172,046 cities, AR/EN search aliases, IANA timezones | CC BY 4.0 (`assets/licenses/geonames-cities1000-cc-by-4.0.txt`) | **Bundled (derived SQLite only — raw zip never in repo)** | pinned raw SHA `07702304…`, derived SHA `68ff610c…`; `scripts/build_city_db.py`; ledger [`phase5-city-sources.md`](phase5-city-sources.md) |
| Athkar recitation audio | — | — | Not bundled | `assets/athkar/` holds text only (`ar.json`, `en.json`); recitation needs a separate performance-rights check |
| `Kiwifu/adhan-mp3` | 224 adhan MP3s | **no LICENSE file** | Not bundled | do not bundle until licensed |
| `assabile.com` | Adhan / athkar downloads | free downloads, no redistribution grant | Not bundled | verify before bundling |
| `mohammed-2-5/islamic-library-data` | data + 4 adhan | **no LICENSE** | Not bundled | avoid |

The built-in **alert chime and iqamah floor** are not an asset: they are
synthesised at runtime in `crates/tawadu-audio/src/chime.rs`, so there is no
recording and no licence to track.

## Rules

1. One entry per third-party asset: source URL, author/reciter, licence, version/date, exact attribution text.
2. Store as a pack manifest entry or `assets/licenses/<file>.txt`.
3. Surface every entry in the in-app **Credits** screen.
4. If an asset cannot be public, keep the code open and host the asset in a
   controlled repository or authenticated download.
5. When in doubt, do not bundle — ask.

## Fonts

| Font | Licence | Use | Bundled |
|---|---|---|---|
| IBM Plex Sans | SIL OFL 1.1 (`assets/licenses/OFL-1.1.txt`) | Latin UI | **Bundled** (`assets/fonts/`) |
| IBM Plex Sans Arabic | SIL OFL 1.1 | Arabic UI | **Bundled** |
| Amiri | SIL OFL 1.1 | Scripture / athkar display | **Bundled** |

## Rust dependencies

Dependency licences are declared in each crate's own `Cargo.toml` and pinned in
the committed `Cargo.lock`; they are not duplicated as a hand-maintained table
here (a table drifts). Note that no automated licence audit (`cargo-deny`) runs
in CI today — see [`SECURITY.md`](../SECURITY.md). The in-app Credits screen lists
bundled assets and fonts plus a curated set of key libraries (hardcoded in
`settings_ui.rs`); it is not a substitute for a dependency audit.
