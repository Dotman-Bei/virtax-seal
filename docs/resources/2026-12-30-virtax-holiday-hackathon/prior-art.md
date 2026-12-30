# Prior Art & Ecosystem Survey — virtax & boxd

- **Extracted:** 2026-12-30
- **Sources:**
  - `gh api orgs/boxd-sh/repos` (fetched 2026-12-30)
  - `gh api search/repositories?q=virtax+created:>2026-12-14` (fetched 2026-12-30)
  - `search_web` across YouTube & GitHub for active Virtax Holiday Hackathon demos (fetched 2026-12-30)

> **Why this matters for `idea-forge`:** The virtax Holiday Hackathon opened on **21 December 2026**. Because public GitHub repos and YouTube demos are already live (as of 30 Dec 2026), knowing **exactly what other entrants have already built** prevents colliding with crowded ideas (e.g., basic AI sandboxes, Postgres fork wrappers, Python/Go/.NET SDKs) and highlights the engineering bar judges are seeing.

---

## 1. Official `boxd-sh` GitHub Ecosystem (12 Public Repos)

| Repo | Language | Stars | Description | URL |
|---|---|---|---|---|
| `boxd-sh/virtax` | Rust | 783 | Fast microVMs with orchestration, storage and networking under one API | `https://github.com/boxd-sh/virtax` |
| `boxd-sh/self-host` | Python | 212 | Fast, isolated machines for AI agents and dev teams, self-hosted on GCP, AWS or bare metal | `https://github.com/boxd-sh/self-host` |
| `boxd-sh/sdk` | Python/TS | 22 | Official Python and TypeScript SDKs for boxd (read-only mirror) | `https://github.com/boxd-sh/sdk` |
| `boxd-sh/boxd-convex` | TypeScript | 5 | Convex component for boxd composable computers | `https://github.com/boxd-sh/boxd-convex` |
| `boxd-sh/boxd-pi-roam` | TypeScript | 5 | boxd machines for Pi Roam | `https://github.com/boxd-sh/boxd-pi-roam` |
| `boxd-sh/boxd-pi` | TypeScript | 2 | boxd sandbox for the Pi coding agent | `https://github.com/boxd-sh/boxd-pi` |
| `boxd-sh/terraform-provider-virtaxinstall` | Go | 1 | Terraform provider for the Virtax installer: write `cluster.toml` from your infra stack | `https://github.com/boxd-sh/terraform-provider-virtaxinstall` |
| `boxd-sh/boxd-langchain` | Python | 1 | boxd sandbox backend for LangChain Deep Agents | `https://github.com/boxd-sh/boxd-langchain` |
| `boxd-sh/boxd-adk` | Python | 1 | boxd tools for Google Agent Development Kit (ADK) | `https://github.com/boxd-sh/boxd-adk` |
| `boxd-sh/boxd-inspect` | Python | 0 | boxd sandbox for Inspect AI evals | `https://github.com/boxd-sh/boxd-inspect` |
| `boxd-sh/boxd-dify` | Python | 0 | boxd tool plugin for Dify | `https://github.com/boxd-sh/boxd-dify` |
| `boxd-sh/tar2ext4` | Go | 0 | OCI/tarball to ext4 disk image helper | `https://github.com/boxd-sh/tar2ext4` |

---

## 2. Active Public Virtax Holiday Hackathon Entries & Demos (Dec 21–30, 2026)

