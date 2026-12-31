import { createPublicKey, verify } from "node:crypto";
import type { Client, Network, OciMachine, OciPoint } from "virtax";
import {
  decodeRefreshResponse,
  decodeStatusResponse,
  encodeRefreshRequest,
  encodeStatusRequest,
  type GuestStatus,
  type SealAdminClient,
} from "@virtax-seal/seal-ctl";

export interface VerifyOptions {
  client: Client;
  admin: SealAdminClient;
  guestImage?: string;
  sealHostUrl?: string;
  sealProxyUrl?: string;
  cleanup?: boolean;
}

export interface VerifyStepResult {
  step: number;
  name: string;
  passed: boolean;
  durationMs: number;
  detail: string;
}

export interface VerifyReport {
  passed: boolean;
  steps: VerifyStepResult[];
}

const ED25519_SPKI_PREFIX = Buffer.from("302a300506032b6570032100", "hex");
const SIGN_PAYLOAD = "virtax-seal-verify-payload";

async function execText(
  client: Client,
  machine: OciMachine,
  cmd: readonly string[],
): Promise<{ code: number; stdout: string; stderr: string }> {
  const res = await client.machine.exec(machine, cmd);
  return {
    code: res.code,
    stdout: new TextDecoder().decode(res.output),
    stderr: new TextDecoder().decode(res.errors),
  };
}

