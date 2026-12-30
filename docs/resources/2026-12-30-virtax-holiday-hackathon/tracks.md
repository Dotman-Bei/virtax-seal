# Tracks, Categories & Roadmap Signals — virtax Holiday Hackathon

- **Extracted:** 2026-12-30
- **Sources:**
  - `https://virtax.dev/hackathon/` (fetched 2026-12-30 via `browser` subagent)
  - `https://virtax.dev/roadmap/` (fetched 2026-12-30 via `browser` subagent)
  - `https://github.com/boxd-sh/virtax` `README.md` & `v0.1.27` releases (fetched 2026-12-30 via `gh api`)
  - `https://docs.virtax.dev/` (fetched 2026-12-30 via `browser` subagent)

---

## 1. Track Structure: Single Open-Ended Challenge

- **Separate Tracks / Sponsor Bounties:** **NONE.**
- **External Partners / Sponsors:** **NONE** listed anywhere on `virtax.dev/hackathon/` or `virtax.dev/hackathon/submit/`. Organizer is solely **Azin Tech Operating Company B.V.** (`boxd` / `virtax`).
- **Challenge Statement (Verbatim):**
  > **`Build something cool on virtax.`**
  >
  > `Build anything that runs on virtax: an application, an addition, an important integration, or anything you'd like to see yourself. Build it on your own server and hand it in before 2 January at 23:59 CET. Win up to $10k cash.`
- **Prize Pool:** `$15,000` across **3 overall winners**: 1st `$10,000`, 2nd `$3,000`, 3rd `$2,000`.
- **Minimum Qualifying Bar:**
  - Runs on `virtax` (and built during the hackathon, 21 Dec 2026 – 2 Jan 2027)
  - Public repository with a README covering: what it does, how to run it, and what is new
  - Video ≤ 3 minutes showing it run
  - Team registered on `virtax.dev/hackathon/#register`, all members in `#virtax-hackathon` on boxd Discord, `boxd-sh/virtax` starred on GitHub

---

## 2. Official Suggested Build Categories (`IDEAS` — Verbatim)

Intro on `https://virtax.dev/hackathon/`:
> `These come from the roadmap in the virtax README. Other ideas count too.`

| Category | Verbatim Description on `virtax.dev/hackathon/` | Freshness / Shipped-Status Cross-Check (as of `v0.1.27`, 2026-12-30) |
|---|---|---|
| **Apps on top** | `Managed databases, managed Kubernetes or AI sandboxes that a team installs in a cluster and runs on the same compute.` | **Open & high-signal.** No built-in "Virtax Apps" framework exists yet. Note heavy hackathon competition in basic AI sandboxes and Postgres branching (see `prior-art.md`). |
| **Host and guest services** | `A service that runs on every host or inside every machine and that the SDK can reach, such as metadata, metrics or a log shipper.` | **Open & high-signal.** `[[cluster.host_services]]` and `[[cluster.guest_services]]` are live in core (with `WhoIs`, `Call`, and `before-capture` / `after-start-from-point` / `after-wake` hooks), with only minimal `try-who` / `try-echo` examples in `plugins/try/`. |
| **Integration points** | `eBPF programs, a placement plugin, metering, a custom API endpoint.` | **Open & high-signal.** Core does not yet ship pluggable placement plugins, custom API endpoints, or billing/metering pipelines (note existing hackathon entries in eBPF egress/metering — see `prior-art.md`). |
| **More languages** | `A Python SDK, or an SDK in another language, built on the API.` | **STALE WARNING:** An official **Python SDK** (`virtax` on PyPI, `sdk/python/`, sync + async) **already shipped in `v0.1.18+`**! Also community hackathon entries already exist for Go (`virtax-go`), C#/.NET (`virtax-dotnet`), and an earlier Python SDK. Do **NOT** pitch a Python SDK. |
| **Installers** | `An installer for GCP or AWS, or for a host distribution the installer does not support yet.` | **PARTIALLY STALE WARNING:** Official AWS (`docs.virtax.dev/setup/install/aws`), Google Cloud (`docs.virtax.dev/setup/install/google-cloud`), Terraform (`boxd-sh/terraform-provider-virtaxinstall`), Debian/Ubuntu/Kali/Fedora 43+/RHEL 10 installers **already shipped** as of late Dec 2026! Remaining gaps: other clouds (Hetzner, Vultr, Azure, DigitalOcean, Equinix/OVH), NixOS/Arch/Alpine host distros, or Secure Boot / clang kernels. |

---

## 3. Complete `virtax.dev/roadmap/` Categories (Verbatim, for `idea-forge` Context)

From `https://virtax.dev/roadmap/` (6 groups):

1. **01 Easier to self-host:**
   - `Installer support for cloud providers, starting with GCP and AWS` *(GCP & AWS docs shipped)*
   - `More storage integrations` — `Our own simple distributed block storage with RDMA support (source coming soon)`
   - `IPv6 for machines`
   - `More host distributions` — `Secure Boot, and kernels built with clang`
2. **02 Easier to extend:**
   - `Simpler configuration for custom Linux kernels and inits on OCI machines`
   - `More examples of how the SDK and the host and guest services work`
   - `More integration points` — `EBPF programs, plugins for placement, custom API endpoints, metering, and many other places`
   - `virtax Apps` — `Install them in a cluster and let your team use higher abstractions on top of the same compute layer, such as managed databases, managed Kubernetes and AI sandboxes`
3. **03 Safer:**
   - `Hardening` — `A sandbox around each machine's VMM and an identity for every node`
   - `RBAC and identity management`
4. **04 More hardware:**
   - `GPU virtualization with live migration support`
5. **05 Faster:**
   - `Performance work is always ongoing` — `Faster wakes and moves, and larger clusters`
6. **06 Available to everyone:**
   - `Windows support for the vx CLI` *(STALE WARNING: `install-vx.ps1` for Windows x86-64 already shipped in `docs.virtax.dev/reference/vx`!)*

Also noted on `https://virtax.dev/architecture/` as **`NEXT`** (not yet built):
- **Routing:** `Addresses held inside the cluster` | Open protocol: `BGP announcements to your routers`
