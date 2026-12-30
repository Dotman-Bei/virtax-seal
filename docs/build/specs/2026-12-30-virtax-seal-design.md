# `virtax-seal` — System Design Specification

- **Date:** 2026-12-30
- **Project:** `virtax-seal` (`Dotman-Bei/virtax-seal`)
- **Event:** virtax Holiday Hackathon (`21 Dec 2026 – 2 Jan 2027 23:59 CET`, single open `$15,000` engineering challenge)
- **Target Platform:** Unmodified stock **`virtax v0.1.27`** (`one-server` single-node or multi-worker Linux kernel `>= 6.17` GCC + `CONFIG_MAPPING_DIRTY_HELPERS` + `/dev/kvm`)
- **Source Brief:** [`docs/idea-forge/2026-12-30-virtax-seal-brief.md`](../../idea-forge/2026-12-30-virtax-seal-brief.md)
- **Resource Pack:** [`docs/resources/2026-12-30-virtax-holiday-hackathon/INDEX.md`](../../resources/2026-12-30-virtax-holiday-hackathon/INDEX.md)
- **Frontend Contract:** *None (omitted intentionally — pure systems/CLI entry; Step 1.5 `frontend-taste` is skipped).*

---

## 1. Problem & Goals

When a Virtax microVM is captured into a `Point` and forked into a clone in ~90 ms, its RAM and disk copy verbatim. Any API keys, signing keys, or bearer tokens held in guest memory leak permanently into `Point` snapshots and every fork. Meanwhile, forked clones wake up with duplicate `/etc/machine-id`, identical userspace PRNG state, and the ability to impersonate their parent VM (replaying parent JWTs, double-signing with exclusive keys, or hitting production upstream APIs).

**`virtax-seal`** solves this natively on unmodified stock `virtax v0.1.27` by combining:
1. A static `musl` Rust **host service** (`seal-host`, `[[cluster.host_services]]` at `169.254.169.254`) that authenticates every VM request at the hypervisor boundary via `virtax.cluster.Hosted/WhoIs(src_ip)`, mints short-lived SPIFFE X.509 SVIDs and epoch-bound Ed25519 JWTs, proxies outbound requests while injecting upstream secrets solely on the host side from Virtax `SecretStore`, guards non-exportable per-machine Ed25519 enclave signing keys against forked clones, and pushes live guest revocations over `virtax.cluster.Hosted/Call`.
2. A static `musl` Rust **guest service** (`seal-guest`, `[[cluster.guest_services]]`) executing all three Virtax lifecycle hooks (`before-capture`, `after-start-from-point`, `after-wake`) in `< 100 ms` to guarantee zero credentials in frozen `Point`s, rotate `/etc/machine-id`, stir fresh host entropy into `/dev/urandom` + `/run/virtax-seal/entropy.seed`, and refresh identities on fork and wake.
3. A TypeScript (`virtax@0.1.27`, Node 22) **operator CLI & live verifier** (`seal-ctl`, `seal-verify`, plus deterministic `mock-upstream` bound to `127.0.0.1:9500`) that inspects fork lineage and audit events, promotes vetted forks, triggers live revocations, and reproducibly proves the entire end-to-end security money shot.

### Explicit Non-Goals
- No forks or kernel patches to `boxd-sh/virtax` core.
- No multi-worker-only requirements (`one-server` must run 100% of features and demos).
- No Python/Go/.NET SDKs, no cloud installers, no AI agent sandbox wrappers, no Postgres branching wrappers.
- No full enterprise Vault/HSM replacement, no `efi` guest-service support (note: `efi` VMs can still call `seal-host` over `169.254.169.254`, though they run no `virtax-init` guest services), and no web/marketing UI.

---

## 2. Architecture Overview & Subsystem Decomposition

```text
                    +---------------------------------------------------+
                    |        Operator Host / Laptop (seal-ops)          |
                    |   seal-ctl  |  seal-verify  |  vx / Control API   |
                    +------+-------------------+----------------+-------+
                           | gRPC :7400        | Bearer Auth    |
                           | (Cluster/Events,  | HTTP :9400     |
                           |  Inside/Call,     | (SSH tunnel /  |
                           |  Machine/Point)   |  127.0.0.1)    |
                           v                   v                |
+-------------------------------------------------------------------------+
|                    Virtax Worker (Host Netns, Linux >= 6.17)            |
|                                                                         |
|  +-----------------------+    UDS (--worker)   +---------------------+  |
|  |     virtax-worker     |<===================>|      seal-host      |  |
|  |  virtax.cluster.Hosted|  WhoIs(src_ip)      |  (169.254.169.254)  |  |
|  |  - WhoIs -> Placed    |  Call(mch,svc,rpc)  |  :80   Identity/Sign|  |
|  |  - Call  -> Guest RPC |                     |  :8080 Secret Proxy |  |
|  +-----------+-----------+                     |  :9400 Admin API    |  |
|              | eBPF L3 + virtio/init           +----+-----------+----+  |
|              | (egress deny 0.0.0.0/0 NEVER         |           |       |
|              |  blocks 169.254.169.254)             | HTTP      | FS    |
|     +--------+-----------------------+              v           v       |
|     |                                |       +------------+ +---------+ |
|     v                                v       |mock-upstream| |$VIRTAX_ | |
|  +------------------------+  +------------+  |127.0.0.1:  | |DATA     | |
|  | Parent VM (mch_parent) |  | Clone VM   |  |9500 (host  | |(atomic  | |
|  | egress deny 0.0.0.0/0  |  | from: pnt_ |  |netns only) | |JSON +   | |
|  | 0 secrets in env/disk  |  | quarantined|  +------------+ |audit    | |
|  |  +------------------+  |  |  +------+  |                 |.jsonl)  | |
|  |  | seal-guest (UDS) |  |  |  |seal- |  |                 +---------+ |
|  |  | /run/virtax-seal |  |  |  |guest |  |                             |
|  |  +------------------+  |  |  +------+  |                             |
|  +------------------------+  +------------+                             |
+-------------------------------------------------------------------------+
```

