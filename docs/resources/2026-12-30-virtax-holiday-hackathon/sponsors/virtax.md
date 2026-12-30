# Sponsor & Platform Technical Reference — `virtax` (by `boxd`)

- **Extracted:** 2026-12-30
- **Latest Observed Release:** **`v0.1.27`** (published `2026-12-30T01:11:28Z`, rapid daily releases `v0.1.23`–`v0.1.27` during Dec 27–30)
- **Canonical Links:**
  - Website: `https://virtax.dev/` · Architecture: `https://virtax.dev/architecture/` · License: `https://virtax.dev/license/`
  - Docs: `https://docs.virtax.dev/` (`llms.txt` / `llms-full.txt`, every page also available as `<url>.md`)
  - GitHub: `https://github.com/boxd-sh/virtax` (783 stars, 35 forks, Rust + Zig + C + TypeScript + Python)
  - Discord: `https://discord.gg/ka46ermEUB` (`#virtax-hackathon`, `#virtax-bugs`, `#virtax`)

---

## 1. Architecture & Performance Benchmarks (Verbatim)

Virtax combines a custom Rust KVM VMM (`virtax-vmm`), a Raft-coordinated control plane (`virtax-control`), a copy-on-write storage engine (`virtax-storage`), a custom **Zig + C host kernel module (`virtax_host.ko`)** for copy-on-write memory (written because `userfaultfd` was ~10× slower: ~2 µs in kernel vs ~22 µs via `userfaultfd`), eBPF + Geneve networking, and built-in ingress (`virtax-ingress`) under one gRPC API.

**Measured Performance** (`boxd-sh/virtax` README, build `e446862e`, Dec 2026, two AMD EPYC workers):
- OCI machine cold start → first command: **`0.69 s`**
- Machine started from a `Point` → first command: **`0.09 s`** (clone usable in `0.27 s`)
- Hibernate: **`0.16 s`** · Wake: **`0.09 s`**
- Live migration (`move`) pause: **`31 ms` median**, **`55 ms` p99** (over 390 moves under load)
- Guest `fsync`: **`0.08 ms`** (returns when worker `virtax-storage` holds write; async push to pool)

**Binaries & Packages in `boxd-sh/virtax`:**

| Program / Package | Runs Where | Repo Path |
|---|---|---|
| `virtax-control` | Control nodes (1, 3, or 5 via Raft) | `control/` |
| `virtax-console` | Beside control nodes (`:7480`) | `console/` |
| `virtax-worker` (+ `virtax-storage`, `virtax-vmm`, `virtax_host.ko`) | Every worker (hypervisor host) | `worker/` |
| `virtax-ingress` | Every ingress node (`:80`, `:443`, `:30000-32767`) | `ingress/` |
| `virtax-init` (+ custom Virtax Linux kernel) | Inside every `oci` machine | `guest/` |
| `vx` | Operator / developer computer | `cli/` |
| `virtax-install` | Operator computer (SSH cluster installer/upgrader) | `installer/` |
| `virtax` (npm) | TypeScript / Node 22+ / Bun apps (+ `virtax/testing`) | `sdk/typescript/` |
| `virtax` (crates.io) | Rust apps (requires `rustc 1.100+` + `tokio`) | `sdk/rust/` |
| `virtax` (PyPI) | Python 3.10+ apps (sync `Client` + `AsyncClient`) | `sdk/python/` |

---

## 2. Exact Linux / KVM / Kernel Runtime Requirements

*(Verbatim from `docs.virtax.dev/setup/install/one-server`, `servers`, `aws`, `google-cloud`, `internals/host-module`)*