### A. Core / Kernel / Hypervisor / Live-Failover / Performance (Highest Technical Depth Observed)
| Project | Stack | One-Liner (Verbatim / Observed) | Source |
|---|---|---|---|
| **Understudy** | Rust/Kernel/eBPF *(YouTube demo)* | High-availability Remus/COLO-inspired failover agent: holds outbound network packets in kernel until a Point commits to shared pool, so another worker takes over TCP connections with zero data loss on sudden power loss (*"The server dies, the connection does not"*) | YouTube (`search_web` 2026-12-30) |
| **Headstart** (`SaltyTaro/headstart`) | Rust/Kernel | *"Virtax machines that start before their memory has arrived."* Streams active memory pages on-demand as touched during wake/replica scale-out | `https://github.com/SaltyTaro/headstart` + YouTube |
| **virtax-rewind** (`iamrobertmoore/virtax-rewind`) | Rust | *"Rewind for virtax: put a running microVM back to its latest point in place, in milliseconds. Built on virtax v0.1.25."* | `https://github.com/iamrobertmoore/virtax-rewind` |
| **virtax-cut** (`Automationbot24x7/virtax-cut`) | Rust | *"Fork a live virtax cluster with packets in flight. Replay a Memcached race in either order, even after the clients exit."* | `https://github.com/Automationbot24x7/virtax-cut` |
| **multiverse** (`rhedwan/multiverse`) | Rust | *"Live branching, TCP-preserving eBPF socket virtualization, and kernel chaos debugging for multi-VM clusters on Virtax"* | `https://github.com/rhedwan/multiverse` |
| **virtax-gpu** (`wezn/virtax-gpu`) | Rust | *"Virtax GPU virtualization and forkable GPU state on ARM64"* | `https://github.com/wezn/virtax-gpu` |
| **vxsandbox (jailer)** (`breakneo/vxsandbox`) | Rust | *"Five-layer Linux VMM process jailer for virtax (boxd-sh/virtax) — Apache-2.0"* | `https://github.com/breakneo/vxsandbox` |
| **uchron** (`Shenhan01-sys/uchron`) | Rust | *"Patch today, effective before the break-in"* (retroactive patching / time-travel security on virtax) | `https://github.com/Shenhan01-sys/uchron` |

### B. eBPF / Metering / Network Safety / Observability
| Project | Stack | One-Liner (Verbatim / Observed) | Source |
|---|---|---|---|
| **virtax-sentry** (`shiran-yu/virtax-sentry`) | Rust / eBPF | *"Egress by name and one byte budget for a virtax machine and all its forks, enforced in eBPF"* | `https://github.com/shiran-yu/virtax-sentry` |
| **virtax-pulse** (`AshunFeiyu/virtax-pulse`) | TypeScript / eBPF | *"Zero-intrusion CO-RE BTF eBPF metering, CoW Point lineage attribution, and Machine/Hibernate + Host --wakes circuit-breaker for Virtax 0.1.19"* | `https://github.com/AshunFeiyu/virtax-pulse` |
| **virtax-fieldkit** (`Dewforest/virtax-fieldkit`) | Python | *"Read-only Virtax allocation metering with verifiable event history and explicit gaps."* | `https://github.com/Dewforest/virtax-fieldkit` |
| **Lowtide** | *(YouTube demo)* | Network record, lease, and tag cleanup safety utility preventing accidental deletion of active/renamed virtax resources | YouTube (`search_web` 2026-12-30) |

### C. AI Agent Sandboxes, Transactional Rollback & Debugging (Crowded Category)
| Project | Stack | One-Liner (Verbatim / Observed) | Source |
|---|---|---|---|
| **nikolas-sapa/virtax-hackathon** | TypeScript | *"Undo for AI agents: when a guess was wrong, every running virtax machine that could have heard of it goes back, memory included. The others keep running."* (causal multi-VM rollback) | `https://github.com/nikolas-sapa/virtax-hackathon` |
| **Rehearsal / GreyBox** (`MatrixTechTeam/Rehearsal`) | Python | *"GreyBox tests an AI agent's risky actions on a forked virtax microVM and shows what would change, so a human can approve before anything real is touched."* | `https://github.com/MatrixTechTeam/Rehearsal` |
| **Branchbox** | Python *(YouTube demo)* | Transactional, forkable AI-agent sandboxes on virtax points with auto-rewind on errors, signals, or timeouts | YouTube (`search_web` 2026-12-30) |
| **rhod** (`Mahrez-cmd/rhod`) | TypeScript | *"A time-travel debugger for Virtax machines: finds the request that broke your app, and tests its answer"* | `https://github.com/Mahrez-cmd/rhod` |
| **forkdiff-virtax** (`Eren-dotcom/forkdiff-virtax`) | Python | *"ForkDiff same-Point HTTP regression diffing on virtax microVMs"* | `https://github.com/Eren-dotcom/forkdiff-virtax` |
| **vxsandbox (warm pool)** (`Misterram143s/vxsandbox`) | Go | *"A warm pool of virtax machines that hands one to each task"* | `https://github.com/Misterram143s/vxsandbox` |
| **cubiczan-virtax-sandbox** (`Cubiczan/cubiczan-virtax-sandbox`) | Python | *"Governed AI-agent sandbox orchestrator built on Virtax"* | `https://github.com/Cubiczan/cubiczan-virtax-sandbox` |
| **virtax-sandbox (Salasa)** (`ahnjongara/virtax-sandbox`) | — | *"Ephemeral microVM sandboxes for AI agents on virtax: per-session TTL, snapshot/restore, and usage metering."* | `https://github.com/ahnjongara/virtax-sandbox` |
| **afterpoint-virtax** (`CallumMales11/afterpoint-virtax`) | HTML/JS | *"Reproducible Virtax workspace recovery protocol and evidence console"* | `https://github.com/CallumMales11/afterpoint-virtax` |
| **CoW MicroVM Tree & gRPC Devbench** | *(YouTube demo)* | Speculative CoW microVM sandboxing + wire-compatible port-7400 HTTP/2 gRPC control plane testbench | YouTube (`search_web` 2026-12-30) |

