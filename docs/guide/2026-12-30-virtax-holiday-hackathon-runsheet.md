# Guide Runsheet — virtax Holiday Hackathon (boxd)

- **Event / Project:** virtax Holiday Hackathon (by boxd)
  - Rules / Hackathon page: `https://virtax.dev/hackathon/`
  - Submit page: `https://virtax.dev/hackathon/submit/`
- **Canonical Repo:** `Dotman-Bei/virtax-holiday-hackathon-2026` *(private — pipeline-created; rename to `<project-slug>` after Step `0` picks the winning project name)*
- **Local Clone:** `c:\Users\bamig\Documents\VIBE CODE\Heisbei Builds\virtax-holiday-hackathon-2026`
- **Tollgate Report:** [`docs/tollgate/2026-12-30-tollgate.md`](../tollgate/2026-12-30-tollgate.md)
  - Verdicts: `0a: CLEAR · 0: CLEAR · 1: CLEAR · 1.5: CLEAR (if UI) · 2: CLEAR (pending Stack Rows) · 2.5: CLEAR (Row 20 deferred) · 3: CLEAR`
- **Routing Profile:** `gemini` *(default from `.agents/routing.json`; all Gemini Neon/Carbon/Helium/Hydrogen variants available; Claude 5.5 not in live enum)*
- **Current Time / Deadline:** `2026-12-30 14:33 CET` → **`2027-01-02 23:59 CET`** (~**81 hours** remaining)
- **Prize Goal:** 1st Place (**$10,000**) out of $15,000 pool ($10k / $3k / $2k)

---

## Goal & Strategy Decisions

- **Pipeline Strategy (Steps to Run):** Run full **`0a → 0 → 1 → 1.5 (if UI) → 2 → 2.5 → 3`**.
  - **Step `0a` (`resource-extractor`) — RUN:** Essential. `virtax` is a specialized Rust microVM virtualization platform (`machines`, `disks`, `networks`, `points`) with specific APIs, licensing, hackathon rules, judging rubric, and submission form requirements. Do **not** guess criteria or API signatures.
  - **Step `0` (`idea-forge`) — RUN:** Essential to pick a single 1st-place-caliber idea that leverages your skills (TypeScript/React, Python, plus available Rust `1.99.0` toolchain) and fits the ~81-hour window.
  - **Step `1` (`architect`) — RUN:** Spec, TDD plans, `manifest.json`, and `submission-draft.md`. Also append `Stack requirements` (including Linux/KVM or remote VM reality check!).
  - **Step `1.5` (`frontend-taste`) — RUN if UI:** Highly recommended if the winning brief includes a web dashboard/control plane/interactive sandbox explorer (`## Frontend contract`). Strong visual polish is a major edge for the $10k prize & demo video.
  - **Step `2` (`orchestrator`) — RUN:** Autonomous build with `build-executor` / `build-executor-pro`.
  - **Step `2.5` (`demo-studio`) — RUN:** Recorded narrated demo video (`ffmpeg 9.0.2` + `libx264` + `aac` + `libass` + `Python 3.12` + `Node 22` all ready on this machine). Crucial for judges evaluating infra projects without wanting to install a hypervisor locally.
  - **Step `3` (`gate-concierge`) — RUN (2 passes: preflight after Step `1`, closing after Step `2`):** Submission form (`https://virtax.dev/hackathon/submit/`), optional repo-public flip, live deploy / video URL verification.
- **Preliminary Track / Angle Shortlist (≤3 — verify verbatim in Step `0a`):**
  *Note: Public search indicates this is a single-challenge "$15k pool ($10k / $3k / $2k) — build something cool on virtax" hackathon with suggested build categories rather than separate sponsor tracks. Step `0a` will verify verbatim.*
  1. **AI Agent Sandboxes / Branching Workspaces (on `points` + `machines` + TS/React UI + Python SDK):** Fits your TypeScript/React + Python skills directly, aligns with `boxd`'s core AI-agent-sandbox narrative, high demo visual wow factor.
  2. **Managed Platform / Control Plane on virtax (e.g., managed DB, ephemeral preview environments, or HA/failover orchestrator):** High practical utility for `virtax` adopters; strong TS/React + API/orchestration fit.
  3. **Python SDK / Developer Tooling + Observability / Metering / Log Shipper:** Strong Python/TS fit and guaranteed shippability within 81 hours — strongest as either a crisp standalone tool with live UI or a bundled SDK layer inside #1/#2.