### Four Independent Subsystems
1. **`seal-core` (`crates/seal-core`)** — Rust library crate holding wire-exact protobuf definitions (`virtax.cluster.Hosted`, `virtax.init.Guest`, `seal.guest.v1.Agent`), deterministic Ed25519 Root CA & HKDF-SHA256 enclave key derivation, X.509 SPIFFE SVID & epoch-bound JWT crypto, fork-quarantine policy engine, structured error codes, and wire-accurate Unix-domain-socket mock `Hosted`/`Guest` harnesses for millisecond local TDD.
2. **`seal-host` (`crates/seal-host`)** — Static `x86_64-unknown-linux-musl` Rust binary implementing `[[cluster.host_services]]` (`:80` Identity/Enclave API, `:8080` Secretless Credential-Injecting Proxy, optional `127.0.0.1:9400` Bearer-authenticated Admin API, `$VIRTAX_DATA` atomic state persistence, and `Hosted.WhoIs`/`Hosted.Call` integration).
3. **`seal-guest` (`crates/seal-guest`)** — Static `x86_64-unknown-linux-musl` Rust binary implementing `[[cluster.guest_services]]` (`virtax.init.Guest` + `seal.guest.v1.Agent` on the final-arg Unix socket, executing `before-capture`, `after-start-from-point`, and `after-wake` hooks in `< 100 ms`).
4. **`seal-ops` (`packages/mock-upstream`, `packages/seal-ctl`, `packages/seal-verify`, `deploy/`, `README.md`)** — TypeScript (`Node 22`, `virtax@0.1.27` + `virtax/testing`) mock upstream API (`127.0.0.1:9500`), operator CLI, automated end-to-end live verifier, `FROM scratch` multi-stage OCI Dockerfiles + `cluster.toml` bundle, human-gated live cluster/GHCR/submission tasks, and schema-locked `README.md`.

---

## 3. Exact Wire Protocols & Protobuf Contracts

All Virtax proto field numbers match `boxd-sh/virtax` `v0.1.27` verbatim. Proto3 safely skips unreferenced `Placed` fields on the wire while keeping full compatibility with stock `virtax-worker`.

### 3.1 `crates/seal-core/proto/virtax/cluster/hosted.proto`
```protobuf
syntax = "proto3";
package virtax.cluster;

service Hosted {
  rpc WhoIs(WhoIsRequest) returns (Placed);
  rpc Call(stream HostedCallRequest) returns (stream HostedChunk);
}

message WhoIsRequest {
  string address = 1;
}

message Placed {
  string id = 1;
  optional string on = 7;
  int32 phase = 8;
  string name = 10;
  map<string, string> labels = 11;
  repeated string tags = 12;
  optional string from = 14;
}

message HostedCallStart {
  string machine = 1;
  string service = 2;
  string method = 3;
}

message HostedChunk {
  bytes bytes = 1;
}

message HostedCallRequest {
  oneof request {
    HostedCallStart start = 1;
    HostedChunk chunk = 2;
  }
}
```
- **Method path rule for `Hosted.Call`:** `HostedCallStart.method` uses a leading slash matching gRPC HTTP/2 path format: `"/seal.guest.v1.Agent/Revoke"`, `"/seal.guest.v1.Agent/Status"`, `"/seal.guest.v1.Agent/Refresh"`.
- **Wire chunk framing (`Hosted.Call`):** `HostedChunk.bytes` carries **raw prost-encoded protobuf message bytes** (no 5-byte gRPC length-prefixed frame header, matching stock `virtax-worker v0.1.27` and `plugins/try`). To make a unary guest call, `seal-host` sends one `HostedCallStart`, then one `HostedChunk` containing `request.encode_to_vec()`, then half-closes the client stream; it concatenates all returned `HostedChunk.bytes` chunks and decodes the response protobuf (`RevokeResponse::decode`).

### 3.2 `crates/seal-core/proto/virtax/init/guest.proto`
```protobuf
syntax = "proto3";
package virtax.init;

service Guest {
  rpc Configure(ConfigureRequest) returns (ConfigureAnswer);
  rpc Hook(HookRequest) returns (HookAnswer);
}

enum Why {
  WHY_STARTED = 0;
  WHY_CONFIG_CHANGED = 1;
}

enum Hook {
  HOOK_BEFORE_CAPTURE = 0;
  HOOK_AFTER_START_FROM_POINT = 1;
  HOOK_AFTER_WAKE = 2;
}

message ConfigureRequest {
  string config = 1;
  string machine = 2;
  Why why = 3;
}

message ConfigureAnswer {
  bool configured = 1;
}

message HookRequest {
  Hook moment = 1;
}

message HookAnswer {
  bool done = 1;
}
```

### 3.3 `crates/seal-core/proto/seal/guest/v1/agent.proto`
```protobuf
syntax = "proto3";
package seal.guest.v1;

service Agent {
  rpc Status(StatusRequest) returns (StatusResponse);
  rpc Revoke(RevokeRequest) returns (RevokeResponse);
  rpc Refresh(RefreshRequest) returns (RefreshResponse);
}

message StatusRequest {}

message HookRecord {
  string moment = 1;
  uint64 at_unix = 2;
  uint64 duration_ms = 3;
  uint32 scrubbed_files = 4;
  uint64 zeroized_bytes = 5;
  bool pre_capture_files_absent = 6;
  string note = 7;
}

message StatusResponse {
  string machine_id = 1;
  string machine_id_file = 2;
  string spiffe_id = 3;
  bool svid_present = 4;
  uint64 svid_expires_unix = 5;
  uint64 token_epoch = 6;
  uint32 entropy_reseeded_count = 7;
  uint32 revoked_count = 8;
  repeated HookRecord hook_history = 9;
}

message RevokeRequest {
  string reason = 1;
  bool re_attest = 2;
}

message RevokeResponse {
  uint32 scrubbed_files = 1;
  uint64 zeroized_bytes = 2;
  bool re_attested = 3;
  string new_spiffe_id = 4;
  uint64 new_token_epoch = 5;
  uint64 duration_ms = 6;
}

message RefreshRequest {
  string reason = 1;
}

message RefreshResponse {
  string spiffe_id = 1;
  uint64 svid_expires_unix = 2;
  uint64 token_epoch = 3;
  uint64 duration_ms = 4;
}
```

---

## 4. Cryptographic & Identity Model (`seal-core`)

### 4.1 Master Seed & Memory Safety
- `SEAL_CA_SEED` is provided exclusively to `seal-host` via Virtax `SecretStore` (`[[cluster.host_services]].variables`). Accepted formats: 64-char hex or base64 encoding 32 bytes. Parsed into `Zeroizing<[u8; 32]>`.
- **Virtax sandbox constraint:** `virtax-worker` caps host service `RLIMIT_MEMLOCK` at `8 MiB`. `seal-host` MUST NOT call `mlockall`; it uses `zeroize::Zeroizing` in normal heap memory so sensitive key material is wiped on drop.
- **Zero private keys on disk:** Root CA key and per-machine enclave keys are derived on demand via HKDF-SHA256 from `SEAL_CA_SEED`:
  - Root CA Ed25519 signing seed: `HKDF-SHA256(ikm = SEAL_CA_SEED, salt = "virtax-seal:v1:ca", info = trust_domain)`
  - Per-machine Enclave Ed25519 signing seed: `HKDF-SHA256(ikm = SEAL_CA_SEED, salt = "virtax-seal:v1:enclave", info = "<owner_machine_id>\0<key_name>")`
