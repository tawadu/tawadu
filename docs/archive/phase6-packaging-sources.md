# Phase 6 packaging sources — installer + signing licence ledger

> **Archived** — land/decision history. Superseded by [packaging/](../../packaging/) and the Windows-only [release workflow](../../.github/workflows/release.yml); see [README.md](../../README.md).

> Phase 6 prep (Scout). **Research only.** No purchase, no signing decision, no
> code, no assets. Code signing/notarisation is a **user decision** per the
> project charter — every price below is information, never a recommendation.
> This document mirrors the accepted `docs/audio-sources.md` and
> `docs/phase5-city-sources.md` format: live-fetched URL + access date, exact
> licence id, exact attribution text, per-item verdict.
>
> **Access date for every external URL in this document: 2026-11-28 (Arab
> Standard Time).** Nothing here is recalled from a previous session. URLs are
> listed verbatim in § Sources.
>
> Rule from `docs/attribution.md`: **no licence entry → do not bundle.**
> Standing rules: offline-first, no telemetry, MIT code with bundled
> assets under their own licences.

---

## 0. Verdict summary

| Item | Verdict |
|---|---|
| NSIS (zlib compression) | **USE-OK** — zlib/libpng, permissive, no fee |
| WiX source (`LICENSE.TXT`, MS-RL) | **USE-OK with condition** — MS-RL source is open; the *binary release* carries a separate OSMF EULA with a fee at ≥ US$10,000 annual gross revenue |
| WiX binary releases (OSMF EULA) | **CONDITIONAL** — user decision if revenue threshold is ever crossed; self-compiling from MS-RL source avoids the EULA entirely |
| `.app` + `hdiutil` | **USE-OK** — macOS built-in, no third-party licence |
| `create-dmg`, `dmgbuild` | **USE-OK** — both MIT |
| AppImageKit | **USE-OK with condition** — MIT for the tool; the *contents* of the AppImage are the app author's responsibility |
| `cargo-deb` | **USE-OK** — MIT |
| `dpkg-deb` | **BUILD-TOOL ONLY** — GPL-2.0-or-later; as a build tool it does not change the app's licence |
| `cargo-rpm` | **USE-OK** — Apache-2.0 |
| Unsigned direct distribution | **POSSIBLE on all three platforms** — with UX/Gatekeeper warnings; no legal blocker found |
| Code signing / notarisation | **INFORMATION ONLY** — costs and prerequisites recorded, no decision taken |

---

## 1. Windows 10 / 11

### 1.1 What an unsigned app faces (requirements, not law)

Microsoft's own developer documentation states the first-download behaviour
directly: [5][6]

| Certificate type | First-download SmartScreen behaviour (verbatim from Microsoft) |
|---|---|
| Microsoft Store | ✅ No warning — covered by Microsoft's certificate |
| Valid Certificate (OV/EV) | ⚠️ Warning — app flagged as unrecognized until reputation accumulates; verified publisher name is displayed |
| No signature | ⚠️ Warning — "Windows protected your PC"; User must choose "Run anyway" before the app can run. Enterprise policy can prevent continuation entirely |
| Self-signed Certificate | ⚠️ Warning — Same behavior as no signature |

Two facts that matter for cost:

1. **"EV certificates no longer bypass SmartScreen."** Microsoft explicitly
   says the old default-positive-reputation behaviour no longer exists and
   "paying a premium for EV solely to avoid SmartScreen warnings is no longer
   justified." EV may still matter for enterprise procurement or kernel-mode
   drivers — neither applies to Tawadu. [5]
2. **Reputation is per-file-hash unless signed with a consistent publisher
   identity.** An unsigned installer starts from zero reputation at every new
   version; Microsoft documents no manual consumer-endpoint mechanism for
   granting reputation. Timestamping keeps a signature valid after the cert
   expires. [5][6]

**Verdict:** an unsigned NSIS/WiX `.exe` installs on Windows 10/11 after the
user clicks through "More info → Run anyway". No legal requirement to sign for
direct distribution was found. The cost is a worse first-run experience, not a
technical block. Enterprise-managed machines may block it outright — record
this as a known limitation, not a defect.

