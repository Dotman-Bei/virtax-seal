# Guide Runsheet — virtax Holiday Hackathon (boxd)

- **Event / Project:** virtax Holiday Hackathon (by boxd)
  - Rules / Hackathon page: `https://virtax.dev/hackathon/`
  - Submit page: `https://virtax.dev/hackathon/submit/`
- **Canonical Repo:** `Dotman-Bei/virtax-holiday-hackathon-2026` *(private — pipeline-created; Step `0` will rename to `<project-slug>` after picking the winning brief; must be flipped **public** before submission in Step `3`)*
- **Local Clone:** `c:\Users\bamig\Documents\VIBE CODE\Heisbei Builds\virtax-holiday-hackathon-2026`
- **Resource Pack:** [`docs/resources/2026-12-30-virtax-holiday-hackathon/INDEX.md`](../resources/2026-12-30-virtax-holiday-hackathon/INDEX.md) *(commit `1319274` — verified by `guide`)*
- **Tollgate Report:** [`docs/tollgate/2026-12-30-tollgate.md`](../tollgate/2026-12-30-tollgate.md)
  - Verdicts: `0a: DONE/CLEAR · 0: CLEAR · 1: CLEAR · 1.5: CLEAR (if UI) · 2: CLEAR (pending Stack Rows + real KVM worker host) · 2.5: CLEAR (Row 20 deferred) · 3: CLEAR`
- **Routing Profile:** `gemini` *(default from `.agents/routing.json`; all Gemini Neon/Carbon/Helium/Hydrogen variants available; Claude 5.5 not in live enum)*
- **Current Time / Deadline:** `2026-12-30 14:56 CET` → **`2027-01-02 23:59 CET`** (~**81 hours** remaining)
- **Prize Goal:** 1st Place (**\$10,000**) out of \$15,000 pool (\$10k / \$3k / \$2k)

---

## Goal & Strategy Decisions (Updated After Step `0a` Verification)

- **Judging Reality (Verbatim):** **NO numeric weights — pure engineering review:** *"The virtax team judges the technology: what an entry does with virtax, how hard the problem is and how well it is built. Not the presentation or the business idea. We may ask to see an entry run."*
  - Implication: **Prioritize hard, real, deep `virtax` engineering over flashy slides.** A real working system exploiting `virtax`-native internals beats a slick wrapper every time.
  - Mandatory README sections: **what it does**, **how to run it (on virtax)**, **what is new** (built during Dec 21 – Jan 2).
  - Video cap: **≤ 3 minutes** (screen recording showing it actually run).
- **Mandatory Pre-Submission Gates:**
  1. [x] Register team at `https://virtax.dev/hackathon/#register` *(user confirmed 2026-12-30)*
  2. [x] Join `#virtax-hackathon` on boxd Discord (`https://discord.gg/ka46ermEUB`) *(user confirmed 2026-12-30)*
  3. [x] Star `boxd-sh/virtax` on GitHub *(user confirmed 2026-12-30)*
  4. [ ] Flip repo public + submit via `https://virtax.dev/hackathon/submit/` (no login, no CAPTCHA — Step `3` closing)
- **Pipeline Strategy (Steps to Run):** **`0a (DONE) → 0 → 1 → 1.5 (only if UI genuinely adds value) → 2 → 2.5 → 3`**.
  - Note: Because judges explicitly discount presentation over engineering, Step `1.5` (`/frontend-taste`) should run **only if** the winning brief's spec includes a `## Frontend contract` (a clean operational dashboard/console or visualizer is useful, not mandatory fluff).
- **Track / Angle Shortlist (≤3 — verified from `tracks.md` + `prior-art.md`):**
  *Single open-ended challenge ("Build something cool on virtax"). NO separate tracks, NO external sponsors.*
  1. **Native Host & Guest Services (`[[cluster.host_services]]` + `[[cluster.guest_services]]` + lifecycle hooks):** Widely underexplored! Only minimal `try-who`/`try-echo` examples exist; `before-capture`, `after-start-from-point`, and `after-wake` hooks + `WhoIs`/`Call` open rich systems territory (e.g., fork-safe identity/secrets/lease/metadata/observability/service-mesh/state coordination inside every VM).
  2. **Hard Infra / Integration Points (placement plugin, RBAC/multi-tenant policy proxy, BGP/routing, custom API endpoint, distributed storage/pool tooling, deterministic live-cluster verification harness):** Directly targets `virtax.dev/roadmap/` gaps with far less crowding than generic AI sandboxes (6+ entries) or Postgres fork wrappers (2 entries).
  3. **Targeted `virtax` Apps / Developer Tooling (skip stale ideas!):** Do **NOT** pitch a Python SDK, AWS/GCP/Terraform installer, or Windows `vx` CLI (all already shipped!). Avoid generic AI sandboxes unless the core mechanism is genuinely novel and deep under the hood.
