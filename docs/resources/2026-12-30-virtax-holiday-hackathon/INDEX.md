# Resource Pack Index — virtax Holiday Hackathon (boxd)

- **Event:** virtax Holiday Hackathon (`21 Dec 2026 – 2 Jan 2027 23:59 CET`)
- **Pack Date:** `2026-12-30`
- **Canonical Repo:** `Dotman-Bei/virtax-holiday-hackathon-2026`
- **Pack Path:** `docs/resources/2026-12-30-virtax-holiday-hackathon/`
- **Campaign Tollgate:** [`docs/tollgate/2026-12-30-tollgate.md`](../../tollgate/2026-12-30-tollgate.md)

---

## Table of Contents

1. [`event.md`](./event.md) — Verbatim dates & deadline (`2 January 2027 at 23:59 CET`), `$15,000` prize breakdown (`$10k / $3k / $2k`), verbatim engineering-only judging criteria (no numeric weights published), all 11 full rules, FAQs, mandatory `#register` / Discord / GitHub-star gates, and exact `/hackathon/submit/` form fields.
2. [`tracks.md`](./tracks.md) — Confirms single open-ended challenge (no separate tracks/bounties/external sponsors), quotes all 5 official `IDEAS` categories and `virtax.dev/roadmap/` items verbatim, and flags shipped/stale items (official Python SDK, AWS/GCP installers, Windows `vx.exe`).
3. [`sponsors/virtax.md`](./sponsors/virtax.md) — Deep verbatim technical reference for `virtax` (`v0.1.27`): architecture, benchmarks, exact Linux/KVM/kernel `>= 6.17` (`CONFIG_MAPPING_DIRTY_HELPERS`, GCC, DKMS, `nftables`) requirements, AWS vs GCP vs Bare-Metal vs WSL2 vs `virtax/testing`, the 4 core primitives + Host/Guest Services (`Hosted`, `Guest` hooks), `vx` CLI, Control gRPC API (`control/api/proto/virtax/control/*.proto`), TypeScript/Python/Rust SDKs, 3-tier licensing, and engineering gotchas.
4. [`prior-art.md`](./prior-art.md) — Complete `boxd-sh` GitHub org inventory (12 repos) plus ~25 active public Virtax Holiday Hackathon entries/demos observed across GitHub and YouTube (Dec 21–30, 2026) to inform `idea-forge` differentiation.

---

## Provenance Table

| Source | URL | Fetch Date | Tool | Confidence / Gaps |
|---|---|---|---|---|
| Hackathon Portal (rules, prizes, FAQ, `#register` DOM) | `https://virtax.dev/hackathon/` | 2026-12-30 | Antigravity `browser` subagent (`flash`) | **High (verbatim).** All 6 `<details>` accordions expanded. Form not submitted (read-only). |
| Hackathon Submission Form | `https://virtax.dev/hackathon/submit/` | 2026-12-30 | Antigravity `browser` subagent (`flash`) | **High (verbatim).** Full DOM extracted; no auth or CAPTCHA. Server-side validation behavior not probed (read-only). |
| Virtax Roadmap | `https://virtax.dev/roadmap/` | 2026-12-30 | Antigravity `browser` subagent (`flash`) | **High (verbatim).** Some listed items already shipped in `v0.1.18–v0.1.27` (flagged below). |
| Virtax Architecture | `https://virtax.dev/architecture/` | 2026-12-30 | Antigravity `browser` subagent (`flash`) | **High (verbatim).** All 7 FAQ accordions expanded. |
| Virtax License Page | `https://virtax.dev/license/` | 2026-12-30 | Antigravity `browser` subagent (`flash`) | **High (verbatim).** Cross-checked against `boxd-sh/virtax/LICENSE`. |
| Virtax Blog Index & Launch Post | `https://virtax.dev/blog/` & `/blog/why-we-built-virtax/` | 2026-12-30 | Antigravity `browser` subagent (`flash`) | **High (verbatim).** All 7 posts indexed; no separate hackathon blog post exists. |
| Virtax Official Documentation (56 pages + `llms-full.txt`) | `https://docs.virtax.dev/` (`llms.txt`, `llms-full.txt`, `setup/install/one-server`, `servers`, `aws`, `google-cloud`, `setup/services.md`, `concepts/*`, `reference/*`, `internals/*`) | 2026-12-30 | Antigravity `browser` subagent (`flash`) + `Invoke-RestMethod` (`services.md`) | **High (verbatim).** Verified 0 mentions of `io_uring`, `vsock`, `btrfs`, `WSL2` across entire 730 KB `llms-full.txt`. |
| `boxd-sh/virtax` Repository (`README.md`, `LICENSE`, `LICENSES/`, `control/api/proto/`, `sdk/`, releases) | `https://github.com/boxd-sh/virtax` | 2026-12-30 | `gh api` (read-only) | **High (verbatim source truth).** Latest release `v0.1.27` (2026-12-30). |
| `boxd-sh` Organization Repositories | `https://github.com/boxd-sh` | 2026-12-30 | `gh api` (read-only) | **High.** All 12 public repos cataloged. |
| Public Hackathon Entries (GitHub + YouTube) | GitHub search (`virtax created:>2026-12-14`) & YouTube | 2026-12-30 | `gh api` + `search_web` | **Medium-High.** Captures public repos & YouTube demos indexed as of 2026-12-30; private/unlisted entries cannot be observed. |
| boxd Discord (`#virtax-hackathon`, `#virtax-bugs`, `#virtax`) | `https://discord.gg/ka46ermEUB` | 2026-12-30 | *Not accessed (auth-gated)* | **GAP (auth-gated).** Read-only policy forbids logging in/joining Discord autonomously. |

