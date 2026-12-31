<!-- demo-script-schema: v2 -->
# virtax-seal — demo script

## 0 — Production card

| field | value |
|---|---|
| Project | virtax-seal |
| Event | virtax Holiday Hackathon |
| Target length | 2:35 |
| Resolution / fps | 1920×1080 @ 30 |
| Voice | Kokoro |
| Music | off |
| Wallet on camera | N/A |
| Upload target | unlisted YouTube — Emmanuel Bamigboye |
| Layout | framed · 1920×1080 |
| Assembly | compose |
| Schema | v2 |

## 1 — Story & time budget

Prove: On unmodified stock Virtax v0.1.27, an air-gapped microVM with zero secrets in RAM or disk obtains hypervisor-attested SPIFFE identity, calls upstream APIs with host-injected secrets, signs via a non-exportable enclave, scrubs tmpfs credentials in 0 ms before Point capture, rotates `/etc/machine-id` and entropy on fork in 19 ms, blocks all three clone impersonation attacks with HTTP 403 at the `Hosted.WhoIs` boundary, and revokes tokens live via `Hosted.Call`.
Money shot: scene S4.

| criterion | weight | seconds |
|---|---|---|
| "what an entry does with virtax" — native `host_services` (`169.254.169.254`, `Hosted.WhoIs`/`Call`, `SecretStore`) + `guest_services` (all 3 hooks) under `egress deny 0.0.0.0/0` | unweighted (~35% engineering share) | 55 |
| "how hard the problem is" — 90 ms CoW fork RAM/secret leak, duplicate `/etc/machine-id`, parent impersonation & `Placed.from` transition latching | unweighted (~23% engineering share) | 35 |
| "how well it is built" & "see it run" — 11/11 live invariants on stock `virtax v0.1.27` (run `52867707692`, `7.85 s`), `0`/`19`/`11 ms` hooks, same-second epoch revocation & public GHCR images | unweighted (~42% engineering share) | 65 |

## 2 — Pre-flight — set up before recording

| # | item | how to verify | ✓ |
|---|---|---|---|
| 1 | App running — local proof showcase server (`node demo/server.mjs`, auto-started in-process by `demo/record.mjs`) | `http://127.0.0.1:4173` responds HTTP 200 with verified proof bundle loaded | ✓ |
| 2 | Demo data — real live `virtax v0.1.27` proof bundle from GitHub Actions run `52867707692` (commit `9a4fee5`) | Confirm `docs/gates/live-verify-proof/{live-verify.log,live-verify.json,lineage.txt,guest-status.json,audit.json,status.json,host-check.txt}` show 11/11 passed and zero secret values | ✓ |
| 3 | Wallet state — N/A (non-Web3 KVM microVM systems/infrastructure project) | N/A — confirm zero wallet extensions or RPC calls | ✓ |
| 4 | Browser hygiene — headless Chromium `1920×1080` per Layout; no login session required | Fresh history-free Playwright context (`chromium.launch` + `newContext`) | ✓ |
| 5 | Desktop hygiene — headless Playwright capture only; zero secrets reachable on screen | All scenes use driver `recorder`; only env-var names (`SEAL_CA_SEED`, `UPSTREAM_PROD_API_KEY`) appear | ✓ |
| 6 | Capture toolchain — session tollgate card green (Node `22.23.4`, Python `3.12`, `ffmpeg 9.0.2`, Kokoro, YouTube Studio ready) | `docs/tollgate/2026-12-30-tollgate.md` + `node browser.mjs --check` in `demo/` | ✓ |
| 7 | Assets — title card (`cards.mjs`), outro QR card for `https://github.com/Dotman-Bei/virtax-seal`, music off | `demo/cards.mjs` + `qrcode@1.5.4` installed; `MUSIC=off` | ✓ |

## 3 — Shot list

