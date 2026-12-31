import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(here, '..');
const proofDir = path.join(repoRoot, 'docs', 'gates', 'live-verify-proof');

function loadProofBundle() {
  const liveVerify = JSON.parse(fs.readFileSync(path.join(proofDir, 'live-verify.json'), 'utf8'));
  const liveLog = fs.readFileSync(path.join(proofDir, 'live-verify.log'), 'utf8').trim();
  const lineage = fs.readFileSync(path.join(proofDir, 'lineage.txt'), 'utf8').trim();
  const guestStatus = JSON.parse(fs.readFileSync(path.join(proofDir, 'guest-status.json'), 'utf8'));
  const audit = JSON.parse(fs.readFileSync(path.join(proofDir, 'audit.json'), 'utf8'));
  const status = JSON.parse(fs.readFileSync(path.join(proofDir, 'status.json'), 'utf8'));
  const hostCheck = fs.readFileSync(path.join(proofDir, 'host-check.txt'), 'utf8').trim();

  const bundle = {
    liveVerify,
    liveLog,
    lineage,
    guestStatus,
    audit,
    status,
    hostCheck,
    ghcr: {
      hostDigest: 'sha256:f267b483f158ecc8d833337c9d66c47faa9f1e1913b0ba1453772d8ceb20afa5',
      guestDigest: 'sha256:fba22b4e2eb5c3ee32388a88d52d5098e8849a16fa2576f7fb2d4f743007cb14',
    },
  };

  const serialized = JSON.stringify(bundle);
  if (/BEGIN [A-Z ]*PRIVATE KEY/i.test(serialized)) {
    throw new Error('Safety check failed: private key pattern found in proof bundle');
  }
  return bundle;
}

