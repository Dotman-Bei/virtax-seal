# Guide Runsheet — `virtax-seal` (virtax Holiday Hackathon)

- **Event / Project:** virtax Holiday Hackathon (by boxd) — **`virtax-seal`**
  - Rules / Hackathon page: `https://virtax.dev/hackathon/`
  - Submit page: `https://virtax.dev/hackathon/submit/`
- **Canonical Repo:** **`Dotman-Bei/virtax-seal`** *(private — flip **public** in Step `3b` closing / `seal-ops:10`)*
- **Local Clone:** `c:\Users\bamig\Documents\VIBE CODE\Heisbei Builds\virtax-holiday-hackathon-2026` *(origin → `https://github.com/Dotman-Bei/virtax-seal.git`)*
- **Resource Pack:** [`docs/resources/2026-12-30-virtax-holiday-hackathon/INDEX.md`](../resources/2026-12-30-virtax-holiday-hackathon/INDEX.md) *(commit `1319274` — verified)*
- **Winning Brief:** [`docs/idea-forge/2026-12-30-virtax-seal-brief.md`](../idea-forge/2026-12-30-virtax-seal-brief.md) *(commit `696788c` — verified)*
- **Design Spec:** [`docs/build/specs/2026-12-30-virtax-seal-design.md`](../build/specs/2026-12-30-virtax-seal-design.md) *(commit `bf8ef8e` — NO `## Frontend contract`, Step `1.5` skipped)*
- **Manifest:** [`docs/build/manifest.json`](../build/manifest.json) *(17/17 autonomous tasks DONE on 1st attempt; 4 `human_gate: true` tasks `seal-ops:7..10` remaining)*
- **Submission Draft:** [`docs/gates/submission-draft.md`](../gates/submission-draft.md)
- **Tollgate Report:** [`docs/tollgate/2026-12-30-tollgate.md`](../tollgate/2026-12-30-tollgate.md) *(S1–S6 PASS; S7–S9 queued for `seal-ops:7..9`)*
- **Routing Profile:** `gemini` *(0 retries, 0 degraded fallbacks across all 17 Step `2` tasks)*
- **Current Time / Deadline:** `2026-12-30 21:02 CET` → **`2027-01-02 23:59 CET`** (**~74.9 hours** remaining)
- **Prize Goal:** 1st Place (**\$10,000**) out of \$15,000 pool (\$10k / \$3k / \$2k)

---

## Mandatory Pre-Submission Gates

1. [x] Register team at `https://virtax.dev/hackathon/#register` *(user confirmed 2026-12-30)*
2. [x] Join `#virtax-hackathon` on boxd Discord (`https://discord.gg/ka46ermEUB`) *(user confirmed 2026-12-30)*
3. [x] Star `boxd-sh/virtax` on GitHub *(user confirmed 2026-12-30)*
4. [ ] Push public GHCR images (`seal-ops:7` — refresh `gh` scope with `write:packages,read:packages`)
5. [ ] Provision live `virtax v0.1.27` KVM cluster + deploy `seal-host`/`seal-guest` + `mock-upstream` (`seal-ops:8`)
6. [ ] Pass live 11-invariant `seal-verify` run (`seal-ops:9`)
7. [ ] Record & upload **≤ 3-min** live demo video (Step `2.5` `/demo-studio`)
8. [ ] Fill `TBD-post-build:` markers, flip `Dotman-Bei/virtax-seal` public, submit on `https://virtax.dev/hackathon/submit/` (`seal-ops:10` / Step `3b` closing)

---

## Step Status

