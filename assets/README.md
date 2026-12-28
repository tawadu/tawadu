# Assets

Everything user-visible that is not code lives here, each with its own licence.

| Folder | Contents | Licence rule |
|---|---|---|
| `voices/` | Athan recordings, grouped into packs | one licence per file; see [../docs/attribution.md](../docs/attribution.md) |
| `athkar/` | Athkar corpus — text only (`ar.json`, `en.json`); no narration audio is bundled | MIT; see [../docs/athkar-corpus.md](../docs/athkar-corpus.md) |
| `sounds/` | Empty by design (`assets/sounds/.gitkeep`) — the alert chime and iqamah floor are **synthesised at runtime** in `crates/tawadu-audio/src/chime.rs`, not recorded | no asset, no licence |
| `fonts/` | IBM Plex Sans, IBM Plex Sans Arabic, Amiri | SIL OFL 1.1 |
| `licenses/` | Per-file licence/attribution text | — |

**Never commit an asset without a licence entry.** Packs are described in
[../docs/voice-pack-format.md](../docs/voice-pack-format.md).