### Mandatory Worker Requirements
| Requirement | Exact Specification | Probe Command |
|---|---|---|
| **OS / Distro** | Debian-family (`apt`: Ubuntu 24.04/26.04, Debian 13, Kali) OR Fedora 43+ / RHEL 10+ (`dnf`), `x86-64` or `arm64`, **`systemd`**, **`glibc >= 2.34`** | `cat /etc/os-release; uname -m; ldd --version` |
| **Hardware Virt** | **`/dev/kvm`** (Intel VT-x / AMD-V; `kvm_intel` or `kvm_amd`). On `arm64`: GICv3+ITS or GICv2 (max 8 vCPUs) + 4 KiB pages | `ls -l /dev/kvm` |
| **Linux Kernel** | **Kernel `>= 6.17`**, compiled with **GCC** (**clang-built kernels are refused**), with **`CONFIG_MAPPING_DIRTY_HELPERS`** enabled (standard distro generic kernel; Debian cloud kernel lacks it and is refused) | `uname -r`; `grep CONFIG_MAPPING_DIRTY_HELPERS /boot/config-$(uname -r)` |
| **Kernel Module Build** | `virtax-host-dkms` builds `virtax_host.ko` (Zig + C) on the worker via **`dkms >= 3.0.11`** + `linux-headers-$(uname -r)` + kernel's exact GCC (`CONFIG_CC_VERSION_TEXT`) | `dpkg -l dkms` |
| **Networking / Kernel** | `nftables` (`ip virtax-net`), eBPF (`/sys/fs/bpf/virtax-net`), `net.ipv4.ip_forward = 1`, `net.ipv4.conf.all.rp_filter` = `0` or `2` (NOT `1`), Ethernet NIC with server IPv4 (no Tailscale/tunnel IP) | `ip -br -4 addr`; `sysctl net.ipv4.conf.all.rp_filter` |
| **RAM & SSH** | `>= 2 GiB` RAM minimum (`>= 4 GiB` recommended; control/ingress alone: `512 MiB` min / `1 GiB` rec); SSH user with passwordless `sudo` | `free -h`; `ssh user@host 'sudo -n true'` |

- **Explicitly NOT required:** `io_uring`, `/dev/vhost-vsock`, and `btrfs` have **0 mentions** across `docs.virtax.dev/llms-full.txt`. Virtax does not use overlayfs or btrfs for VM disks.
- **Distro kernel upgrade commands (verbatim from docs):**
  - Ubuntu 24.04 (ships 6.8): `sudo apt install linux-generic-hwe-24.04` and reboot.
  - Ubuntu 26.04: ships kernel 7.0 (`linux-gcp` / generic) — works out of the box.
  - Debian 13 (ships 6.12): `sudo apt install -t trixie-backports linux-image-amd64` and `sudo apt purge linux-image-cloud-amd64 'linux-image-*-cloud-amd64'` before reboot.
  - RHEL 10 clones (ship 6.12): requires ELRepo `kernel-ml`.

### Deployment Targets Comparison
- **Single Server (`one-server`):** Control (`10.255.255.251`), Worker (`10.255.255.249`), Ingress (`10.255.255.250`) share one Linux host over `10.255.255.248/29`; pool is a local file (`/var/lib/virtax/pool.img`, e.g., `64GiB`). Limitation: **cannot add a 2nd worker** and **cannot live-move** (`move`) machines to another worker.
- **Google Cloud (`docs.virtax.dev/setup/install/google-cloud`):** **Officially supported on regular Intel VMs with nested virtualization** (e.g., `n2-standard-8`) running **`ubuntu-2604-lts-amd64`** (kernel 7.0 `linux-gcp`), `canIpForward=true`, `rp_filter=2`, GCS zonal bucket pool (or single-server file pool).
- **AWS (`docs.virtax.dev/setup/install/aws`):** Workers officially require **`.metal`** instances (`c5n.metal`, `c5.metal`, `m5zn.metal`, `c7g.metal`, `m7g.metal`) with Ubuntu 24.04 HWE (6.17+) + S3 Express One Zone / S3 pool. *(Docs explicitly note non-metal Intel nested virt on AWS is unsupported/untested.)*
- **WSL2 (not mentioned in Virtax docs):** Stock WSL2 (`5.10.16.3-microsoft-standard-WSL2`) fails the `>= 6.17` + `CONFIG_MAPPING_DIRTY_HELPERS` + `nftables` + DKMS requirements even when `/dev/kvm` is exposed.
- **Offline / Unit Testing:** TypeScript SDK exports **`virtax/testing`** (an in-memory fake control plane) for local TDD without a live cluster.

### Install & Auth Bootstrap Commands (Verbatim)
```bash
# 1. Install virtax-install (Linux/macOS; Windows: irm https://storage.googleapis.com/virtax-releases/install-virtax-install.ps1 | iex)
curl -fsSL https://storage.googleapis.com/virtax-releases/install-virtax-install.sh | sh
./virtax-install init --example single-node
./virtax-install up cluster.toml --dry-run
./virtax-install up cluster.toml

# 2. Install vx CLI (Linux/macOS; Windows: irm https://storage.googleapis.com/virtax-releases/install-vx.ps1 | iex)
curl -fsSL https://storage.googleapis.com/virtax-releases/install-vx.sh | sh

# 3. Connect using generated .virtax-state/api-key
export VIRTAX_API=203.0.113.10             # bare IP/host = plain gRPC :7400; https://api.example.com = TLS :443
export VIRTAX_API_KEY="$(cat .virtax-state/api-key)"
vx node list
```
- Console on single-server: `ssh -N -L 7480:10.255.255.251:7480 user@<server-ip>` → `http://localhost:7480`.
- Client CA trust (Node/Bun): `export NODE_EXTRA_CA_CERTS="$HOME/virtax-cluster/.virtax-state/ca.pem"`.
- Additional operator keys on control node: `sudo virtax-control --config /etc/virtax/control.toml key --name <name>`.