| id | title | seconds | visual (route/action/window) | narration cue | driver | wallet verbs | gate assertion | retakes | take |
|---|---|---|---|---|---|---|---|---|---|
| S0 | virtax-seal | 6 | `showCard title` — `virtax-seal` + one-line zero-trust fork-safety claim | S0 "virtax-seal brings fork-safe…" | recorder | — | title card visible | 1 | 1 |
| S1 | The 90ms CoW Fork Hazard & Hypervisor Boundary | 22 | `/#architecture` — trust-boundary diagram; pointer clicks `#btn-boundary-shield` highlighting `169.254.169.254` `Hosted.WhoIs`/`Call` + `SecretStore` vs air-gapped VMs (`egress deny 0.0.0.0/0`) | S1 "Forking a Virtax…" | recorder | — | `#arch-shield-active` visible with `169.254.169.254` & `Hosted.WhoIs` | 3 | 1 |
| S2 | Captured Live Run #52867707692 — Zero-Secret Parent Boot | 23 | `/#terminal` — labeled captured terminal playback of real GitHub Actions KVM run `52867707692` (`Linux 7.0.0-1021-aws`, stock `virtax v0.1.27`); pointer clicks `#btn-play-boot` animating verbatim Steps 1–4 & audit seq 1–3 | S2 "Here is real…" | recorder | — | `#step-row-4` shows `[PASS] Step 4: Exclusive enclave signing (19ms)` | 3 | 1 |
| S3 | Lifecycle Hooks — 0ms Scrub, 19ms Fork Hygiene, 11ms Wake | 23 | `/#hooks` — pointer clicks `#btn-show-hooks` rendering measured `guest-status.json` latency bars (`0 ms` `before-capture` 4 files / `1804 B` zeroized, `19 ms` `after-start-from-point` `preCaptureFilesAbsent: true` + rotated `machine-id`, `11 ms` `after-wake`) | S3 "Before Point capture,…" | recorder | — | `#hooks-verified-badge` shows `0ms · 19ms · 11ms` & `preCaptureFilesAbsent: true` | 3 | 1 |
| S4 | Money Shot — 3 Clone Attacks Blocked at Hypervisor (403) | 35 | `/#quarantine` — side-by-side Parent (`mch_00308deb0c410d13b689`, `200 OK`) vs Quarantined Clone (`mch_9e6466922ced183b9946` from `pnt_8097a103c75fb04812f7`); pointer clicks `#btn-run-attacks` revealing captured Step 8 (`55 ms`, audit seq 7–9): `403 TokenBoundToParent`, `403 CloneSigningBlocked`, `403 ForkQuarantined` | S4 "Now the money…" | recorder | — | `#attacks-blocked-banner` displays all three `403` codes + wake non-quarantine | 3 | 1 |
| S5 | Lineage Tree, Scoped Promotion & Live Hosted.Call Revoke | 23 | `/#lineage` — verbatim `seal-ctl lineage` tree; pointer clicks `#btn-show-revoke` revealing Step 9 (`PROMOTED(prod)` `200` while enclave stays `403`) & Step 11 (`Hosted.Call` push revoke at Unix `1798675865`, `epoch=1`, `old_jwt=403 TokenRevoked`, `new_jwt=200`) | S5 "seal-ctl shows live…" | recorder | — | `#epoch-fence-badge` displays `epoch=1 · guest_pushed=true · 403 TokenRevoked` | 3 | 1 |
| S6 | 11/11 Live Invariants in 7.85s · Public GHCR Drop-In | 15 | `/#summary` — pointer clicks `#btn-show-ghcr` displaying `11/11 ALL INVARIANTS PASSED (7.85 s)` scorecard, public `FROM scratch` `musl` GHCR images (`virtax-seal-host:v0.1.0`, `virtax-seal-guest:v0.1.0`), and `cluster.toml` drop-in | S6 "All eleven invariants…" | recorder | — | `#summary-all-passed` displays `ALL 11 INVARIANTS PASSED` & GHCR tags | 3 | 1 |
| S7 | virtax-seal — Run It on Stock Virtax v0.1.27 | 8 | `showCard outro` — QR code + `https://github.com/Dotman-Bei/virtax-seal` + track line | S7 "Explore the code,…" | recorder | — | outro QR card and repo URL visible | 1 | 1 |

## 4 — Narration script

**S0** · words: 9 · planned: 3.8s @ ~2.4 w/s · tone: crisp systems intro · gloss: virtax → VUR-tax
1. virtax-seal brings fork-safe identity, secretless egress, and anti-clone signing.

**S1** · words: 43 · planned: 17.9s @ ~2.4 w/s · tone: architectural clarity · gloss: WhoIs → Who-Is
1. Forking a Virtax microVM from a Point copies guest RAM and disk verbatim.
2. Secrets in RAM leak into snapshots, and clones share machine IDs.
3. virtax-seal runs guests air-gapped with zero secrets in RAM.
4. Every call crosses the link-local service, verified via Hosted WhoIs.

