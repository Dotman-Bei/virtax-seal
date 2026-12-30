# Gate Ledger — `virtax-seal` (virtax Holiday Hackathon 2026)

- **Project / Canonical Repo:** `Dotman-Bei/virtax-seal` *(private; flip public in Step `3b` / Gate 8)*
- **Event:** virtax Holiday Hackathon (`https://virtax.dev/hackathon/` · Submit: `https://virtax.dev/hackathon/submit/`)
- **Hard Deadline:** `2027-01-02 23:59 CET` (`2027-01-02T22:59:00Z`)
- **Active Pass:** **Step `3a` (`MODE: preflight-and-deploy`)** — scope strictly limited to Gates **1–6** (`S7`, `seal-ops:7`, `S8`, `S9`, `seal-ops:8`, `seal-ops:9`). Gates **7–10** (`seal-ops:10` / submission) are **HELD** until after Step `2.5` (`/demo-studio`) produces the `<= 3 min` demo video URL.
- **Last Updated:** 2026-12-30 (session `3c982b21-32d5-4693-854a-8f301c7fd3f7`, model: Gemini Neon, High effort)

> **Unbreakable Safety Floor:** Zero execution without explicit per-gate user consent (`"run gate N"` / `"run gates N–M"`). Zero plaintext secrets in git, logs, screenshots, or this ledger — secrets live only in git-ignored `.env`, OS keyring, or Virtax `SecretStore` and are referenced by env-var name only.

---

## Session Tollgate Card (Step `3a` Boot — 2026-12-30, session `3c982b21`)

