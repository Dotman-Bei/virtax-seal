# Guide Runsheet — `virtax-seal` (virtax Holiday Hackathon)

- **Event / Project:** virtax Holiday Hackathon (by boxd) — **`virtax-seal`**
  - Rules / Hackathon page: `https://virtax.dev/hackathon/`
  - Submit page: `https://virtax.dev/hackathon/submit/`
- **Canonical Repo:** **`Dotman-Bei/virtax-seal`** *(private — renamed from `Dotman-Bei/virtax-holiday-hackathon-2026`; flip **public** in Step `3` closing / `seal-ops:10`)*
- **Local Clone:** `c:\Users\bamig\Documents\VIBE CODE\Heisbei Builds\virtax-holiday-hackathon-2026` *(origin → `https://github.com/Dotman-Bei/virtax-seal.git`)*
- **Resource Pack:** [`docs/resources/2026-12-30-virtax-holiday-hackathon/INDEX.md`](../resources/2026-12-30-virtax-holiday-hackathon/INDEX.md) *(commit `1319274` — verified)*
- **Winning Brief:** [`docs/idea-forge/2026-12-30-virtax-seal-brief.md`](../idea-forge/2026-12-30-virtax-seal-brief.md) *(commit `696788c` — verified)*
- **Design Spec:** [`docs/build/specs/2026-12-30-virtax-seal-design.md`](../build/specs/2026-12-30-virtax-seal-design.md) *(commit `bf8ef8e` — NO `## Frontend contract`, Step `1.5` skipped)*
- **Manifest:** [`docs/build/manifest.json`](../build/manifest.json) *(verified `PASSED (21 task(s), 0 warning(s))`: 17 autonomous + 4 `human_gate: true` `seal-ops:7..10`)*
- **Submission Draft:** [`docs/gates/submission-draft.md`](../gates/submission-draft.md)
- **Tollgate Report:** [`docs/tollgate/2026-12-30-tollgate.md`](../tollgate/2026-12-30-tollgate.md) *(Stack Requirements S1–S9 appended)*
- **Routing Profile:** `gemini` *(default from `.agents/routing.json`; all Gemini Neon/Carbon/Helium/Hydrogen variants live; Claude 5.5 not in live enum)*
- **Current Time / Deadline:** `2026-12-30 19:15 CET` → **`2027-01-02 23:59 CET`** (**~76.7 hours** remaining)
- **Prize Goal:** 1st Place (**\$10,000**) out of \$15,000 pool (\$10k / \$3k / \$2k)

---

## Calendar-Fit Verdict

- **Status:** **GREEN** (~76.7 hrs remaining; ~20–28 hrs left across autonomous build, live cluster bring-up/E2E, ≤ 3-min demo video, and submission).
- **Recommended Review Mode for Step `2` (`orchestrator`):** **`autonomous`** (spec & all 4 plans passed `plan-reviewer` + `validate-manifest.mjs` with 0 warnings; pauses automatically before `human_gate: true` tasks `seal-ops:7..10`).

---

## Mandatory Pre-Submission Gates

1. [x] Register team at `https://virtax.dev/hackathon/#register` *(user confirmed 2026-12-30)*
2. [x] Join `#virtax-hackathon` on boxd Discord (`https://discord.gg/ka46ermEUB`) *(user confirmed 2026-12-30)*
3. [x] Star `boxd-sh/virtax` on GitHub *(user confirmed 2026-12-30)*
4. [ ] Push public GHCR images (`seal-ops:7` — **note:** refresh `gh` scope with `write:packages,read:packages`!)
5. [ ] Live `virtax v0.1.27` KVM cluster + `seal-verify` (`seal-ops:8..9`)
6. [ ] Record & upload ≤ 3-min demo video (Step `2.5`)
7. [ ] Flip `Dotman-Bei/virtax-seal` public + submit at `https://virtax.dev/hackathon/submit/` (`seal-ops:10` + Step `3` closing)

---

## Step Status

| Step | Seat | Status | Active Model | Committed Baton |
|---|---|---|---|---|
| `0a` | `resource-extractor` | **DONE** (`1319274`) | `Gemini Neon (High)` | `docs/resources/2026-12-30-virtax-holiday-hackathon/` + tollgate |
| `0` | `idea-forge` | **DONE** (`696788c`) | `Gemini Neon (Extra)` | `docs/idea-forge/2026-12-30-virtax-seal-brief.md` + repo rename |
| `1` | `architect` | **DONE** (`bf8ef8e`) | `Gemini Neon (Extra)` | `docs/build/{specs,plans,manifest.json}` + `submission-draft.md` + Stack S1–S9 |
| `1.5` | `frontend-taste` | **SKIPPED** | — | Spec intentionally omits `## Frontend contract` (pure systems/CLI entry) |
| `2` | `orchestrator` | **NEXT** | Recommended: `Gemini Neon (High)` | Verified scoped commits for 17 autonomous tasks (`seal-core:1..4`, `seal-host:1..4`, `seal-guest:1..3`, `seal-ops:1..6`) |
| `3a` | `gate-concierge` *(preflight)* | **NEXT (parallel)** | Recommended: `Gemini Carbon (High)` | `docs/gates/<date>-gate-ledger.md` + live KVM host + GHCR scope + `vx`/`virtax-install` |
| `2.5` | `demo-studio` | Pending *(≤ 3 min hard cap!)* | Recommended: `Gemini Carbon (High)` | `docs/demo/*-demo-script.md`, `demo/`, resolved video URL |
| `3b` | `gate-concierge` *(closing)* | Pending | Recommended: `Gemini Neon (High)` | `seal-ops:7..10` outcomes + confirmed `/hackathon/submit/` |

*(Current `guide` session running as: `Gemini Helium (High)`)*

---

## Single Next Action

Launch **two parallel fresh Antigravity sessions** (keep this `guide` tab open):
1. **Step `2` (`/orchestrator`)** at **`Gemini Neon (High)`** (`tier: top · effort: high`) — executes the 17 autonomous build tasks and stops before `seal-ops:7..10`.
2. **Step `3` Preflight (`/gate-concierge`, `MODE: preflight`)** at **`Gemini Carbon (High)`** (`tier: standard · effort: high`) — inventories human gates (`write:packages` GHCR scope, `vx`/`virtax-install v0.1.27`, live KVM `virtax v0.1.27` host) in parallel so `seal-ops:7..9` run immediately once Step `2` finishes.

---

## Open Blockers / Watch Items

- **Missing `gh` GHCR scope (caught by `guide`):** `Dotman-Bei` token currently has `delete_repo, gist, read:org, repo, workflow` — **missing `write:packages,read:packages`** required for `seal-ops:7` GHCR push (`gh auth refresh -s write:packages,read:packages`).
- **Live KVM host (`S9`):** Provision single-node Linux KVM host (`kernel >= 6.17` GCC + `CONFIG_MAPPING_DIRTY_HELPERS` + `/dev/kvm`, e.g., GCP `n2-standard-8` `ubuntu-2604-lts-amd64` or nested-KVM VPS) during Step `3` preflight so `seal-ops:8..9` don't bottleneck Dec 31 / Jan 1.
- **`vx` / `virtax-install` (`S8`):** Install `v0.1.27` during Step `3` preflight.
- **Video hard cap:** `≤ 3 minutes`.
