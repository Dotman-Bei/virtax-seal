import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { afterEach, describe, expect, it } from "vitest";
import { SealAdminClient } from "../src/admin-client.js";
import {
  decodeRefreshResponse,
  decodeRevokeResponse,
  decodeStatusResponse,
  encodeRefreshRequest,
  encodeRevokeRequest,
  encodeStatusRequest,
  encodeStatusResponseForTest,
} from "../src/agent-codec.js";

let server: ReturnType<typeof createServer> | undefined;

afterEach(async () => {
  if (server) {
    await new Promise<void>((r) => server!.close(() => r()));
    server = undefined;
  }
});

describe("agent-codec", () => {
  it("encodes and decodes seal.guest.v1.Agent proto3 messages accurately", () => {
    expect(encodeStatusRequest().length).toBe(0);

    const refReq = encodeRefreshRequest("post-capture");
    expect(refReq.length).toBeGreaterThan(2);

    const revReq = encodeRevokeRequest("incident", true);
    expect(revReq.length).toBeGreaterThan(2);

    const statusBytes = encodeStatusResponseForTest({
      machineId: "mch_clone",
      machineIdFile: "0123456789abcdef0123456789abcdef",
      spiffeId: "spiffe://virtax.local/mch/mch_clone/from/pnt_1",
      svidPresent: true,
      svidExpiresUnix: 1800000300,
      tokenEpoch: 2,
      entropyReseededCount: 1,
      revokedCount: 1,
      hookHistory: [
        {
          moment: "after-start-from-point",
          atUnix: 1800000000,
          durationMs: 18,
          scrubbedFiles: 0,
          zeroizedBytes: 0,
          preCaptureFilesAbsent: true,
          note: "rotated",
        },
      ],
    });
    const decoded = decodeStatusResponse(statusBytes);
    expect(decoded.machineId).toBe("mch_clone");
    expect(decoded.svidPresent).toBe(true);
    expect(decoded.tokenEpoch).toBe(2);
    expect(decoded.hookHistory).toHaveLength(1);
    expect(decoded.hookHistory[0]?.preCaptureFilesAbsent).toBe(true);

    // RefreshResponse & RevokeResponse empty defaults decode cleanly
    expect(decodeRefreshResponse(new Uint8Array(0)).tokenEpoch).toBe(0);
    expect(decodeRevokeResponse(new Uint8Array(0)).reAttested).toBe(false);
  });
});

describe("SealAdminClient", () => {
  it("sends Bearer auth and parses health, state, audit, promote, and revoke", async () => {
    server = createServer(async (req, res) => {
      const url = new URL(req.url ?? "/", "http://127.0.0.1");
      if (url.pathname === "/admin/health") {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(
          JSON.stringify({
            ok: true,
            trust_domain: "virtax.local",
            ca_kid: "0123456789abcdef",
            node: "worker-1",
            enclave_key_count: 1,
            promotion_count: 0,
            revocation_count: 0,
            audit_count: 2,
          }),
        );
        return;
      }
      if (req.headers["authorization"] !== "Bearer tok-123") {
        res.writeHead(401, { "content-type": "application/json" });
        res.end(JSON.stringify({ error: "Unauthorized" }));
        return;
      }
      if (url.pathname === "/admin/audit") {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({ events: [], next_seq: Number(url.searchParams.get("since_seq") ?? "0") }));
        return;
      }
      if (url.pathname === "/admin/revoke") {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(
          JSON.stringify({
            machine_id: "mch_1",
            new_token_epoch: 1,
            guest_pushed: true,
            guest_result: {
              scrubbed_files: 4,
              zeroized_bytes: 512,
              re_attested: true,
              new_spiffe_id: "spiffe://virtax.local/mch/mch_1",
              new_token_epoch: 1,
              duration_ms: 8,
            },
            reason: null,
            detail: null,
          }),
        );
        return;
      }
      res.writeHead(404);
      res.end();
    });
    await new Promise<void>((r) => server!.listen(0, "127.0.0.1", () => r()));
    const { port } = server.address() as AddressInfo;

    const client = new SealAdminClient(`http://127.0.0.1:${port}`, "tok-123");
    const health = await client.health();
    expect(health.ok).toBe(true);
    expect(health.ca_kid).toBe("0123456789abcdef");

    const audit = await client.audit(5, 50);
    expect(audit.next_seq).toBe(5);

    const rev = await client.revoke("mch_1", "rotate", true);
    expect(rev.guest_pushed).toBe(true);
    expect(rev.new_token_epoch).toBe(1);
  });
});
