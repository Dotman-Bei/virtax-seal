<!-- readme-schema: R3-cli-tool v1 + event-overlay -->
# virtax-seal

Fork-safe zero-trust workload identity, secretless outbound credential proxy, and anti-clone signing enclave built natively on Virtax v0.1.27 host and guest services.

## Demo

- **Demo video (<= 3 min):** https://youtu.be/tJSc_BLrGwQ (`2:40`, live 11-invariant proof on stock `virtax v0.1.27`)
- **Published OCI images:** `ghcr.io/dotman-bei/virtax-seal-host:v0.1.0` (`sha256:f267b483f158ecc8d833337c9d66c47faa9f1e1913b0ba1453772d8ceb20afa5`) · `ghcr.io/dotman-bei/virtax-seal-guest:v0.1.0` (`sha256:fba22b4e2eb5c3ee32388a88d52d5098e8849a16fa2576f7fb2d4f743007cb14`)
- **Live cluster verification report:** [GitHub Actions Run `52867707692`](https://github.com/Dotman-Bei/virtax-seal/actions/runs/52867707692) (`ALL 11 INVARIANTS PASSED` in `7.85 s` on stock `virtax v0.1.27`) · archived redacted proof bundle in [`docs/gates/live-verify-proof/`](docs/gates/live-verify-proof/)

## What it does

When a Virtax microVM is captured into a `Point` and forked in ~90 ms, RAM and disk copy verbatim — leaking any API keys, signing keys, or bearer tokens held inside guest memory into storage snapshots and every clone, while clones wake with duplicate `/etc/machine-id` and can impersonate their parent.

**`virtax-seal`** eliminates raw secrets from guest VM memory and enforces cryptographic fork boundaries on unmodified stock `virtax v0.1.27` using native `[[cluster.host_services]]` (`seal-host` at `169.254.169.254`) and `[[cluster.guest_services]]` (`seal-guest` with all three Virtax lifecycle hooks). Guests run air-gapped under `egress deny 0.0.0.0/0` (which Virtax's eBPF dataplane exempts for host services), obtain hypervisor-attested SPIFFE X.509 SVIDs and epoch-bound Ed25519 JWTs via `Hosted.WhoIs`, call upstream APIs through a host-side secretless proxy backed by Virtax `SecretStore`, and sign payloads with non-exportable per-machine Ed25519 enclave keys. When a VM is captured and forked, `before-capture` zeroizes tmpfs credentials in `< 50 ms`, `after-start-from-point` rotates `/etc/machine-id` and reseeds userspace entropy, and `seal-host` latches fork lineage during the worker's `Phase::Running` hold window so clones are immediately blocked from replaying parent JWTs (`403 TokenBoundToParent`), signing with parent enclave keys (`403 CloneSigningBlocked`), or hitting production proxy routes (`403 ForkQuarantined`).

## Quickstart

Run the complete local wire-accurate TDD suite (Rust `seal-core`/`seal-host`/`seal-guest` over real Unix domain sockets + TypeScript `mock-upstream`/`seal-ctl`/`seal-verify` on `virtax/testing`):

```bash
# 1. Rust workspace unit + full 11-invariant in-process E2E lifecycle tests
cargo test --workspace

# 2. TypeScript mock-upstream, seal-ctl, and seal-verify suites
npm install
npm test
```

## Built at virtax Holiday Hackathon 2026

- **Event:** virtax Holiday Hackathon (`21 Dec 2026 – 2 Jan 2027 23:59 CET`, single open `$15,000` engineering challenge)
- **Target categories:** Host and guest services (`[[cluster.host_services]]` + `[[cluster.guest_services]]` + `Hosted.WhoIs`/`Call` + all 3 hooks) & Safer / Identity
- **Team:** heisbei (`Dotman-Bei`)
- **Built during the hackathon:** 100% of `crates/seal-core`, `crates/seal-host`, `crates/seal-guest`, `packages/mock-upstream`, `packages/seal-ctl`, `packages/seal-verify`, and `deploy/` was designed and implemented from scratch during the virtax Holiday Hackathon (Dec 30, 2026 – Jan 2, 2027). No prior codebase was carried over.

## Install

### Build Static `FROM scratch` OCI Images (`x86_64-unknown-linux-musl`)

```bash
docker build -f deploy/Dockerfile.host -t ghcr.io/dotman-bei/virtax-seal-host:v0.1.0 .
docker build -f deploy/Dockerfile.guest -t ghcr.io/dotman-bei/virtax-seal-guest:v0.1.0 .
```

### Bootstrap Virtax `SecretStore` (Environment Variable Names Only)

Set `VIRTAX_API`, `VIRTAX_API_KEY`, `SEAL_CA_SEED`, `SEAL_ADMIN_TOKEN`, `UPSTREAM_PROD_API_KEY`, and `UPSTREAM_SANDBOX_API_KEY` in your shell, then run:

```bash
bash deploy/bootstrap-secrets.sh
```

Append [`deploy/cluster.seal.toml.example`](deploy/cluster.seal.toml.example) into your `cluster.toml` with the printed `sto_...` ID and apply with `virtax-install up cluster.toml`.

## Usage

### Run the 11-Invariant End-to-End Money Shot on a Live Cluster

```bash
# On the cluster host (loopback only — reachable by seal-host in host netns, unreachable by air-gapped VMs):
npm run start --workspace=@virtax-seal/mock-upstream

# From your operator shell (with SSH tunnel to 127.0.0.1:9400 if remote):
export VIRTAX_API="<control-ip>"
export VIRTAX_API_KEY="<operator-api-key>"
export SEAL_ADMIN_URL="http://127.0.0.1:9400"
export SEAL_ADMIN_TOKEN="<admin-token>"

npm run verify --workspace=@virtax-seal/seal-verify
```

### Inspect Lineage, Promote a Vetted Fork, or Push a Live `Hosted.Call` Revocation

```bash
npx --workspace=@virtax-seal/seal-ctl seal-ctl lineage
npx --workspace=@virtax-seal/seal-ctl seal-ctl guest-status <mch_id>
npx --workspace=@virtax-seal/seal-ctl seal-ctl promote <mch_clone> --from <pnt_id> --routes prod
npx --workspace=@virtax-seal/seal-ctl seal-ctl revoke <mch_id> --reason rotate
npx --workspace=@virtax-seal/seal-ctl seal-ctl watch
```

## Commands / API reference

### `seal-ctl` Subcommands
- `seal-ctl status [--json]` — host health, CA key ID, active machine/enclave/promotion/revocation counts
- `seal-ctl lineage [--json]` — live `parent -> Point -> clone` tree with `ORIGINAL` / `QUARANTINED` / `PROMOTED` badges
- `seal-ctl guest-status <mch_id> [--json]` — invokes `/seal.guest.v1.Agent/Status` via Control API `Inside/Call`
- `seal-ctl guest-refresh <mch_id>` — invokes `/seal.guest.v1.Agent/Refresh` (repopulates parent `/run/virtax-seal/*` after `point.wait`)
- `seal-ctl promote <mch_id> --from <pnt_id> --routes <r1,r2>` — explicitly promotes a vetted fork
- `seal-ctl revoke <mch_id> [--no-re-attest]` — bumps monotonic `token_epoch` + live `Hosted.Call` scrub/re-attest
- `seal-ctl audit [--since <seq>] [--limit <n>]` — structured `$VIRTAX_DATA/audit.jsonl` entries
- `seal-ctl watch` — streams Virtax `Cluster/Events` alongside `seal-host` audit events

### `seal-host` HTTP Endpoints (`169.254.169.254`)
- `:80`: `GET /v1/health`, `GET /v1/ca/bundle`, `GET /v1/identity`, `POST /v1/svid`, `POST /v1/verify-jwt`, `GET /v1/entropy`, `POST /v1/enclave/keys`, `POST /v1/sign`
- `:8080`: `ANY /proxy/<route_name>/<path...>` (secretless credential injection + response leak guard)
- `127.0.0.1:9400` (Bearer `SEAL_ADMIN_TOKEN`): `GET /admin/health`, `GET /admin/state`, `GET /admin/audit`, `POST /admin/promote`, `POST /admin/revoke`

### Environment Variables
| Variable | Purpose |
|---|---|
| `VIRTAX_API` | Virtax Control API endpoint (`ip` or `https://...`) |
| `VIRTAX_API_KEY` | Virtax Control API operator key |
| `VIRTAX_DATA` | Host service persistent directory (`/var/lib/virtax/services/host/seal-host/data`) |
| `VIRTAX_NODE` | Worker node name injected by `virtax-worker` |
| `SEAL_CA_SEED` | 32-byte hex/base64 master seed (Virtax `SecretStore` key `ca-seed`) |
| `SEAL_ADMIN_TOKEN` | Bearer token for `127.0.0.1:9400` admin API (`SecretStore` key `admin-token`) |
| `UPSTREAM_PROD_API_KEY` | Host-only production upstream secret (`SecretStore` key `upstream-prod-api-key`) |
| `UPSTREAM_SANDBOX_API_KEY` | Host-only sandbox upstream secret (`SecretStore` key `upstream-sandbox-api-key`) |
| `SEAL_ADMIN_URL` | Admin API URL for `seal-ctl` / `seal-verify` (default `http://127.0.0.1:9400`) |
| `SEAL_VERIFY_IMAGE` | Optional OCI image override for `seal-verify` (default `docker.io/curlimages/curl:8.11.1`) |

## How it works

1. **Hypervisor-Bound Caller Identity (`Hosted.WhoIs`):** On every request to `169.254.169.254`, `seal-host` resolves the kernel TCP peer IP against `virtax.cluster.Hosted/WhoIs`, making caller spoofing impossible even as guest `root`.
2. **First-Seen Fork Latching Across Virtax's `Phase::Running` Transition:** In stock `virtax v0.1.27`, `virtax-worker` holds `Transition { to: Phase::Running }` while `seal-guest`'s `after-start-from-point` hook runs (`Placed.from == Some(pnt_id)`), then clears `Placed.from = None` once `Running`. Conversely, a waking original VM temporarily sets `Placed.from = Some(hib_pnt)`. `seal-host` atomically latches `first_seen_from` in `$VIRTAX_DATA/known-machines.json` on first sight — permanently quarantining clones even after `Running`, without ever falsely quarantining a waking original VM.
3. **Zero Private Keys on Disk & Monotonic Epoch Revocation:** Root CA and per-`(owner_machine_id, key_name)` Ed25519 enclave keys are derived on demand via HKDF-SHA256 from `SEAL_CA_SEED` held in `Zeroizing` RAM (respecting Virtax's 8 MiB `RLIMIT_MEMLOCK` cap without `mlockall`). Per-machine monotonic `token_epoch` (`ep`) persisted in `$VIRTAX_DATA/revocations.json` eliminates same-second revocation/re-attestation races, and `POST /admin/revoke` persists the epoch before pushing `/seal.guest.v1.Agent/Revoke` via `Hosted.Call` (returning `guest_pushed: false` cleanly if the VM is hibernated or non-local).
4. **Honest Guest Hygiene (`seal-guest`):** `before-capture` overwrites tmpfs credentials with zero bytes and unlinks them with no racy repopulation timer (parent keeps serving proxy/enclave via `WhoIs`, then refreshes via `Agent/Refresh` after `point.wait`). `after-start-from-point` proves `pre_capture_files_absent == true`, stirs `/dev/urandom` and writes `/run/virtax-seal/entropy.seed` (alongside Virtax v0.1.27's kernel CRNG fork reseed), atomically rotates `/etc/machine-id`, and fetches the clone's `/from/<pnt>` SPIFFE SVID.

## How to run it

### Prerequisites
- Stock **`virtax v0.1.27`** Linux server (`one-server` or multi-worker) with `/dev/kvm`, Linux kernel `>= 6.17` (GCC + `CONFIG_MAPPING_DIRTY_HELPERS`), e.g., GCP `n2-standard-8` (`ubuntu-2604-lts-amd64`) or nested-KVM Linux VPS.
- `vx` CLI (`v0.1.27`), Node `>= 22`, Rust `1.100+` + Docker (if building images from source).

### Step-by-Step on a Live `virtax` Cluster
1. Build and push `virtax-seal-host` and `virtax-seal-guest` (`FROM scratch` static `musl`) to GHCR or a local registry.
2. Export `VIRTAX_API`, `VIRTAX_API_KEY`, `SEAL_CA_SEED`, `SEAL_ADMIN_TOKEN`, `UPSTREAM_PROD_API_KEY`, and `UPSTREAM_SANDBOX_API_KEY`, then run `bash deploy/bootstrap-secrets.sh`.
3. Add the `[[cluster.host_services]]` and `[[cluster.guest_services]]` entries from `deploy/cluster.seal.toml.example` into your `cluster.toml` and run `virtax-install up cluster.toml`.
4. Start `mock-upstream` on the cluster host (`127.0.0.1:9500`) and tunnel `127.0.0.1:9400` if running `seal-verify` from a remote laptop.
5. Run `npm run verify --workspace=@virtax-seal/seal-verify` and observe all 11 invariants pass (`ALL 11 INVARIANTS PASSED`).

## What is new

Everything in this repository is new work built during the **virtax Holiday Hackathon (21 Dec 2026 – 2 Jan 2027)** specifically for stock **`virtax v0.1.27`**:
- Native Rust `[[cluster.host_services]]` (`seal-host`) + `[[cluster.guest_services]]` (`seal-guest`) static `musl` / `FROM scratch` binaries using wire-exact `Hosted.WhoIs`, `Hosted.Call`, `Guest.Configure`, and all three lifecycle hooks (`before-capture`, `after-start-from-point`, `after-wake`).
- First-seen fork latching engineered specifically around Virtax `v0.1.27`'s `Placed.from` transition and hibernate/wake semantics.
- Secretless L7 credential-injecting proxy + response leak guard running over Virtax's `169.254.169.254` `egress deny 0.0.0.0/0` exemption.
- Exclusive per-machine HKDF-SHA256 Ed25519 anti-clone signing enclave + monotonic `token_epoch` revocation with live `Hosted.Call` push.
- TypeScript operator CLI (`seal-ctl`), deterministic host-netns `mock-upstream`, and automated 11-invariant live verifier (`seal-verify`) tested on both `virtax/testing` and real `virtax` clusters.

## Roadmap

- Multi-worker shared state replication (e.g., syncing `known-machines.json` and `enclave-owners.json` across workers via cluster metadata or Raft-backed KV) for live-migrated (`move`) VMs.
- Workload mTLS Envoy/SPIFFE SDS Unix socket inside `seal-guest` for zero-touch service-to-service mTLS between Virtax microVMs.
- OpenTelemetry trace export from `seal-host` audit events.

## License

Apache-2.0