**S2** · words: 48 · planned: 20.0s @ ~2.4 w/s · tone: evidence-driven · gloss: SPIFFE → SPIF-ee; KVM → K-V-M
1. Here is real captured output from our live GitHub Actions run on stock Virtax.
2. The parent VM boots air-gapped on Linux KVM with zero secrets.
3. It receives a SPIFFE identity in nineteen milliseconds and proxies upstream in fifteen.
4. seal-host injects the secret host-side and signs inside its enclave.

**S3** · words: 45 · planned: 18.8s @ ~2.4 w/s · tone: precise engineering telemetry · gloss: re-attests → ree-uh-TESTS
1. Before Point capture, seal-guest zeroizes four credential files in zero milliseconds.
2. The parent keeps serving via WhoIs, then refreshes tmpfs post-capture.
3. When a clone forks from that Point, after-start-from-point finishes hygiene in nineteen milliseconds.
4. It proves zero files survived, rotates machine-id, stirs entropy, and re-attests.

**S4** · words: 65 · planned: 27.1s @ ~2.4 w/s · tone: decisive money-shot climax · gloss: JWT → J-W-T; SVID → S-V-I-D
1. Now the money shot: three live clone attacks.
2. First, replaying the parent JWT fails with 403 TokenBoundToParent.
3. Second, signing with the parent enclave key fails with 403 CloneSigningBlocked.
4. Third, calling the production proxy route fails with 403 ForkQuarantined — all three blocked in fifty-five milliseconds.
5. First-seen fork latching keeps clones quarantined after Phase Running.
6. Meanwhile, waking the parent refreshes its SVID in eleven milliseconds unquarantined.

**S5** · words: 46 · planned: 19.2s @ ~2.4 w/s · tone: operator control · gloss: seal-ctl → seal-control
1. seal-ctl shows live fork lineage and explicit promotion for vetted clones.
2. Promotion unlocks production proxy access while exclusive enclave signing stays blocked.
3. Live revocation bumps monotonic token epoch one and pushes scrub via Hosted Call.
4. In that same second, epoch-zero tokens return 403 while epoch-one succeeds.

**S6** · words: 33 · planned: 13.8s @ ~2.4 w/s · tone: confident wrap-up · gloss: musl → MUSS-uhl; GHCR → G-H-C-R
1. All eleven invariants pass in under eight seconds on stock Virtax.
2. Both services ship as static musl FROM scratch images on GHCR.
3. Add two cluster stanzas and run seal-verify on any single-server host.

**S7** · words: 15 · planned: 6.3s @ ~2.4 w/s · tone: clean sign-off · gloss: Dotman-Bei → Dot-man Bay
1. Explore the code, proof bundle, and verifier on GitHub under Dotman-Bei.
2. Thank you for watching.

## 5 — Assembly plan

Order: S0 (title card) → S1 → S2 → S3 → S4 → S5 → S6 → S7 (outro card; cards are `showCard` rows in §3). Transitions: hard cuts.
Captions: on, sentence-timed (`compose`), high-contrast bottom margin inside `framed · 1920×1080` (`#0B0D12` canvas, `1600×900` stage). Music: off. Finish: `finish.py`, −14 LUFS.
Export: 1080p h264, `exports/demo-final.mp4`. Mechanics: `references/demo-stack.md`.

## 6 — QC record