| Step | Seat | Status | Active Model | Committed Baton |
|---|---|---|---|---|
| `0a` | `resource-extractor` | **DONE** (`1319274`) | `Gemini Neon (High)` | `docs/resources/2026-12-30-virtax-holiday-hackathon/` + tollgate |
| `0` | `idea-forge` | **DONE** (`696788c`) | `Gemini Neon (Extra)` | `docs/idea-forge/2026-12-30-virtax-seal-brief.md` + repo rename |
| `1` | `architect` | **DONE** (`bf8ef8e`) | `Gemini Neon (Extra)` | `docs/build/{specs,plans,manifest.json}` + `submission-draft.md` + S1–S9 |
| `1.5` | `frontend-taste` | **SKIPPED** | — | Spec omits `## Frontend contract` (`DEMO OPTIONAL` on submit form) |
| `2` | `orchestrator` | **DONE** (`ab81de3`) | `Gemini Neon (High)` | 17/17 autonomous commits, 20 Rust tests + 5 TS suites + static `FROM scratch` OCI + schema-locked README |
| `3a` | `gate-concierge` *(deploy `seal-ops:7..9`)* | **NEXT** | Recommended: `Gemini Neon (High)` *(top tier for `human_gate: true`)* | `docs/gates/2026-12-30-gate-ledger.md` + public GHCR images + live KVM cluster + live 11/11 `seal-verify` proof |
| `2.5` | `demo-studio` | Pending *(after `3a`, ≤ 3 min cap!)* | Recommended: `Gemini Carbon (High)` | `docs/demo/*-demo-script.md`, `demo/`, resolved video URL |
| `3b` | `gate-concierge` *(closing `seal-ops:10`)* | Pending *(after `2.5`)* | Recommended: `Gemini Neon (High)` | `TBD-post-build:` resolved, repo public, `/hackathon/submit/` receipt |

*(Current `guide` session running as: `Gemini Helium (High)`)*

---

## Single Next Action

Open a **fresh Antigravity session** with **`Gemini Neon (High)`** (`tier: top · effort: high` — required for `human_gate: true` tasks) and run **Step `3a` (`/gate-concierge`)** to execute the consented deploy & live-verification tail (**`seal-ops:7..9`** ONLY — stop before `seal-ops:10` so Step `2.5` `/demo-studio` records the real live cluster before final submission!).

---

## Open Blockers / Watch Items

- **\$0 Live KVM Pivot (Resolved — Verified 2026-12-30!):** User has \$0 cloud budget and `bei` is expired. Verified via `Ramy888/virtax-lab` (passing CI runs on `2026-12-28`) that **GitHub Actions' free `ubuntu-26.04` runner** ships Linux kernel `>= 6.17` + `/dev/kvm` + `systemd` + `nftables` + `CONFIG_MAPPING_DIRTY_HELPERS` and runs real unmodified stock `virtax` single-node (`one-server`) via `virtax-install` **for \$0.00** (no credit card; 2000 free mins/mo private, unlimited when public).
  - **New Gate 4–6 plan:** Add `.github/workflows/live-verify.yml` (`runs-on: ubuntu-26.04`, `workflow_dispatch`) that installs stock `virtax v0.1.27` locally via loopback SSH (matching `one-server` docs), configures `rp_filter=2` + `iptables FORWARD 10.64.0.0/10`, bootstraps ephemeral `SecretStore` keys (masked with `::add-mask::`), deploys public `ghcr.io/dotman-bei/virtax-seal-{host,guest}:v0.1.0`, starts `mock-upstream` on `127.0.0.1:9500`, runs `seal-verify run` (**all 11/11 invariants live**), captures `seal-ctl lineage`, `seal-ctl audit`, `guest-status`, and uploads structured proof artifacts for Step `2.5` (`/demo-studio`) and judges!
- **Gates 1–3 DONE (`a5d2f9a`):** `gh` `write:packages,read:packages` verified; `ghcr.io/dotman-bei/virtax-seal-{host,guest}:v0.1.0` pushed **Public** & anonymously verified (`GHCR_PUBLIC_OK`); `vx 0.1.27` & `virtax-install 0.1.27` installed on Windows + WSL2.
- **Keep `seal-ops:10` held until AFTER Step `2.5`:** `/hackathon/submit/` requires the `≤ 3-minute` live demo video URL.
- **Schedule cushion:** `~72.5 hours` remaining.