### 1.2 Bundling-tool licence ledger

| Tool | Source URL | Licence id | Licence page / text source | Exact licence text (key line) | Verdict |
|---|---|---|---|---|---|
| **NSIS 3** (Nullsoft Scriptable Install System) | https://nsis.sourceforge.io/License | `Zlib` (zlib/libpng) for source, plug-ins, docs, examples, headers, graphics; `bzip2` for the bzip2 module; `CPL-1.0` for the LZMA module (with a linking exception) | https://nsis.sourceforge.io/License | *"Permission is granted to anyone to use this software for any purpose, including commercial applications, and to alter it and redistribute it freely, subject to the following restrictions: 1. The origin of this software must not be misrepresented… 2. Altered source versions must be plainly marked as such… 3. This notice may not be removed or altered from any source distribution."* | **USE-OK** — choose **zlib** compression; the LZMA module's CPL-1.0 applies to modifications of that module, with an express exception permitting static/dynamic linking without subjecting linked code to CPL |
| **WiX Toolset** (source) | https://github.com/wixtoolset/wix/blob/main/LICENSE.TXT | `MS-RL` (Microsoft Reciprocal License) | https://github.com/wixtoolset/wix/blob/main/LICENSE.TXT | *"Copyright (c) .NET Foundation and contributors. This software is released under the Microsoft Reciprocal License (MS-RL) (the 'License'); you may not use the software except in compliance with the License."* | **USE-OK** — source is OSI-approved open source; MS-RL is reciprocal (modifications to WiX itself must be published under MS-RL), which does **not** affect an app that merely consumes the tool |
| **WiX Toolset** (binary release) | https://github.com/wixtoolset/wix/blob/main/OSMFEULA.txt | **OSMF EULA** (Open Source Maintenance Fee Agreement), layered over MS-RL | https://github.com/wixtoolset/wix/blob/main/OSMFEULA.txt | *"The Fee applies only to Users that use the Software as part of revenue-generating activities and have an annual gross revenue greater than or equal to US$10,000. Users whose annual gross revenue is less than US$10,000 are exempt from this Fee."* §3: *"The Fee is not a license fee. The Software's source code is licensed to User under the OSI License and remains freely distributable under the terms of the OSI License."* §4: *"User may independently compile binaries from the Software's source code without this Agreement, subject to OSI License terms."* | **CONDITIONAL** — Tawadu is free/open source with no revenue, so it is exempt today. If revenue ever reaches US$10,000/yr this becomes a user decision; self-compiling from source under MS-RL avoids the EULA. The project's own docs confirm the OSMF participation. [1][2][3] |

**MS-RL vs OSMF, plainly:** the two are not contradictory. The licence on the
source is MS-RL (open source). The EULA covers only the *pre-compiled binary
release* the project distributes and charges a maintenance fee for above the
revenue threshold; it explicitly does not restrict source access,
self-compiled binaries, or redistribution of the binary under MS-RL. [2]

### 1.3 Code-signing prices and prerequisites — RESEARCH ONLY, NO DECISION

All figures are published list prices with access date 2026-11-28; they are
volatile and a purchase is **not** authorised by this ledger.

| Option | Price (published, checked 2026-11-28) | Prerequisites | Source |
|---|---|---|---|
| Microsoft Store (MSIX) | US$0 — Microsoft re-signs the package | Free developer account; Store review | [6] |
| SignPath Foundation (open source) | **Free** code signing for qualifying OSS projects | OSI-approved licence, public repo, active development; build must be automated and integrated with SignPath; OV-level certificate, key held on Foundation HSM | [22][23] |
| SSL.com OV / IV code signing | US$129/yr OV, US$349/yr EV (1-year list); cheaper on 5-year terms | Identity validation; token, HSM or eSigner cloud | [19][20] |
| Sectigo / DigiCert / GlobalSign / Certum | roughly US$220–$1,100/yr depending on OV vs EV, reseller and key storage | Organisation validation (EV needs a registered entity); FIPS token or cloud HSM | [20][21] |
| Azure Artifact Signing (Basic / Premium) | US$9.99/mo (5,000 signatures) / US$99.99/mo (100,000) | Azure account; eligibility restrictions | [21] |