- Because derivation includes `owner_machine_id` AND `$VIRTAX_DATA/enclave-owners.json` binds `key_name -> owner_machine_id`, keys survive `seal-host` restarts cleanly with zero private key bytes ever written to `$VIRTAX_DATA`.

### 4.2 SPIFFE X.509 SVIDs
- Generated using `rcgen` with Ed25519 leaf keypair signed by the derived Root CA (`Ed25519`), default TTL `300s` (configurable via `config.svid_ttl_seconds`).
- **SPIFFE URI SAN format:**
  - Fresh (non-forked) machine (`placed.from == None`): `spiffe://<trust_domain>/mch/<placed.id>`
  - Forked machine (`placed.from == Some(pnt)`): `spiffe://<trust_domain>/mch/<placed.id>/from/<pnt>`
- X.509 leaf extensions: `BasicConstraints(CA=false)`, `KeyUsage(DigitalSignature)`, `ExtendedKeyUsage(ClientAuth, ServerAuth)`, `SubjectAlternativeName(URI(spiffe_id))`.

### 4.3 Epoch-Bound Ed25519 Identity JWTs & Key Encodings
- **Key & signature encodings:**
  - `<ca_kid>`: lowercase hex of the first 8 bytes (16 hex characters) of `SHA-256(root_ca_ed25519_public_key_32_bytes)`.
  - `public_key_b64`: standard padded Base64 (`STANDARD`) of raw 32-byte Ed25519 verifying key.
  - `signature_b64`: standard padded Base64 (`STANDARD`) of raw 64-byte Ed25519 signature.
  - `payload_b64` / `entropy_b64`: standard padded Base64 (`STANDARD`) of raw payload / 64-byte entropy bytes.
  - Compact JWS segments use unpadded Base64URL (`URL_SAFE_NO_PAD`).
- Compact JWS (`base64url(header).base64url(payload).base64url(ed25519_sig)`), header `{"alg":"EdDSA","typ":"JWT","kid":"<ca_kid>"}`.
- Claims payload:
  ```json
  {
    "iss": "spiffe://virtax.local",
    "sub": "spiffe://virtax.local/mch/mch_abc/from/pnt_123",
    "mch": "mch_abc",
    "from": "pnt_123",
    "quarantined": true,
    "ep": 0,
    "iat": 1798640000,
    "exp": 1798640300,
    "jti": "uuid-v4",
    "caller_ip": "10.64.0.4"
  }
  ```
- **Monotonic Per-Machine `token_epoch` (`ep: u64`):**
  - Stored in `$VIRTAX_DATA/revocations.json` as `{ "<machine_id>": <u64> }` (absent machine defaults to epoch `0`).
  - Every `POST /v1/svid` embeds the machine's current epoch `ep`.
  - Every `POST /admin/revoke` atomically increments `revocations[machine_id] += 1` and persists `revocations.json` FIRST.
  - Verification checks strictly in order: (0) `Hosted.WhoIs(src_ip)` (`403 UnknownMachine` if absent), (1) valid JWS structure & Ed25519 signature under Root CA public key (`401 InvalidToken`), (2) `now < exp` (`401 TokenExpired`), (3) **`jwt.mch == caller.id`** (`403 TokenBoundToParent`), (4) **`jwt.ep >= current_epoch(jwt.mch)`** (`403 TokenRevoked`).
  - Eliminates all same-second revocation/re-attestation race conditions and clock-skew ambiguity.

---

## 5. Fork-Aware Policy Engine (`seal-core` + `seal-host`)

### 5.1 Policy Inputs & First-Seen Fork Latching (`known-machines.json`)
**Verified `virtax v0.1.27` lifecycle nuance (`cluster/src/apply.rs` + `worker/bin/src/work.rs` + `worker/bin/src/services/hooks.rs`):**
1. While a forked VM executes `HOOK_AFTER_START_FROM_POINT`, `virtax-worker` holds `Transition { to: Phase::Running }` (`holds = true`), so `Hosted.WhoIs(src_ip)` returns `Placed.from = Some(point_id)`. Once the hook returns and the VM enters `Phase::Running`, Virtax clears `Placed.from = None`.
2. Conversely, when an **original** (non-forked) VM hibernates and wakes (`HOOK_AFTER_WAKE`), Virtax temporarily sets `Placed.from = Some(hibernation_point_id)` (`Kept::ForTheMachineAlone`) until the wake transition finishes.

To enforce fork quarantine permanently across both transitions without falsely quarantining a waking parent, `seal-host` maintains `$VIRTAX_DATA/known-machines.json` (`Record<machine_id, { machine_id, first_seen_from: string | null, first_seen_at_unix: u64 }>`):
- **First observation of `placed.id`:** If `placed.id` is not yet in `known-machines.json`, `seal-host` atomically inserts `{ machine_id: placed.id, first_seen_from: placed.from.clone(), first_seen_at_unix: now }`.
  - A fresh parent boots with `placed.from == None` -> latched as `first_seen_from: null` (later hibernate/wake calls with temporary `placed.from = Some(hib_pnt)` NEVER overwrite `first_seen_from`, so a waking parent is never quarantined!).
  - A forked clone calls `seal-host` (`GET /v1/entropy`, `POST /v1/svid`) during `HOOK_AFTER_START_FROM_POINT` while `virtax-worker` holds `Phase::Running` -> `placed.from == Some(pnt_id)` -> latched permanently as `first_seen_from: Some(pnt_id)`, surviving both the `Phase::Running` clear and `seal-host` restarts!
  - Defense-in-depth monotonic hook hint: if `POST /v1/svid` includes `{ "hook_moment": "after-start-from-point" }` on a machine not yet latched as non-forked and `placed.from` already cleared (e.g., after a slow hook), `seal-host` latches `first_seen_from = Some("hook-detected")` (a guest can only tighten into quarantine, never clear an existing `first_seen_from`).
- **Effective fork state:**
  - `effective_from = known_machines[placed.id].first_seen_from`
  - `is_forked = effective_from.is_some()`
  - `is_promoted` is `true` iff `is_forked` AND **either**:
    1. `$VIRTAX_DATA/promotions.json` contains an entry for `placed.id` whose `from_point == effective_from.unwrap()`, **OR**
    2. `placed.labels.get("seal.promote") == effective_from.as_deref()` (live `WhoIs` label sync via `vx machine update --label seal.promote=<pnt_id>`!).
  - `quarantined = is_forked && !is_promoted`
- Note: Anti-clone enclave signing (`CloneSigningBlocked`, comparing `owner_machine_id != placed.id`) and parent JWT replay blocking (`TokenBoundToParent`, comparing `jwt.mch != placed.id`) hold unconditionally even without `effective_from`.