- **Risk Appetite Recommendation:** **`balanced` leaning `novel-wow` on concept, `safe-feasible` on infra execution.** With **~81 hours** left and targeting **1st place ($10,000)**, a generic CRUD wrapper or thin CLI won't win $10k — pick a sharp, unmistakable `virtax`-native killer feature (especially exploiting `points` live snapshots / fast microVM branching), while keeping the runtime/demo strictly verifiable on whatever Linux/KVM or remote VM setup you have. *Final call is yours in Step `0` kickoff.*
- **Sponsor / Docs Extraction Depth:** **Deep on `virtax` core only** — exact API/CLI endpoints, SDKs, `machines` / `disks` / `networks` / `points` primitives, install/runtime requirements (Linux/KVM/cloud VM options), license terms, hackathon rules, verbatim judging criteria & weights, submit form fields (`https://virtax.dev/hackathon/submit/`), and prior art / existing public hackathon entries (e.g., failover agents, etc.). No external Web3/sponsor tracks unless `virtax.dev/hackathon/` names partners.

---

## Step Status

| Step | Seat | Status | Active Model | Committed Baton |
|---|---|---|---|---|
| `0a` | `resource-extractor` | **NEXT** | Recommended: `Gemini Neon (High)` | `docs/resources/<date>-virtax-holiday-hackathon/` + updated tollgate |
| `0` | `idea-forge` | Pending | Recommended: `Gemini Neon (Extra)` | `docs/idea-forge/<date>-<slug>-brief.md` (+ repo rename) |
| `1` | `architect` | Pending | Recommended: `Gemini Neon (Extra)` | `docs/build/{specs,plans,manifest.json}` + `docs/gates/submission-draft.md` |
| `1.5` | `frontend-taste` | Pending (if UI) | Recommended: `Gemini Neon (High)` | `docs/design/frontend-reference.md`, `docs/design/ref/`, `frontend-ui` plan |
| `2` | `orchestrator` | Pending | Recommended: `Gemini Neon (High)` | Verified scoped task commits on canonical branch |
| `2.5` | `demo-studio` | Pending | Recommended: `Gemini Carbon (High)` | `docs/demo/*-demo-script.md`, `demo/`, resolved video URL |
| `3` | `gate-concierge` | Pending (2 passes) | Preflight: `Gemini Carbon (High)` · Closing: `Gemini Neon (High)` | `docs/gates/*-gate-ledger.md` + confirmed submission |

*(Current `guide` session running as: `Gemini Helium (High)`)*

---

## Single Next Action

Open a **fresh Antigravity session** with **Gemini Neon (High)** (`tier: top · effort: high`) and paste the filled **Step `0a` (`/resource-extractor`)** kickoff provided in chat. Return here once `docs/resources/` and the updated tollgate report are pushed to `Dotman-Bei/virtax-holiday-hackathon-2026`.

---

## Open Blockers / Watch Items

- **Compute & KVM layout (probed 2026-12-30):**
  - **Local WSL2 (`Ubuntu-24.04`):** **`/dev/kvm` + `vmx` AVAILABLE**, `8` vCPU, `7.4Gi` free RAM, `196G` free disk, `root` — strongest candidate for running live `virtax` microVMs **if** `virtax` supports kernel `5.10.16.3` (verify minimum kernel / `io_uring` / eBPF requirements in Step `0a`).
  - **Remote SSH `heisbei` (AWS EC2):** `Ubuntu 26.04.1 LTS`, `2` vCPU, `4.2Gi` free RAM, `22G` free disk, `node v22.22.1`, `python3 3.14.4`, `docker` — **NO `/dev/kvm`**, **NO `vmx`/`svm`**. Great for deploying a public web UI/control plane/API server; **cannot** host KVM microVMs.
  - Step `0a` must also check whether `virtax` provides any hosted sandbox/credits or non-KVM dev mode.
- **No external Web3 CLIs (`forge`/`cast`/`sui`)** on host — expected N/A unless hackathon rules reveal a crypto/chain integration.
- **Calendar squeeze (~81 hrs):** Do not let Step `0a` or `0` drag past today (`2026-12-30`). Aim to finish `0a + 0 + 1 (+ 1.5)` by early `2026-12-31`, build through `2027-01-01`, and reserve `2027-01-02` for polish, `demo-studio`, and `gate-concierge` submission well before `23:59 CET`.