---

## 3. Core Primitives & Extension Model

### Four Core Primitives
1. **Machine (`mch_`):**
   - Kinds: **`oci`** (default — boots Virtax Linux kernel + `virtax-init`; supports `exec`, `logs`, `fs`, `tunnel`, SSH gateway, guest services, console) and **`efi`** (`x86-64` only — UEFI full OS VM; console + net only, no `exec`/`fs`/guest services).
   - Lifecycle phases: `stopped`, `running`, `paused`, `hibernated`.
   - Sizing: Default `1` vCPU / `1 GiB` RAM. Live `resize` works within `[boot_memory, --most-memory]` in **`128 MiB` steps** (`--most-cpus` / `--most-memory` fixed at create time).
   - Devices: `block` (`/dev/disk/by-id/virtio-<name>`, 1 machine per disk, live `plug`/`unplug`), `net` (live `plug`/`unplug`).
2. **Disk (`dsk_`):**
   - Detached CoW block storage (`create` ext4, `from-image` min 10 GiB or files+1 GiB, `from-url` public URL only, `copy` instant zero-cost CoW, `grow` only, `pin`/`unpin`).
   - States: `making`, `ready`, `failed`, `frozen` (belongs to a `Point`; must `copy` before attaching), `lost`.
   - Unpushed write buffer cap: **max 2 GiB per disk** on worker local storage (`push_before_stop_seconds` default 100s).
3. **Network (`net_`):**
   - Private L3 eBPF-enforced networks (`10.64.0.0/10` default, gateway+DNS at `10.64.0.1`, `/32` per net device, MAC `02:00:<ip>`, MTU `1450`, Geneve UDP `6082` between workers).
   - Internal DNS (`--known-as`, TTL `5 s`); egress rules (up to **32 rules** per net device, first-match-wins, unmatched allowed unless `deny 0.0.0.0/0`). eBPF node-guard blocks machines from reaching cluster nodes; link-local `169.254.0.0/16` dropped unless assigned to a host service.
4. **Point (`pnt_`) + Pins + Hibernate + Live Move:**
   - Instant CoW snapshot of a machine's memory + vCPU/device state + all disks at one instant. Capturable while `running`, `paused`, or `hibernated`.
   - **Fork workflow:** `capture` → `point wait` → `disk copy` (every disk of point) → `machine create --point <pnt_>` with `--net` for every net device. Fork gets new IP/MAC/genid/hostname/kernel RNG reseed (0.1.27+), inherits last `10,000` log lines. **Gotcha:** does NOT rewrite `/etc/machine-id` or userspace PRNGs; a fork can consume up to **2× its RAM** on worker (point memory + written dirty pages).
   - **Pins (`disk pin` / `point pin`):** Pre-warms layers/memory in 64 MiB segments on worker local disks for instant cold-starts (`rules >= 9`).
   - **Hibernate / Wake:** `hibernate` frees 100% worker CPU/RAM; `host create ... --wakes` holds up to **256 connections** for **120 s** while waking on HTTP/TLS/pass traffic.
   - **Live Move (`move` / `back`):** Pre-copy over 8 parallel streams (max 30 rounds, 50 ms target pause, 1 s max pause, 600 s timeout).

### Ingress & Routing Resources
- **Public Port (`prt_`):** TCP/UDP forward on `30000–32767` (TCP MSS clamp `1360`).
- **Host (`hst_`):** Domain on `:80`/`:443` (`http` TLS-terminating + WebSocket, `tls` raw TCP, `pass` SNI passthrough; `--wakes`, `--proxy-protocol`, `--from`).
- **SSH Gateway (`gtw_`):** SSH/SCP/reverse-tunnel directly into `oci` machine via `virtax-init` without `sshd`.
- **Zones (`zon_`), Certificates (`crt_`), Issuers, Secret Stores (`sto_`), Registry Credentials (`rgc_`), API Keys (`key_`).**

