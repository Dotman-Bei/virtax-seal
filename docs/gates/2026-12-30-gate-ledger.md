# Gate Ledger — `virtax-seal` (virtax Holiday Hackathon 2026)

- **Project / Canonical Repo:** `Dotman-Bei/virtax-seal` *(PUBLIC — verified Gate 8 on 2026-12-31)*
- **Event:** virtax Holiday Hackathon (`https://virtax.dev/hackathon/` · Submit: `https://virtax.dev/hackathon/submit/`)
- **Hard Deadline:** `2027-01-02 23:59 CET` (`2027-01-02T22:59:00Z`)
- **Active Pass:** **Step `3b` (`MODE: closing`) — COMPLETE.** All Gates **1–10** (`seal-ops:7..10`) and Step `2.5` demo video (`https://youtu.be/tJSc_BLrGwQ`, `2:40` unlisted) are **DONE**; official entry submitted (`POST /api/hackathon-submit` → `200 OK`, `{"ok":true,"team":"Heisbei","versions":1}`, `x-nf-request-id: 01MB6EVBFDJ73P4MV7BCDE7FYR`).
- **Last Updated:** 2026-12-31 (session `6dd1481b-8a9f-48e8-beb2-fdb0f0af4e42`, model: Gemini Neon, High effort)

> **Unbreakable Safety Floor:** Zero execution without explicit per-gate user consent (`"run gate N"` / `"run gates N–M"`). Zero plaintext secrets in git, logs, screenshots, or this ledger — secrets live only in git-ignored `.env`, OS keyring, or Virtax `SecretStore` and are referenced by env-var name only.

---

## Session Tollgate Card (Step `3b` Closing Boot — 2026-12-31, session `6dd1481b`)

| Row | Capability | Class | Result | Evidence |
|---|---|---|---|---|
| **5** | Antigravity `browser` subagent | hard | **PASS** | `browser` listed and active in this session's `<subagents>` |
| **15** | Cross-session secret store writable | degraded | **PASS** | `git check-ignore -v .env` → `.gitignore:2:.env` |
| **S7** | `gh` CLI auth (`Dotman-Bei`) & repo visibility | hard (`seal-ops:10`) | **PASS** | `gh auth status`: logged in as `Dotman-Bei` (keyring, HTTPS; scopes `delete_repo, gist, read:org, repo, workflow, write:packages`); `Dotman-Bei/virtax-seal` currently `PRIVATE`; local `main` synced at `a5a5fe1` |

### Prior Session Tollgate Card (Step `3a` Boot — 2026-12-30, session `3c982b21`)

