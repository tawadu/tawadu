# Security Policy

## Reporting a vulnerability

**Do not open a public issue** for security problems.

Use GitHub's private vulnerability reporting on this repository:

→ **<https://github.com/tawadu/tawadu/security/advisories/new>**

(Repository → *Security* → *Report a vulnerability*. If that form is unavailable to you, open a minimal public issue asking for a private channel — with no details of the flaw — and we will open one.)

Please include:

- a description of the issue and its impact,
- steps to reproduce,
- affected versions/commits,
- any suggested mitigation.

We aim to acknowledge within 72 hours and to keep you informed. Please give us a reasonable window before any public disclosure.

## Scope

In scope: the application, its bundled assets, and the packaging scripts in this repository. Tawadu has no update mechanism, no server component and no network code path in its default configuration.

Out of scope: third-party services we merely link to, and local attacks requiring physical access to an unlocked machine.

## Our posture

- Offline-first: no telemetry, no crash reporters that phone home, no third-party SDKs with network access.
- Local data (settings, athkar progress, the fired-event ledger, mosque profiles) stays in a local SQLite file in the user's app-data directory.
- Bundled audio and datasets are pinned and attributed in [`docs/attribution.md`](docs/attribution.md).
- Dependencies are pinned in the committed `Cargo.lock`. They are **not** currently audited by an automated scanner in CI (`cargo-deny` is not configured); that is known debt, not a claim.
- The Windows release artefacts are built from the tagged commit by `.github/workflows/release.yml` (NSIS installer and portable zip).

## Supported versions

Only the latest `main` and the most recent release receive security fixes.

_Last reviewed: 2026-12-28._
