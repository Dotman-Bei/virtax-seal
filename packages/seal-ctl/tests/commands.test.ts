import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { afterEach, describe, expect, it } from "vitest";
import { connect } from "virtax";
import { control, type Control } from "virtax/testing";
import { SealAdminClient } from "../src/admin-client.js";
import { encodeStatusResponseForTest } from "../src/agent-codec.js";
import { runSealCtlCommand } from "../src/commands.js";

let ctl: Control | undefined;
let httpSrv: ReturnType<typeof createServer> | undefined;

afterEach(async () => {
  if (ctl) {
    await ctl.close();
    ctl = undefined;
  }
  if (httpSrv) {
    await new Promise<void>((r) => httpSrv!.close(() => r()));
    httpSrv = undefined;
  }
});

describe("seal-ctl commands against virtax/testing", () => {
  it("renders lineage, queries guest-status via Inside/Call, and promotes/revokes cleanly", async () => {
    const guestReply = encodeStatusResponseForTest({
      machineId: "mch_parent",
      machineIdFile: "abcdef0123456789abcdef0123456789",
      spiffeId: "spiffe://virtax.local/mch/mch_parent",
      svidPresent: true,
      svidExpiresUnix: 1800000300,
      tokenEpoch: 0,
      entropyReseededCount: 0,
      revokedCount: 0,
      hookHistory: [],
    });

    ctl = await control({
      handlers: {
        "Inside.Call": async (call: {
          on(ev: string, fn: (...a: unknown[]) => void): void;
          write(msg: unknown): void;
          end(): void;
        }) => {
          await new Promise<void>((resolve) => {
            call.on("data", () => {});
            call.on("end", () => {
              call.write({ bytes: Buffer.from(guestReply) });
              call.end();
              resolve();
            });
          });
        },
      },
    });

    const client = await connect({ endpoint: "127.0.0.1", apiKey: "test-key" });
    const net = await client.network.create({ name: "seal-net" });
    const img = await client.image.oci("docker.io/curlimages/curl:8.11.1", { name: "curl-img" });
    const parent = await client.machine.create({
      name: "payments-parent",
      from: img,
      labels: { env: "prod" },
      devices: [client.machine.device.net({ name: "eth0", network: net })],
    });
    const pt = await client.machine.capture(parent, { name: "snap-1" });
    const clone = await client.machine.create({
      name: "payments-clone",
      from: await client.image.point(pt),
      labels: { env: "prod" },
      devices: [client.machine.device.net({ name: "eth0", network: net })],
    });

    let promoted = false;
    httpSrv = createServer(async (req, res) => {
      const url = new URL(req.url ?? "/", "http://127.0.0.1");
      res.writeHead(200, { "content-type": "application/json" });
      if (url.pathname === "/admin/health") {
        res.end(JSON.stringify({ ok: true, trust_domain: "virtax.local", ca_kid: "deadbeef01020304", node: "worker-1", enclave_key_count: 1, promotion_count: promoted ? 1 : 0, revocation_count: 0, audit_count: 1 }));
      } else if (url.pathname === "/admin/state") {
        res.end(
          JSON.stringify({
            node: "worker-1",
            trust_domain: "virtax.local",
            ca_kid: "deadbeef01020304",
            known_machines: {
              [parent.id]: { machine_id: parent.id, first_seen_from: null, first_seen_at_unix: 100 },
              [clone.id]: { machine_id: clone.id, first_seen_from: pt.id, first_seen_at_unix: 105 },
            },
            enclave_keys: {},
            promotions: promoted
              ? { [clone.id]: { machine_id: clone.id, from_point: pt.id, allowed_routes: ["prod"], promoted_at_unix: 110, reason: "ok" } }
              : {},
            revocations: {},
            routes: [],
          }),
        );
      } else if (url.pathname === "/admin/promote") {
        promoted = true;
        res.end(JSON.stringify({ machine_id: clone.id, from_point: pt.id, allowed_routes: ["prod"], promoted_at_unix: 110, reason: "ok" }));
      } else if (url.pathname === "/admin/audit") {
        res.end(JSON.stringify({ events: [{ seq: 1, at_unix: 100, node: "worker-1", kind: "svid_issued", machine_id: parent.id, from_point: null, detail: {} }], next_seq: 1 }));
      } else if (url.pathname === "/admin/revoke") {
        res.end(JSON.stringify({ machine_id: parent.id, new_token_epoch: 1, guest_pushed: true, guest_result: { scrubbed_files: 4, zeroized_bytes: 512, re_attested: true, new_spiffe_id: "spiffe://virtax.local/mch/p", new_token_epoch: 1, duration_ms: 4 }, reason: null, detail: null }));
      }
    });
    await new Promise<void>((r) => httpSrv!.listen(0, "127.0.0.1", () => r()));
    const { port } = httpSrv.address() as AddressInfo;
    const admin = new SealAdminClient(`http://127.0.0.1:${port}`, "tok");

    const lines: string[] = [];
    const deps = {
      client,
      admin,
      stdout: (s: string) => lines.push(s),
      stderr: (s: string) => lines.push(`ERR:${s}`),
    };

    expect(await runSealCtlCommand(["lineage"], deps)).toBe(0);
    expect(lines.join("\n")).toContain(parent.id);
    expect(lines.join("\n")).toContain(clone.id);
    expect(lines.join("\n")).toContain("QUARANTINED");

    lines.length = 0;
    expect(await runSealCtlCommand(["guest-status", parent.id, "--json"], deps)).toBe(0);
    const parsed = JSON.parse(lines.join("\n")) as { machineId: string; svidPresent: boolean };
    expect(parsed.svidPresent).toBe(true);

    lines.length = 0;
    expect(await runSealCtlCommand(["promote", clone.id, "--from", pt.id, "--routes", "prod"], deps)).toBe(0);
    expect(lines.join("\n")).toContain("promoted");

    lines.length = 0;
    expect(await runSealCtlCommand(["revoke", parent.id], deps)).toBe(0);
    expect(lines.join("\n")).toContain("epoch=1");

    await client.close();
  });
});
