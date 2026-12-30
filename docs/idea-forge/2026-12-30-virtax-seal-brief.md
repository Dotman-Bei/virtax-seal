# Project Brief — `virtax-seal`

- **Date:** 2026-12-30
- **Event:** virtax Holiday Hackathon (by Azin Tech Operating Company B.V. / boxd) — `https://virtax.dev/hackathon/` (submit: `https://virtax.dev/hackathon/submit/`)
- **Deadline:** `2027-01-02 23:59 CET` (`2027-01-02T22:59:00Z`)
- **Project Slug:** `virtax-seal`
- **Canonical Repo:** `Dotman-Bei/virtax-seal` *(upgraded from pipeline-created `Dotman-Bei/virtax-holiday-hackathon-2026`)*
- **Risk Appetite:** `novel-wow` (deep systems engineering, narrow sharp scope)

---

## Problem

When a Virtax microVM is captured into a `Point` and forked into a clone in ~90 ms, its entire RAM and disk copy verbatim — meaning any API keys, TLS/signing keys, or session tokens in guest memory permanently leak into storage snapshots and every fork, while forked clones wake up with duplicate `/etc/machine-id`, identical userspace PRNG state, and the ability to impersonate the parent VM (splitting leases, replaying tokens, or double-signing). Meanwhile, Virtax clusters have no built-in IMDS/SPIFFE workload identity, no secretless credential brokering, and no fork-aware credential hygiene despite shipping native host services (`Hosted.WhoIs`/`Call`) and guest lifecycle hooks designed for exactly this boundary.

---

## Solution

**`virtax-seal`** is a fork-safe zero-trust workload identity, secretless outbound credential proxy, and anti-clone signing enclave built natively on Virtax's `[[cluster.host_services]]` (`169.254.169.254` + `Hosted.WhoIs`/`Call`) and `[[cluster.guest_services]]` (`before-capture`, `after-start-from-point`, `after-wake`) so raw secrets never enter guest VM memory and forked clones can never impersonate their parent.

---

## Must-Have Demo Features

1. **Hypervisor-Attested Workload Identity & Fork-Safe Lifecycle Hygiene (`seal-host` + `seal-guest`):**
   - `seal-host` (`[[cluster.host_services]]` at `169.254.169.254`, static `x86_64-unknown-linux-musl` Rust binary) calls `virtax.cluster.Hosted/WhoIs(src_ip)` on every request to read the hypervisor-verified `Placed { id, name, labels, tags, from }` record — impossible to spoof even as guest `root` — and mints short-lived X.509 SPIFFE SVIDs (`spiffe://<cluster>/mch/<id>` and fork-tagged `/from/<point_id>`) plus signed Ed25519 identity JWTs using a CA seed held exclusively in `seal-host` via Virtax `SecretStore`.
   - `seal-guest` (`[[cluster.guest_services]]`, static `x86_64-unknown-linux-musl` Rust binary serving `virtax.init.Guest` + `seal.guest.v1.Agent`) executes all three Virtax lifecycle hooks in `< 100 ms` (well inside the 5 s init / 10 s worker timeout):
     - **`before-capture`:** atomically zeroizes and removes ephemeral SVID cert/key/JWT files from tmpfs (`/run/virtax-seal/`) and signals registered processes before memory freezes, leaving zero valid credentials in captured `Point`s.
     - **`after-start-from-point`:** observes the new `machine.id` from `virtax-init`'s `Configure(..., WHY_CONFIG_CHANGED)`, atomically rotates `/etc/machine-id` (fixing Virtax's documented fork-identity hazard), mixes fresh host CSPRNG entropy into `/dev/urandom` and `/run/virtax-seal/entropy.seed`, and fetches a fresh fork-attributed SVID.
     - **`after-wake`:** transparently refreshes expired short-lived SVIDs/JWTs within milliseconds of waking from hibernation.