**No decision taken.** Recorded for the user: the cheapest no-cost path for a
genuine OSS project is SignPath Foundation; the cheapest paid public path is an
OV certificate, and EV buys nothing for SmartScreen. Timestamp every signature
(SHA-256 + RFC 3161) if signing is ever adopted. [5]

---

## 2. macOS

### 2.1 What an unsigned app faces

Apple's documentation is explicit on Gatekeeper, notarisation and the user override. [7][9][11]

- Gatekeeper verifies the Developer ID signature and notarisation ticket for
  software downloaded outside the App Store. *"By default, macOS Catalina and
  later also requires software to be notarized."* [9]
- *"Beginning in macOS 10.15, all software built after June 1, 2019, and
  distributed with Developer ID must be notarized."* [7]
- *"On macOS, if your app isn't downloaded from the Mac App Store or signed
  with a Developer ID certificate, it won't launch unless the user completely
  disables Gatekeeper."* [11]
- The user-facing alternative is a per-app override (Control-click → Open, or
  Privacy & Security → Open Anyway). Apple frames running unsigned/unnnotarized
  software as a malware risk. [9]

**Verdict:** a raw unsigned `.app`/DMG is *distributable* but hits a hard
Gatekeeper dialog and requires a user override. To notarise, the app must be
Developer ID-signed with the hardened runtime enabled and a secure timestamp,
then uploaded to Apple's notary service via `notarytool` or the Notary API;
Apple returns a ticket that is stapled to the software. [7]

### 2.2 Bundling-tool licence ledger

| Item | Source URL | Licence id | Licence page / text source | Exact licence text / note | Verdict |
|---|---|---|---|---|---|
| `.app` bundle from the Rust build | N/A — platform artifact | N/A | N/A | A directory bundle produced by the build; no third-party component is introduced | **USE-OK** |
| `hdiutil` (DMG creation, macOS built-in) | N/A — ships with macOS | N/A (OS tool) | N/A | `create-dmg` is a shell script wrapping `hdiutil` + Finder AppleScript; nothing except a standard macOS install is required | **USE-OK** — no external licence or download |
| `create-dmg` | https://github.com/create-dmg/create-dmg/blob/master/LICENSE [14] | `MIT` | https://github.com/create-dmg/create-dmg/blob/master/LICENSE | *"The MIT License (MIT) Copyright (c) 2008-2014 Andrey Tarantsov Copyright (c) 2020 Andrew Janke"* | **USE-OK** — permissive; the script only shells out to OS tools |
| `dmgbuild` | https://pypi.org/project/dmgbuild/ [15] | `MIT` | https://pypi.org/project/dmgbuild/ (SPDX field "MIT") | SPDX licence expression `MIT` | **USE-OK** — Python wrapper, macOS-only |

### 2.3 Cost and prerequisites — RESEARCH ONLY, NO DECISION

| Option | Price (published, checked 2026-11-28) | Prerequisites | Source |
|---|---|---|---|
| Apple Developer Program | **US$99 per membership year** (local currency where available) | Enrolment as an individual or organisation; credit card; generates the Developer ID certificate required for notarisation | [10] |
| Fee waiver | US$0 for eligible nonprofit organisations, accredited educational institutions and government entities | Request and approval by Apple | [10] |
| Mac App Store | US$99/yr membership + commission on sales | Sandboxing required; App Review | [8][10] |

**No decision taken.** Notarisation is build-time: the binary is uploaded to
Apple, a ticket is returned and stapled. This is a **release-pipeline network
step, not runtime telemetry** — it does not conflict with offline-first at run
time. It does require an account tied to an identity and an annual payment.

---

## 3. Linux

### 3.1 Unsigned distribution