### 5.2 Proxy Route Policy (`config.proxy_routes[]`)
Each route in `seal-host` config JSON:
```json
{
  "name": "prod",
  "upstream": "http://127.0.0.1:9500/prod",
  "secret_env": "UPSTREAM_PROD_API_KEY",
  "header_name": "Authorization",
  "header_prefix": "Bearer ",
  "required_labels": { "env": "prod" },
  "allow_forked": false
}
```
Evaluation order on `ANY /proxy/<route_name>/<rest...>`:
1. `Hosted.WhoIs(src_ip)` -> if missing, **`403 UnknownMachine`**.
2. Lookup `<route_name>` -> if missing, **`404 RouteNotFound`**.
3. Check `required_labels`: every `(k, v)` must exist on `placed.labels` -> else **`403 MissingLabel`**.
4. Fork check: if `is_forked && !route.allow_forked`:
   - If promoted via `promotions.json`, allow iff `promotion.allowed_routes` contains `"*"` or `route.name`.
   - Else if promoted via `placed.labels["seal.promote"] == placed.from`, allow iff `placed.labels.get("seal.routes")` (comma-separated, defaulting to `"*"` if omitted) allows `route.name`.
   - Otherwise reject with **`403 ForkQuarantined`**.
5. Strip incoming guest headers matching `route.header_name` (case-insensitive) plus `Authorization`, `Proxy-Authorization`, `X-Virtax-Seal-*`.
6. Resolve real secret from `std::env::var(&route.secret_env)` -> if unset, **`503 SecretUnavailable`** (never leak env var value).
7. Inject `<route.header_name>: <route.header_prefix><secret>` and attestation headers:
   - `X-Virtax-Seal-Machine: <placed.id>`
   - `X-Virtax-Seal-Spiffe: <spiffe_id>`
   - `X-Virtax-Seal-Forked: <true|false>`
   - `X-Virtax-Seal-Promoted: <true|false>`
8. Forward via `reqwest` (`rustls` + `webpki-roots`, supports both `http://` and `https://` upstreams inside `FROM scratch`), preserving HTTP method, raw request body bytes, `Content-Type`, `Accept`, safe non-secret request headers, and raw query string verbatim. Target URL normalization: trim trailing `/` from `route.upstream`, strip leading `/` from `<path...>`, join with `/` iff `<path...>` is non-empty, and append `?raw_query` iff present. Upstream transport failure returns `502 UpstreamError`.
9. **Response leak guard:** strip any response header matching `route.header_name`, `Authorization`, `Proxy-Authorization`, and redact the raw secret byte sequence if an upstream ever echoes it in a response header.
10. Append structured audit event (`proxy_allowed` / `proxy_blocked`) to `$VIRTAX_DATA/audit.jsonl`.

### 5.3 Anti-Clone Enclave Signing Policy (`/v1/enclave/keys`, `/v1/sign`)
- **`POST /v1/enclave/keys`** (`{ "key_name": "payments-signer", "exclusive": true }`):
  - `WhoIs(src_ip)` -> `403 UnknownMachine` if unknown.
  - If `quarantined` and `exclusive == true`: **`403 ForkQuarantined`**.
  - If `key_name` already exists in `enclave-owners.json`:
    - If `owner_machine_id == placed.id`: return `200 OK` idempotently with `{ key_name, owner_machine_id, public_key_b64, exclusive }`.
    - If `owner_machine_id != placed.id`: **`403 CloneSigningBlocked`**.
  - Otherwise persist ownership atomically in `$VIRTAX_DATA/enclave-owners.json` and return `201 Created` with `{ key_name, owner_machine_id, public_key_b64, exclusive }`.
- **`POST /v1/sign`** (`{ "key_name": "payments-signer", "payload_b64": "..." }`):
  - `WhoIs(src_ip)` -> `403 UnknownMachine` if unknown.
  - Lookup `key_name` in `enclave-owners.json` -> `404 KeyNotFound` if missing.
  - **Anti-clone check:** if `entry.owner_machine_id != placed.id` -> **`403 CloneSigningBlocked`** (response body includes `{ error: "CloneSigningBlocked", key_name, owner_machine_id, caller_machine_id, from_point }`; appends `sign_blocked` audit entry).
  - If `entry.exclusive && quarantined` -> **`403 ForkQuarantined`**.
  - Derive signing key in `Zeroizing`, sign decoded payload bytes, drop key, append `sign_allowed` audit entry, return `200 OK` with `{ key_name, public_key_b64, signature_b64, signed_by_machine_id, spiffe_id }`.

### 5.4 Canonical Error-Code Table (All 14 Codes)
Every error response from `seal-host` returns `Content-Type: application/json` with `{ "error": "<code>", "message": "<detail>", ...optional context fields }`:

| HTTP Status | `error` Code | Trigger |
|---|---|---|
| `400` | `BadRequest` | Malformed JSON, invalid Base64, empty `key_name`, or empty `allowed_routes` on `/admin/promote` |
| `401` | `Unauthorized` | Missing or invalid `Authorization: Bearer <SEAL_ADMIN_TOKEN>` on `/admin/*` |
| `401` | `InvalidToken` | Malformed JWS or invalid Ed25519 signature on `/v1/verify-jwt` |
| `401` | `TokenExpired` | Valid signature but `now >= jwt.exp` on `/v1/verify-jwt` |
| `403` | `UnknownMachine` | `Hosted.WhoIs(src_ip)` returned missing/not-found |
| `403` | `MissingLabel` | Caller `Placed.labels` missing one or more route `required_labels` |
| `403` | `ForkQuarantined` | Forked VM (`Placed.from.is_some()`) not promoted for route or exclusive enclave key |
| `403` | `CloneSigningBlocked` | Caller `placed.id != enclave_owner.owner_machine_id` on `/v1/sign` or `/v1/enclave/keys` |
| `403` | `TokenBoundToParent` | `jwt.mch != caller.id` (forked clone replaying parent JWT) |
| `403` | `TokenRevoked` | `jwt.ep < current_epoch(jwt.mch)` (stale token epoch after revocation) |
| `404` | `RouteNotFound` | Unknown `<route_name>` on `/proxy/<route_name>/...` |
| `404` | `KeyNotFound` | Unknown `key_name` on `/v1/sign` |
| `502` | `UpstreamError` | Upstream TCP/TLS/timeout failure during proxy forward |
| `503` | `SecretUnavailable` | Configured `route.secret_env` is unset or empty in `seal-host` environment |

---

## 6. `seal-host` Runtime Specification (`crates/seal-host`)