| Row | Capability | Class | Result | Evidence |
|---|---|---|---|---|
| **5** | Antigravity `browser` subagent | hard | **PASS** | `browser` listed and active in this session's `<subagents>` |
| **7** | Email inbox reachable | conditional | **N-A** | Not required for Step `3a` (`seal-ops:7..9`); no email plugin accounts connected |
| **8** | Burner wallet toolchain | conditional | **N-A** | Non-Web3 KVM infrastructure hackathon; no wallet/faucet gates |
| **15** | Cross-session secret store writable | degraded | **PASS** | `git check-ignore -v .env` → `.gitignore:2:.env`; Windows `HKCU\Environment` verified |
| **S3** | WSL2 `dockerd` + static OCI builds | hard | **PASS** | `dockerd 29.1.3` active in WSL2 `Ubuntu-24.04`; `virtax-seal-host:dev` & `virtax-seal-guest:dev` already built |
| **S7** | `gh` CLI auth (`Dotman-Bei`) + GHCR scopes | hard (`seal-ops:7`) | **PASS** | Authenticated as `Dotman-Bei` (keyring, HTTPS); scopes `delete_repo, gist, read:org, repo, workflow, write:packages` — **Gate 1 done** |
| **S8** | `vx` & `virtax-install` (`v0.1.27`) | hard (`seal-ops:8`) | **PASS** | `vx 0.1.27` (`8b14ca6b`) & `virtax-install 0.1.27` verified on both Windows (`C:\Users\bamig\AppData\Local\Programs\virtax\`) and WSL2 (`/root/.local/bin/`) — **Gate 3 done** |
| **S9** | Live Linux KVM host (`kernel >= 6.17` GCC + `CONFIG_MAPPING_DIRTY_HELPERS` + `/dev/kvm`) | hard (`seal-ops:8..9`) | **MISSING** | Not yet provisioned (`gcloud` not installed; `heisbei` EC2 has no `/dev/kvm`; **Gate 4**) |

---

## Pre-Completed Mandatory Event Gates

| ID | Gate | Tier | Pass | Evidence / Notes | Status |
|---|---|---|---|---|---|
| `G0a` | Register team at `https://virtax.dev/hackathon/#register` | Tier B/C | pre-campaign | User confirmed completed 2026-12-30 | `done` |
| `G0b` | Join `#virtax-hackathon` on boxd Discord (`https://discord.gg/ka46ermEUB`) | Tier B | pre-campaign | User confirmed completed 2026-12-30 | `done` |
| `G0c` | Star `boxd-sh/virtax` on GitHub | Tier A/B | pre-campaign | User confirmed completed 2026-12-30 | `done` |

---

## Full Gate Inventory (Dependency-First Order)

| ID | Gate (`task id`) | Tier (+ Reason) | Pass | Exact Tool Plan | Human Moment (Tier B/C) | Risk Note | Status |
|---|---|---|---|---|---|---|---|
| **1** | Refresh `gh` CLI OAuth scopes for GHCR (`S7`) | **Tier B** — interactive GitHub browser/device-code OAuth approval required | `3a` (preflight-and-deploy) | `run_command`: `gh auth refresh -h github.com -s write:packages,read:packages`; verify scopes via `gh auth status` | Approve GitHub device code / OAuth scope grant in browser for `Dotman-Bei` | Adds `write:packages,read:packages` to local OS keyring `gh` token; never echoes token | `done` |
| **2** | Push static `FROM scratch` OCI images to GHCR & verify anonymous public pull (`seal-ops:7`) | **Tier A** (login/tag/push/inspect) + **Tier B** (GitHub Packages UI visibility flip if packages default to private) | `3a` (preflight-and-deploy) | 1. `run_command`: `gh auth token \| wsl -d Ubuntu-24.04 -- docker login ghcr.io -u Dotman-Bei --password-stdin`<br>2. `run_command` (WSL2): tag `virtax-seal-{host,guest}:dev` → `ghcr.io/dotman-bei/virtax-seal-{host,guest}:v0.1.0` and `docker push` both; record `sha256` digests<br>3. `browser` subagent (`flash`): flip `virtax-seal-host` & `virtax-seal-guest` package visibility to **Public** under `github.com/users/Dotman-Bei/packages/container/*/settings`<br>4. `run_command` (WSL2): isolated empty `DOCKER_CONFIG=/tmp/anon-docker-cfg docker manifest inspect` on both images → `GHCR_PUBLIC_OK` | Complete GitHub login / 2FA / sudo-mode confirmation in browser pane if prompted during package visibility flip | Publishes compiled `seal-host` & `seal-guest` binaries publicly on GHCR (zero secrets inside; repo stays private until Gate 8). Never echo `gh auth token`. | `done` |
| **3** | Install `vx` & `virtax-install` `v0.1.27` (`S8`) | **Tier A** — downloads official Virtax `v0.1.27` release binaries | `3a` (preflight-and-deploy) | `run_command`: install `vx` (`v0.1.27`) and `virtax-install` (`v0.1.27`) via official `https://storage.googleapis.com/virtax-releases/install-{vx,virtax-install}.{ps1,sh}` (Windows host and/or WSL2 `Ubuntu-24.04` so `deploy/bootstrap-secrets.sh` and `virtax-install` work cleanly); verify `vx version` and `virtax-install --version` | None (unless OS execution policy/SmartScreen prompts) | Runs official upstream Virtax installer scripts pinned to `v0.1.27` | `done` |
| **4** | Provision & SSH-verify live Linux KVM host (`S9`) | **Tier C** (cloud VM creation / paid VPS billing) + **Tier A** (read-only SSH eligibility probe once provisioned) | `3a` (preflight-and-deploy) | **User (Tier C):** provision GCP `n2-standard-8` (`ubuntu-2604-lts-amd64`, `--enable-nested-virtualization`, `--can-ip-forward`, `rp_filter=2`) or nested-KVM Linux VPS (exact commands in §Host Provisioning Guide below) and share `<user>@<host-ip>`<br>**Agent (Tier A, after host ready):** `run_command`: `ssh <user>@<host> 'uname -r; ls -l /dev/kvm; grep CONFIG_MAPPING_DIRTY_HELPERS /boot/config-$(uname -r); sysctl net.ipv4.conf.all.rp_filter; sudo -n true && echo SUDO_OK'` | **Human-only (Tier C):** GCP/VPS account billing, VM creation, firewall rules, and SSH key setup (shut down VM after demo to cap spend) | Incurs cloud compute spend (~$0.39/hr on-demand for GCP `n2-standard-8`); restrict TCP `7400` to your IP or SSH-tunnel it | `pending` |
| **5** | Provision single-node `virtax v0.1.27` cluster, bootstrap `SecretStore`, deploy `seal-host`/`seal-guest`, and start `mock-upstream` (`seal-ops:8`) | **Tier A** — CLI/SSH deploy against user-provided KVM host using generated secrets stored only in git-ignored `.env` + Virtax `SecretStore` | `3a` (preflight-and-deploy) | 1. `run_command`: in `$HOME/virtax-cluster/` (outside git repo), `virtax-install init --example single-node` → configure `<user>@<host-ip>` & `v0.1.27` → `virtax-install up cluster.toml --dry-run` → `virtax-install up cluster.toml`<br>2. `run_command`: generate fresh random `SEAL_CA_SEED`, `SEAL_ADMIN_TOKEN`, `UPSTREAM_PROD_API_KEY`, `UPSTREAM_SANDBOX_API_KEY` + store with `VIRTAX_API` & `VIRTAX_API_KEY` in git-ignored `.env` (zero secret output)<br>3. `run_command`: run `deploy/bootstrap-secrets.sh` (loads env vars, creates Virtax `SecretStore` `sto_...`)<br>4. `run_command`: append `deploy/cluster.seal.toml.example` (with `<STORE_ID>`) into `$HOME/virtax-cluster/cluster.toml` and re-run `virtax-install up cluster.toml`<br>5. `run_command` (SSH): sync & start `mock-upstream` on `127.0.0.1:9500` on cluster host with `chmod 600` env file; verify `http://127.0.0.1:9500/health`, `http://127.0.0.1:9400/admin/health`, and `vx host-service get seal-host; vx guest-service get seal-guest` | None if passwordless `sudo` and SSH key auth are ready (pauses if SSH passphrase/host-key prompt appears) | Installs `virtax_host.ko` (DKMS), `nftables`, and systemd units on the dedicated KVM host; cluster state kept outside git repo; zero secrets printed or committed | `pending` |
| **6** | Run live 11-invariant `seal-verify` money shot on stock `virtax v0.1.27` cluster (`seal-ops:9`) | **Tier A** — runs automated verifier against live cluster | `3a` (preflight-and-deploy) | `run_command`: open SSH tunnel (`-L 9400:127.0.0.1:9400`, plus `-L 7400:...` if needed), verify `curl -sS http://127.0.0.1:9400/admin/health`, source git-ignored `.env`, run `npm run verify --workspace=@virtax-seal/seal-verify` expecting `ALL 11 INVARIANTS PASSED`; record sanitized verification log & digests | None | Spins up, captures, forks, hibernates, wakes, revokes, and cleans up temporary test microVMs on live cluster | `pending` |
| **7** | Resolve remaining `TBD-post-build:` markers in `README.md` & `docs/gates/submission-draft.md` | **Tier A** (with user-confirmed registration team name & email) | `3b` (**HELD until after Step `2.5`**) | `edit_file` on `README.md` & `docs/gates/submission-draft.md` once Step `2.5` provides the `<= 3 min` demo video URL; re-run `README.md` R3 schema conformance check | Confirm exact registered `Team name` and `Your email` from `#register` | Ensures zero `TBD-post-build:` markers and zero secrets before repo flip | `held (post-Step-2.5)` |
| **8** | Flip `Dotman-Bei/virtax-seal` from private to public (`seal-ops:10a`) | **Tier A** (explicit consent + identity check + history secret scan) | `3b` (**HELD until after Step `2.5`**) | `run_command`: verify `gh auth status` (`Dotman-Bei`) + secret scan → `gh repo edit Dotman-Bei/virtax-seal --visibility public --accept-visibility-change-consequences` → `gh repo view Dotman-Bei/virtax-seal --json visibility --jq .visibility` (`PUBLIC`) | Separate explicit consent in Step `3b` | Exposes full git history publicly on GitHub | `held (post-Step-2.5)` |
| **9** | Fill hackathon submission form draft (`https://virtax.dev/hackathon/submit/`, `seal-ops:10b`) | **Tier A** (public form; Tier B if unexpected challenge appears) | `3b` (**HELD until after Step `2.5`**) | `browser` subagent (`flash`): fill `#hs-team`, `#hs-email`, `#hs-repo`, `#hs-video`, `#hs-about` (leave `#hs-demo` optional and hidden `.rgtrap` `referral` blank), screenshot preview, STOP before clicking `Hand in` | Review form preview before authorizing Gate 10 | Form matches team strictly by registered `Team name` + `Your email` | `held (post-Step-2.5)` |
| **10** | Final submit — click `Hand in` on `https://virtax.dev/hackathon/submit/` (`seal-ops:10c`) | **Tier B / Tier C** — separate final consent (or user clicks directly) | `3b` (**HELD until after Step `2.5`**) | `browser` subagent clicks `Hand in` (or user clicks directly in browser pane); capture confirmation screen/URL | Explicit separate consent or direct user click | Official entry hand-in (re-submissions allowed until `2027-01-02 23:59 CET`) | `held (post-Step-2.5)` |

---

## Host Provisioning Guide (Gate 4 / `S9` — Tier C Reference Commands)

Virtax `v0.1.27` workers require **Linux `x86-64` or `arm64`, `/dev/kvm`, GCC-built kernel `>= 6.17` with `CONFIG_MAPPING_DIRTY_HELPERS`, `systemd`, `dkms >= 3.0.11`, `nftables`, `ip_forward=1`, `rp_filter ∈ {0,2}`, Ethernet IPv4 NIC, passwordless `sudo`, and `>= 4 GiB` RAM**.

### Option A (Recommended by Virtax Docs): GCP `n2-standard-8` Nested-KVM VM
*(Officially documented at `docs.virtax.dev/setup/install/google-cloud`; ~$0.39/hr on-demand — delete/stop right after Step `2.5` demo recording!)*

```bash
# 1. Create the nested-KVM Ubuntu 26.04 LTS VM (ships GCC kernel 7.0 linux-gcp + CONFIG_MAPPING_DIRTY_HELPERS)
gcloud compute instances create virtax-seal-node \
  --zone=us-central1-a \
  --machine-type=n2-standard-8 \
  --min-cpu-platform="Intel Cascade Lake" \
  --enable-nested-virtualization \
  --can-ip-forward \
  --image-family=ubuntu-2604-lts-amd64 \
  --image-project=ubuntu-os-cloud \
  --boot-disk-size=100GB \
  --boot-disk-type=pd-ssd \
  --tags=virtax-node

# (Fallback if ubuntu-2604-lts-amd64 is unavailable in your project/zone:
#  use --image-family=ubuntu-2404-lts-amd64, then inside the VM run:
#  sudo apt-get update && sudo apt-get install -y linux-generic-hwe-24.04 && sudo reboot)

# 2. Restrict Virtax control port 7400 to your IP only (optional if using SSH tunnel for :7400)
MY_IP="$(curl -s https://ifconfig.me)"
gcloud compute firewall-rules create allow-virtax-control-me \
  --allow=tcp:7400 \
  --source-ranges="${MY_IP}/32" \
  --target-tags=virtax-node

# 3. SSH into the VM once to configure rp_filter=2 + ip_forward=1 and verify KVM + kernel:
gcloud compute ssh virtax-seal-node --zone=us-central1-a -- '
  set -e
  printf "net.ipv4.ip_forward = 1\nnet.ipv4.conf.all.rp_filter = 2\nnet.ipv4.conf.default.rp_filter = 2\n" | sudo tee /etc/sysctl.d/99-virtax.conf
  sudo sysctl --system >/dev/null
  uname -r
  ls -l /dev/kvm
  grep CONFIG_MAPPING_DIRTY_HELPERS /boot/config-$(uname -r)
  sudo -n true && echo READY_FOR_VIRTAX
'
```

### Option B: Nested-KVM / Bare-Metal Linux VPS (Hetzner / OVH / Vultr / Existing Server)
- Pick **Ubuntu 26.04 LTS** (kernel 7.0 out of the box), **Ubuntu 24.04 LTS** (run `sudo apt-get update && sudo apt-get install -y linux-generic-hwe-24.04 && sudo reboot`), or **Debian 13** (`sudo apt-get install -t trixie-backports linux-image-amd64 && sudo apt-get purge 'linux-image-*-cloud-amd64' && sudo reboot`).
- Ensure `/dev/kvm` exists, passwordless `sudo` works for your SSH user, `rp_filter=2` & `ip_forward=1` are set in `/etc/sysctl.d/99-virtax.conf`, and `>= 80 GB` free disk (for the `64 GiB` `pool.img`).

---

## Secret Store Inventory (Names & Locations Only — Zero Values)

| Env Var Name | Local Store Location | Cluster Store Location | Populated By |
|---|---|---|---|
| `VIRTAX_API` | `.env` (git-ignored) | — | Gate 5 (`seal-ops:8`) |
| `VIRTAX_API_KEY` | `.env` (git-ignored) & `$HOME/virtax-cluster/.virtax-state/api-key` (outside repo) | Control node API key | Gate 5 (`seal-ops:8`) |
| `SEAL_CA_SEED` | `.env` (git-ignored) | Virtax `SecretStore` key `ca-seed` | Gate 5 (`seal-ops:8`) |
| `SEAL_ADMIN_TOKEN` | `.env` (git-ignored) | Virtax `SecretStore` key `admin-token` | Gate 5 (`seal-ops:8`) |
| `UPSTREAM_PROD_API_KEY` | `.env` (git-ignored) | Virtax `SecretStore` key `upstream-prod-api-key` | Gate 5 (`seal-ops:8`) |
| `UPSTREAM_SANDBOX_API_KEY` | `.env` (git-ignored) | Virtax `SecretStore` key `upstream-sandbox-api-key` | Gate 5 (`seal-ops:8`) |
| `SEAL_ADMIN_URL` | `.env` (git-ignored) (`http://127.0.0.1:9400`) | — | Gate 5 (`seal-ops:8`) |

---

## Execution Evidence Log

*(Updated after each consented gate completes and is independently verified.)*

- **Gate 1 (`S7`) — `done` (2026-12-30):** Verified `gh auth status` for `Dotman-Bei` (keyring, HTTPS) now includes `write:packages` (implies `read:packages`): `'delete_repo', 'gist', 'read:org', 'repo', 'workflow', 'write:packages'`.
- **Gate 2 (`seal-ops:7`) — `done` (2026-12-30):** Pushed static `FROM scratch` `x86_64-unknown-linux-musl` OCI images to GHCR under `Dotman-Bei`, flipped both packages to **Public** via GitHub Packages settings, verified isolated anonymous `DOCKER_CONFIG=/tmp/anon-docker-cfg docker manifest inspect` returned `GHCR_PUBLIC_OK`, and ran `docker logout ghcr.io`:
  - `ghcr.io/dotman-bei/virtax-seal-host:v0.1.0` — `sha256:f267b483f158ecc8d833337c9d66c47faa9f1e1913b0ba1453772d8ceb20afa5`
  - `ghcr.io/dotman-bei/virtax-seal-guest:v0.1.0` — `sha256:fba22b4e2eb5c3ee32388a88d52d5098e8849a16fa2576f7fb2d4f743007cb14`
- **Gate 3 (`S8`) — `done` (2026-12-30):** Installed `vx 0.1.27` (`built from 8b14ca6b60289398feee5ab58a68d2617f6577f2`) and `virtax-install 0.1.27` (SHA256SUMS verified) on both Windows (`C:\Users\bamig\AppData\Local\Programs\virtax\{vx,virtax-install}.exe`, added to User `PATH`) and WSL2 `Ubuntu-24.04` (`/root/.local/bin/{vx,virtax-install}`). Git worktree clean.