No mandatory code-signing requirement for direct `.deb`, `.rpm` or AppImage
distribution was found in the sources consulted; signing is relevant when
publishing to a *repository* (GPG-signed `Release` files / RPM headers), which
is an optional distribution channel, not a requirement to hand a user an
installer. AppImage's own distribution guide says to host the file on a normal
web server (GitHub Releases is recommended for OSS) and puts the burden of
third-party licence compliance on the app author. [13]

### 3.2 Tool licence ledger

| Tool / format | Source URL | Licence id | Licence page / text source | Exact licence text / note | Verdict |
|---|---|---|---|---|---|
| AppImageKit | https://github.com/AppImage/AppImageKit/blob/main/LICENSE [12] | `MIT` | https://github.com/AppImage/AppImageKit/blob/main/LICENSE | *"Copyright (c) 2004-20 Simon Peter… Permission is hereby granted, free of charge… The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software."* The file adds: *"this license does NOT apply to the contents of AppImages that anyone may create"* | **USE-OK** — tool is MIT; app author must satisfy every bundled dependency's licence [13] |
| `cargo-deb` 3.8.0 | https://crates.io/crates/cargo-deb [16] | `MIT` | https://crates.io/crates/cargo-deb (registry licence field + repo `LICENSE`) | *"The MIT License (MIT) Copyright (c) 2016 Michael Murphy Copyright (c) 2017 Kornel Lesiński"* | **USE-OK** — build-time tool only |
| `dpkg-deb` (Debian toolchain) | https://metadata.ftp-master.debian.org/changelogs//main/d/dpkg/dpkg_1.21.23_copyright [18] | `GPL-2.0-or-later` | https://metadata.ftp-master.debian.org/changelogs//main/d/dpkg/dpkg_1.21.23_copyright | *"License: GPL-2+ … This program is free software; you can redistribute it and/or modify it under the terms of the GNU General Public License… either version 2 of the License, or (at your option) any later version."* | **BUILD-TOOL ONLY** — invoked at build time; GPL does not attach to the `.deb` payload merely because `dpkg-deb` built it |
| `cargo-rpm` 0.8.0 | https://crates.io/crates/cargo-rpm [17] | `Apache-2.0` | https://crates.io/crates/cargo-rpm (registry licence field) | *"Licensed under the Apache License, Version 2.0 (the 'License'); you may not use this file except in compliance with the License."* | **USE-OK** — permissive, build-time only; note it is Apache-2.0, **not** MIT |

**Verdict:** Linux packaging carries no licence blocker and no signing cost.
The only standing obligation is the same one AppImage states: ship the
notices/source for every third-party dependency included in the payload. [13]

---

## 4. Bundled asset obligations carried into every installer

Every installer/packages must carry `assets/licenses/` and surface the same
entries in the in-app Credits screen (`docs/attribution.md` rules 1–3). Exact
attribution strings below are copied verbatim from the committed licence
entries, not retyped from memory.