async function guestCurl(
  client: Client,
  machine: OciMachine,
  method: string,
  url: string,
  jsonBody?: unknown,
): Promise<{ status: number; body: Record<string, unknown> }> {
  const parts = ["curl", "-sS", "-X", method, "-w", "'\\n%{http_code}'"];
  if (jsonBody !== undefined) {
    const escaped = JSON.stringify(jsonBody).replace(/'/g, "'\\''");
    parts.push("-H", "'Content-Type: application/json'", "-d", `'${escaped}'`);
  }
  parts.push(`'${url}'`);
  const script = `OUT=$(${parts.join(" ")}); CODE=$(printf '%s' "$OUT" | tail -n1); BODY=$(printf '%s' "$OUT" | sed '$d'); printf '%s\\n%s' "$CODE" "$BODY"`;
  const res = await execText(client, machine, ["sh", "-c", script]);
  if (res.code !== 0) {
    throw new Error(`guest curl failed (code ${res.code}): ${res.stderr}`);
  }
  const nl = res.stdout.indexOf("\n");
  const status = Number(nl >= 0 ? res.stdout.slice(0, nl).trim() : res.stdout.trim());
  const rawBody = nl >= 0 ? res.stdout.slice(nl + 1).trim() : "{}";
  return { status, body: JSON.parse(rawBody || "{}") as Record<string, unknown> };
}

async function getGuestStatus(client: Client, machine: OciMachine): Promise<GuestStatus> {
  const raw = await client.machine
    .service(machine, "seal-guest")
    .unary("/seal.guest.v1.Agent/Status", encodeStatusRequest());
  return decodeStatusResponse(raw);
}

function assert(cond: unknown, msg: string): asserts cond {
  if (!cond) throw new Error(msg);
}

export async function runMoneyShotVerification(opts: VerifyOptions): Promise<VerifyReport> {
  const imageRef = opts.guestImage ?? process.env["SEAL_VERIFY_IMAGE"] ?? "docker.io/curlimages/curl:8.11.1";
  const hostUrl = (opts.sealHostUrl ?? "http://169.254.169.254:80").replace(/\/+$/, "");
  const proxyUrl = (opts.sealProxyUrl ?? "http://169.254.169.254:8080").replace(/\/+$/, "");
  const steps: VerifyStepResult[] = [];

  let net: Network | undefined;
  let parent: OciMachine | undefined;
  let clone: OciMachine | undefined;
  let point: OciPoint | undefined;

  const runStep = async (step: number, name: string, fn: () => Promise<string>) => {
    const t0 = Date.now();
    try {
      const detail = await fn();
      steps.push({ step, name, passed: true, durationMs: Date.now() - t0, detail });
    } catch (err) {
      steps.push({
        step,
        name,
        passed: false,
        durationMs: Date.now() - t0,
        detail: err instanceof Error ? err.message : String(err),
      });
      throw err;
    }
  };

  let parentJwt = "";
  let parentMachineIdFile = "";
  let preHibernateJti = "";

  try {
    await runStep(1, "Air-gap & zero-secret boot", async () => {
      net = await opts.client.network.create({ name: `seal-verify-${Date.now()}` });
      const bootImg = await opts.client.image.oci(imageRef, { name: `seal-verify-img-${Date.now()}` });
      parent = (await opts.client.machine.create({
        name: `seal-parent-${Date.now()}`,
        from: bootImg,
        command: ["sh", "-c", "while true; do sleep 3600; done"],
        labels: { env: "prod" },
        services: [{ service: "seal-guest" }],
        devices: [
          opts.client.machine.device.net({
            name: "eth0",
            network: net,
            egress: [{ action: "deny", to: "0.0.0.0/0" }],
          }),
        ],
      })) as OciMachine;
      await opts.client.machine.until(parent, "running");

      const envCheck = await execText(opts.client, parent, [
        "sh",
        "-c",
        "tr '\\0' '\\n' < /proc/1/environ # SEAL_CHECK_ENV",
      ]);
      assert(!envCheck.stdout.includes("UPSTREAM_PROD_API_KEY"), "secret leaked into /proc/1/environ");
      assert(!envCheck.stdout.includes("SEAL_CA_SEED"), "CA seed leaked into /proc/1/environ");

      const blockedNet = await execText(opts.client, parent, [
        "curl",
        "-sS",
        "--max-time",
        "2",
        "http://1.1.1.1",
      ]);
      assert(blockedNet.code !== 0, "expected egress deny 0.0.0.0/0 to block direct internet");
      return `parent=${parent.id} air-gapped with 0 env secrets`;
    });

    await runStep(2, "Initial hypervisor-attested identity", async () => {
      const st = await getGuestStatus(opts.client, parent!);
      assert(st.svidPresent, "parent SVID files not present");
      assert(st.spiffeId.includes(`/mch/${parent!.id}`), `unexpected SPIFFE ID: ${st.spiffeId}`);
      assert(st.tokenEpoch === 0, `expected token_epoch 0, got ${st.tokenEpoch}`);
      parentMachineIdFile = st.machineIdFile;

      const idResp = await guestCurl(opts.client, parent!, "GET", `${hostUrl}/v1/identity`);
      assert(idResp.status === 200, `identity status=${idResp.status}`);
      const jwtRead = await execText(opts.client, parent!, ["cat", "/run/virtax-seal/svid.jwt"]);
      parentJwt = jwtRead.stdout.trim();
      assert(parentJwt.length > 0, "parent svid.jwt empty");
      return `spiffe=${st.spiffeId} machine-id=${parentMachineIdFile}`;
    });

    await runStep(3, "Secretless proxy success", async () => {
      const r = await guestCurl(opts.client, parent!, "POST", `${proxyUrl}/proxy/prod/charge`, {
        amount: 100,
      });
      assert(r.status === 200, `expected 200 on prod proxy, got ${r.status}`);
      assert(r.body["auth_verified"] === true, "upstream did not verify host-injected auth");
      assert(r.body["caller_machine"] === parent!.id, "caller_machine mismatch");
      return `200 OK host-injected secret verified for ${parent!.id}`;
    });

    await runStep(4, "Exclusive enclave signing", async () => {
      const createRes = await guestCurl(opts.client, parent!, "POST", `${hostUrl}/v1/enclave/keys`, {
        key_name: "payments-signer",
        exclusive: true,
      });
      assert(createRes.status === 201 || createRes.status === 200, `create key status=${createRes.status}`);

      const signRes = await guestCurl(opts.client, parent!, "POST", `${hostUrl}/v1/sign`, {
        key_name: "payments-signer",
        payload_b64: Buffer.from(SIGN_PAYLOAD).toString("base64"),
      });
      assert(signRes.status === 200, `sign status=${signRes.status}`);
      const rawPub = Buffer.from(String(signRes.body["public_key_b64"]), "base64");
      const rawSig = Buffer.from(String(signRes.body["signature_b64"]), "base64");
      const keyObj = createPublicKey({
        key: Buffer.concat([ED25519_SPKI_PREFIX, rawPub]),
        format: "der",
        type: "spki",
      });
      assert(verify(null, Buffer.from(SIGN_PAYLOAD), keyObj, rawSig), "Ed25519 signature invalid");
      return "Ed25519 enclave signature cryptographically verified";
    });

    await runStep(5, "Live Point capture (before-capture scrub)", async () => {
      point = (await opts.client.machine.capture(parent!, { name: `seal-pt-${Date.now()}` }, { wait: true })) as OciPoint;
      const st = await getGuestStatus(opts.client, parent!);
      const cap = st.hookHistory.find((h) => h.moment === "before-capture");
      assert(cap, "before-capture hook missing from parent hook_history");
      assert(cap.durationMs < 100, `before-capture took ${cap.durationMs}ms >= 100ms`);
      assert(cap.scrubbedFiles >= 3 && cap.zeroizedBytes > 0, "before-capture did not scrub SVID files");
      return `point=${point.id} scrubbed=${cap.scrubbedFiles} zeroized=${cap.zeroizedBytes}B in ${cap.durationMs}ms`;
    });

    await runStep(6, "Parent continuity + explicit Agent/Refresh", async () => {
      const r = await guestCurl(opts.client, parent!, "POST", `${proxyUrl}/proxy/prod/charge`, {
        amount: 200,
      });
      assert(r.status === 200, "parent proxy failed while tmpfs scrubbed");
      const refRaw = await opts.client.machine
        .service(parent!, "seal-guest")
        .unary("/seal.guest.v1.Agent/Refresh", encodeRefreshRequest("post-point-wait"));
      decodeRefreshResponse(refRaw);
      const st = await getGuestStatus(opts.client, parent!);
      assert(st.svidPresent, "parent SVID not restored after Agent/Refresh");
      return "parent kept serving uninterrupted and repopulated /run/virtax-seal";
    });

    await runStep(7, "Live fork (after-start-from-point hygiene)", async () => {
      const resumed = await opts.client.image.point(point!);
      clone = (await opts.client.machine.create({
        name: `seal-clone-${Date.now()}`,
        from: resumed,
        labels: { env: "prod" },
        devices: [
          opts.client.machine.device.net({
            name: "eth0",
            network: net!,
            egress: [{ action: "deny", to: "0.0.0.0/0" }],
          }),
        ],
      })) as OciMachine;
      await opts.client.machine.until(clone, "running");

      const st = await getGuestStatus(opts.client, clone);
      const forkHook = st.hookHistory.find((h) => h.moment === "after-start-from-point");
      assert(forkHook, "after-start-from-point missing on clone");
      assert(forkHook.preCaptureFilesAbsent, "frozen Point leaked SVID files!");
      assert(forkHook.durationMs < 150, `after-start-from-point took ${forkHook.durationMs}ms`);
      assert(st.machineIdFile !== parentMachineIdFile, "clone /etc/machine-id did not rotate");
      assert(st.entropyReseededCount >= 1, "clone entropy_reseeded_count < 1");
      assert(st.spiffeId.includes("/from/"), `clone SPIFFE ID missing /from/: ${st.spiffeId}`);

      const seedCheck = await execText(opts.client, clone, ["wc", "-c", "/run/virtax-seal/entropy.seed"]);
      assert(seedCheck.stdout.trim().startsWith("64"), `unexpected entropy.seed size: ${seedCheck.stdout}`);
      return `clone=${clone.id} rotated machine-id, pre_absent=true, spiffe=${st.spiffeId}`;
    });

    await runStep(8, "Three live clone attacks blocked at hypervisor boundary", async () => {
      const r1 = await guestCurl(opts.client, clone!, "POST", `${hostUrl}/v1/verify-jwt`, {
        token: parentJwt,
      });
      assert(r1.status === 403 && r1.body["error"] === "TokenBoundToParent", `expected TokenBoundToParent, got ${r1.status} ${JSON.stringify(r1.body)}`);

      const r2 = await guestCurl(opts.client, clone!, "POST", `${hostUrl}/v1/sign`, {
        key_name: "payments-signer",
        payload_b64: Buffer.from("clone-forge").toString("base64"),
      });
      assert(r2.status === 403 && r2.body["error"] === "CloneSigningBlocked", `expected CloneSigningBlocked, got ${r2.status} ${JSON.stringify(r2.body)}`);

      const r3 = await guestCurl(opts.client, clone!, "POST", `${proxyUrl}/proxy/prod/charge`, {
        amount: 999,
      });
      assert(r3.status === 403 && r3.body["error"] === "ForkQuarantined", `expected ForkQuarantined, got ${r3.status} ${JSON.stringify(r3.body)}`);
      return "blocked: TokenBoundToParent + CloneSigningBlocked + ForkQuarantined";
    });

    await runStep(9, "Scoped sandbox + explicit promotion", async () => {
      const sb = await guestCurl(opts.client, clone!, "GET", `${proxyUrl}/proxy/sandbox/echo`);
      assert(sb.status === 200, `clone sandbox expected 200, got ${sb.status}`);

      await opts.admin.promote(clone!.id, point!.id, ["prod"], "seal-verify-promote");
      const prodAfter = await guestCurl(opts.client, clone!, "POST", `${proxyUrl}/proxy/prod/charge`, {
        amount: 50,
      });
      assert(prodAfter.status === 200, `promoted clone prod expected 200, got ${prodAfter.status}`);

      const stillBlocked = await guestCurl(opts.client, clone!, "POST", `${hostUrl}/v1/sign`, {
        key_name: "payments-signer",
        payload_b64: Buffer.from("still-owned-by-parent").toString("base64"),
      });
      assert(stillBlocked.status === 403 && stillBlocked.body["error"] === "CloneSigningBlocked", "promoted clone should still be blocked on exclusive parent key");
      return "sandbox=200, promoted prod=200, exclusive parent enclave still 403";
    });

    await runStep(10, "Hibernate + Wake (after-wake refresh)", async () => {
      const preIdRaw = await execText(opts.client, parent!, ["cat", "/run/virtax-seal/identity.json"]);
      preHibernateJti = String((JSON.parse(preIdRaw.stdout) as Record<string, unknown>)["jti"] ?? "");
      assert(preHibernateJti.length > 0, "pre-hibernate jti missing");

      await opts.client.machine.hibernate(parent!);
      await opts.client.machine.until(parent!, "hibernated");
      await opts.client.machine.wake(parent!);
      await opts.client.machine.until(parent!, "running");

      const st = await getGuestStatus(opts.client, parent!);
      const wakeHook = st.hookHistory.find((h) => h.moment === "after-wake");
      assert(wakeHook, "after-wake hook missing on parent");
      assert(wakeHook.durationMs < 150, `after-wake took ${wakeHook.durationMs}ms`);
      assert(st.svidPresent, "SVID missing after wake");

      const postIdRaw = await execText(opts.client, parent!, ["cat", "/run/virtax-seal/identity.json"]);
      const postWakeJti = String((JSON.parse(postIdRaw.stdout) as Record<string, unknown>)["jti"] ?? "");
      assert(postWakeJti !== preHibernateJti, "jti did not rotate on after-wake");
      return `after-wake in ${wakeHook.durationMs}ms; jti rotated`;
    });

    await runStep(11, "Live Hosted.Call push revocation + epoch fencing", async () => {
      const preRevokeJwt = (await execText(opts.client, parent!, ["cat", "/run/virtax-seal/svid.jwt"])).stdout.trim();
      const rev = await opts.admin.revoke(parent!.id, "seal-verify-live-revoke", true);
      assert(rev.guest_pushed, `expected guest_pushed=true, got ${JSON.stringify(rev)}`);
      assert(rev.new_token_epoch === 1, `expected epoch 1, got ${rev.new_token_epoch}`);
      assert((rev.guest_result?.scrubbed_files ?? 0) >= 3, "revoke did not scrub files");

      const oldCheck = await guestCurl(opts.client, parent!, "POST", `${hostUrl}/v1/verify-jwt`, {
        token: preRevokeJwt,
      });
      assert(oldCheck.status === 403 && oldCheck.body["error"] === "TokenRevoked", `expected TokenRevoked, got ${oldCheck.status} ${JSON.stringify(oldCheck.body)}`);

      const newJwt = (await execText(opts.client, parent!, ["cat", "/run/virtax-seal/svid.jwt"])).stdout.trim();
      const newCheck = await guestCurl(opts.client, parent!, "POST", `${hostUrl}/v1/verify-jwt`, {
        token: newJwt,
      });
      assert(newCheck.status === 200 && newCheck.body["valid"] === true, "new epoch-1 JWT failed validation");
      return `guest_pushed=true epoch=${rev.new_token_epoch} old_jwt=403 new_jwt=200`;
    });
  } catch {
    return { passed: false, steps };
  } finally {
    if (opts.cleanup !== false) {
      for (const m of [clone, parent]) {
        if (m) {
          await opts.client.machine.stop(m, { force: true }).catch(() => {});
          await opts.client.machine.remove(m).catch(() => {});
        }
      }
      if (point) await opts.client.point.remove(point).catch(() => {});
      if (net) await opts.client.network.remove(net).catch(() => {});
    }
  }

  return { passed: steps.every((s) => s.passed), steps };
}