### Extensions: Host Services & Guest Services (`docs.virtax.dev/setup/services.md`)
- **Host Service (`[[cluster.host_services]]` in `cluster.toml`):**
  - Runs once per worker as an unprivileged process (`virtax-<name>`, persistent dir `$VIRTAX_DATA`, env `VIRTAX_NODE`) bound to a cluster-wide IPv4 `at` (e.g. `169.254.169.254` or `10.64.255.200`).
  - Worker injects `--listen=<ip> --config=<json-path> --worker=<unix-socket>`.
  - Speaks gRPC `virtax.cluster.Hosted` on `--worker` socket:
    - **`WhoIs(addr)`** → identifies which local machine (`id`, `name`, `shape`) originated a packet.
    - **`Call(machine, service, method, chunks...)`** → invokes a guest service RPC inside a machine on the same worker.
- **Guest Service (`[[cluster.guest_services]]` in `cluster.toml`):**
  - Runs inside every `oci` machine granted it (started by `virtax-init` from `/virtax/services/<NAME>/`, listening on `/run/virtax/services/<NAME>.sock`).
  - Receives lifecycle **`hooks`** (10 s hard timeout; target `< 5 s`):
    - **`before-capture`** (before `capture` or `hibernate`)
    - **`after-start-from-point`** (after fork/restore from point)
    - **`after-wake`** (after waking from hibernation)
  - Reachable via Control API (`Inside/Call` / `vx machine call`) or a worker's Host Service (`Hosted/Call`).

---

## 4. `vx` CLI Reference (`docs.virtax.dev/reference/vx`)

- **Env vars:** `VIRTAX_API`, `VIRTAX_API_KEY`, `VIRTAX_VERSION`, `VIRTAX_INSTALL_DIR`.
- **Exit codes:** `0` ok · `2` Invalid · `3` Missing (`NOT_FOUND`) · `4` Conflict (`FAILED_PRECONDITION`) · `5` Exhausted · `6` Forbidden · `7` Unavailable · `125` `exec` harness failed · `130` Ctrl-C · otherwise guest exit code.
- **Command groups (verbatim):**
  - Auth/Meta: `login`, `logout`, `whoami`, `version`, `key (create|list|get|update|revoke)`, `completion (bash|zsh|fish|powershell)`
  - `machine`: `create`, `get`, `list`, `update`, `remove`, `wait`, `start`, `stop`, `pause`, `resume`, `hibernate`, `wake`, `capture`, `move`, `back`, `resize`, `plug`, `unplug`, `egress`, `names`, `exec`, `logs`, `tunnel`, `console`, `env`, `services`, `call`, `fs (read|write|stat|list|mkdir|remove|rename|realpath)`
  - `disk`: `create`, `from-image`, `from-url`, `copy`, `grow`, `wait`, `get`, `list`, `update`, `pin`, `unpin`, `remove`
  - `point`: `wait`, `list`, `get`, `update`, `pin`, `unpin`, `remove`
  - `network`: `create`, `list`, `get`, `update`, `remove`
  - Ingress/DNS/TLS: `range (list|get)`, `port (allocate|route|allow|release|list|get|update)`, `host (create|wait|route|certify|allow|proxy-protocol|list|get|update|remove)`, `gateway (create|authorize|revoke|point|allow|get|list|update|remove)`, `zone (create|get|list|update|set|unset|remove)`, `certificate (issue|import|get|list|update|wait|renew|remove)`, `issuer (list|get)`
  - Secrets/Services/Cluster: `secret (store ...|set|set-all|get|list|remove)`, `registry-credential`, `host-service (list|get)`, `guest-service (list|get)`, `node (list|get|join|drain|undrain|exclude|include|leave)`, `cluster (version|leader|pool|totals|events)`, `license (install|get|remove)`, `usage-reports`

---

## 5. Control gRPC API (Verbatim Proto Services & RPCs)

- **Transport:** **gRPC over HTTP/2 only** (no REST/HTTP JSON API, no gRPC reflection).
  - External: `<api.example.com>:443` (TLS) · Internal: `<control-ip>:7400` (plaintext; any control node forwards writes to Raft leader).
- **Auth metadata:** `authorization: Bearer <api-key-or-session>` (unauthenticated calls allowed only for `Cluster/Leadership`, `Access/Provider|Begin|Finish|Pair|Paired`).
- **Limits:** `4 MiB` max request size; `1 GiB` max response size (v0.1.26+).
- **Proto extraction:** `npm pack virtax@<ver>` → `package/proto/` (or directly in `boxd-sh/virtax` under `control/api/proto/virtax/control/`, `cluster/proto/`, `machine/proto/`, `guest/init/proto/`).