| Row | Capability | Class | Result | Evidence |
|---|---|---|---|---|
| **5** | Antigravity `browser` subagent | hard | **PASS** | `browser` listed and active in this session's `<subagents>` |
| **7** | Email inbox reachable | conditional | **N-A** | Not required for Step `3a` (`seal-ops:7..9`); no email plugin accounts connected |
| **8** | Burner wallet toolchain | conditional | **N-A** | Non-Web3 KVM infrastructure hackathon; no wallet/faucet gates |
| **15** | Cross-session secret store writable | degraded | **PASS** | `git check-ignore -v .env` → `.gitignore:2:.env`; Windows `HKCU\Environment` verified |
| **S3** | WSL2 `dockerd` + static OCI builds | hard | **PASS** | `dockerd 29.1.3` active in WSL2 `Ubuntu-24.04`; `virtax-seal-host:dev` & `virtax-seal-guest:dev` already built |
| **S7** | `gh` CLI auth (`Dotman-Bei`) + GHCR scopes | hard (`seal-ops:7`) | **PASS** | Authenticated as `Dotman-Bei` (keyring, HTTPS); scopes `delete_repo, gist, read:org, repo, workflow, write:packages` — **Gate 1 done** |
| **S8** | `vx` & `virtax-install` (`v0.1.27`) | hard (`seal-ops:8`) | **PASS** | `vx 0.1.27` (`8b14ca6b`) & `virtax-install 0.1.27` verified on both Windows (`C:\Users\bamig\AppData\Local\Programs\virtax\`) and WSL2 (`/root/.local/bin/`) — **Gate 3 done** |
| **S9** | Live Linux KVM host (`kernel >= 6.17` GCC + `CONFIG_MAPPING_DIRTY_HELPERS` + `/dev/kvm`) | hard (`seal-ops:8..9`) | **PASS ($0.00)** | Verified live in runs `52866412207` & `52867707692` on `ubuntu-26.04`: `Linux 7.0.0-1021-aws x86_64`, `/dev/kvm`, `CONFIG_MAPPING_DIRTY_HELPERS=y`, `rp_filter=2`, `43G` free — **Gate 4 done** |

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
| **4** | Provision & verify live Linux KVM host (`S9` — \$0 GitHub Actions `ubuntu-26.04` runner) | **Tier A** — free GitHub Actions `ubuntu-26.04` KVM runner (`$0.00` spend, zero cloud billing; pivoted from Tier C cloud VM per user instruction) | `3a` (preflight-and-deploy) | `.github/workflows/live-verify.yml` (`runs-on: ubuntu-26.04`, `workflow_dispatch`): prints `uname -a`, `/dev/kvm`, `CONFIG_MAPPING_DIRTY_HELPERS`, `rp_filter` into `out/host-check.txt` | None (explicit user consent given for Gates 4–6) | `$0.00` spend on ephemeral GitHub-hosted runner; zero secrets in repo or logs | `done` |
| **5** | Install single-node `virtax v0.1.27`, bootstrap `SecretStore`, deploy `seal-host`/`seal-guest`, and start `mock-upstream` (`seal-ops:8`) | **Tier A** — runs inside ephemeral GitHub Actions `ubuntu-26.04` runner using `::add-mask::` ephemeral secrets + public GHCR images | `3a` (preflight-and-deploy) | `.github/workflows/live-verify.yml`: loopback SSH + `rp_filter=2` + `iptables FORWARD 10.64.0.0/10` → `virtax-install` `v0.1.27` (`one-server`) + `vx v0.1.27` → generate masked ephemeral secrets → `deploy/bootstrap-secrets.sh` → attach `deploy/cluster.seal.toml.example` (`ghcr.io/dotman-bei/virtax-seal-{host,guest}:v0.1.0`) → `virtax-install up` → verify `vx host-service/guest-service get` & `:9400/admin/health` → start `mock-upstream` on `127.0.0.1:9500` | None (explicit user consent given for Gates 4–6) | Ephemeral runner destroyed after job; all generated secrets masked via `::add-mask::` and never printed | `done` |
| **6** | Run live 11-invariant `seal-verify` money shot & capture `seal-ctl` proof bundle (`seal-ops:9`) | **Tier A** — runs inside same live `virtax v0.1.27` workflow & uploads proof artifacts | `3a` (preflight-and-deploy) | `.github/workflows/live-verify.yml` + `gh workflow run live-verify.yml` + `gh run watch` + `gh run download`: runs `npm run verify --workspace=@virtax-seal/seal-verify -- --keep` (`ALL 11 INVARIANTS PASSED`) + `seal-ctl status/lineage/guest-status/audit` → uploads `live-verify-proof` artifact (`live-verify.json`, `live-verify.log`, `lineage.txt`, `audit.json`, `guest-status.json`, `status.json`, `host-check.txt`) | None (explicit user consent given for Gates 4–6) | Verifies all 11 invariants end-to-end on real stock `virtax v0.1.27` KVM cluster; redacted proof uploaded | `done` |
| **7** | Resolve remaining `TBD-post-build:` markers in `README.md` & `docs/gates/submission-draft.md` | **Tier A** (with user-confirmed registration team name & email) | `3b` (closing) | `edit_file` on `README.md` (`demo-video-url`, `ghcr-image-digests`, `live-verify-log`) & `docs/gates/submission-draft.md` (`ghcr-image-digests`, `live-verify-log`, `registered-team-name`, `registered-contact-email`; `public-repo-url` finalized after Gate 8); re-run `README.md` R3-cli-tool v1 + event-overlay conformance check (`PASS`); commit & push | Confirm exact registered `Team name` and `Your email` from `#register` | Ensures zero `TBD-post-build:` markers (except post-flip repo visibility confirmation) and valid R3 README schema before repo flip | `done` |
| **8** | Secret scan git history & flip `Dotman-Bei/virtax-seal` from private to public (`seal-ops:10a`) | **Tier A** (explicit consent + identity check + history secret scan) | `3b` (closing) | `run_command`: full git-history secret scan (`.env`, private keys, tokens, `storage-state*.json`) + verify `gh auth status` (`Dotman-Bei`) → `gh repo edit Dotman-Bei/virtax-seal --visibility public --accept-visibility-change-consequences` → verify `gh repo view Dotman-Bei/virtax-seal --json visibility --jq .visibility` (`PUBLIC`) + anonymous HTTP reachability check (`https://github.com/Dotman-Bei/virtax-seal`) + finalize `TBD-post-build:public-repo-url` in `submission-draft.md` | Separate explicit consent | Exposes full git history publicly on GitHub | `done` |
| **9** | Fill & preview hackathon submission form draft (`https://virtax.dev/hackathon/submit/`, `seal-ops:10b`) — **NO submit click** | **Tier A** (public form; Tier B if unexpected challenge appears) | `3b` (closing) | `browser` subagent (`flash`): navigate to `https://virtax.dev/hackathon/submit/`, fill `#hs-team`, `#hs-email`, `#hs-repo` (`https://github.com/Dotman-Bei/virtax-seal`), `#hs-video` (`https://youtu.be/tJSc_BLrGwQ`), `#hs-about`; leave `#hs-demo` optional and hidden `.rgtrap` `name="referral"` blank; verify values & present preview; **STOP before clicking `Hand in`** | Review exact filled preview before authorizing Gate 10 | Form matches team strictly by registered `Team name` + `Your email` | `done` |
| **10** | Final submit — click `Hand in` on `https://virtax.dev/hackathon/submit/` & record receipt (`seal-ops:10c`) | **Tier B / Tier C** — separate explicit final consent (or user clicks directly) | `3b` (closing) | `browser` subagent clicks `Hand in` in same open tab (or user clicks directly in browser pane); capture confirmation text/screen/receipt; record in ledger, commit, and push | Explicit separate consent (`"run gate 10"`) or direct user click | Official entry hand-in (re-submissions allowed until `2027-01-02 23:59 CET`) | `done` |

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
- **Gate 4 (`S9`) & Gate 5 (`seal-ops:8`) — `done` (2026-12-31, Run `52866412207` — `https://github.com/Dotman-Bei/virtax-seal/actions/runs/52866412207`):**
  - Free `$0.00` GitHub Actions `ubuntu-26.04` runner verified: `Linux 7.0.0-1024-azure x86_64`, `/dev/kvm`, `CONFIG_MAPPING_DIRTY_HELPERS=y`, `rp_filter=2`, `40G` free on `/` after runner cleanup.
  - Stock `virtax v0.1.27` single-node cluster (`ctl-0`, `ingress-0`, `worker-0`, build `c4473dc9b62ba4b2`) installed cleanly with `virtax_host.ko` DKMS.
  - `deploy/bootstrap-secrets.sh` populated Virtax `SecretStore` (`sto_027271651aa18a602c9d`), `seal-host` (`169.254.169.254`, `:9400/admin/health` OK) and `seal-guest` (`before-capture`, `after-start-from-point`, `after-wake`) deployed from public GHCR images, and `mock-upstream` verified healthy on `127.0.0.1:9500`.
- **Gate 6 (`seal-ops:9`) — `done` (2026-12-31, Run `52867707692` — `https://github.com/Dotman-Bei/virtax-seal/actions/runs/52867707692`, commit `9a4fee5`, `3m 24s`, `$0.00`):**
  - After user-authorized 1-line fix `await opts.client.machine.until(parent!, "hibernated");` in `packages/seal-verify/src/verifier.ts` (`9a4fee5`), **ALL 11/11 INVARIANTS PASSED** live on unmodified stock `virtax v0.1.27` (`Linux 7.0.0-1021-aws x86_64`, `/dev/kvm`, `CONFIG_MAPPING_DIRTY_HELPERS=y`, `SecretStore` `sto_dd70a0c81f971eb2ea6f`) in **`7.85 s`** total:
    1. Air-gap & zero-secret boot (`6744ms`) — `parent=mch_00308deb0c410d13b689`
    2. Hypervisor-attested SPIFFE SVID (`19ms`) — `spiffe://virtax.local/mch/mch_00308deb0c410d13b689`
    3. Secretless proxy (`15ms`) — `200 OK` host-injected secret verified
    4. Exclusive enclave signing (`19ms`) — Ed25519 signature cryptographically verified
    5. Live Point capture (`210ms`) — `pnt_8097a103c75fb04812f7`, `before-capture` scrubbed 4 files / zeroized `1804B` in `0ms`
    6. Parent continuity + `Agent/Refresh` (`59ms`) — uninterrupted serving + repopulated `/run/virtax-seal`
    7. Live fork (`237ms`) — `clone=mch_9e6466922ced183b9946`, `after-start-from-point` in `19ms`, `pre_absent=true`, rotated `/etc/machine-id` (`7ad543ec3cbfedda43a098fc7d9b5cb6`), entropy reseeded, `/from/pnt_8097a103c75fb04812f7` SVID
    8. Three live clone attacks blocked at hypervisor boundary (`55ms`) — `403 TokenBoundToParent` + `CloneSigningBlocked` + `ForkQuarantined`
    9. Scoped sandbox + explicit promotion (`52ms`) — sandbox `200`, promoted prod `200`, parent exclusive enclave still `403`
    10. Hibernate + Wake (`374ms`) — `after-wake` in `11ms`, `jti` rotated, waking original stayed `quarantined: false`
    11. Live `Hosted.Call` push revocation + epoch fencing (`65ms`) — `guest_pushed=true`, `epoch=1`, scrubbed 4 files / `1804B`, `old_jwt=403 (TokenRevoked)`, `new_jwt=200` within the exact same Unix second (`1798675865`)
  - Clean redacted proof bundle archived in `docs/gates/live-verify-proof/` (`live-verify.json`, `live-verify.log`, `lineage.txt`, `audit.json`, `guest-status.json`, `status.json`, `host-check.txt`) for Step `2.5` (`/demo-studio`) and judges. Zero secrets present.
  - **Step `3a` COMPLETE (Gates 1–6 all `done`).** Gates **7–10** (`seal-ops:10` / public repo flip / `/hackathon/submit/`) remain **HELD** until after Step `2.5` (`/demo-studio`) produces the `<= 3 min` demo video URL.
- **Step `2.5` Demo Video (`demo-studio` Stage 8) — `done` (2026-12-31, session `29dda191`):**
  - Rendered `demo/exports/demo-final.mp4` (`1920×1080 @ 30 fps` H.264, `48 kHz` AAC, `I = -14.7 LUFS`, true peak `-0.3 dBFS`, `160.37 s` / `2:40`, `8.30 MB`) from verified Run `52867707692` proof artifacts (`8/8` headless Playwright scenes on `take 1`, `0` page errors, `0` on-screen secrets across all 32 inspected QC frames).
  - User completed Stage 7 Watch Gate and granted separate upload consent. Signed-in YouTube Studio identity (`Emmanuel Bamigboye`) verified via `browser` subagent; after Chrome DevTools MCP file-picker root boundary blocked programmatic file attach, handed off cleanly for user upload with full §7 disclosures (synthetic voice `Kokoro kokoro-onnx full, af_heart`; real captured proof artifacts from Run `52867707692`; music off).
  - **Unlisted YouTube URL:** `https://youtu.be/tJSc_BLrGwQ` — verified **logged-out** (cookie-free HTTP + YouTube oEmbed): `OEMBED_STATUS: 200`, `WATCH_STATUS: 200`, `PLAYABILITY: OK`, `LENGTH_SECONDS: 160` (`2:40`, safely under `3:00` hard cap), `IS_UNLISTED: true`.
  - Resolved `TBD-post-build:demo-video-url` in `docs/gates/submission-draft.md` and confirmed `0` `storage-state*.json` or temporary wallet profiles remain in workspace. Gates **7–10** are now ready for Step `3b` (`/gate-concierge` closing pass).
- **Gate 7 (`seal-ops:10` prep) — `done` (2026-12-31, session `6dd1481b`, commit `aa8293b`):**
  - Resolved all remaining `TBD-post-build:` markers in `README.md` (`demo-video-url` → `https://youtu.be/tJSc_BLrGwQ`, `ghcr-image-digests` → both `v0.1.0` `sha256` digests, `live-verify-log` → GitHub Actions Run `52867707692` + `docs/gates/live-verify-proof/`) and `docs/gates/submission-draft.md` (team `heisbei`; contact email intentionally omitted from git per user instruction for direct Gate 9 entry).
  - Re-ran the schema-locked `R3-cli-tool v1 + event-overlay` heading conformance check on `README.md` → **`PASS`**.
- **Gate 8 (`seal-ops:10a`) — `done` (2026-12-31, session `6dd1481b`):**
  - Ran full git-history secret scan across all `117` committed files and full commit diff history: **`0` secret hits** (only `.env`-like path is placeholder `demo/.env.example` with blank values; zero `.env`, `storage-state*.json`, private keys, tokens, or JWTs).
  - Verified `gh auth status` logged in as `Dotman-Bei`, executed `gh repo edit Dotman-Bei/virtax-seal --visibility public --accept-visibility-change-consequences`, and independently verified:
    - `gh repo view Dotman-Bei/virtax-seal --json visibility --jq .visibility` → **`PUBLIC`**
    - Anonymous `HEAD https://github.com/Dotman-Bei/virtax-seal` → **HTTP `200`**
    - Anonymous `GET https://api.github.com/repos/Dotman-Bei/virtax-seal` → **`private: False`**, `full_name: Dotman-Bei/virtax-seal`
  - Finalized `TBD-post-build:public-repo-url` in `docs/gates/submission-draft.md` (`0` `TBD-post-build:` markers remain in `README.md` or `docs/gates/submission-draft.md`).
- **Gate 9 (`seal-ops:10b` — Fill Draft & Preview, NO submit) — `done` (2026-12-31, session `6dd1481b`, browser subagent `2569875a`):**
  - Filled `https://virtax.dev/hackathon/submit/` and left tab open without clicking `Hand in`:
    - `#hs-team`: `heisbei` (`7/60` chars, valid)
    - `#hs-email`: *(user-supplied registered email verified in live browser DOM, `30/120` chars — omitted from git)*
    - `#hs-repo`: `https://github.com/Dotman-Bei/virtax-seal` (`41/400` chars, valid)
    - `#hs-video`: `https://youtu.be/tJSc_BLrGwQ` (`28/400` chars, valid)
    - `#hs-demo`: `""` (confirmed blank)
    - `input[name="referral"]` (honeypot): `""` (confirmed blank/untouched)
    - `#hs-about`: `2,710/3,000` chars (valid, zero truncation)
  - Verified `form.checkValidity() === true`, zero validation errors, zero CAPTCHA/login challenges, and `HAND IN` button visible & **NOT clicked**. Awaiting separate Gate 10 consent.
- **Gate 10 (`seal-ops:10c` — Final Submit `Hand in`) — `done` (2026-12-31T16:28:01Z, session `6dd1481b`, browser subagent `2569875a`):**
  - After separate explicit user consent (`"run gate 10"`), submitted `https://virtax.dev/hackathon/submit/` via `POST https://virtax.dev/api/hackathon-submit` → **HTTP `200 OK`**.
  - **API Response:** `{"ok":true,"team":"Heisbei","versions":1}` (`x-nf-request-id: 01MB6EVBFDJ73P4MV7BCDE7FYR`).
  - **Verbatim Page Confirmation:**
    - Kicker: `RECEIVED`
    - Heading: `Heisbei's entry is in.`
    - Message: `Every member gets a mail with the links. Questions go to #virtax-hackathon on the Discord.`
  - **Submitted Links Verified:** `repo = https://github.com/Dotman-Bei/virtax-seal` (`PUBLIC`), `video = https://youtu.be/tJSc_BLrGwQ` (`2:40` unlisted), `demo = ""`, `referral = ""` (honeypot blank), `about` = exact `2,710`-char summary; contact email omitted from git.
  - **ALL GATES (1–10) AND STEP `3b` CLOSING PASS COMPLETE.**