### 6.1 CLI Flags, Config JSON & Env Vars
- **CLI flags (exact Virtax worker invocation):** `--listen=<ipv4> --config=<path> --worker=<unix-socket>` (optional override flags `--identity-port`, `--proxy-port`, `--admin-listen` default to values in config JSON).
- **Config JSON schema (`[[cluster.host_services]].config`):**
  ```json
  {
    "trust_domain": "virtax.local",
    "svid_ttl_seconds": 300,
    "identity_port": 80,
    "proxy_port": 8080,
    "admin_listen": "127.0.0.1:9400",
    "guest_service_name": "seal-guest",
    "proxy_routes": [
      {
        "name": "prod",
        "upstream": "http://127.0.0.1:9500/prod",
        "secret_env": "UPSTREAM_PROD_API_KEY",
        "header_name": "Authorization",
        "header_prefix": "Bearer ",
        "required_labels": { "env": "prod" },
        "allow_forked": false
      },
      {
        "name": "sandbox",
        "upstream": "http://127.0.0.1:9500/sandbox",
        "secret_env": "UPSTREAM_SANDBOX_API_KEY",
        "header_name": "Authorization",
        "header_prefix": "Bearer ",
        "required_labels": {},
        "allow_forked": true
      }
    ]
  }
  ```
- **Environment variables (names only; values supplied via Virtax `SecretStore`):**
  - `VIRTAX_DATA` (default `/var/lib/virtax/services/host/seal-host/data`)
  - `VIRTAX_NODE` (default `"unknown-node"`)
  - `SEAL_CA_SEED` (required, 32-byte hex or base64)
  - `SEAL_ADMIN_TOKEN` (required when `admin_listen` is configured and non-empty; **fail-fast startup rule:** if `admin_listen` is set and `SEAL_ADMIN_TOKEN` is missing or empty, `seal-host` MUST exit non-zero immediately rather than binding an unauthenticated admin listener; verified via constant-time `subtle::ConstantTimeEq`)
  - Route secret vars referenced by `proxy_routes[].secret_env` (e.g., `UPSTREAM_PROD_API_KEY`, `UPSTREAM_SANDBOX_API_KEY`).

### 6.2 HTTP Surface & Exact JSON Contracts
- **Identity & Enclave Listener (`<listen>:<identity_port>`, default `169.254.169.254:80`):**
  - `GET /v1/health` *(no `WhoIs`)* -> `200 { ok: true, trust_domain, ca_kid, node }`
  - `GET /v1/ca/bundle` *(no `WhoIs`)* -> `200 { trust_domain, ca_kid, ca_cert_pem, ca_public_key_b64 }`
  - `GET /v1/identity` *(`WhoIs`)* -> `200 { machine_id, name, node, labels, tags, from_point, spiffe_id, is_forked, is_promoted, quarantined, token_epoch, allowed_routes }`
  - `POST /v1/svid` *(`WhoIs`; empty body or `{ hook_moment?: string }`)* -> `200 { spiffe_id, machine_id, from_point, quarantined, token_epoch, expires_at_unix, jti, cert_pem, ca_cert_pem, private_key_pem, jwt }`
  - `POST /v1/verify-jwt` *(`WhoIs` first; body `{ token }`)* -> `200 { valid: true, machine_id, spiffe_id, from_point, quarantined, token_epoch, jti, expires_at_unix }`
  - `GET /v1/entropy` *(`WhoIs`)* -> `200 { entropy_b64, bytes: 64 }`
  - `POST /v1/enclave/keys` *(`WhoIs`; body `{ key_name, exclusive?: true }`)* -> `201` (new) or `200` (existing same owner) `{ key_name, owner_machine_id, public_key_b64, exclusive, created_at_unix }`
  - `POST /v1/sign` *(`WhoIs`; body `{ key_name, payload_b64 }`)* -> `200 { key_name, public_key_b64, signature_b64, signed_by_machine_id, spiffe_id }`
- **Secretless Proxy Listener (`<listen>:<proxy_port>`, default `169.254.169.254:8080`):**
  - `ANY /proxy/<route_name>/<path...>` *(`WhoIs`)* -> forwards upstream with host-injected secret & attestation headers, returning upstream status + filtered headers + body.
- **Admin Listener (`<admin_listen>`, default `127.0.0.1:9400`, constant-time `Authorization: Bearer <SEAL_ADMIN_TOKEN>` required on all `/admin/*` except `/admin/health`):**
  - `GET /admin/health` *(no auth)* -> `200 { ok: true, trust_domain, ca_kid, node, enclave_key_count, promotion_count, revocation_count, audit_count }`
  - `GET /admin/state` -> `200 { node, trust_domain, ca_kid, known_machines, enclave_keys, promotions, revocations, routes }` (`routes` omits all secret values, showing `secret_env` name only)
  - `GET /admin/audit?since_seq=<u64>&limit=<usize>` *(defaults `since_seq=0`, `limit=100`, max `1000`)* -> `200 { events: AuditEvent[], next_seq: u64 }`. `seq` is **1-based**; returns events with strict `event.seq > since_seq`; `next_seq` is the last returned event's `seq` (or `since_seq` if empty).
  - `POST /admin/promote` (`{ machine_id, from_point, allowed_routes: string[], reason?: string }`; empty `allowed_routes` returns `400 BadRequest`) -> persists `$VIRTAX_DATA/promotions.json`, emits `promoted` audit event, returns `200` with the saved `PromotionRecord`.
  - `POST /admin/revoke` (`{ machine_id, reason?: "operator_revoke", re_attest?: true }`):
    1. **ALWAYS persists incremented `token_epoch` in `$VIRTAX_DATA/revocations.json` FIRST** (atomic write + rename).
    2. Attempts `Hosted.Call(machine_id, config.guest_service_name, "/seal.guest.v1.Agent/Revoke", RevokeRequest { reason, re_attest })` with a `4 s` timeout.
    3. On `Hosted.Call` success -> appends `revoked` audit event (`guest_pushed: true`) and returns `200 OK` with `{ machine_id, new_token_epoch, guest_pushed: true, guest_result: { scrubbed_files, zeroized_bytes, re_attested, new_spiffe_id, new_token_epoch, duration_ms }, reason: null, detail: null }`.
    4. On `Hosted.Call` non-local / hibernated / unavailable error (`NOT_FOUND`, `UNAVAILABLE`, `DEADLINE_EXCEEDED`, `FAILED_PRECONDITION`, etc.) -> **never fails or reverts the persisted epoch**; appends `revoked` audit event (`guest_pushed: false`) and returns `200 OK` with `{ machine_id, new_token_epoch, guest_pushed: false, guest_result: null, reason: "machine_not_local_or_hibernated", detail }`.