**Core Verbatim RPC Signatures (`control/api/proto/virtax/control/*.proto`):**
- **`Machine` (`machine.proto`):** `Create`, `Get`, `List`, `Update`, `Remove`, `Start`, `Stop`, `Pause`, `Resume`, `Hibernate`, `Wake`, `Capture`, `Move`, `Back`, `Resize`, `Plug`, `Unplug`, `Egress`, `Names`, `Console` (bidi stream), `Moving` (server stream)
- **`Disk` (`disk.proto`):** `Create`, `FromImage`, `FromUrl`, `Copy`, `Grow`, `Get`, `List`, `Update`, `Ready`, `Remove`, `Pin`, `Unpin`
- **`Point` (`point.proto`):** `Get`, `List`, `Update`, `Ready`, `Remove`, `Pin`, `Unpin`
- **`Network` (`network.proto`):** `Create`, `Get`, `List`, `Update`, `Remove`
- **`Inside` (`inside.proto`):** `Exec` (bidi), `Join` (bidi), `Tunnel` (bidi), `Logs` (server stream), `Call` (bidi — guest service RPC), `Environment`, `Services`
- **`Fs` (`fs.proto`):** `Read` (stream), `Write` (client stream), `Stat`, `List` (stream), `Mkdir`, `Remove`, `Rename`, `Realpath`
- **`Cluster` (`cluster.proto`):** `Join`, `Drain`, `Exclude`, `Include`, `Leave`, `Nodes`, `Node`, `Undrain`, `Leadership` (stream), `Events` (stream), `Version`, `Pool`, `Totals`
- **`Host` (`host.proto`):** `Create`, `Get`, `List`, `Update`, `Point`, `Certify`, `Allow`, `ProxyProtocol`, `Ready`, `Remove`
- **`Port` (`port.proto`):** `Allocate`, `Get`, `List`, `Update`, `Point`, `Allow`, `Release`
- **`Gateway` (`gateway.proto`):** `Create`, `Get`, `List`, `Update`, `Point`, `Allow`, `Authorize`, `Revoke`, `Remove`
- **Additional services:** `HostService` (`Get`, `List`), `GuestService` (`Get`, `List`), `Range`, `Zone`, `Issuer`, `Certificate`, `Secret`, `RegistryCredential`, `Access`, `License`, `UsageReports`.

---

## 6. Official SDKs (Verbatim Signatures & Snippets)

### TypeScript SDK (`npm install virtax` — Node 22+ or Bun)
- Exports: `connect`, `GiB`, `failed`, `id`, `serveGuestService`, `hostServiceRuntime`, plus `virtax/testing` (in-memory fake control plane).
- Namespaces: `client.network`, `client.image` (`oci`, `efi`, `point`), `client.disk`, `client.machine` (`device`, `create`, `get`, `list`, `update`, `watch`, `until`, `start`, `stop`, `restart`, `pause`, `resume`, `hibernate`, `wake`, `capture`, `move`, `back`, `moving`, `addDevice`, `addBlock`, `addNet`, `removeDevice`, `resize`, `setEgress`, `setNames`, `exec`, `spawn`, `connect`, `join`, `tunnel`, `logs`, `console`, `fs`, `setEnvironment`, `addService`, `configureService`, `removeService`, `service`), `client.point`, `client.range`, `client.port`, `client.host`, `client.gateway`, `client.zone`, `client.issuer`, `client.certificate`, `client.secret`, `client.registryCredential`, `client.guestService`, `client.hostService`, `client.access`, `client.node`, `client.cluster`, `client.events`, `client.license`, `client.usageReports`.

```typescript
import { connect, GiB } from "virtax";
const client = await connect(); // reads VIRTAX_API & VIRTAX_API_KEY
const net = await client.network.create({ name: "app" });
const boot = await client.image.oci("docker.io/library/busybox:1.37", { name: "web-boot" });
const m = await client.machine.create({
  name: "web-1", cpus: 2, memory: GiB(2), most: { cpus: 8, memory: GiB(16) },
  from: boot, args: ["httpd", "-f", "-p", "8080"],
  devices: [client.machine.device.net({ name: "eth0", network: net })],
});
await client.machine.until(m, "running");
const point = await client.machine.capture(m, { name: "fork-pt" }, { wait: true });
const forked = await client.machine.create({
  name: "web-2", from: await client.image.point(point),
  devices: [client.machine.device.net({ name: "eth0", network: net })],
});
```

