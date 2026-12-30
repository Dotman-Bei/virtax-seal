# Guide Runsheet — `virtax-seal` (virtax Holiday Hackathon)

- **Event / Project:** virtax Holiday Hackathon (by boxd) — **`virtax-seal`**
  - Rules / Hackathon page: `https://virtax.dev/hackathon/`
  - Submit page: `https://virtax.dev/hackathon/submit/`
- **Canonical Repo:** **`Dotman-Bei/virtax-seal`** *(private — renamed from pipeline-created `Dotman-Bei/virtax-holiday-hackathon-2026`; must be flipped **public** before submission in Step `3`)*
- **Local Clone:** `c:\Users\bamig\Documents\VIBE CODE\Heisbei Builds\virtax-holiday-hackathon-2026` *(origin → `https://github.com/Dotman-Bei/virtax-seal.git`)*
- **Resource Pack:** [`docs/resources/2026-12-30-virtax-holiday-hackathon/INDEX.md`](../resources/2026-12-30-virtax-holiday-hackathon/INDEX.md) *(commit `1319274` — verified)*
- **Winning Brief:** [`docs/idea-forge/2026-12-30-virtax-seal-brief.md`](../idea-forge/2026-12-30-virtax-seal-brief.md) *(commit `696788c` — verified)*
- **Tollgate Report:** [`docs/tollgate/2026-12-30-tollgate.md`](../tollgate/2026-12-30-tollgate.md)
  - Verdicts: `0a: DONE/CLEAR · 0: DONE/CLEAR · 1: CLEAR · 1.5: SKIP (CLI/systems entry unless spec adds ## Frontend contract) · 2: CLEAR (pending Stack Rows + live KVM host) · 2.5: CLEAR (Row 20 deferred) · 3: CLEAR`
- **Routing Profile:** `gemini` *(default from `.agents/routing.json`; all Gemini Neon/Carbon/Helium/Hydrogen variants live; Claude 5.5 not in live enum)*
- **Current Time / Deadline:** `2026-12-30 15:10 CET` → **`2027-01-02 23:59 CET`** (**~80.8 hours** remaining)
- **Prize Goal:** 1st Place (**\$10,000**) out of \$15,000 pool (\$10k / \$3k / \$2k)

---

## Calendar-Fit Verdict (Owned by `guide`)

- **Verdict:** **FIT — GREEN (~24–33 hrs estimated vs. ~80.8 hrs remaining, >2× buffer).**
  - Step `1` (`architect`): ~1 hr
  - Step `1.5` (`frontend-taste`): **SKIP** *(pure systems/infra entry; brief excludes heavy marketing UI and judges explicitly score engineering over presentation)*
  - Step `2` (`orchestrator` — Rust `seal-core`/`seal-host`/`seal-guest` + `musl`/`FROM scratch` OCI + TS `seal-ctl`/`seal-verify` + mock upstream + local TDD): ~18–24 hrs autonomous build
  - Human-gated live cluster bring-up (`GCP n2-standard-8` `ubuntu-2604-lts-amd64` or KVM VPS + `virtax-install` + GHCR push + live `seal-verify`): ~2–4 hrs *(start provisioning in parallel during Step `1`!)*
  - Step `2.5` (`demo-studio`, ≤ 3-min terminal/cluster recording): ~2–3 hrs
  - Step `3` (`gate-concierge` closing — README check, public repo flip, `/hackathon/submit/`): ~1 hr
- **Biggest schedule risk:** Late provisioning of the live `virtax-worker` host (`kernel >= 6.17` + `/dev/kvm`). Provision it **today/tomorrow (Dec 30–31)** via Step `3` preflight in parallel with Step `2` so real-cluster verification lands early.

---

## Goal & Strategy Decisions