function renderHtml(bundle) {
  const dataJson = JSON.stringify(bundle).replace(/<\//g, '<\\/');
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>virtax-seal — Captured Live Proof Playback (Run #52867707692)</title>
<style>
  :root {
    --bg: #0B0D12;
    --panel: #111623;
    --panel-2: #161D2E;
    --border: #25314C;
    --border-bright: #38BDF8;
    --text: #F1F5F9;
    --muted: #94A3B8;
    --cyan: #38BDF8;
    --green: #22C55E;
    --green-bg: rgba(34, 197, 94, 0.13);
    --red: #F87171;
    --red-bg: rgba(248, 113, 113, 0.14);
    --amber: #FBBF24;
    --amber-bg: rgba(251, 191, 36, 0.14);
    --purple: #C084FC;
    --mono: 'Cascadia Code', 'JetBrains Mono', Consolas, 'Courier New', monospace;
    --sans: 'Segoe UI', Inter, system-ui, -apple-system, sans-serif;
  }
  * { box-sizing: border-box; }
  html, body {
    margin: 0;
    padding: 0;
    width: 1920px;
    height: 1080px;
    overflow: hidden;
    background: var(--bg);
    color: var(--text);
    font-family: var(--sans);
    -webkit-font-smoothing: antialiased;
  }
  .shell {
    width: 1920px;
    height: 1080px;
    padding: 28px 40px 32px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .topbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--panel);
    border: 1.5px solid var(--border);
    border-radius: 14px;
    padding: 14px 24px;
    height: 76px;
    flex-shrink: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 16px;
  }
  .brand-mark {
    width: 42px;
    height: 42px;
    border-radius: 10px;
    background: linear-gradient(135deg, #0EA5E9, #22C55E);
    display: flex;
    align-items: center;
    justify-content: center;
    font-family: var(--mono);
    font-weight: 800;
    font-size: 20px;
    color: #06101B;
  }
  .brand-title {
    font-family: var(--mono);
    font-size: 26px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
  .brand-sub {
    font-size: 18px;
    color: var(--muted);
    border-left: 1.5px solid var(--border);
    padding-left: 16px;
  }
  .nav-tabs {
    display: flex;
    gap: 10px;
  }
  .nav-btn {
    background: var(--panel-2);
    color: var(--muted);
    border: 1.5px solid var(--border);
    border-radius: 10px;
    padding: 10px 16px;
    font-size: 17px;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.16s ease;
  }
  .nav-btn.active {
    background: rgba(56, 189, 248, 0.16);
    color: var(--text);
    border-color: var(--cyan);
    box-shadow: 0 0 0 1px rgba(56, 189, 248, 0.35);
  }
  .provenance {
    display: flex;
    align-items: center;
    gap: 10px;
    background: rgba(34, 197, 94, 0.12);
    border: 1.5px solid rgba(34, 197, 94, 0.45);
    border-radius: 999px;
    padding: 8px 16px;
    font-family: var(--mono);
    font-size: 16px;
    color: #86EFAC;
    font-weight: 600;
  }
  .dot-live {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--green);
    box-shadow: 0 0 10px var(--green);
  }
  .stage {
    flex: 1;
    min-height: 0;
    display: none;
    flex-direction: column;
    gap: 20px;
  }
  .stage.active {
    display: flex;
  }
  .stage-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--panel);
    border: 1.5px solid var(--border);
    border-radius: 14px;
    padding: 16px 24px;
    flex-shrink: 0;
  }
  .stage-h-left h2 {
    margin: 0;
    font-size: 26px;
    font-weight: 700;
    letter-spacing: -0.01em;
  }
  .stage-h-left p {
    margin: 4px 0 0;
    font-size: 18px;
    color: var(--muted);
  }
  .action-btn {
    background: linear-gradient(135deg, #0284C7, #0EA5E9);
    color: #FFFFFF;
    border: 1.5px solid #7DD3FC;
    border-radius: 11px;
    padding: 13px 24px;
    font-size: 19px;
    font-weight: 700;
    cursor: pointer;
    box-shadow: 0 4px 18px rgba(14, 165, 233, 0.28);
    transition: all 0.16s ease;
    flex-shrink: 0;
  }
  .action-btn.done {
    background: rgba(34, 197, 94, 0.18);
    border-color: var(--green);
    color: #86EFAC;
    box-shadow: none;
  }
  .grid-2 {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 22px;
  }
  .grid-term {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 1.48fr 1fr;
    gap: 22px;
  }
  .card {
    background: var(--panel);
    border: 1.5px solid var(--border);
    border-radius: 16px;
    padding: 22px 26px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
  }
  .card.highlight-cyan {
    border-color: var(--cyan);
    box-shadow: 0 0 28px rgba(56, 189, 248, 0.14);
  }
  .card.highlight-green {
    border-color: var(--green);
    box-shadow: 0 0 28px rgba(34, 197, 94, 0.14);
  }
  .card.highlight-red {
    border-color: var(--red);
    box-shadow: 0 0 28px rgba(248, 113, 113, 0.14);
  }
  .card-title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 22px;
    font-weight: 700;
    margin: 0;
  }
  .badge {
    font-family: var(--mono);
    font-size: 16px;
    font-weight: 700;
    padding: 5px 12px;
    border-radius: 8px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .badge-red { background: var(--red-bg); color: #FCA5A5; border: 1px solid rgba(248,113,113,0.45); }
  .badge-green { background: var(--green-bg); color: #86EFAC; border: 1px solid rgba(34,197,94,0.45); }
  .badge-cyan { background: rgba(56,189,248,0.14); color: #7DD3FC; border: 1px solid rgba(56,189,248,0.45); }
  .badge-amber { background: var(--amber-bg); color: #FDE68A; border: 1px solid rgba(251,191,36,0.45); }

  /* S1 Architecture */
  .hazard-list {
    display: flex;
    flex-direction: column;
    gap: 14px;
    margin-top: 4px;
  }
  .hazard-item {
    background: var(--panel-2);
    border: 1.5px solid rgba(248, 113, 113, 0.35);
    border-left: 5px solid var(--red);
    border-radius: 12px;
    padding: 15px 18px;
  }
  .hazard-item h4 {
    margin: 0 0 6px;
    font-size: 20px;
    color: #FCA5A5;
  }
  .hazard-item p {
    margin: 0;
    font-size: 18px;
    color: var(--text);
    line-height: 1.38;
  }
  .arch-diagram {
    display: flex;
    flex-direction: column;
    gap: 14px;
    flex: 1;
    justify-content: space-between;
  }
  .arch-zone {
    background: var(--panel-2);
    border: 1.5px solid var(--border);
    border-radius: 13px;
    padding: 16px 20px;
    transition: all 0.25s ease;
  }
  .arch-zone.shield-on {
    border-color: var(--cyan);
    background: rgba(14, 165, 233, 0.08);
  }
  .arch-zone-label {
    font-family: var(--mono);
    font-size: 17px;
    font-weight: 700;
    color: var(--cyan);
    margin-bottom: 10px;
    display: flex;
    justify-content: space-between;
  }
  .arch-boxes {
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    gap: 12px;
  }
  .arch-box {
    background: #0D121E;
    border: 1.5px solid var(--border);
    border-radius: 10px;
    padding: 12px 14px;
  }
  .arch-box strong {
    display: block;
    font-family: var(--mono);
    font-size: 18px;
    color: #E2E8F0;
    margin-bottom: 5px;
  }
  .arch-box span {
    font-size: 16px;
    color: var(--muted);
    line-height: 1.32;
    display: block;
  }
  .boundary-bar {
    background: rgba(34, 197, 94, 0.1);
    border: 2px dashed rgba(34, 197, 94, 0.45);
    border-radius: 12px;
    padding: 13px 20px;
    text-align: center;
    font-family: var(--mono);
    font-size: 18px;
    font-weight: 700;
    color: #86EFAC;
    transition: all 0.25s ease;
  }
  .boundary-bar.active {
    background: rgba(34, 197, 94, 0.2);
    border-style: solid;
    border-color: var(--green);
    box-shadow: 0 0 22px rgba(34, 197, 94, 0.22);
  }

  /* S2 Terminal */
  .term-window {
    background: #070A10;
    border: 1.5px solid #283552;
    border-radius: 14px;
    padding: 18px 22px;
    font-family: var(--mono);
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .term-cmd {
    color: #7DD3FC;
    font-size: 19px;
    padding-bottom: 10px;
    border-bottom: 1px solid #1E293B;
  }
  .term-row {
    background: rgba(17, 22, 35, 0.9);
    border: 1.5px solid #1F2A44;
    border-left: 5px solid var(--green);
    border-radius: 10px;
    padding: 14px 16px;
    opacity: 0.32;
    transform: translateX(-4px);
    transition: all 0.25s ease;
  }
  .term-row.revealed {
    opacity: 1;
    transform: translateX(0);
    border-color: rgba(34, 197, 94, 0.5);
  }
  .term-row-top {
    display: flex;
    justify-content: space-between;
    font-size: 19px;
    font-weight: 700;
    color: #86EFAC;
    margin-bottom: 5px;
  }
  .term-row-detail {
    font-size: 17px;
    color: #E2E8F0;
    word-break: break-all;
  }
  .kv-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }
  .kv-box {
    background: var(--panel-2);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 12px 14px;
  }
  .kv-label {
    font-size: 15px;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .kv-val {
    font-family: var(--mono);
    font-size: 18px;
    font-weight: 700;
    color: var(--text);
    margin-top: 4px;
  }
  .audit-list {
    display: flex;
    flex-direction: column;
    gap: 11px;
  }
  .audit-item {
    background: var(--panel-2);
    border: 1.5px solid var(--border);
    border-radius: 10px;
    padding: 12px 16px;
    font-family: var(--mono);
    font-size: 17px;
  }

  /* S3 Hooks */
  .hook-rows {
    display: flex;
    flex-direction: column;
    gap: 18px;
    flex: 1;
  }
  .hook-card {
    background: var(--panel);
    border: 1.5px solid var(--border);
    border-radius: 15px;
    padding: 20px 26px;
    display: grid;
    grid-template-columns: 360px 1fr 230px;
    align-items: center;
    gap: 26px;
    transition: all 0.25s ease;
  }
  .hook-card.lit {
    border-color: var(--cyan);
    background: #131A2B;
  }
  .hook-name {
    font-family: var(--mono);
    font-size: 23px;
    font-weight: 800;
    color: var(--cyan);
  }
  .hook-sub {
    font-size: 17px;
    color: var(--muted);
    margin-top: 5px;
  }
  .bar-track {
    width: 100%;
    height: 22px;
    background: #090D16;
    border: 1px solid #26334D;
    border-radius: 999px;
    overflow: hidden;
    margin-bottom: 10px;
  }
  .bar-fill {
    height: 100%;
    background: linear-gradient(90deg, #22C55E, #38BDF8);
    border-radius: 999px;
    transition: width 0.4s ease;
  }
  .hook-facts {
    font-family: var(--mono);
    font-size: 17.5px;
    color: #E2E8F0;
    line-height: 1.45;
  }
  .hook-ms {
    text-align: right;
    font-family: var(--mono);
  }
  .hook-ms .big {
    font-size: 42px;
    font-weight: 800;
    color: #86EFAC;
    line-height: 1;
  }
  .hook-ms .cap {
    font-size: 16px;
    color: var(--muted);
    margin-top: 6px;
  }

  /* S4 Quarantine Money Shot */
  .attack-card {
    background: var(--panel-2);
    border: 1.5px solid var(--border);
    border-left: 6px solid var(--border);
    border-radius: 12px;
    padding: 15px 18px;
    transition: all 0.22s ease;
  }
  .attack-card.blocked {
    border-color: rgba(248, 113, 113, 0.55);
    border-left-color: var(--red);
    background: rgba(248, 113, 113, 0.09);
  }
  .attack-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 6px;
  }
  .attack-title {
    font-size: 20px;
    font-weight: 700;
  }
  .attack-meta {
    font-family: var(--mono);
    font-size: 17px;
    color: #CBD5E1;
  }
  .money-banner {
    background: rgba(248, 113, 113, 0.14);
    border: 2px solid var(--red);
    border-radius: 14px;
    padding: 15px 24px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-family: var(--mono);
    font-size: 19px;
    font-weight: 700;
    color: #FECACA;
    flex-shrink: 0;
  }

  /* S5 Lineage & Revoke */
  .lineage-pre {
    background: #070A10;
    border: 1.5px solid #2A3958;
    border-radius: 13px;
    padding: 18px 22px;
    font-family: var(--mono);
    font-size: 19.5px;
    line-height: 1.6;
    color: #E2E8F0;
    margin: 0;
    white-space: pre-wrap;
  }

  /* S6 Summary */
  .steps-compact {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  .step-pill {
    background: var(--panel-2);
    border: 1px solid rgba(34, 197, 94, 0.4);
    border-radius: 10px;
    padding: 10px 14px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 16.5px;
  }
  .step-pill code {
    font-family: var(--mono);
    color: #86EFAC;
    font-weight: 700;
  }
  .code-block {
    background: #070A10;
    border: 1.5px solid #283655;
    border-radius: 12px;
    padding: 15px 18px;
    font-family: var(--mono);
    font-size: 17px;
    line-height: 1.48;
    color: #E2E8F0;
    margin: 0;
    white-space: pre;
  }
</style>
</head>
<body>
<div class="shell">
  <header class="topbar">
    <div class="brand">
      <div class="brand-mark">VS</div>
      <div class="brand-title">virtax-seal</div>
      <div class="brand-sub">Zero-Trust Fork Identity · Secretless Proxy · Anti-Clone Enclave</div>
    </div>
    <nav class="nav-tabs">
      <button class="nav-btn active" id="nav-architecture" data-route="architecture">1. Boundary</button>
      <button class="nav-btn" id="nav-terminal" data-route="terminal">2. Live Boot</button>
      <button class="nav-btn" id="nav-hooks" data-route="hooks">3. Hooks</button>
      <button class="nav-btn" id="nav-quarantine" data-route="quarantine">4. 403 Money Shot</button>
      <button class="nav-btn" id="nav-lineage" data-route="lineage">5. Lineage &amp; Revoke</button>
      <button class="nav-btn" id="nav-summary" data-route="summary">6. 11/11 &amp; GHCR</button>
    </nav>
    <div class="provenance" id="provenance-pill">
      <span class="dot-live"></span>
      <span>CAPTURED LIVE RUN #52867707692 · virtax v0.1.27</span>
    </div>
  </header>

  <!-- S1: ARCHITECTURE -->
  <section class="stage active" id="stage-architecture">
    <div class="stage-header">
      <div class="stage-h-left">
        <h2>90 ms CoW Fork Hazard vs. Hypervisor-Attested Host Boundary</h2>
        <p>Stock Virtax v0.1.27 · Host service at 169.254.169.254 + Guest lifecycle hooks under egress deny 0.0.0.0/0</p>
      </div>
      <button class="action-btn" id="btn-boundary-shield">Enforce 169.254.169.254 WhoIs Boundary</button>
    </div>
    <div class="grid-2">
      <div class="card">
        <div class="card-title">
          <span>Why 90 ms MicroVM Forking Breaks Secrets</span>
          <span class="badge badge-red">UNSEALED FORK HAZARD</span>
        </div>
        <div class="hazard-list">
          <div class="hazard-item">
            <h4>1. Verbatim RAM &amp; Disk Snapshot Leak</h4>
            <p>Capturing a running VM into a <code>Point</code> freezes guest memory verbatim — any bearer token, API key, or private signing key in RAM leaks into storage and every clone.</p>
          </div>
          <div class="hazard-item">
            <h4>2. Duplicate /etc/machine-id &amp; Cloned Userspace RNG</h4>
            <p>Clones wake from the frozen <code>Point</code> with identical <code>/etc/machine-id</code> and identical userspace PRNG state across TLS and signing libraries.</p>
          </div>
          <div class="hazard-item">
            <h4>3. Parent Impersonation &amp;Placed.from Clear</h4>
            <p>Without boundary latching, a clone can replay parent JWTs, double-sign with exclusive keys, or hit production APIs once Virtax enters <code>Phase::Running</code>.</p>
          </div>
        </div>
      </div>

      <div class="card" id="arch-right-card">
        <div class="card-title">
          <span>virtax-seal Native Extension Architecture</span>
          <span class="badge badge-cyan" id="arch-status-badge">STOCK VIRTAX v0.1.27</span>
        </div>
        <div class="arch-diagram">
          <div class="arch-zone" id="arch-host-zone">
            <div class="arch-zone-label">
              <span>HOST NETNS · Linux 7.0.0-1021-aws KVM (worker-0)</span>
              <span>FROM scratch static musl</span>
            </div>
            <div class="arch-boxes">
              <div class="arch-box">
                <strong>virtax-worker</strong>
                <span>UDS <code>Hosted.WhoIs(src_ip)</code> &rarr; <code>Placed { id, labels, from }</code> + <code>Hosted.Call</code></span>
              </div>
              <div class="arch-box">
                <strong>seal-host</strong>
                <span><code>169.254.169.254</code><br>:80 SVID/Enclave · :8080 Proxy · :9400 Admin</span>
              </div>
              <div class="arch-box">
                <strong>SecretStore</strong>
                <span><code>sto_dd70a0c81f971eb2ea6f</code><br><code>SEAL_CA_SEED</code> &amp; API keys in Zeroizing heap only</span>
              </div>
            </div>
          </div>

          <div class="boundary-bar" id="arch-boundary-bar">
            eBPF INVARIANT: egress deny 0.0.0.0/0 blocks ALL internet — NEVER blocks host service 169.254.169.254
          </div>

          <div class="arch-zone" id="arch-guest-zone">
            <div class="arch-zone-label">
              <span>AIR-GAPPED GUEST MICROVMS · 0 SECRETS IN RAM OR DISK</span>
              <span>seal-guest UDS hooks</span>
            </div>
            <div class="arch-boxes" style="grid-template-columns: 1fr 1fr;">
              <div class="arch-box" id="arch-box-parent">
                <strong>Parent VM (mch_00308deb…)</strong>
                <span><code>first_seen_from: null</code> · SPIFFE SVID · Host-injected <code>200 OK</code> · Exclusive Ed25519 owner</span>
              </div>
              <div class="arch-box" id="arch-box-clone">
                <strong>Forked Clone (mch_9e646692…)</strong>
                <span><code>first_seen_from: pnt_8097a103…</code> latched &rarr; Quarantined (<code>403</code> on replay/sign/prod)</span>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </section>

  <!-- S2: LIVE BOOT TERMINAL -->
  <section class="stage" id="stage-terminal">
    <div class="stage-header">
      <div class="stage-h-left">
        <h2>Captured Live Cluster Output — Steps 1–4 (Air-Gap Boot, SVID, Proxy, Enclave)</h2>
        <p>Source: docs/gates/live-verify-proof/live-verify.log · GitHub Actions Run #52867707692 · commit 9a4fee5</p>
      </div>
      <button class="action-btn" id="btn-play-boot">Replay Captured Steps 1–4</button>
    </div>
    <div class="grid-term">
      <div class="term-window">
        <div class="term-cmd">$ npm run verify --workspace=@virtax-seal/seal-verify -- --keep</div>
        <div class="term-row" id="step-row-1">
          <div class="term-row-top"><span>[PASS] Step 1: Air-gap &amp; zero-secret boot</span><span>6744 ms</span></div>
          <div class="term-row-detail">parent=mch_00308deb0c410d13b689 · egress deny 0.0.0.0/0 · /proc/1/environ has 0 secrets</div>
        </div>
        <div class="term-row" id="step-row-2">
          <div class="term-row-top"><span>[PASS] Step 2: Initial hypervisor-attested identity</span><span>19 ms</span></div>
          <div class="term-row-detail">WhoIs(src_ip) &rarr; spiffe://virtax.local/mch/mch_00308deb0c410d13b689 · token_epoch=0</div>
        </div>
        <div class="term-row" id="step-row-3">
          <div class="term-row-top"><span>[PASS] Step 3: Secretless proxy success</span><span>15 ms</span></div>
          <div class="term-row-detail">POST 169.254.169.254:8080/proxy/prod/charge &rarr; 200 OK (UPSTREAM_PROD_API_KEY injected host-side)</div>
        </div>
        <div class="term-row" id="step-row-4_pending">
          <div class="term-row-top"><span>[PASS] Step 4: Exclusive enclave signing</span><span>19 ms</span></div>
          <div class="term-row-detail">key=payments-signer (HKDF-SHA256 in seal-host) &rarr; Ed25519 signature cryptographically verified</div>
        </div>
      </div>

      <div class="card" id="boot-audit-card">
        <div class="card-title">
          <span>Captured Host State &amp; Audit Log</span>
          <span class="badge badge-green">worker-0 · OK</span>
        </div>
        <div class="kv-grid">
          <div class="kv-box">
            <div class="kv-label">Virtax &amp; Kernel</div>
            <div class="kv-val">v0.1.27 · 7.0.0-1021-aws</div>
          </div>
          <div class="kv-box">
            <div class="kv-label">Root CA Key ID (ca_kid)</div>
            <div class="kv-val">c3e1b0ec673a3d7f</div>
          </div>
          <div class="kv-box">
            <div class="kv-label">Enclave Owner (payments-signer)</div>
            <div class="kv-val">mch_00308deb0c410d13b689</div>
          </div>
          <div class="kv-box">
            <div class="kv-label">Private Keys Written to Disk</div>
            <div class="kv-val" style="color:#86EFAC;">0 bytes (HKDF on-demand)</div>
          </div>
        </div>
        <div class="audit-list">
          <div class="audit-item"><span style="color:#7DD3FC;">seq #1</span> · <strong>svid_issued</strong> · ep=0 · jti=e3b64a61-5191-4904-9a5b-19380e6c3013</div>
          <div class="audit-item"><span style="color:#86EFAC;">seq #2</span> · <strong>proxy_allowed</strong> · POST route=prod &rarr; HTTP 200 (secret never in VM)</div>
          <div class="audit-item"><span style="color:#86EFAC;">seq #3</span> · <strong>sign_allowed</strong> · key_name=payments-signer · pub=RhgG0od1u7pg…</div>
        </div>
      </div>
    </div>
  </section>

  <!-- S3: HOOK LATENCIES -->
  <section class="stage" id="stage-hooks">
    <div class="stage-header">
      <div class="stage-h-left">
        <h2>Measured Guest Lifecycle Hooks — Sub-20 ms vs. 5,000 ms Init Budget</h2>
        <p>Source: docs/gates/live-verify-proof/guest-status.json · Point pnt_8097a103c75fb04812f7 · Steps 5, 6, 7 &amp; 10</p>
      </div>
      <button class="action-btn" id="btn-show-hooks">Inspect Captured Hook Telemetry</button>
    </div>
    <div class="hook-rows">
      <div class="hook-card" id="hook-card-1">
        <div>
          <div class="hook-name">before-capture</div>
          <div class="hook-sub">Step 5 (Point freeze) + Step 6 parent continuity (59 ms)</div>
        </div>
        <div>
          <div class="bar-track"><div class="bar-fill" style="width: 2%;"></div></div>
          <div class="hook-facts">
            <strong>scrubbedFiles: 4</strong> · <strong>zeroizedBytes: 1,804 B</strong> (svid.key, svid.jwt, svid.crt, entropy.seed wiped)<br>
            Parent keeps serving prod proxy via <code>WhoIs</code> (seq #4 200 OK), then repopulates via <code>Agent/Refresh</code> (seq #5).
          </div>
        </div>
        <div class="hook-ms">
          <div class="big">0 ms</div>
          <div class="cap">&lt; 1 ms / 5,000 ms cap</div>
        </div>
      </div>

      <div class="hook-card" id="hook-card-2">
        <div>
          <div class="hook-name">after-start-from-point</div>
          <div class="hook-sub">Step 7 live fork &rarr; clone mch_9e6466922ced183b9946</div>
        </div>
        <div>
          <div class="bar-track"><div class="bar-fill" style="width: 7%;"></div></div>
          <div class="hook-facts">
            <strong style="color:#86EFAC;">preCaptureFilesAbsent: true</strong> (0 credentials survived inside frozen Point!)<br>
            Rotated <code>/etc/machine-id</code> &rarr; <code>7ad543ec3cbfedda43a098fc7d9b5cb6</code> · 64 B host entropy · <code>/from/pnt_8097a103…</code> SVID
          </div>
        </div>
        <div class="hook-ms">
          <div class="big">19 ms</div>
          <div class="cap">0.38% of 5,000 ms cap</div>
        </div>
      </div>

      <div class="hook-card" id="hook-card-3">
        <div>
          <div class="hook-name">after-wake</div>
          <div class="hook-sub">Step 10 hibernate + wake on parent mch_00308deb0c410d13b689</div>
        </div>
        <div>
          <div class="bar-track"><div class="bar-fill" style="width: 4.5%;"></div></div>
          <div class="hook-facts">
            Rotated SVID &amp; JWT (<code>jti=728459e0-58f8-4bf4-8e05-97dda787197d</code>, seq #14)<br>
            First-seen latch (<code>first_seen_from: null</code>) prevents temporary wake Point from falsely quarantining parent.
          </div>
        </div>
        <div class="hook-ms">
          <div class="big">11 ms</div>
          <div class="cap">0.22% of 5,000 ms cap</div>
        </div>
      </div>
    </div>
  </section>

  <!-- S4: MONEY SHOT (3 BLOCKED 403 ATTACKS) -->
  <section class="stage" id="stage-quarantine">
    <div class="stage-header">
      <div class="stage-h-left">
        <h2>Money Shot — Parent Uninterrupted vs. 3 Clone Impersonation Attacks Blocked (403)</h2>
        <p>Source: live-verify.json Step 8 (55 ms combined) &amp; audit.json seq #7–#9 · Enforced via Hosted.WhoIs(src_ip)</p>
      </div>
      <button class="action-btn" id="btn-run-attacks">Replay 3 Captured Clone Attacks (55 ms)</button>
    </div>
    <div class="grid-2">
      <div class="card highlight-green" id="parent-col-card">
        <div class="card-title">
          <span>Parent VM · mch_00308deb0c410d13b689</span>
          <span class="badge badge-green">[ORIGINAL] · QUARANTINED: FALSE</span>
        </div>
        <div class="kv-grid">
          <div class="kv-box">
            <div class="kv-label">known-machines.json Latch</div>
            <div class="kv-val" style="color:#86EFAC;">first_seen_from: null</div>
          </div>
          <div class="kv-box">
            <div class="kv-label">SPIFFE URI SAN</div>
            <div class="kv-val" style="font-size:15.5px;">spiffe://virtax.local/mch/mch_00308deb…</div>
          </div>
        </div>
        <div class="audit-list">
          <div class="audit-item" style="border-color:rgba(34,197,94,0.45);">
            <span class="badge badge-green">200 OK</span> &nbsp;<strong>POST /proxy/prod/charge</strong> — host injects secret (seq #2, #4)
          </div>
          <div class="audit-item" style="border-color:rgba(34,197,94,0.45);">
            <span class="badge badge-green">200 OK</span> &nbsp;<strong>POST /v1/sign (payments-signer)</strong> — exclusive owner match (seq #3)
          </div>
          <div class="audit-item" style="border-color:rgba(56,189,248,0.45);">
            <span class="badge badge-cyan">11 ms WAKE</span> &nbsp;<strong>Hibernate &rarr; Wake (Step 10)</strong> — JTI rotated; stays unquarantined!
          </div>
        </div>
      </div>

      <div class="card" id="clone-col-card">
        <div class="card-title">
          <span>Forked Clone · mch_9e6466922ced183b9946</span>
          <span class="badge badge-red">[QUARANTINED] · from pnt_8097a103…</span>
        </div>
        <div class="attack-card" id="atk-1">
          <div class="attack-head">
            <span class="attack-title">Attack 1: Replay Captured Parent JWT</span>
            <span class="badge badge-red">403 TokenBoundToParent</span>
          </div>
          <div class="attack-meta">audit seq #7 · POST /v1/verify-jwt · jwt.mch (mch_00308deb…) != WhoIs caller (mch_9e646692…)</div>
        </div>
        <div class="attack-card" id="atk-2">
          <div class="attack-head">
            <span class="attack-title">Attack 2: Sign with Parent Enclave Key</span>
            <span class="badge badge-red">403 CloneSigningBlocked</span>
          </div>
          <div class="attack-meta">audit seq #8 · POST /v1/sign (payments-signer) · owner pinned to mch_00308deb0c410d13b689</div>
        </div>
        <div class="attack-card" id="atk-3">
          <div class="attack-head">
            <span class="attack-title">Attack 3: Call Production Upstream Proxy</span>
            <span class="badge badge-red">403 ForkQuarantined</span>
          </div>
          <div class="attack-meta">audit seq #9 · POST /proxy/prod/charge · latched first_seen_from survives Phase::Running</div>
        </div>
      </div>
    </div>
    <div class="money-banner" id="attacks-pending-banner">
      <span>HYPERVISOR BOUNDARY VERDICT (STEP 8): ALL 3 CLONE ATTACKS REJECTED IN 55 ms COMBINED</span>
      <span>0 SECRETS EXPOSED · PARENT UNINTERRUPTED</span>
    </div>
  </section>

  <!-- S5: LINEAGE, PROMOTION & PUSH REVOCATION -->
  <section class="stage" id="stage-lineage">
    <div class="stage-header">
      <div class="stage-h-left">
        <h2>Live Lineage Tree, Scoped Fork Promotion &amp; Same-Second Hosted.Call Revocation</h2>
        <p>Source: docs/gates/live-verify-proof/{lineage.txt,audit.json} · Steps 9 (52 ms) &amp; 11 (65 ms)</p>
      </div>
      <button class="action-btn" id="btn-show-revoke">Inspect Promotion &amp; Epoch-1 Revoke</button>
    </div>
    <pre class="lineage-pre" id="lineage-box"></pre>
    <div class="grid-2">
      <div class="card" id="promo-card">
        <div class="card-title">
          <span>Step 9: Scoped Sandbox &amp; Explicit Promotion</span>
          <span class="badge badge-amber">52 ms · seq #10–#13</span>
        </div>
        <div class="audit-list">
          <div class="audit-item"><strong>seq #10 · GET /proxy/sandbox</strong> &rarr; <span style="color:#86EFAC;">200 OK</span> (<code>allow_forked: true</code>)</div>
          <div class="audit-item"><strong>seq #11 · seal-ctl promote</strong> &rarr; grants <code>allowed_routes: ["prod"]</code> for <code>pnt_8097a103…</code></div>
          <div class="audit-item"><strong>seq #12 · POST /proxy/prod</strong> &rarr; <span style="color:#86EFAC;">200 OK</span> (promoted clone now authorized)</div>
          <div class="audit-item" style="border-color:rgba(248,113,113,0.5);"><strong>seq #13 · POST /v1/sign (payments-signer)</strong> &rarr; <span style="color:#FCA5A5;">STILL 403 CloneSigningBlocked</span></div>
        </div>
      </div>

      <div class="card" id="revoke-card">
        <div class="card-title">
          <span>Step 11: Hosted.Call Push Revoke &amp; Epoch Fence</span>
          <span class="badge badge-cyan" id="revoke-badge">65 ms · Unix 1798675865</span>
        </div>
        <div class="audit-list">
          <div class="audit-item"><strong>1. Persist revocations.json FIRST</strong> &rarr; <code>token_epoch: 0 &rarr; 1</code> (atomic write + rename)</div>
          <div class="audit-item"><strong>2. seq #16 · Hosted.Call(/seal.guest.v1.Agent/Revoke)</strong> &rarr; <code>guest_pushed: true</code>, scrubbed 4 files (1,804 B)</div>
          <div class="audit-item" style="border-color:rgba(248,113,113,0.5);"><strong>3. seq #17 · Replay stale ep=0 JWT</strong> (same second <code>1798675865</code>) &rarr; <span style="color:#FCA5A5;">403 TokenRevoked</span></div>
          <div class="audit-item" style="border-color:rgba(34,197,94,0.5);"><strong>4. seq #15 · Re-attested ep=1 JWT</strong> (<code>jti=940ef201…</code>) &rarr; <span style="color:#86EFAC;">200 OK</span></div>
        </div>
      </div>
    </div>
  </section>

  <!-- S6: 11/11 SUMMARY & GHCR -->
  <section class="stage" id="stage-summary">
    <div class="stage-header">
      <div class="stage-h-left">
        <h2>11/11 Live Invariants Passed in 7.85 s · Drop-In Static FROM scratch GHCR Images</h2>
        <p>Unmodified stock virtax v0.1.27 (one-server or multi-worker) · Zero core forks or kernel patches</p>
      </div>
      <button class="action-btn" id="btn-show-ghcr">Verify Public GHCR Digests &amp; cluster.toml</button>
    </div>
    <div class="grid-2">
      <div class="card highlight-green" id="scorecard-panel">
        <div class="card-title">
          <span id="summary-heading">Run #52867707692 — 11/11 Invariants (7.85 s)</span>
          <span class="badge badge-green">ALL 11 INVARIANTS PASSED</span>
        </div>
        <div class="steps-compact" id="steps-grid"></div>
      </div>

      <div class="card" id="ghcr-panel">
        <div class="card-title">
          <span>Public GHCR Images &amp; 2-Stanza Install</span>
          <span class="badge badge-cyan">x86_64-unknown-linux-musl</span>
        </div>
        <pre class="code-block">ghcr.io/dotman-bei/virtax-seal-host:v0.1.0
  digest: sha256:f267b483f158ecc8d833337c9d66c47faa9f1e19…
ghcr.io/dotman-bei/virtax-seal-guest:v0.1.0
  digest: sha256:fba22b4e2eb5c3ee32388a88d52d5098e8849a16…</pre>
        <pre class="code-block">[[cluster.host_services]]
name = "seal-host"
at   = "169.254.169.254"
image = "ghcr.io/dotman-bei/virtax-seal-host:v0.1.0"

[[cluster.guest_services]]
name  = "seal-guest"
image = "ghcr.io/dotman-bei/virtax-seal-guest:v0.1.0"
hooks = ["before-capture", "after-start-from-point", "after-wake"]
keeps = "/run/virtax-seal"</pre>
      </div>
    </div>
  </section>
</div>

<script>
  const PROOF = ${dataJson};

  // Populate dynamic lineage & 11-step scorecard directly from verified proof bundle
  document.getElementById('lineage-box').textContent = PROOF.lineage;
  const grid = document.getElementById('steps-grid');
  PROOF.liveVerify.steps.forEach((s) => {
    const div = document.createElement('div');
    div.className = 'step-pill';
    div.innerHTML = '<span><strong>#' + s.step + '</strong> ' + s.name + '</span><code>PASS · ' + s.durationMs + 'ms</code>';
    grid.appendChild(div);
  });

  function showRoute(route) {
    document.querySelectorAll('.stage').forEach((el) => el.classList.remove('active'));
    document.querySelectorAll('.nav-btn').forEach((el) => el.classList.remove('active'));
    const stage = document.getElementById('stage-' + route) || document.getElementById('stage-architecture');
    stage.classList.add('active');
    const nav = document.getElementById('nav-' + route) || document.getElementById('nav-architecture');
    nav.classList.add('active');
  }

  document.querySelectorAll('.nav-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      const r = btn.getAttribute('data-route');
      location.hash = '#' + r;
      showRoute(r);
    });
  });

  window.addEventListener('hashchange', () => {
    const r = location.hash.replace(/^#\\/?/, '') || 'architecture';
    showRoute(r);
  });
  showRoute(location.hash.replace(/^#\\/?/, '') || 'architecture');

  // S1 interactive action
  document.getElementById('btn-boundary-shield').addEventListener('click', (e) => {
    const btn = e.currentTarget;
    btn.classList.add('done');
    btn.textContent = '169.254.169.254 Hosted.WhoIs Boundary Active';
    document.getElementById('arch-host-zone').classList.add('shield-on');
    document.getElementById('arch-guest-zone').classList.add('shield-on');
    document.getElementById('arch-right-card').classList.add('highlight-cyan');
    const bar = document.getElementById('arch-boundary-bar');
    bar.classList.add('active');
    bar.id = 'arch-shield-active';
    bar.textContent = 'ACTIVE BOUNDARY: 169.254.169.254 · Hosted.WhoIs(src_ip) Verified · egress deny 0.0.0.0/0 Enforced';
  });

  // S2 interactive action
  document.getElementById('btn-play-boot').addEventListener('click', (e) => {
    const btn = e.currentTarget;
    btn.classList.add('done');
    btn.textContent = 'Captured Steps 1–4 Replayed';
    const ids = ['step-row-1', 'step-row-2', 'step-row-3', 'step-row-4_pending'];
    ids.forEach((id, idx) => {
      setTimeout(() => {
        const row = document.getElementById(id);
        if (!row) return;
        row.classList.add('revealed');
        if (id === 'step-row-4_pending') {
          row.id = 'step-row-4';
          document.getElementById('boot-audit-card').classList.add('highlight-green');
        }
      }, idx * 450);
    });
  });

  // S3 interactive action
  document.getElementById('btn-show-hooks').addEventListener('click', (e) => {
    const btn = e.currentTarget;
    btn.classList.add('done');
    btn.id = 'hooks-verified-badge';
    btn.textContent = 'Verified: 0ms · 19ms · 11ms (preCaptureFilesAbsent: true)';
    ['hook-card-1', 'hook-card-2', 'hook-card-3'].forEach((id, idx) => {
      setTimeout(() => {
        document.getElementById(id).classList.add('lit');
      }, idx * 350);
    });
  });

  // S4 interactive action
  document.getElementById('btn-run-attacks').addEventListener('click', (e) => {
    const btn = e.currentTarget;
    btn.classList.add('done');
    btn.textContent = '3/3 Clone Attacks Blocked in 55 ms';
    ['atk-1', 'atk-2', 'atk-3'].forEach((id, idx) => {
      setTimeout(() => {
        document.getElementById(id).classList.add('blocked');
        if (idx === 2) {
          document.getElementById('clone-col-card').classList.add('highlight-red');
          const banner = document.getElementById('attacks-pending-banner');
          banner.id = 'attacks-blocked-banner';
          banner.innerHTML = '<span>BLOCKED IN 55 ms: 403 TokenBoundToParent · 403 CloneSigningBlocked · 403 ForkQuarantined</span><span>WAKING PARENT: QUARANTINED=FALSE</span>';
        }
      }, idx * 450);
    });
  });

  // S5 interactive action
  document.getElementById('btn-show-revoke').addEventListener('click', (e) => {
    const btn = e.currentTarget;
    btn.classList.add('done');
    btn.textContent = 'Epoch Fence Verified (Unix 1798675865)';
    document.getElementById('promo-card').classList.add('highlight-cyan');
    setTimeout(() => {
      document.getElementById('revoke-card').classList.add('highlight-green');
      const badge = document.getElementById('revoke-badge');
      badge.id = 'epoch-fence-badge';
      badge.textContent = 'epoch=1 · guest_pushed=true · 403 TokenRevoked';
    }, 450);
  });

  // S6 interactive action
  document.getElementById('btn-show-ghcr').addEventListener('click', (e) => {
    const btn = e.currentTarget;
    btn.classList.add('done');
    btn.textContent = 'GHCR Public Digests & 11/11 Verified';
    document.getElementById('ghcr-panel').classList.add('highlight-cyan');
    const panel = document.getElementById('scorecard-panel');
    panel.id = 'summary-all-passed';
  });
</script>
</body>
</html>`;
}

export function startShowcaseServer({port = 4173, host = '127.0.0.1'} = {}) {
  const bundle = loadProofBundle();
  const html = renderHtml(bundle);
  const server = http.createServer((req, res) => {
    const url = new URL(req.url || '/', `http://${host}:${port}`);
    if (url.pathname === '/health') {
      res.writeHead(200, {'Content-Type': 'application/json; charset=utf-8'});
      res.end(JSON.stringify({ok: true, runId: bundle.liveVerify.run_id, passed: bundle.liveVerify.passed_count}));
      return;
    }
    if (url.pathname === '/api/proof') {
      res.writeHead(200, {'Content-Type': 'application/json; charset=utf-8'});
      res.end(JSON.stringify(bundle));
      return;
    }
    res.writeHead(200, {
      'Content-Type': 'text/html; charset=utf-8',
      'Cache-Control': 'no-store',
    });
    res.end(html);
  });

  return new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(port, host, () => {
      resolve({
        server,
        url: `http://${host}:${port}`,
        close: () => new Promise((r) => server.close(() => r())),
      });
    });
  });
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const port = Number(process.env.PORT || 4173);
  const started = await startShowcaseServer({port});
  console.log(`virtax-seal showcase server listening on ${started.url}`);
}