2. **Secretless Credential-Injecting Proxy, Anti-Clone Signing Enclave & Live `Hosted.Call` Revocation:**
   - Guest VMs run air-gapped with **`egress deny 0.0.0.0/0`** and **zero upstream API keys or exclusive private keys** in env, disk, or RAM — exploiting Virtax's eBPF invariant that egress rules never block a host service.
   - **Secretless L7 Proxy (`169.254.169.254:8080`):** Guests route authorized upstream API calls through `seal-host`, which checks `WhoIs(src_ip)` against label + fork-quarantine policy (`Placed.from.is_some()` blocks exclusive/production routes until explicitly promoted), injects real upstream credentials from Virtax `SecretStore` solely on the host side, forwards upstream, and strips sensitive headers.
   - **Anti-Clone Non-Exportable Signing Enclave (`169.254.169.254:80/v1/sign`):** Exclusive Ed25519 keys stay strictly inside `seal-host` (backed by `SecretStore` + `$VIRTAX_DATA`) and bind to one owner `machine.id`; any forked clone (`mch_fork != mch_owner`) attempting to sign with the parent's key or replay a parent token is immediately rejected at the hypervisor boundary (`403 CloneSigningBlocked` / `403 ForkQuarantined`).
   - **Live Push Revocation (`Hosted.Call`):** `seal-host` proactively calls `seal-guest`'s `/seal.guest.v1.Agent/Revoke` RPC via `Hosted.Call` (over the worker's virtio/init channel — works even under `egress deny 0.0.0.0/0`) to immediately scrub and re-attest a running VM when policy changes or impersonation is detected.
3. **Operator CLI, Live Lineage/Audit Observer & Automated End-to-End Verifier (`seal-ctl` + `seal-verify`):**
   - TypeScript (`virtax` SDK, Node 22+) CLI subscribing to `Cluster/Events` + `seal-host` structured audit events to inspect active machines, fork lineage (`parent → Point → clone`), SVID/quarantine status, measured hook latencies, proxy injections, and blocked clone attacks — plus explicit `seal-ctl promote <mch_id>` to grant a vetted fork its own scoped capability profile.
   - One-command reproducible live-cluster verification harness (`seal-verify`) that exercises the entire parent → secretless-proxy → enclave-sign → capture → fork → impersonation-block → hibernate → wake → live-revoke sequence against a real `virtax` cluster and asserts every security and latency invariant.

---

## Target Track(s) / Bounties

- **Single Open-Ended Challenge:** `Build something cool on virtax` (`$15,000` total pool: 1st `$10,000`, 2nd `$3,000`, 3rd `$2,000`; no separate tracks or external sponsors).
- **Direct Official Category Alignment (`tracks.md`):**
  - **Host and guest services** (`[[cluster.host_services]]` + `[[cluster.guest_services]]` + `Hosted.WhoIs`/`Call` + all 3 lifecycle hooks) — highlighted verbatim on `virtax.dev/hackathon/` and `virtax.dev/roadmap/` §02 (*"More examples of how the SDK and the host and guest services work"*).
  - **Safer / Identity & Security** (`virtax.dev/roadmap/` §03 *Safer* — workload identity, secret isolation, and fork-safe cryptographic boundaries).

---

## Published Judging Criteria & Weights (Verbatim)

- **Published Numeric Weights:** **None.**
- **Verbatim from `https://virtax.dev/hackathon/` (`How we judge.`):**
  > `We build infrastructure, so we look at what you built on virtax and how it works under the hood. The prizes go to the engineering. A polished pitch or presentation are nice to have, but won't dramatically change the result.`
  >
  > `Send a video of up to three minutes so we can see it run. A screen recording is fine.`