| check | scene(s) | pass/fail | note |
|---|---|---|---|
| money shot visible | S4 (plus S3, S5) | PASS | `05-s4-{b,c}.jpg` & `s4.png` clearly show Parent (`200 OK`, `quarantined: false`) vs Clone (`403 TokenBoundToParent`, `403 CloneSigningBlocked`, `403 ForkQuarantined` in `55 ms` combined) |
| text legible at 1080p | S0–S7 | PASS | All 24 QC JPEGs & 8 1080p PNGs verified legible; minor cosmetic residual in S1 left card item 3 heading (`"&Placed.from"` missing space after `&`) |
| captions present + synced | S0–S7 | PASS | 28 sentence-timed captions verified in `captions.en.srt` (`00:00:00,400`–`00:02:38,849`) and rendered crisply in bottom margin |
| no capture yellow border | S0–S7 | N/A | All scenes use headless Playwright `recorder` (no `gfxcapture` scenes) |
| no secret / no address that shouldn't be on screen | S0–S7 | PASS | All 32 frames inspected: zero private keys, bearer tokens, `.env` values, credentials, or personal emails; only public IDs & env-var names |
| per-scene duration within budget | S0–S7 | PASS | `s0=6.37s`, `s1=22.17s`, `s2=23.23s`, `s3=24.07s`, `s4=36.13s`, `s5=24.53s`, `s6=15.50s`, `s7=8.20s` (each within +0.2s–1.5s of planned seconds) |
| total duration within ±10% | S0–S7 | PASS | `160.20 s` (`2:40.2`) vs `155 s` (`2:35`) target (`+3.35%`, inside `2:25–2:45` target window and `19.80 s` under `3:00` hard cap) |
| audio present, loudness sane | S0–S7 | PASS | `I = -14.7 LUFS`, true peak `-0.3 dBFS`, 48 kHz AAC (`input_i = -25.75 LUFS`, `+1.7 dB` corrected from `-15.7 LUFS`) |
| pointer visible at every click | S1–S6 | PASS | `#__demo_pointer` blue/white ring visible across tab/button/card transitions in `02-s1` through `07-s6` (hidden on `S0`/`S7` cards) |
| title and captions clear of the product | S0–S7 | PASS | `framed · 1920×1080` (`1600×900` stage on `#0B0D12`) keeps titles above and captions below with zero overlap |
| narration matches the recorded result | S0–S7 | PASS | Every spoken latency (`0ms`, `19ms`, `15ms`, `11ms`, `55ms` combined), error code, epoch fence, and `11/11` count matches Run `#52867707692` |
| page errors reviewed (each listed with a verdict) | S0–S7 | PASS | `pageErrors: []`, `failedTakes: []`, `blocked: []` in `demo/build/recording.json` (`8/8` scenes succeeded on `take 1`) |

## 7 — Publish block

| field | value |
|---|---|
| Upload target + account | unlisted YouTube — Emmanuel Bamigboye |
| Title | virtax-seal — Fork-Safe Workload Identity, Secretless Proxy & Anti-Clone Enclave on Virtax v0.1.27 |
| Description | virtax-seal eliminates raw secrets from Virtax microVM memory and enforces cryptographic fork boundaries on unmodified stock virtax v0.1.27 using native [[cluster.host_services]] (169.254.169.254, Hosted.WhoIs/Call, SecretStore) and [[cluster.guest_services]] (before-capture, after-start-from-point, after-wake). Visualizes real captured proof artifacts from GitHub Actions live KVM run 52867707692 (11/11 invariants passed in 7.85 s on Linux 7.0.0-1021-aws). Repo: https://github.com/Dotman-Bei/virtax-seal · Music attribution: none (music off). |
| Tags | virtax, microvm, spiffe, workload-identity, kvm, rust, zero-trust, hackathon |
| Disclosures | Visuals render real captured proof artifacts from GitHub Actions live KVM run 52867707692 on stock virtax v0.1.27 (zero fabricated metrics); synthetic voice: Kokoro (kokoro-onnx full, af_heart); sped-up footage: none; music: none |
| Visibility | unlisted |
| URL | https://youtu.be/tJSc_BLrGwQ |
| Verified logged-out | 2026-12-31 |
| Resolves | submission-draft demo video URL |

## 8 — Status ledger

| date | event | by |
|---|---|---|
| 2026-12-31 | scripted | demo-studio |
| 2026-12-31 | approved | user |
| 2026-12-31 | pre-flight verified | demo-studio |
| 2026-12-31 | superseded-edit (tightened §4 from 368 to 304 words after measured Kokoro 2.13 w/s length-gate stop at 185.3s; kept S4 line 4 verbatim) | demo-studio |
| 2026-12-31 | recorded (8/8 scenes) | demo-studio |
| 2026-12-31 | narrated (kokoro-onnx full, af_heart) | demo-studio |
| 2026-12-31 | assembled | demo-studio |
| 2026-12-31 | finished (I=-14.7 LUFS) | demo-studio |
| 2026-12-31 | QC passed [residuals: minor missing space in S1 card heading "&Placed.from"] | demo-studio |
| 2026-12-31 | watched | user |
| 2026-12-31 | uploaded (https://youtu.be/tJSc_BLrGwQ) | user |
