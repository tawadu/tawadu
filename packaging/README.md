# Packaging

Release artifacts are built on a `v*` tag by
[`.github/workflows/release.yml`](../.github/workflows/release.yml). The
workflow runs the release gate first (fmt, clippy, tests, and tag == workspace
version), then builds each platform artifact in its own job, and finally a
single `release` job publishes all four files with **one** `SHA256SUMS`
(SHA-256, lowercase hex, `sha256sum -c` compatible).

## Artifacts

| Platform | Artifact(s) | Script | CI job | Built / tested where |
|---|---|---|---|---|
| Windows | `tawadu-<ver>-windows-x64-setup.exe` (NSIS 3.13.0 installer), `tawadu-<ver>-windows-x64.zip` (portable) | [`build_windows.ps1`](build_windows.ps1), [`tawadu_installer.nsi`](tawadu_installer.nsi) | `windows` (windows-latest) | Built and smoke-tested on Windows; published for v0.1.x and v0.2.0. Script parses clean under the PowerShell AST parser. |
| macOS | `tawadu-<ver>-macos-<arch>.zip` (wraps `tawadu-app.app`, ad-hoc signed) | [`scripts/build_macos_app.sh`](scripts/build_macos_app.sh), [`templates/Info.plist`](templates/Info.plist) | `macos` (macos-14, arm64 runner) | The script is authored for macOS but was only syntax-reviewed on Windows; the CI job builds it on a real macOS runner. **Not run-tested, not signed with a Developer ID, not notarised.** |
| Linux | `tawadu-<ver>-linux-x64.tar.gz` | [`scripts/build_linux_tarball.sh`](scripts/build_linux_tarball.sh), [`linux/tawadu.desktop`](linux/tawadu.desktop), [`linux/tawadu.svg`](linux/tawadu.svg) | `linux` (ubuntu-latest) | Script checked with `sh -n` and smoke-tested on a staged tree on Windows; the CI job builds it on a real Ubuntu runner. **Not yet run-tested on a Linux desktop** (tray needs a StatusNotifier watcher; otherwise the app keeps its window shown). |

Nothing here is code-signed or notarised. macOS is ad-hoc signed
(`codesign --sign -`) so a local build runs; a downloaded copy still hits
Gatekeeper until it is signed with a Developer ID and notarised. Linux
tarballs carry no signature. Windows builds are unsigned.

## Linux tarball

```
tawadu-<ver>-linux-x64/
  tawadu-app       release binary (fonts, athkar corpus, voice packs embedded)
  cities.db        the one runtime asset, read from beside the executable
  LICENSE
  licenses/        per-asset attribution (shown in Settings -> Credits)
  tawadu.desktop   app-menu entry (Exec=tawadu, Icon=tawadu)
  tawadu.svg       the niche mark (design/logo-mark-green.svg)
```

Run it in place:

```sh
tar -xzf tawadu-0.2.0-linux-x64.tar.gz
cd tawadu-0.2.0-linux-x64
chmod +x tawadu-app
./tawadu-app
```

`cities.db` must stay beside the binary. The binary links dynamically against
the usual desktop libraries (ALSA, Fontconfig/FreeType, X11/xkbcommon/Wayland,
libxdo); the `-dev` packages listed in the README are only needed to build.

Optional app-menu entry — `tawadu.desktop` assumes the binary and icon are
installed under the names `tawadu`:

```sh
install -Dm755 tawadu-app   ~/.local/bin/tawadu
install -Dm644 tawadu.svg   ~/.local/share/icons/hicolor/scalable/apps/tawadu.svg
install -Dm644 tawadu.desktop ~/.local/share/applications/tawadu.desktop
```

With `~/.local/bin` on `PATH`, Tawadu then appears in the app menu (and the
desktop entry matches its window: `StartupWMClass=tawadu`). Run
`cargo build --release --locked -p tawadu-app` (plus the README's Linux
build dependencies) before invoking any of these scripts locally; the Windows
script builds the binary itself, the macOS and Linux scripts expect it to
exist.

## Verifying a release

```sh
sha256sum -c SHA256SUMS
```

The release job refuses to publish unless exactly four `tawadu-*` artifacts
arrived (installer, portable zip, macOS zip, Linux tarball), so a missing
platform fails the run instead of shipping a short checksum list.