- **Risk Appetite Recommendation:** **`novel-wow` (deep systems engineering, narrow sharp scope).** To beat entries like *Understudy*, *Headstart*, *virtax-rewind*, *virtax-cut*, and *multiverse*, pick a hard, unmistakable `virtax`-native technical problem that can be **proven live on a real `virtax` cluster** within ~81 hours (with `virtax/testing` fake control plane backing fast unit/integration TDD).
- **Sponsor / Docs Extraction Depth:** **Complete** (`docs/resources/2026-12-30-virtax-holiday-hackathon/`). Known gap: auth-gated Discord `#virtax-hackathon` / `#virtax-bugs`.

---

## Step Status

| Step | Seat | Status | Active Model | Committed Baton |
|---|---|---|---|---|
| `0a` | `resource-extractor` | **DONE** (`1319274`) | `Gemini Neon (High)` | `docs/resources/2026-12-30-virtax-holiday-hackathon/` + updated tollgate |
| `0` | `idea-forge` | **NEXT** | Recommended: `Gemini Neon (Extra)` | `docs/idea-forge/<date>-<slug>-brief.md` (+ repo rename) |
| `1` | `architect` | Pending | Recommended: `Gemini Neon (Extra)` | `docs/build/{specs,plans,manifest.json}` + `docs/gates/submission-draft.md` |
| `1.5` | `frontend-taste` | Pending *(if `## Frontend contract`)* | Recommended: `Gemini Neon (High)` | `docs/design/frontend-reference.md`, `docs/design/ref/`, `frontend-ui` plan |
| `2` | `orchestrator` | Pending | Recommended: `Gemini Neon (High)` | Verified scoped task commits on canonical branch |
| `2.5` | `demo-studio` | Pending *(≤ 3 min hard cap!)* | Recommended: `Gemini Carbon (High)` | `docs/demo/*-demo-script.md`, `demo/`, resolved video URL |
| `3` | `gate-concierge` | Pending (2 passes) | Preflight: `Gemini Carbon (High)` · Closing: `Gemini Neon (High)` | `docs/gates/*-gate-ledger.md` + confirmed submission |

*(Current `guide` session running as: `Gemini Helium (High)`)*

---

## Single Next Action

Open a **fresh Antigravity session** with **Gemini Neon (Extra)** (`tier: top · effort: max`) and paste the filled **Step `0` (`/idea-forge`)** kickoff provided in chat. Return here once `docs/idea-forge/*-brief.md` is committed, pushed, and the repo is renamed to `<project-slug>`.

---

## Open Blockers / Watch Items

- **CRITICAL — Live `virtax-worker` host needed for Step `2` / `2.5`:**
  - Stock local WSL2 (`5.10.16.3`) has `/dev/kvm` but **fails kernel `>= 6.17` + `CONFIG_MAPPING_DIRTY_HELPERS` + `nftables`** (good for `rustc 1.100.1`, `vx`, and `virtax/testing` only).
  - Remote SSH `heisbei` (AWS EC2) has kernel `7.0.0` but **NO `/dev/kvm`** (cannot run `virtax-worker`; good for dashboard/API/control plane only).
  - **Action needed from user (before Step `2`):** Provision a live `virtax` worker target — cleanest officially supported option is **GCP `n2-standard-8` (`ubuntu-2604-lts-amd64`, nested virt, kernel 7.0 out of the box)**, OR a bare-metal / nested-KVM Linux VPS (Ubuntu 24.04 HWE 6.17+ / 26.04 / Debian 13 backports), OR check whether the `bei` SSH host has `/dev/kvm` + kernel ≥ 6.17.
- **Step `0a` Honest Gap:** Auth-gated boxd Discord (`#virtax-hackathon` & `#virtax-bugs`). User should join it anyway (mandatory registration gate) and flag any mid-hackathon organizer announcements or bug workarounds.
- **Video hard cap:** `≤ 3 minutes` (strictly enforce in Step `2.5` `/demo-studio`).
- **Calendar fit (~81 hrs):** Target Step `0` + `1` today (`2026-12-30` evening), build + live cluster verification through `2027-01-01`, and lock polish + `demo-studio` + `gate-concierge` submission on `2027-01-02` well before `23:59 CET`.