- **Verbatim from `https://virtax.dev/hackathon/#rules` (Full Rule #6 — `Judging.`):**
  > `Judging. The virtax team judges the technology: what an entry does with virtax, how hard the problem is and how well it is built. Not the presentation or the business idea. We may ask to see an entry run. Our decision is final.`

---

## Why It Wins

- **True White-Space Gap (Zero Collisions Across ~25 Public Entries in `prior-art.md`):**
  - Public entries cluster heavily in generic AI sandboxes (6+ entries), Postgres live forking (*dryfork*, *Offshoot*), language SDKs (*virtax-go*, *virtax-dotnet*, plus official Python SDK already shipped in `v0.1.18+`), and eBPF egress/metering (*virtax-sentry*, *virtax-pulse*, *virtax-fieldkit*).
  - **Zero observed entries** combine Virtax's native `[[cluster.host_services]]` (`169.254.169.254`, `Hosted.WhoIs` returning `Placed.from` + `labels`, `Hosted.Call`), `[[cluster.guest_services]]` (all 3 hooks: `before-capture`, `after-start-from-point`, `after-wake`), `SecretStore`, and eBPF `egress deny 0.0.0.0/0` host-service bypass to solve Virtax's documented CoW-fork security and identity hazards.
- **Evidence-Bound Judge's-Eye Head-to-Head Edge vs. Strongest Competitors:**
  - **vs. *Understudy* (HA failover packet-hold) & *virtax-cut*/*multiverse* (cluster fork/replay):** Matches their deep systems-engineering seriousness (cryptographic hypervisor-boundary enforcement + zero-secret guest RAM + deterministic anti-clone fencing rather than guest-trusted scripts) while **winning decisively on native Virtax extension architecture and live-runnable installability** — drops into **any unmodified stock `virtax v0.1.27` cluster (including `one-server`)** via two `cluster.toml` entries and static `musl` binaries, with zero custom kernel patches or PolyForm core forks (critical because judges warn *"We may ask to see an entry run"*).
  - **vs. *virtax-sentry* (eBPF DNS egress + byte budget):** Operates at a strictly complementary, unaddressed systems layer — *virtax-sentry* filters outbound DNS/bytes in eBPF, whereas `virtax-seal` eliminates raw secrets from VM RAM/Points altogether, enforces cryptographic hypervisor-attested SPIFFE identities and anti-clone signing via `Hosted.WhoIs` (`Placed.from`), and executes sub-100 ms fork/hibernate/wake guest hygiene hooks.

---

## Demo Money Shot

*(Designed to land crisply inside the **≤ 3-minute hard video cap** via a live terminal + cluster recording:)*

1. A locked-down microVM (`egress deny 0.0.0.0/0`, verified empty `/proc/1/environ` and zero secrets on disk) fetches its hypervisor-attested SPIFFE SVID from `169.254.169.254`, calls an upstream API through `seal-host` (**`200 OK`** — real secret injected solely on the host side via `WhoIs`), and signs a payload with its exclusive enclave key (**`SIGNATURE VALID`**).
2. We live-capture a `Point` and fork a clone VM in ~300 ms: `before-capture` scrubs ephemeral SVID files in `< 50 ms` before memory freezes (audit confirms **zero secrets** in the frozen `Point`!), and `after-start-from-point` automatically rotates `/etc/machine-id`, reseeds entropy, and mints a distinct fork SVID (`spiffe://.../mch_<clone>/from/<pnt>`).
3. Inside the clone VM, we immediately attempt three live attacks — (a) replaying the parent's captured JWT, (b) signing with the parent's exclusive enclave key, and (c) hitting the parent's production upstream proxy route — and **all three fail instantaneously at the hypervisor boundary (`403 ForkQuarantined` / `403 CloneSigningBlocked`) via `Hosted.WhoIs`**, while the parent VM keeps serving uninterrupted and a hibernated VM wakes in ~90 ms with `after-wake` transparently refreshing its expired SVID.

---

## Out of Scope (Explicit)

- **No forks or kernel patches to `boxd-sh/virtax` core** (must run cleanly on unmodified stock `virtax v0.1.27` via official `cluster.toml` services, gRPC Control API, and `SecretStore`).
- **No multi-worker-only requirements** (`one-server` single-node live cluster MUST execute 100% of features and demos cleanly; multi-worker clusters work automatically without requiring `move` to prove the core invariants).
- **No stale-roadmap deliverables:** no Python/Go/.NET SDK, no AWS/GCP/Terraform installer, no Windows `vx` wrapper, no generic AI-agent sandbox orchestrator, and no Postgres branching wrapper.
- **No full enterprise Vault/KMS/PKI replacement, no HSM hardware driver, no `efi` guest-service support** (`efi` VMs run no `virtax-init` guest services per Virtax spec, though they can still query `seal-host` over `169.254.169.254`), and **no heavy marketing web app** (focus engineering strictly on the Rust host/guest services, TypeScript CLI/verifier, and optional minimal read-only operator audit view only if architect deems it helpful for demo legibility).

---

## Feasibility Notes for the Architect

### 1. Verified `virtax v0.1.27` Contracts & Exact Proto Signatures
All contracts below were verified directly against `boxd-sh/virtax` (`v0.1.27`, 2026-12-30) and `https://docs.virtax.dev/setup/services.md`:

- **Host Service (`[[cluster.host_services]]` in `cluster.toml`):**
  - Config keys: `name` (keep short, e.g., `seal-host` → Unix user `virtax-seal-host`, `< 32` bytes), `at = "169.254.169.254"` (link-local; Virtax drops `169.254.0.0/16` unless bound to a host service, and **VM egress rules never block a host service**), `image`, `command`/`args`, `config` (JSON at `--config=<path>`), `variables = { SEAL_CA_SEED = { store = "sto_...", name = "ca-seed" }, ... }`.
  - Injected worker args: `--listen=<ip> --config=<json-path> --worker=<unix-socket>`.
  - Environment: `PATH`, configured `variables`, `VIRTAX_NODE`, `VIRTAX_DATA` (persistent writable dir `/var/lib/virtax/services/host/seal-host/data`; **write ALL persistent state strictly inside `$VIRTAX_DATA`**, never beside `files/`).
  - Sandbox & privileges (`worker/bin/src/services/host.rs`): runs in host network namespace (full outbound TCP/HTTPS + `virtax-control:7400` connectivity), unprivileged user `virtax-seal-host`, granted **`CAP_NET_BIND_SERVICE`** (can bind `:80`/`:443` directly on `169.254.169.254`), `RLIMIT_MEMLOCK` capped at **8 MiB** (do NOT call `mlockall`; use `zeroize` in normal heap), no setuid/file-cap escalation.
  - **Worker gRPC service (`cluster/proto/virtax/cluster/hosted.proto`):**
    - `service Hosted` on `--worker` Unix domain socket:
      - `rpc WhoIs(WhoIsRequest { string address = 1; }) returns (virtax.cluster.Placed);` — returns **`Placed`** (`id = 1`, `shape = 2`, `inside = 3`, `on = 7`, `phase = 8`, `name = 10`, `labels = 11`, `tags = 12`, `made = 13`, **`optional string from = 14`** — authoritative fork `Point` ID!).
      - `rpc Call(stream HostedCallRequest) returns (stream HostedChunk);` — `HostedCallStart { machine, service, method }` followed by raw protobuf message chunks to invoke any guest service RPC on a local VM.
- **Guest Service (`[[cluster.guest_services]]` in `cluster.toml`):**
  - Config keys: `name = "seal-guest"`, `image`, `command`, `hooks = ["before-capture", "after-start-from-point", "after-wake"]`, `keeps = "/run/virtax-seal"`.
  - Started by `virtax-init` as `root` inside every `oci` machine assigned `--service seal-guest`, listening on the Unix socket passed as its final CLI arg (`/run/virtax/services/seal-guest.sock`).
  - **Init gRPC service (`guest/init/proto/virtax/init/guest.proto`):**
    - `service Guest`:
      - `rpc Configure(ConfigureRequest { string config = 1; string machine = 2; Why why = 3; }) returns (ConfigureAnswer { bool configured = 1; });` (`WHY_STARTED = 0`, `WHY_CONFIG_CHANGED = 1`).
      - `rpc Hook(HookRequest { virtax.init.Hook moment = 1; }) returns (HookAnswer { bool done = 1; });` (`HOOK_BEFORE_CAPTURE = 0`, `HOOK_AFTER_START_FROM_POINT = 1`, `HOOK_AFTER_WAKE = 2`).
  - **Verified hook ordering (`guest/init/src/services.rs`):** On fork (`after-start-from-point`), `virtax-init` calls `Configure` with the **new** `machine.id` (`WHY_CONFIG_CHANGED`) and **waits for `Configure` to finish BEFORE calling `Hook(HOOK_AFTER_START_FROM_POINT)`**. Init waits **5 s** per service (worker waits **10 s** total); design all hooks to complete in **`< 200 ms`**.
  - **Static binary requirement:** Neither worker nor `virtax-init` chroots services. Compile `seal-host` and `seal-guest` as static **`x86_64-unknown-linux-musl`** Rust binaries packaged in `FROM scratch` OCI images so they run identically on any Linux host distro and inside minimal guest images (`alpine:3.21`, `busybox:1.37`, `debian`).
- **Control Plane gRPC API & Official TypeScript SDK (`virtax@0.1.27`):**
  - Transport: HTTP/2 gRPC (`VIRTAX_API`, `VIRTAX_API_KEY`; plain `:7400` on bare IP or TLS `:443` on HTTPS URL).
  - Key SDK APIs: `connect()`, `client.machine.{create, get, list, update, until, capture, hibernate, wake, setEgress, exec, service(...).unary(...)}`, `client.disk.copy`, `client.image.{oci, point}`, `client.secret.{createStore, set}`, `client.events` (`Cluster/Events` stream), `client.hostService.list`, `client.guestService.list`.
  - **Pin SDK & CLI versions** to exact installed cluster version (`v0.1.27` or latest matching tag).

### 2. Dual-Layer Verification Plan (Fast Local TDD + Real Live Virtax Cluster)
- **Layer 1 — Fast Local TDD (WSL2 `rustc 1.100.1` + Windows/WSL2 Node `v22.23.4`, zero cloud dependency during inner loop):**
  - **Rust workspace (`crates/seal-core`, `crates/seal-host`, `crates/seal-guest`):** `cargo test` runs against wire-accurate local Unix-domain-socket harnesses implementing `virtax.cluster.Hosted` (`WhoIs` returning synthetic `Placed` records with/without `from`, plus `Call` routing straight into a live `seal-guest` Unix socket!) and `virtax.init.Guest` (`Configure` + all 3 `Hook` moments). Tests verify X.509 SPIFFE SVID crypto, Ed25519 JWT signing/verification, fork quarantine (`Placed.from`), secretless proxy header injection & leak assertions, anti-clone signing block, `before-capture` tmpfs scrub/zeroize, `after-start-from-point` `/etc/machine-id` rotation & entropy reseed, `after-wake` refresh, and `Hosted.Call` push revocation.
  - **TypeScript CLI & operator tooling (`packages/seal-ctl`, `packages/seal-verify`):** `vitest` runs against the official **`virtax/testing`** in-memory fake control plane + local `seal-host` HTTP admin test fixture.
  - **Container build check:** Multi-stage `Dockerfile` builds static `x86_64-unknown-linux-musl` binaries in WSL2 Docker (or `cross`/`musl` target) and verifies `ldd` reports `not a dynamic executable` / statically linked.
- **Layer 2 — Real Live Virtax Cluster Execution & Demo Proof (Required by Full Rule #4 & #6):**
  - **Target host (must satisfy Linux kernel `>= 6.17` GCC + `CONFIG_MAPPING_DIRTY_HELPERS` + `/dev/kvm` + `nftables` + `systemd`):**
    - **Primary recommended target:** Single **Google Cloud `n2-standard-8` VM** with nested virtualization enabled (`--enable-nested-virtualization`, `canIpForward=true`, `rp_filter=2`) running **`ubuntu-2604-lts-amd64`** (ships kernel `7.0` `linux-gcp` out of the box per `docs.virtax.dev/setup/install/google-cloud`), installed via `virtax-install init --example single-node` + `virtax-install up cluster.toml`.
    - **Alternate target:** Any bare-metal or nested-KVM Linux VPS (Hetzner/Vultr/OVH) running Ubuntu 24.04 (`linux-generic-hwe-24.04`, kernel `>= 6.17`), Ubuntu 26.04, or Debian 13 backports (`linux-image-amd64`, cloud kernel purged).
    - *(Note from tollgate: local WSL2 `5.10.16.3` is used ONLY for Rust `1.100.1` builds/tests/Docker, and AWS EC2 `heisbei` lacks `/dev/kvm` so it cannot run `virtax-worker`.)*
  - **Image delivery:** Push public `FROM scratch` OCI images (`ghcr.io/dotman-bei/virtax-seal-host:<tag>` and `ghcr.io/dotman-bei/virtax-seal-guest:<tag>`) via authenticated `gh` / GHCR (or run an optional local `registry:2` on the single-server host for self-contained offline demos) and reference them directly in `cluster.toml`.
  - **Deterministic upstream target for demo:** Include a lightweight self-hosted mock upstream API server (requiring a specific `Authorization: Bearer <secret>` header stored ONLY in Virtax `SecretStore` and echoing back caller verification metadata — e.g., hosted on the operator/demo host or a companion Virtax network/endpoint) so the secretless proxy demo has **zero third-party API key or internet-rate-limit flakiness** and judges can reproduce it 100% self-contained!

### 3. Day-1 External Dependencies & Pre-Submission Gates (Zero Uncontrollable Blockers)
- **Zero third-party approvals, KYC, paid SaaS APIs, or live market dependencies.**
- **Provisioned infra needed before Step 2 live-E2E & Step 2.5 demo:** 1 live KVM Linux host (`kernel >= 6.17`, e.g., GCP `n2-standard-8` `ubuntu-2604-lts-amd64` or nested-KVM VPS) + public GHCR image push (using already-authenticated `Dotman-Bei` GitHub account).
- **Mandatory hackathon gates (for Step 3 `gate-concierge`):** Register team at `https://virtax.dev/hackathon/#register`, join `#virtax-hackathon` on boxd Discord (`https://discord.gg/ka46ermEUB`), star `boxd-sh/virtax` on GitHub, flip `Dotman-Bei/virtax-seal` public with required README (`what it does`, `how to run it`, `what is new`), record `<= 3 min` live demo video, and submit at `https://virtax.dev/hackathon/submit/`.