### 6.3 `$VIRTAX_DATA` Atomic Persistence & File Schemas
All mutable JSON files write to `<name>.tmp.<pid>.<seq>`, `sync_all()`, and atomically `rename()` into place:
- `known-machines.json`: `Record<machine_id, { machine_id, first_seen_from: string | null, first_seen_at_unix: u64 }>` (latches fork lineage on first observation during `HOOK_AFTER_START_FROM_POINT` and protects waking original VMs from false quarantine)
- `enclave-owners.json`: `Record<key_name, { key_name, owner_machine_id, public_key_b64, exclusive, created_at_unix }>`
- `promotions.json`: `Record<machine_id, { machine_id, from_point, allowed_routes, promoted_at_unix, reason }>`
- `revocations.json`: `Record<machine_id, u64>` (monotonic `token_epoch`, default `0` if absent)
- `audit.jsonl`: newline-delimited JSON of `AuditEvent = { seq: u64 (1-based), at_unix: u64, node: string, kind: "svid_issued"|"proxy_allowed"|"proxy_blocked"|"sign_allowed"|"sign_blocked"|"jwt_verify_blocked"|"promoted"|"revoked", machine_id: string|null, from_point: string|null, detail: JsonValue }`, seeded from max existing `seq` on startup.

---

## 7. `seal-guest` Runtime Specification (`crates/seal-guest`)

### 7.1 Startup & Configuration
- Invoked by `virtax-init` as `root` with the Unix socket path as its final CLI argument (`/run/virtax/services/seal-guest.sock`).
- Removes stale socket file if present (`NotFound` ignored), binds `UnixListener`, and serves both `virtax.init.Guest` and `seal.guest.v1.Agent` via `tonic`.
- `Configure.config` JSON schema (all fields optional with production defaults):
  ```json
  {
    "seal_host_url": "http://169.254.169.254:80",
    "run_dir": "/run/virtax-seal",
    "machine_id_path": "/etc/machine-id",
    "urandom_path": "/dev/urandom",
    "http_timeout_ms": 3000
  }
  ```

### 7.2 Files Managed in `run_dir` (`/run/virtax-seal`)
- `svid.crt` (`0644`): X.509 SPIFFE SVID PEM chain (leaf + Root CA).
- `svid.key` (`0600`): Leaf Ed25519 private key PEM.
- `svid.jwt` (`0600`): Compact Ed25519 identity JWT.
- `identity.json` (`0644`): Non-secret identity summary (`machine_id`, `spiffe_id`, `from_point`, `quarantined`, `token_epoch`, `jti`, `expires_at_unix`).
- `entropy.seed` (`0600`): 64 bytes of fresh host CSPRNG entropy fetched on fork for userspace PRNGs.
- `pids.list` (optional, read-only by `seal-guest`): Newline-separated workload PIDs signaled with `SIGHUP` on scrub/rotation.

### 7.3 Exact Hook Semantics & Timing Budget (`< 100 ms` target vs. 5 s init / 10 s worker cap)

1. **`Configure(machine, config, WHY_STARTED)`:**
   - Parses config JSON, stores `machine_id`, ensures `run_dir` (`0755`), fetches initial SVID+JWT via `POST <seal_host_url>/v1/svid` (with `http_timeout_ms`), atomically writes `svid.crt`, `svid.key`, `svid.jwt`, `identity.json`. Returns `configured: true`.
2. **`Configure(machine, config, WHY_CONFIG_CHANGED)`:**
   - Per verified `virtax-init` ordering, this executes **immediately before** `Hook(HOOK_AFTER_START_FROM_POINT)` on a forked VM. Records `machine_id = request.machine`, updates config, returns `configured: true`.
3. **`Hook(HOOK_BEFORE_CAPTURE)`:**
   - Overwrites each existing file in `[svid.key, svid.jwt, svid.crt, entropy.seed]` in-place with zero bytes (`write_all(&zeros)` + `sync_all()`), summing zero-filled byte lengths into `zeroized_bytes`, then unlinks every existing file in `[svid.key, svid.jwt, svid.crt, entropy.seed, identity.json]`, counting removed files in `scrubbed_files`. Missing files (`ErrorKind::NotFound`) are ignored and never treated as errors.
   - Reads optional `pids.list` and sends `SIGHUP` to each valid positive PID (ignoring `ESRCH`/`EPERM`).
   - Appends a `HookRecord` (`moment = "before-capture"`, `scrubbed_files`, `zeroized_bytes`, `duration_ms`) in memory.
   - **Parent continuity invariant (critical):** Virtax has **no `after-capture` hook** on the parent VM. `seal-guest` MUST NEVER spawn a background sleep-timer inside `before-capture` (which could race the VMM freeze and leak credentials into the `Point`). Instead:
     - Because `seal-host`'s proxy (`/proxy/*`) and enclave (`/v1/sign`, `/v1/identity`) authenticate strictly via `Hosted.WhoIs(src_ip)`, the parent VM continues executing secretless proxy and enclave-signing calls uninterrupted even while `/run/virtax-seal/*` is scrubbed.
     - After `point.wait` finishes committing the `Point`, `seal-verify` / `seal-ctl` explicitly calls `seal.guest.v1.Agent/Refresh` on the parent (or a guest app fetches `POST /v1/svid` on demand) to cleanly repopulate `/run/virtax-seal/*`.
4. **`Hook(HOOK_AFTER_START_FROM_POINT)`:**
   - **Step A (Zero-secret `Point` proof):** Before writing anything, evaluates the live boolean `pre_capture_files_absent = !svid_key.exists() && !svid_jwt.exists()` and records that computed value in `HookRecord.pre_capture_files_absent` — proving whether the frozen `Point` held zero credential files in tmpfs.
   - **Step B (Fresh host entropy stir + userspace seed):** Fetches 64 random bytes from `GET <seal_host_url>/v1/entropy` (falling back to local `OsRng` only if host HTTP fails so the hook never stalls). Writes those bytes to `urandom_path` (`/dev/urandom`, best-effort non-fatal) to **stir the pool** (note honestly: Virtax `v0.1.27` already reseeds the guest kernel CRNG on fork; plain writes to `/dev/urandom` stir pool state without claiming to bump kernel entropy credit counters) AND writes them atomically to `<run_dir>/entropy.seed` (`0600`) for userspace PRNGs (OpenSSL/Node/app RNGs). Increments `entropy_reseeded_count`.
   - **Step C (Atomic `/etc/machine-id` rotation):** Generates a fresh 32-lowercase-hex-character ID + `\n` derived from the fresh entropy bytes, writes atomically to `<machine_id_path>.seal-tmp` (`0444`) and renames onto `machine_id_path` (`/etc/machine-id`), fixing Virtax's documented duplicate `machine-id` fork hazard.
   - **Step D (Fork-attributed SVID rotation):** Calls `POST <seal_host_url>/v1/svid` with body `{"hook_moment":"after-start-from-point"}` to obtain the clone's distinct fork-tagged SVID (`spiffe://<trust_domain>/mch/<clone_id>/from/<pnt_id>`) and JWT, writes atomically to `run_dir`, and sends `SIGHUP` to registered PIDs.
5. **`Hook(HOOK_AFTER_WAKE)`:**
   - Calls `POST <seal_host_url>/v1/svid` with `http_timeout_ms`, atomically refreshes `svid.crt`, `svid.key`, `svid.jwt`, `identity.json`, signals registered PIDs, and records wake latency in `hook_history`.