### Python SDK (`pip install virtax` / `uv add virtax` — Python 3.10+, v0.1.18+)
- Clients: blocking `virtax.Client()` and asyncio `virtax.AsyncClient()`.
- Attributes: `network`, `image`, `disk`, `machine`, `inside` (`exec`, `join`, `tunnel`, `logs`, `call`, `environment`, `services`), `fs`, `point`, `range`, `port`, `host`, `gateway`, `zone`, `issuer`, `certificate`, `secret`, `registry_credential`, `guest_service`, `host_service`, `access`, `cluster`, `license`, `usage_reports`.
- Errors: `VirtaxError` subclasses `Invalid`, `Forbidden`, `Missing`, `Conflict`, `Exhausted`, `Unavailable` (with `.failure`).

```python
import virtax
with virtax.Client() as client:
    net = client.network.create(name="web")
    img = client.image.oci("docker.io/library/busybox:1.37")
    m = client.machine.create(
        img, name="web-1", args=["httpd", "-f", "-p", "8080"],
        devices=[virtax.NetDevice(name="eth0", network=net.id)], wait=True,
    )
```

### Rust SDK (`cargo add virtax` — `rustc 1.100+` + `tokio`)
- Features: `serde`, `tool` (`Client::trusting`, leader-wait status).
- Connect: `Client::from_env().await?`, `Client::builder().api(api).await?`, `Client::connect(&api, key)`.
- Plural accessors (`machines()`, `disks()`, `networks()`, `points()`, ...) + singular handles (`machine(&id).{exec,join,logs,tunnel,call,console,moving,fs,plug,unplug,egress,resize,move_,back,until,watch,capture,stop,remove}`).

---

## 7. Licensing Terms (Verbatim from `boxd-sh/virtax/LICENSE` & `virtax.dev/license/`)

Virtax uses a **3-tier license** (Copyright `Azin Tech Operating Company B.V.`, Dutch law / Amsterdam courts):
1. **Edge (`sdk/`, `cli/`, `control/api/`, `client/`, `cluster/proto/`, `machine/`, `monitoring/`):** **Apache-2.0** (open source). *"What you build against the SDKs, CLI and API is yours, under any license you choose."*
2. **Core (VMM, control plane, cluster, storage, networking, ingress, console, installer):** Source-available under **PolyForm Noncommercial License 1.0.0** + **Virtax Small Company Exception** — free for personal/homelab/research/non-profit/school/government AND companies with **< 25 employees & contractors AND < \$10,000,000 USD prior-year revenue** (whole corporate group). Also 30-day non-production evaluation for larger companies, 6-month grace period on growth, no license keys enforced, and a **9-month abandonment → Apache-2.0** conversion clause.
3. **Kernel (`worker/kernel/`, `guest/kernel/`, `worker/ebpf/`, `ingress/ebpf/`):** **GPL-2.0-only** (ABI headers dual-licensed `GPL-2.0-only OR MIT`).

---

## 8. Key Gotchas & Engineering Pitfalls

- **Pin SDK version to cluster version:** Virtax is shipping daily (`v0.1.23` → `v0.1.27` in 3 days). Match `virtax@<version>` across `virtax-install`, `vx`, and SDKs.
- **Single-server cannot live-migrate (`move`):** `one-server` has 1 worker for good (`up` refuses a 2nd worker). If a project demonstrates multi-worker live migration or node failover, it needs ≥ 2 workers (e.g., two GCP `n2-standard-8` nested-virt VMs + GCS zonal bucket).
- **Fork memory doubling & PRNG/machine-id:** Forked machines can consume up to **2× their RAM** on a worker (use `put_away` swap); Virtax reseeds kernel RNG on fork (0.1.27+) but does **not** touch `/etc/machine-id` or userspace PRNGs (OpenSSL/Node `Math.random`).
- **Host/Guest service binary portability:** Neither worker nor `virtax-init` chroots services; build static binaries (e.g., `x86_64-unknown-linux-musl`) for portability across host/guest distros.
- **Guest service hooks timeout:** `before-capture`, `after-start-from-point`, and `after-wake` are hard-cut at **10 s** (design for `< 5 s`).
- **Host service directory ownership (0.1.25+):** Write persistent state ONLY to `$VIRTAX_DATA`, never beside `files/`.
