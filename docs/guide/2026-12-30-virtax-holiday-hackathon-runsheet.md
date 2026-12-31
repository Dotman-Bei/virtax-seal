# Guide Runsheet — `virtax-seal` (virtax Holiday Hackathon)

- **Event / Project:** virtax Holiday Hackathon (by boxd) — **`virtax-seal`**
  - Rules / Hackathon page: `https://virtax.dev/hackathon/`
  - Submit page: `https://virtax.dev/hackathon/submit/`
- **Canonical Repo:** **`Dotman-Bei/virtax-seal`** *(private — flip **public** in Step `3b` closing / `seal-ops:10`)*
- **Local Clone:** `c:\Users\bamig\Documents\VIBE CODE\Heisbei Builds\virtax-holiday-hackathon-2026` *(origin → `https://github.com/Dotman-Bei/virtax-seal.git`)*
- **Resource Pack:** [`docs/resources/2026-12-30-virtax-holiday-hackathon/INDEX.md`](../resources/2026-12-30-virtax-holiday-hackathon/INDEX.md) *(commit `1319274` — verified)*
- **Winning Brief:** [`docs/idea-forge/2026-12-30-virtax-seal-brief.md`](../idea-forge/2026-12-30-virtax-seal-brief.md) *(commit `696788c` — verified)*
- **Design Spec:** [`docs/build/specs/2026-12-30-virtax-seal-design.md`](../build/specs/2026-12-30-virtax-seal-design.md) *(commit `bf8ef8e` — NO `## Frontend contract`, Step `1.5` skipped)*
- **Manifest:** [`docs/build/manifest.json`](../build/manifest.json) *(17/17 autonomous DONE + `seal-ops:7..9` DONE live on `virtax v0.1.27`! Only `seal-ops:10` remains)*
- **Live Proof Bundle:** [`docs/gates/live-verify-proof/`](../gates/live-verify-proof/) *(GitHub Actions run `52867707692`, **11/11 PASSED in `7.85 s` for \$0.00**)*
- **Gate Ledger:** [`docs/gates/2026-12-30-gate-ledger.md`](../gates/2026-12-30-gate-ledger.md) *(Gates 1–6 DONE; Gates 7–10 held for Step `3b` after Step `2.5`)*
- **Submission Draft:** [`docs/gates/submission-draft.md`](../gates/submission-draft.md)
- **Tollgate Report:** [`docs/tollgate/2026-12-30-tollgate.md`](../tollgate/2026-12-30-tollgate.md)
- **Routing Profile:** `gemini`
- **Current Time / Deadline:** `2026-12-31 16:48 CET` → **`2027-01-02 23:59 CET`** (**~55.2 hours** remaining)
- **Prize Goal:** 1st Place (**\$10,000**) out of \$15,000 pool (\$10k / \$3k / \$2k)

---

## Mandatory Pre-Submission Gates

1. [x] Register team at `https://virtax.dev/hackathon/#register` *(user confirmed 2026-12-30)*
2. [x] Join `#virtax-hackathon` on boxd Discord (`https://discord.gg/ka46ermEUB`) *(user confirmed 2026-12-30)*
3. [x] Star `boxd-sh/virtax` on GitHub *(user confirmed 2026-12-30)*
4. [x] Push public GHCR images (`seal-ops:7` — `a5d2f9a`, anonymous pull `GHCR_PUBLIC_OK`)
5. [x] Live `virtax v0.1.27` KVM cluster + deploy `seal-host`/`seal-guest` + `mock-upstream` (`seal-ops:8` — **\$0.00** GitHub Actions `ubuntu-26.04`)
6. [x] Live 11-invariant `seal-verify` run (`seal-ops:9` — **11/11 PASSED in `7.85 s`**, run `52867707692`, commit `2e4f17c`)
7. [x] Record & upload **≤ 3-min** live demo video (**Step `2.5` `/demo-studio`** — `https://youtu.be/tJSc_BLrGwQ`, `2:40`, unlisted, logged-out verified, `69d9943`)
8. [ ] Fill remaining `TBD-post-build:` markers, flip `Dotman-Bei/virtax-seal` public, submit on `https://virtax.dev/hackathon/submit/` (`seal-ops:10` / **Step `3b` closing**)

---

## Step Status

| Step | Seat | Status | Active Model | Committed Baton |
|---|---|---|---|---|
| `0a` | `resource-extractor` | **DONE** (`1319274`) | `Gemini Neon (High)` | `docs/resources/2026-12-30-virtax-holiday-hackathon/` + tollgate |
| `0` | `idea-forge` | **DONE** (`696788c`) | `Gemini Neon (Extra)` | `docs/idea-forge/2026-12-30-virtax-seal-brief.md` + repo rename |
| `1` | `architect` | **DONE** (`bf8ef8e`) | `Gemini Neon (Extra)` | `docs/build/{specs,plans,manifest.json}` + `submission-draft.md` + S1–S9 |
| `1.5` | `frontend-taste` | **SKIPPED** | — | Spec omits `## Frontend contract` (`DEMO OPTIONAL` on submit form) |
| `2` | `orchestrator` | **DONE** (`ab81de3`) | `Gemini Neon (High)` | 17/17 autonomous commits (0 retries) |
| `3a` | `gate-concierge` *(Gates 1–6 / `seal-ops:7..9`)* | **DONE** (`2e4f17c`) | `Gemini Neon (High)` | Public GHCR images + **\$0.00** live `virtax v0.1.27` cluster + **11/11** proof bundle (`52867707692`) |
| `2.5` | `demo-studio` | **DONE** (`69d9943`) | `Gemini Carbon (High)` | `docs/demo/2026-12-31-demo-script.md`, `demo/`, `https://youtu.be/tJSc_BLrGwQ` (`2:40`, verified logged-out) |
| `3b` | `gate-concierge` *(closing Gates 7–10 / `seal-ops:10`)* | **NEXT** | Recommended: `Gemini Neon (High)` | `TBD-post-build:` resolved, repo public, `/hackathon/submit/` receipt |

*(Current `guide` session running as: `Gemini Helium (High)`)*

---

## Single Next Action

Open a **fresh Antigravity session** with **`Gemini Neon (High)`** (`tier: top · effort: high`) and run **Step `3b` (`/gate-concierge`, `MODE: closing`)** for Gates 7–10 (`seal-ops:10`): resolve remaining `TBD-post-build:` markers in `README.md` & `submission-draft.md`, scan git history for zero secrets, flip `Dotman-Bei/virtax-seal` **public**, fill & preview `https://virtax.dev/hackathon/submit/` (separate consent before final `Hand in` click!), and return here with the confirmation receipt so I can close the runsheet!

---

## Open Blockers / Watch Items

- **None.** All engineering, real-cluster KVM verification (`11/11`), GHCR public images, and secret hygiene are green with **~70.7 hours** left before `2027-01-02 23:59 CET`!
- **Demo honesty rule:** Use ONLY real verified numbers, IDs, logs, and outputs from `docs/gates/live-verify-proof/` (run `52867707692`) and zero fabricated metrics/fake secrets.
- **Hard video cap:** **`≤ 3 minutes`** (`180 s` max — aim for **`145–165 s`**).