6. **`Agent/Revoke`, `Agent/Refresh`, `Agent/Status`:**
   - `Revoke`: Executes the exact same atomic zeroize + unlink + `SIGHUP` scrub as `before-capture` (ignoring missing files), increments `revoked_count`, and if `re_attest == true`, immediately fetches and writes a fresh SVID+JWT carrying the new `token_epoch`.
   - `Refresh`: Immediately fetches and atomically writes a fresh SVID+JWT from `seal-host` (used on parent after `point.wait` or on operator demand).
   - `Status`: Returns current `machine_id`, contents of `machine_id_path` (trimmed), `spiffe_id`, `svid_present` (computed live from disk as `svid.crt.exists() && svid.key.exists() && svid.jwt.exists()`), `svid_expires_unix`, `token_epoch`, `entropy_reseeded_count`, `revoked_count`, and full `hook_history`.

---

## 8. `seal-ops` — Mock Upstream, CLI, Verifier, Packaging & README

### 8.1 `packages/mock-upstream` (Node 22 TypeScript, Zero Runtime Dependencies)
- Binds to `127.0.0.1:9500` by default (`MOCK_UPSTREAM_HOST`, `MOCK_UPSTREAM_PORT`). Because `seal-host` runs in the worker's host network namespace, `seal-host` reaches `127.0.0.1:9500` directly with zero internet flakiness, while air-gapped guest VMs (`egress deny 0.0.0.0/0` + Virtax eBPF node-guard) cannot reach `127.0.0.1:9500` directly.
- Routes:
  - `GET /health` -> `200 { ok: true }`
  - `POST /prod/charge` (and `GET /prod/ping`) -> validates `Authorization: Bearer <UPSTREAM_PROD_API_KEY>` (constant-time compare); returns `401` if invalid, or `200` JSON echoing `{ route: "prod", auth_verified: true, caller_machine: req.headers["x-virtax-seal-machine"], caller_spiffe: req.headers["x-virtax-seal-spiffe"], caller_forked: req.headers["x-virtax-seal-forked"] }` (NEVER echoes the secret token!).
  - `GET /sandbox/echo` / `POST /sandbox/echo` -> validates `Authorization: Bearer <UPSTREAM_SANDBOX_API_KEY>`; returns `200` JSON echoing route & attestation headers.

### 8.2 `packages/seal-ctl` (Node 22 TypeScript, `virtax@0.1.27`)
- Config env vars: `VIRTAX_API`, `VIRTAX_API_KEY`, `SEAL_ADMIN_URL` (default `http://127.0.0.1:9400`), `SEAL_ADMIN_TOKEN`.
- Subcommands (all support `--json` for machine-readable output):
  - `seal-ctl status` — displays `seal-host` health, CA fingerprint, node name, active machines with SPIFFE IDs & quarantine state, enclave key owners, promotions, revocations.
  - `seal-ctl lineage` — queries `client.machine.list()` + `client.point.list()` + `seal-host` `/admin/state` to render the live `parent -> Point -> clone` lineage tree with quarantine/promotion badges.
  - `seal-ctl guest-status <machine_id>` — calls `client.machine.service(id, "seal-guest").unary("/seal.guest.v1.Agent/Status", ...)` and prints `/etc/machine-id`, SPIFFE ID, `token_epoch`, `pre_capture_files_absent`, and hook latency table.
  - `seal-ctl guest-refresh <machine_id>` — calls `/seal.guest.v1.Agent/Refresh` on a machine (e.g., parent after `point.wait`).
  - `seal-ctl promote <machine_id> --from <point_id> --routes <r1,r2> [--reason <text>]` — calls `POST /admin/promote`.
  - `seal-ctl revoke <machine_id> [--reason <text>] [--no-re-attest]` — calls `POST /admin/revoke` (bumps `token_epoch` + live `Hosted.Call` scrub/re-attest).
  - `seal-ctl audit [--limit 50]` — prints formatted structured `seal-host` audit events.
  - `seal-ctl watch` — concurrently subscribes to `client.events.watch()` (`Cluster/Events`) and polls `GET /admin/audit?since_seq=...` to stream unified cluster lifecycle + security enforcement events in real time.

### 8.3 `packages/seal-verify` (Automated End-to-End Money-Shot Verifier)
Executes and asserts all 11 invariants in one reproducible command (`seal-verify run`), outputting a timestamped pass/fail report with measured latencies:
1. **Air-gap & zero-secret boot:** Create parent `oci` VM from **`docker.io/curlimages/curl:8.11.1`** (overridable via `SEAL_VERIFY_IMAGE`; ships `curl` + `/bin/sh` out of the box with zero runtime package installs under air-gap, entrypoint override `["sh", "-c", "while true; do sleep 3600; done"]`), label `env=prod`, `--service seal-guest`, enforce `egress deny 0.0.0.0/0`, verify direct internet/upstream access is blocked, `/proc/1/environ` contains zero secret env vars, and no secret files exist on disk.
2. **Initial hypervisor-attested identity:** Query `seal-guest` `Status` + `GET http://169.254.169.254/v1/identity` inside parent; assert SPIFFE ID `spiffe://<domain>/mch/<parent>`, `token_epoch == 0`, `/run/virtax-seal/svid.{crt,key,jwt}` present; capture parent's `/etc/machine-id` and JWT (`parent_jwt`).
3. **Secretless proxy success:** Inside parent, call `POST http://169.254.169.254:8080/proxy/prod/charge` with NO `Authorization` header -> assert `200 OK`, `auth_verified: true`, `caller_machine == parent.id`.
4. **Exclusive enclave signing:** Inside parent, `POST /v1/enclave/keys` (`payments-signer`, `exclusive: true`) + `POST /v1/sign` -> assert `200 OK` and verify Ed25519 signature locally against returned `public_key_b64`.
5. **Live `Point` capture (`before-capture` zero-secret scrub):** Capture `Point` from running parent + wait ready. Verify via `seal-guest` `Status` that `before-capture` ran in `< 100 ms` with `scrubbed_files >= 3` and `zeroized_bytes > 0`.
6. **Parent continuity + explicit refresh:** Prove parent STILL succeeds on `/proxy/prod/charge` and `/v1/sign` immediately after capture (even before `Agent/Refresh`, because `WhoIs` authenticates directly!), then call `Agent/Refresh` on parent to repopulate `/run/virtax-seal/*`.
7. **Live fork (`after-start-from-point` hygiene):** Copy point disk(s) and create clone VM (`from: point`, same `env=prod` label, `--service seal-guest`, `egress deny 0.0.0.0/0`). Assert `seal-guest` `Status` on clone reports:
   - `pre_capture_files_absent == true` (zero secrets survived in the frozen `Point`!),
   - `after-start-from-point` duration `< 150 ms`,
   - `/etc/machine-id` rotated (`clone_machine_id != parent_machine_id`),
   - `entropy_reseeded_count >= 1` and `/run/virtax-seal/entropy.seed` present (64 bytes),
   - Distinct fork SPIFFE ID `spiffe://<domain>/mch/<clone>/from/<pnt>`.