| Asset | Licence id | Licence page / text source | Exact attribution text (verbatim from the licence entry) | Obligation in the installer | Verdict |
|---|---|---|---|---|---|
| GeoNames derived `assets/cities.db` | `CC BY-4.0` | https://creativecommons.org/licenses/by/4.0/ [26] · `assets/licenses/geonames-cities1000-cc-by-4.0.txt` | *"City data derived from the GeoNames Gazetteer (https://www.geonames.org/), `cities1000.zip` … This work is licensed under a Creative Commons Attribution 4.0 License (https://creativecommons.org/licenses/by/4.0/). GeoNames is a project of Unxos GmbH, St. Gallen, Switzerland. The data is provided 'as is'… The database was filtered and re-formatted for Tawadu; the source records were otherwise unmodified."* | Credit + licence link + **indication of changes** must travel in the installed copy | **CLEAR** if the licence file and Credits row ship |
| A1 `Beautiful_adhan.ogg` | `CC0-1.0` | https://creativecommons.org/publicdomain/zero/1.0/ [27] · `assets/licenses/commons-beautiful-adhan.txt` | *"Beautiful adhan — Adam-synagda — Wikimedia Commons, 2022-04-29 — https://commons.wikimedia.org/wiki/File:Beautiful_adhan.ogg — CC0 1.0 Universal (https://creativecommons.org/publicdomain/zero/1.0/)."* | No legal attribution duty; the credit is voluntary and already in the entry | **CLEAR** |
| A2 `Adhan.ogg` | `CC0-1.0` | https://creativecommons.org/publicdomain/zero/1.0/ [27] · `assets/licenses/commons-adhan-short.txt` | *"Adhan — Aishatu98 — Wikimedia Commons, 2026-07-15 — https://commons.wikimedia.org/wiki/File:Adhan.ogg — CC0 1.0 Universal (https://creativecommons.org/publicdomain/zero/1.0/)."* | Same as A1 | **CLEAR** |
| Hisn al-Muslim TEXT (pinned `d793023e`) | `MIT` | `assets/licenses/azkar-api-mit.txt` | *"MIT License — Copyright (c) 2026 Islamic Pro - Azkar API Contributors — Permission is hereby granted, free of charge…"* (full text in the entry) | Copyright + permission notice in all copies; text only (recitation MP3s not bundled) | **CLEAR** |
| IBM Plex Sans / **IBM Plex Sans Arabic** | `OFL-1.1` | https://github.com/IBM/plex/blob/master/LICENSE.txt | *"Copyright © 2017 IBM Corp. with Reserved Font Name 'Plex'"*; OFL: *"Original or Modified Versions of the Font Software may be bundled, embedded, redistributed and/or sold with any software provided that any reserved names are not used by Modified Versions… no Modified Version of the Font Software may use the Reserved Font Name(s) unless explicit written permission is granted."* | Copyright notice + OFL text must accompany the font; font may not be sold by itself; do not reuse the "Plex" RFN for modified fonts | **CLEAR** — unmodified bundling is explicitly permitted |
| **Amiri** | `OFL-1.1` | https://github.com/aliftype/amiri/blob/main/OFL.txt | *"Copyright 2010-2022 The Amiri Project Authors (https://github.com/aliftype/amiri). This Font Software is licensed under the SIL Open Font License, Version 1.1."* | Same OFL conditions as Plex | **CLEAR** — unmodified bundling permitted |

OFL is a **licence file obligation, not an attribution-in-Credits obligation**:
the font's copyright line and the full OFL text must travel with the installed
font files. There is no requirement to pay or to register. [24][25]

**Not carried into any installer:** the CC BY-SA starter-pack candidates A3/A4
(from `docs/audio-sources.md`) — v1 ships CC0 athans only — and the rejected
PDM Fajr tier (Sentinel ruling: REJECT). No share-alike obligation rides on
the packaged starter pack.

---

## 5. Offline-first / no-telemetry / open-source release flags

| Flag | Assessment |
|---|---|
| **Network at build time vs run time** | Code signing (CA validation), Apple notarisation (upload to Apple) and WiX Burn prerequisite downloads are **build/release-time** operations. None requires the installed app to phone home. Tawadu's runtime stays fully offline. |
| **No telemetry** | No analytics or crash-reporting dependency was added by any packaging tool in this ledger. `notify-rust`, `tray-icon`, `ksni`, `zbus`, `windows`, etc. remain local-only (see `docs/attribution.md`). |
| **Auto-update** | AppImageUpdate is an opt-in network feature mentioned by AppImage's guide; **do not enable it** for the offline-first release. Updates stay manual downloads. [13] |
| **Store distribution** | Microsoft Store or Mac App Store would add store/update plumbing and review requirements; not selected in this ledger. Direct download keeps the release simple and offline. [6][8] |
| **WiX OSMF binary fee** | Exempt below US$10,000 annual gross revenue; becomes a **user decision** if the project ever crosses it. Self-compiling MS-RL source avoids the EULA. [2] |
| **CC BY-SA audio** | Excluded from v1 — no share-alike burden on the starter pack. |
| **EV certificate premium** | Microsoft states EV no longer improves SmartScreen; paying extra for it "solely to avoid SmartScreen warnings is no longer justified". [5] |
| **Reputation** | Every unsigned release starts at zero reputation; a user override is required on Windows and macOS. This is a UX cost, not a licence or telemetry problem. [5][9] |
| **Licence notice shipping** | All three OS packages must include `assets/licenses/` and the Credits screen. Missing notices — not signing — is the real compliance blocker. |