### D. Databases, Kubernetes, IaC & Language SDKs
| Project | Stack | One-Liner (Verbatim / Observed) | Source |
|---|---|---|---|
| **dryfork** (`ParanormalRave/dryfork`) | Rust | Forks a running production Postgres VM (keeping open transactions & locks in memory) to dry-run schema migrations while live queries hit original | `https://github.com/ParanormalRave/dryfork` |
| **Offshoot** | *(YouTube demo)* | Zero-dump, zero-restore branching of a running Postgres microVM (memory, cache, disks) into an isolated writable branch in seconds | YouTube (`search_web` 2026-12-30) |
| **vessi** (`Emmo00/vessi`) | Rust | *"Kubernetes pods built on virtax"* | `https://github.com/Emmo00/vessi` |
| **virtax-csi** (`Alafedoyinsola/virtax-csi`) | Go | *"Kubernetes volumes on virtax disks: a CSI driver (work in progress)"* | `https://github.com/Alafedoyinsola/virtax-csi` |
| **virtax-declarative** (`rafaelqas/virtax-declarative`) | Go | *"OpenTofu and Terraform provider for Virtax machines, Points and live forks"* | `https://github.com/rafaelqas/virtax-declarative` |
| **virtax-go** (`backburner036-prog/virtax-go`) | Go | *"Go SDK for virtax — fast microVMs under one API"* | `https://github.com/backburner036-prog/virtax-go` |
| **virtax-dotnet** (`efimov-agent/virtax-dotnet`) | C# | *".NET client for the Virtax control API (gRPC): machines, exec, logs, files, points, fork, hibernate"* | `https://github.com/efimov-agent/virtax-dotnet` |
| **virtax-python-sdk** (`revan997/virtax-python-sdk`) | Python | *"Python SDK for Virtax microVM platform"* (note: official `virtax` PyPI SDK also shipped in `v0.1.18+`) | `https://github.com/revan997/virtax-python-sdk` |
| **virtax-lab** (`Ramy888/virtax-lab`) | Shell | *"Experiments on virtax machines, on GitHub's free runners"* | `https://github.com/Ramy888/virtax-lab` |

---

## 3. Competitive Landscape Takeaways (Factual Observations Only)

- **Very crowded spaces:** Generic AI-agent sandboxes (6+ entries), Postgres live-forking (2 entries), basic language SDKs (official TS/Rust/Python + community Go/.NET), and basic eBPF metering/egress (2–3 entries).
- **High-bar benchmark:** The strongest visible competitors (**Understudy**, **Headstart**, **virtax-rewind**, **virtax-cut**, **multiverse**, **virtax-sentry**, **nikolas-sapa causal undo**) exploit **virtax-unique primitives** — CoW memory `Point`s, host/guest services + lifecycle hooks (`before-capture`, `after-start-from-point`, `after-wake`), eBPF dataplane, `Inside` streaming RPCs, or `virtax_host.ko` — rather than wrapping CRUD calls.
- **Underexplored native virtax surfaces:** Native `[[cluster.host_services]]` (`virtax.cluster.Hosted` `WhoIs`/`Call`) + `[[cluster.guest_services]]` (lifecycle hooks), BGP/routing (`NEXT` on architecture), placement plugins, distributed storage / NVMe-oF / bucket-pool tooling, RBAC/multi-tenant policy proxies, custom kernel/init tooling, and deterministic live-cluster verification harnesses.