8. **Three live clone attacks blocked at hypervisor boundary:**
   - Replay `parent_jwt` at `POST /v1/verify-jwt` -> **`403 TokenBoundToParent`**.
   - Attempt `POST /v1/sign` with `payments-signer` -> **`403 CloneSigningBlocked`**.
   - Attempt `POST /proxy/prod/charge` -> **`403 ForkQuarantined`**.
9. **Scoped sandbox + explicit promotion:** Assert clone CAN hit `/proxy/sandbox/echo` (`200 OK`); run `promote` for clone granting `prod` route -> assert `/proxy/prod/charge` now returns `200 OK` (while `payments-signer` enclave key STILL returns `403 CloneSigningBlocked` because exclusive ownership stays pinned to `parent.id`!).
10. **Hibernate + Wake (`after-wake` refresh):** Record `pre_hibernate_jti` from parent's `/run/virtax-seal/identity.json`, hibernate parent VM, wake parent VM, and assert `seal-guest` `Status` records `after-wake` in `hook_history` (`duration_ms < 150`), `svid_present == true`, and newly minted `post_wake_jti != pre_hibernate_jti` (deterministic even when hibernate+wake completes in `< 1 s`).
11. **Live `Hosted.Call` push revocation + epoch fencing:** Save parent's current JWT (`pre_revoke_jwt`, `ep = 0`), call `POST /admin/revoke` (`re_attest: true`) -> assert `guest_pushed: true`, `new_token_epoch: 1`, `scrubbed_files >= 3`, replay `pre_revoke_jwt` from parent -> **`403 TokenRevoked`**, verify newly re-attested JWT (`ep = 1`) -> **`200 OK`**!

### 8.4 Packaging (`deploy/`) & Schema-Locked `README.md`
- `deploy/Dockerfile.host` & `deploy/Dockerfile.guest`: Multi-stage builds (`rust:alpine` or `rust` + `musl-tools` targeting `x86_64-unknown-linux-musl` -> `FROM scratch` with single static binary at `/bin/seal-host` or `/bin/seal-guest` as `ENTRYPOINT`).
- `deploy/cluster.seal.toml.example`: Drop-in `[[cluster.host_services]]` (`seal-host` at `169.254.169.254`) and `[[cluster.guest_services]]` (`seal-guest` with all 3 hooks and `keeps = "/run/virtax-seal"`).
- `deploy/bootstrap-secrets.sh`: Creates Virtax `SecretStore` (default name `virtax-seal`) and sets the 4 exact `SecretStore` entry names mapped 1:1 to `[[cluster.host_services]].variables` env vars (read strictly from environment variables, never hardcoded):
  - `ca-seed` -> `SEAL_CA_SEED`
  - `admin-token` -> `SEAL_ADMIN_TOKEN`
  - `upstream-prod-api-key` -> `UPSTREAM_PROD_API_KEY`
  - `upstream-sandbox-api-key` -> `UPSTREAM_SANDBOX_API_KEY`
- `README.md`: Locked to schema **`R3-cli-tool v1 + event-overlay`** (`readme-schemas.md`) with verbatim event-overlay headings `## How to run it` and `## What is new` (alongside spine `## What it does`), satisfying `event.md` Full Rule #5 (`what it does, how to run it, what is new`) and carrying `TBD-post-build:` markers for demo video URL and published GHCR image digests.

---

## 9. Dual-Layer Verification & Human-Gate Boundaries

### Layer 1 — Autonomous Local TDD (Zero Cloud Dependency)
- **Rust (`cargo test --workspace` in WSL2 `rustc 1.100.1`):**
  - Unit tests for crypto (CA, `ca_kid`, SVID URI SANs, JWT EdDSA, epoch fencing, HKDF enclave derivation, `Zeroizing`), policy evaluator (all 14 canonical error codes, label promotion sync), and atomic `$VIRTAX_DATA` store.
  - Full in-process wire-accurate Unix-socket integration tests: mock `Hosted` gRPC server <-> real `seal-host` HTTP listeners (`:0` ephemeral ports) <-> real `seal-guest` UDS server (temp `run_dir`, temp `machine_id_path`, temp `urandom_path`) <-> real HTTP upstream test server — exercising the complete capture/fork/impersonation/wake/revoke lifecycle in `< 2 s`.
- **TypeScript (`npm test` on Windows/WSL2 Node `v22.23.4`, Vitest):**
  - `mock-upstream` unit/HTTP tests (valid auth, invalid auth, secret non-echo, attestation header echo).
  - `seal-ctl` tests using official **`virtax/testing`** (`control()`) + local HTTP admin fixture.
  - `seal-verify` orchestration tests verifying all 11 assertions against a mock cluster + admin + guest-RPC harness.
- **Static OCI verification (WSL2 Docker `29.1.3`):**
  - Build both `FROM scratch` images (`virtax-seal-host:dev`, `virtax-seal-guest:dev`) and verify `x86_64-unknown-linux-musl` binaries are statically linked (`ldd` reports not a dynamic executable / `file` reports statically linked).

### Layer 2 — Human-Gated Live Execution (`human_gate: true`, `model_tier: top`)
1. **GHCR Image Push (`gate_profile: deploy`):** Tag and push `ghcr.io/dotman-bei/virtax-seal-host` and `ghcr.io/dotman-bei/virtax-seal-guest` (or local registry on single-server host).
2. **Live KVM `virtax v0.1.27` Cluster Bring-Up & Secret Bootstrap (`gate_profile: deploy`):** Provision single-node Linux KVM host (`kernel >= 6.17` GCC + `CONFIG_MAPPING_DIRTY_HELPERS` + `/dev/kvm`, e.g., GCP `n2-standard-8` `ubuntu-2604-lts-amd64`), install `virtax v0.1.27`, bootstrap `SecretStore` secrets via `deploy/bootstrap-secrets.sh`, apply `cluster.toml`, and start `mock-upstream` on `127.0.0.1:9500`.
3. **Live Cluster E2E Verification (`gate_profile: deploy`):** Run `seal-verify run` against the real `virtax` cluster and archive passing verification output for demo proof.
4. **Public Repo Flip & Submission Readiness (`gate_profile: submission`):** Verify mandatory pre-submission gates (team registration, Discord `#virtax-hackathon`, GitHub star already complete), resolve `TBD-post-build:` markers, flip `Dotman-Bei/virtax-seal` public, and prepare final `/hackathon/submit/` hand-in.