---

## 6. Open decisions for Atlas / the user (research only, no decision here)

1. **Sign Windows installer or ship unsigned?** Free OSS path exists (SignPath
   Foundation); unsigned path is legal but shows a warning. User decision. [5][22]
2. **Notarise macOS or ship unsigned?** Requires Developer ID + US$99/yr and a
   build-time upload; unsigned requires a Gatekeeper override. User decision. [7][10]
3. **WiX or NSIS?** NSIS is the lower-friction choice if the OSMF binary EULA
   is unwanted; WiX source under MS-RL is fine if self-compiled. User decision. [1][2][4]
4. **Linux target set for v1:** AppImage, `.deb`, `.rpm` — no licence blocker
   for any; packaging effort is the only constraint.
5. **Fee-waiver eligibility** (Apple Developer Program) — only if notarisation
   is chosen. [10]

---

## 7. Dead ends and gaps (honest reporting)

- **Inno Setup was not researched.** No primary licence page was fetched, so
  it is deliberately absent from the tool table rather than asserted from
  memory.
- **`rpm` tooling licence** (the `rpm` C toolchain itself) was not
  primary-verified; only `cargo-rpm` (Apache-2.0) is. If `.rpm` is chosen,
  fetch and record the RPM project's licence before committing a packaging
  script.
- **Code-signing prices are volatile and mostly secondary** (comparison sites
  cross-checked against SSL.com's product page). Treat the ranges as indicative
  and re-fetch at purchase time. No price here authorises a purchase.
- **Microsoft Learn's SmartScreen page carried an "access requires
  authorization" banner in the rendered HTML**, but the body (including the
  comparison table and the EV note) was returned in full and is quoted here. [5]
- **The Mac App Store path is out of scope** — it changes sandboxing, review
  and update mechanics and was not researched beyond Apple's comparison table. [8]
- **MoIA** is not re-raised; its clearance is recorded in `docs/attribution.md`.

---

## Sources

[1] https://github.com/wixtoolset/wix/blob/main/LICENSE.TXT
[2] https://github.com/wixtoolset/wix/blob/main/OSMFEULA.txt
[3] https://docs.firegiant.com/wix
[4] https://nsis.sourceforge.io/License
[5] https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation
[6] https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/publish-first-app
[7] https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution
[8] https://developer.apple.com/macos/distribution
[9] https://support.apple.com/en-us/102445
[10] https://developer.apple.com/programs/whats-included
[11] https://help.apple.com/xcode/mac/current/en.lproj/dev033e997ca.html
[12] https://github.com/AppImage/AppImageKit/blob/main/LICENSE
[13] https://docs.appimage.org/packaging-guide/distribution.html
[14] https://github.com/create-dmg/create-dmg/blob/master/LICENSE
[15] https://pypi.org/project/dmgbuild
[16] https://crates.io/crates/cargo-deb
[17] https://crates.io/crates/cargo-rpm
[18] https://metadata.ftp-master.debian.org/changelogs//main/d/dpkg/dpkg_1.21.23_copyright
[19] https://www.ssl.com/products/software-integrity/code-signing
[20] https://ssl.sh/compare/best-code-signing-certificate
[21] https://dawloom.com/blog/code-signing-certificate-cost
[22] https://signpath.org
[23] https://about.signpath.io/product/open-source
[24] https://github.com/IBM/plex/blob/master/LICENSE.txt
[25] https://github.com/aliftype/amiri/blob/main/OFL.txt
[26] https://creativecommons.org/licenses/by/4.0
[27] https://creativecommons.org/publicdomain/zero/1.0
