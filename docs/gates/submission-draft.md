# Hackathon Submission Draft — `virtax-seal`

- **Event:** virtax Holiday Hackathon (by Azin Tech Operating Company B.V. / boxd)
- **Submission Portal:** `https://virtax.dev/hackathon/submit/` *(public form; no login or CAPTCHA; leave hidden `.rgtrap` `referral` field blank)*
- **Hard Deadline:** **`2027-01-02 23:59 CET`** (`2027-01-02T22:59:00Z`)
- **Resubmission Policy:** *"A team can hand in again until the deadline; the last hand-in counts."*

---

## Pre-Submission Mandatory Checklist

| # | Gate | Status | Notes |
|---|---|---|---|
| 1 | Register team at `https://virtax.dev/hackathon/#register` | **ALREADY DONE** | User confirmed 2026-12-30 |
| 2 | Join `#virtax-hackathon` on boxd Discord (`https://discord.gg/ka46ermEUB`) | **ALREADY DONE** | User confirmed 2026-12-30 |
| 3 | Star `boxd-sh/virtax` on GitHub | **ALREADY DONE** | User confirmed 2026-12-30 |
| 4 | Push public `FROM scratch` OCI images to GHCR (`seal-ops:7`) | **DONE (Gate 2)** | `ghcr.io/dotman-bei/virtax-seal-host:v0.1.0` (`sha256:f267b483f158ecc8d833337c9d66c47faa9f1e1913b0ba1453772d8ceb20afa5`) · `ghcr.io/dotman-bei/virtax-seal-guest:v0.1.0` (`sha256:fba22b4e2eb5c3ee32388a88d52d5098e8849a16fa2576f7fb2d4f743007cb14`) |
| 5 | Run live `seal-verify` on stock `virtax v0.1.27` cluster (`seal-ops:8`–`9`) | **DONE (Gates 4–6)** | [GitHub Actions Run `52867707692`](https://github.com/Dotman-Bei/virtax-seal/actions/runs/52867707692) (`ALL 11 INVARIANTS PASSED` in `7.85 s`) · proof archived in `docs/gates/live-verify-proof/` |
| 6 | Record & upload live demo video (`<= 3 minutes` hard cap) | **DONE (Step `2.5`)** | `https://youtu.be/tJSc_BLrGwQ` (`2:40` / `160 s`, unlisted, verified logged-out 2026-12-31) |
| 7 | Flip `Dotman-Bei/virtax-seal` from private to **public** (`seal-ops:10`) | **DONE (Gate 8)** | `https://github.com/Dotman-Bei/virtax-seal` (`PUBLIC`, anonymous HTTP `200`, API `private: false`) |
| 8 | Submit form at `https://virtax.dev/hackathon/submit/` | **DONE (Gate 10)** | `POST /api/hackathon-submit` → `200 OK` (`{"ok":true,"team":"Heisbei","versions":1}`, `x-nf-request-id: 01MB6EVBFDJ73P4MV7BCDE7FYR`) · *"Heisbei's entry is in."* (2026-12-31T16:28:01Z) |

---

## Exact Portal Fields (`https://virtax.dev/hackathon/submit/`)

### 1. `Team name` (`#hs-team`, max 60 chars, required)
`heisbei` *(exact team name registered at `#register`)*

### 2. `Your email` (`#hs-email`, max 120 chars, required)
*(Provided directly by user at Gate 9 browser form fill — intentionally omitted from git for privacy.)*

### 3. `Code` (`#hs-repo`, max 400 chars, required — public repo with 3-part README: what it does, how to run it, what is new)
`https://github.com/Dotman-Bei/virtax-seal` *(verified `PUBLIC` & anonymously reachable in Gate 8)*

### 4. `Video` (`#hs-video`, max 400 chars, required — **`<= 3 minutes`** showing it run)
`https://youtu.be/tJSc_BLrGwQ`

### 5. `Demo optional` (`#hs-demo`, max 400 chars, optional)
*(Omit — pure systems/CLI host+guest service entry; `README.md` + `seal-verify` reproduce the live demo on any stock `virtax v0.1.27` cluster.)*

### 6. `What you built` (`#hs-about`, max 3000 chars, required)
> **`virtax-seal`** is a fork-safe zero-trust workload identity system, secretless outbound credential proxy, and anti-clone signing enclave built natively on unmodified stock `virtax v0.1.27` host and guest services.
>
> When a Virtax microVM is captured into a `Point` and forked in ~90 ms, RAM and disk copy verbatim — leaking in-memory secrets into snapshots and every clone while clones wake with duplicate `/etc/machine-id` and can impersonate their parent. `virtax-seal` fixes this at the hypervisor boundary with two static `x86_64-unknown-linux-musl` Rust binaries in `FROM scratch` OCI images (`seal-host` and `seal-guest`) plus a TypeScript operator CLI and 11-invariant live verifier (`seal-ctl` and `seal-verify`):
>
> - **`seal-host` (`[[cluster.host_services]]` at `169.254.169.254`):** Resolves every caller's kernel TCP peer IP via `virtax.cluster.Hosted/WhoIs` (impossible to spoof even as guest `root`), derives Root CA and exclusive per-machine Ed25519 enclave keys on demand via HKDF-SHA256 from `SEAL_CA_SEED` in Virtax `SecretStore` (zero private keys on disk; uses `Zeroizing` without `mlockall` to respect Virtax's 8 MiB `RLIMIT_MEMLOCK` cap), and latches `first_seen_from` in `$VIRTAX_DATA/known-machines.json` during `virtax-worker`'s `after-start-from-point` hold window so clones stay quarantined even after Virtax clears `Placed.from` upon entering `Phase::Running` (while waking original VMs with temporary hibernation `Point`s are never falsely quarantined). Guest VMs run air-gapped with `egress deny 0.0.0.0/0` (which Virtax's eBPF dataplane exempts for host services), calling upstream APIs through `seal-host:8080` where real secrets are injected solely host-side with a response leak guard. Clones attempting to replay parent JWTs (`403 TokenBoundToParent`), sign with exclusive parent enclave keys (`403 CloneSigningBlocked`), or hit production proxy routes (`403 ForkQuarantined`) are blocked instantaneously at the hypervisor boundary until explicitly promoted. Live revocation atomically bumps a per-machine monotonic `token_epoch` in `$VIRTAX_DATA/revocations.json` (race-free within the same second) and pushes `/seal.guest.v1.Agent/Revoke` over `virtax.cluster.Hosted/Call` (falling back gracefully when a VM is hibernated or non-local).
> - **`seal-guest` (`[[cluster.guest_services]]`):** Serves `virtax.init.Guest` and `seal.guest.v1.Agent` on `/run/virtax/services/seal-guest.sock` and executes all three Virtax hooks in `< 100 ms`: `before-capture` atomically zeroizes and unlinks `/run/virtax-seal/*` with zero racy repopulation timers (parent keeps serving via `WhoIs` and refreshes on demand via `Agent/Refresh`), `after-start-from-point` verifies zero pre-capture credentials survived in the frozen `Point`, stirs `/dev/urandom` + writes `/run/virtax-seal/entropy.seed`, atomically rotates `/etc/machine-id`, and fetches the clone's `/from/<pnt>` SPIFFE SVID; `after-wake` transparently refreshes SVIDs/JWTs after hibernation.
> - **Verification:** Full local TDD over wire-accurate Unix-domain-socket `Hosted`/`Guest` harnesses + `virtax/testing`, plus one-command live cluster verification (`seal-verify run`) proving all 11 invariants end-to-end on unmodified stock `virtax v0.1.27`.

### 7. Hidden honeypot (`name="referral"`, `.rgtrap`)
*(Leave completely blank.)*