- **Winning Concept (`virtax-seal`):** Fork-safe zero-trust workload identity, secretless outbound credential proxy, and anti-clone signing enclave built natively on Virtax `[[cluster.host_services]]` (`169.254.169.254`, `Hosted.WhoIs`/`Call`) + `[[cluster.guest_services]]` (`before-capture`, `after-start-from-point`, `after-wake`) + `SecretStore` + `egress deny 0.0.0.0/0`.
- **Mandatory Pre-Submission Gates:**
  1. [x] Register team at `https://virtax.dev/hackathon/#register` *(user confirmed 2026-12-30)*
  2. [x] Join `#virtax-hackathon` on boxd Discord (`https://discord.gg/ka46ermEUB`) *(user confirmed 2026-12-30)*
  3. [x] Star `boxd-sh/virtax` on GitHub *(user confirmed 2026-12-30)*
  4. [ ] Flip `Dotman-Bei/virtax-seal` public + submit via `https://virtax.dev/hackathon/submit/` (Step `3` closing)
- **Pipeline Strategy:** `0a (DONE) → 0 (DONE) → 1 → [3 preflight in parallel] → 2 → 2.5 → 3 closing` *(skip `1.5` unless architect adds `## Frontend contract`)*.

---

## Step Status

| Step | Seat | Status | Active Model | Committed Baton |
|---|---|---|---|---|
| `0a` | `resource-extractor` | **DONE** (`1319274`) | `Gemini Neon (High)` | `docs/resources/2026-12-30-virtax-holiday-hackathon/` + tollgate |
| `0` | `idea-forge` | **DONE** (`696788c`) | `Gemini Neon (Extra)` | `docs/idea-forge/2026-12-30-virtax-seal-brief.md` + repo rename → `Dotman-Bei/virtax-seal` |
| `1` | `architect` | **NEXT** | Recommended: `Gemini Neon (Extra)` | `docs/build/{specs,plans,manifest.json}` + `docs/gates/submission-draft.md` + Stack Rows |
| `1.5` | `frontend-taste` | **SKIP (default)** | — | Only run if Step `1` spec declares `## Frontend contract` |
| `2` | `orchestrator` | Pending | Recommended: `Gemini Neon (High)` | Verified scoped task commits on `main` |
| `2.5` | `demo-studio` | Pending *(≤ 3 min hard cap!)* | Recommended: `Gemini Carbon (High)` | `docs/demo/*-demo-script.md`, `demo/`, resolved video URL |
| `3` | `gate-concierge` | Pending (2 passes) | Preflight: `Gemini Carbon (High)` · Closing: `Gemini Neon (High)` | `docs/gates/*-gate-ledger.md` + confirmed submission |

*(Current `guide` session running as: `Gemini Helium (High)`)*

---

## Single Next Action

Open a **fresh Antigravity session** with **Gemini Neon (Extra)** (`tier: top · effort: xhigh`) and paste the filled **Step `1` (`/architect`)** kickoff provided in chat. Return here once `docs/build/{specs,plans,manifest.json}` and `docs/gates/submission-draft.md` are pushed to `Dotman-Bei/virtax-seal` so I can verify the baton, check Stack Rows, and hand you **Step `2` (`/orchestrator`)** + parallel **Step `3` preflight**.

---

## Open Blockers / Watch Items

- **CRITICAL — Live `virtax-worker` host needed for Step `2` live-E2E & Step `2.5` demo:**
  - Stock local WSL2 (`5.10.16.3`) has `/dev/kvm` but **fails kernel `>= 6.17` + `CONFIG_MAPPING_DIRTY_HELPERS` + `nftables`** (good for `rustc 1.100.1`, `musl` builds, `cargo test`, Docker, `vx`, and `virtax/testing`).
  - Remote SSH `heisbei` (AWS EC2) has kernel `7.0.0` but **NO `/dev/kvm`** (good only for auxiliary mock upstream / operator server, **not** `virtax-worker`).
  - **Recommended target:** Single **GCP `n2-standard-8` (`ubuntu-2604-lts-amd64`, nested virt, `canIpForward=true`, `rp_filter=2`)** OR a bare-metal / nested-KVM Linux VPS (kernel `>= 6.17` GCC + `CONFIG_MAPPING_DIRTY_HELPERS`).
- **Verify `x86_64-unknown-linux-musl` target & `virtax` protobufs** during Step `1` Stack Requirements so `orchestrator` catches missing tooling before Task 1.
- **Video hard cap:** `≤ 3 minutes`.
- **Mandatory README checklist:** (1) what it does, (2) how to run it on `virtax`, (3) what is new.