---

## Verified Discrepancies & Freshness Warnings

1. **Python SDK already shipped vs. Hackathon `IDEAS`:**
   - `https://virtax.dev/hackathon/` lists under `IDEAS -> More languages`: *"A Python SDK, or an SDK in another language, built on the API."*
   - **Verified reality (`https://docs.virtax.dev/reference/python-sdk` & `boxd-sh/virtax/sdk/python/`):** An official `virtax` Python SDK (blocking `Client` + `AsyncClient`) shipped in **`v0.1.18+`** (now at `v0.1.27`).
2. **AWS & GCP installers already shipped vs. Hackathon `IDEAS` / `roadmap/`:**
   - `https://virtax.dev/hackathon/` and `https://virtax.dev/roadmap/` suggest *"An installer for GCP or AWS"*.
   - **Verified reality (`https://docs.virtax.dev/setup/install/aws`, `google-cloud`, `terraform`):** Official AWS, Google Cloud, and Terraform (`boxd-sh/terraform-provider-virtaxinstall`) guides/providers are already live.
3. **Windows `vx` CLI already shipped vs. `roadmap/`:**
   - `https://virtax.dev/roadmap/` still lists *"Windows support for the vx CLI"*.
   - **Verified reality (`https://docs.virtax.dev/reference/vx`):** `install-vx.ps1` (Windows `x86-64`) is already live.
4. **No numeric judging weights:**
   - No percentage rubric is published. Judging is strictly qualitative engineering review (*"what an entry does with virtax, how hard the problem is and how well it is built. Not the presentation or the business idea."*).

---

## Explicit Gaps (Honest Inventory)

- **Auth-gated Discord (`https://discord.gg/ka46ermEUB`):** `#virtax-hackathon` and `#virtax-bugs` could not be crawled without logging in. Any informal Q&A, mid-hackathon clarifications, or bug workarounds posted only in Discord are NOT in this pack. *(Note: Joining `#virtax-hackathon` is a mandatory registration requirement for the user in Step 3 / preflight!)*
- **Live form submission / backend validation:** Neither `#register` nor `/hackathon/submit/` was submitted (strict read-only boundary). Both forms use `<form novalidate="">` with JS validation.
- **Unlisted / private competing entries:** `prior-art.md` reflects only publicly indexed GitHub repos and YouTube videos as of `2026-12-30`.
- **Hosted / free virtax cluster credits:** No mention of organizer-provided servers or cloud credits appeared on `virtax.dev/hackathon/` (FAQ explicitly answers `Do I need my own server?` → `Yes.`). Any ad-hoc Discord credit offer, if one exists, is invisible behind the Discord auth gate.
