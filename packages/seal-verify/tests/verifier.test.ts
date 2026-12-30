import { generateKeyPairSync, sign } from "node:crypto";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { afterEach, describe, expect, it } from "vitest";
import { connect } from "virtax";
import { control, type Control } from "virtax/testing";
import {
  encodeStatusResponseForTest,
  SealAdminClient,
} from "@virtax-seal/seal-ctl";
import { runMoneyShotVerification } from "../src/verifier.js";

let ctl: Control | undefined;
let adminSrv: ReturnType<typeof createServer> | undefined;

afterEach(async () => {
  if (ctl) {
    await ctl.close();
    ctl = undefined;
  }
  if (adminSrv) {
    await new Promise<void>((r) => adminSrv!.close(() => r()));
    adminSrv = undefined;
  }
});

describe("seal-verify 11-invariant runner", () => {
  it("passes all 11 invariants against scripted virtax/testing cluster + admin API", async () => {
    const { privateKey, publicKey } = generateKeyPairSync("ed25519");
    const rawPub = publicKey.export({ format: "der", type: "spki" }).subarray(-32);
    const pubB64 = rawPub.toString("base64");

    let clonePromoted = false;
    let parentEpoch = 0;
    let parentWakeCount = 0;
    let parentId = "";
    let cloneId = "";

    const makeGuestStatus = (machineId: string) => {
      const isClone = machineId !== parentId;
      return encodeStatusResponseForTest({
        machineId,
        machineIdFile: isClone
          ? "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
          : "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        spiffeId: isClone
          ? `spiffe://virtax.local/mch/${machineId}/from/pnt_test`
          : `spiffe://virtax.local/mch/${machineId}`,
        svidPresent: true,
        svidExpiresUnix: 1800000300,
        tokenEpoch: isClone ? 0 : parentEpoch,
        entropyReseededCount: isClone ? 1 : 0,
        revokedCount: isClone ? 0 : parentEpoch,
        hookHistory: isClone
          ? [
              {
                moment: "after-start-from-point",
                atUnix: 1800000010,
                durationMs: 22,
                scrubbedFiles: 0,
                zeroizedBytes: 0,
                preCaptureFilesAbsent: true,
                note: "rotated",
              },
            ]
          : [
              {
                moment: "before-capture",
                atUnix: 1800000005,
                durationMs: 12,
                scrubbedFiles: 4,
                zeroizedBytes: 1200,
                preCaptureFilesAbsent: false,
                note: "scrubbed",
              },
              ...(parentWakeCount > 0
                ? [
                    {
                      moment: "after-wake",
                      atUnix: 1800000020,
                      durationMs: 19,
                      scrubbedFiles: 0,
                      zeroizedBytes: 0,
                      preCaptureFilesAbsent: false,
                      note: "refreshed",
                    },
                  ]
                : []),
            ],
      });
    };

    ctl = await control({
      exec: ({ machine: machineId, command }) => {
        if (!parentId) parentId = machineId;
        else if (machineId !== parentId) cloneId = machineId;
        const cmd = command.join(" ");
        const isClone = machineId !== parentId;

        if (cmd.includes("SEAL_CHECK_ENV")) {
          return { code: 0, output: "PATH=/usr/bin\n" };
        }
        if (cmd.includes("http://1.1.1.1")) {
          return { code: 7, output: "", errors: "blocked by egress deny" };
        }
        if (cmd.includes("cat /run/virtax-seal/svid.jwt")) {
          const jwt = isClone ? "clone.jwt.ep0" : `parent.jwt.ep${parentEpoch}`;
          return { code: 0, output: jwt };
        }
        if (cmd.includes("cat /run/virtax-seal/identity.json")) {
          return {
            code: 0,
            output: JSON.stringify({
              machine_id: machineId,
              jti: isClone ? "jti-clone" : `jti-parent-w${parentWakeCount}-e${parentEpoch}`,
              token_epoch: isClone ? 0 : parentEpoch,
            }),
          };
        }
        if (cmd.includes("wc -c /run/virtax-seal/entropy.seed")) {
          return { code: 0, output: "64 /run/virtax-seal/entropy.seed\n" };
        }
        if (cmd.includes("/v1/identity")) {
          return {
            code: 0,
            output: `200\n${JSON.stringify({
              machine_id: machineId,
              spiffe_id: isClone
                ? `spiffe://virtax.local/mch/${machineId}/from/pnt_test`
                : `spiffe://virtax.local/mch/${machineId}`,
              quarantined: isClone && !clonePromoted,
              token_epoch: isClone ? 0 : parentEpoch,
            })}`,
          };
        }
        if (cmd.includes("/proxy/prod/charge")) {
          if (isClone && !clonePromoted) {
            return { code: 0, output: `403\n${JSON.stringify({ error: "ForkQuarantined" })}` };
          }
          return {
            code: 0,
            output: `200\n${JSON.stringify({ auth_verified: true, caller_machine: machineId })}`,
          };
        }
        if (cmd.includes("/proxy/sandbox/echo")) {
          return {
            code: 0,
            output: `200\n${JSON.stringify({ auth_verified: true, caller_machine: machineId })}`,
          };
        }
        if (cmd.includes("/v1/enclave/keys")) {
          return {
            code: 0,
            output: `201\n${JSON.stringify({ key_name: "payments-signer", owner_machine_id: parentId, public_key_b64: pubB64 })}`,
          };
        }
        if (cmd.includes("/v1/sign")) {
          if (isClone) {
            return { code: 0, output: `403\n${JSON.stringify({ error: "CloneSigningBlocked" })}` };
          }
          const sigB64 = sign(null, Buffer.from("virtax-seal-verify-payload"), privateKey).toString("base64");
          return {
            code: 0,
            output: `200\n${JSON.stringify({ key_name: "payments-signer", public_key_b64: pubB64, signature_b64: sigB64 })}`,
          };
        }
        if (cmd.includes("/v1/verify-jwt")) {
          if (isClone && cmd.includes("parent.jwt.ep0")) {
            return { code: 0, output: `403\n${JSON.stringify({ error: "TokenBoundToParent" })}` };
          }
          if (!isClone && parentEpoch > 0 && cmd.includes("parent.jwt.ep0")) {
            return { code: 0, output: `403\n${JSON.stringify({ error: "TokenRevoked" })}` };
          }
          return { code: 0, output: `200\n${JSON.stringify({ valid: true, token_epoch: parentEpoch })}` };
        }
        return { code: 0, output: "ok" };
      },
      handlers: {
        "Inside.Call": async (call: {
          on(ev: string, fn: (msg: Record<string, unknown>) => void): void;
          write(msg: unknown): void;
          end(): void;
        }) => {
          let targetMachine = parentId;
          let method = "";
          await new Promise<void>((resolve) => {
            call.on("data", (msg) => {
              const start = msg["start"] as Record<string, unknown> | undefined;
              if (start && typeof start["machine"] === "string" && start["machine"]) {
                targetMachine = start["machine"];
              }
              if (start && typeof start["method"] === "string" && start["method"]) {
                method = start["method"];
              }
            });
            call.on("end", () => {
              if (method.endsWith("/Status")) {
                call.write({ bytes: Buffer.from(makeGuestStatus(targetMachine)) });
              } else {
                call.write({ bytes: Buffer.alloc(0) });
              }
              call.end();
              resolve();
            });
          });
        },
        "Machine.Wake": async (call: { request: { machine: string } }) => {
          parentWakeCount += 1;
          const m = ctl!.state["machines"].get(call.request.machine);
          if (m) {
            m["phase"] = "PHASE_RUNNING";
            m["wanted"] = "PHASE_RUNNING";
          }
          return m;
        },
      },
    });

    adminSrv = createServer(async (req, res) => {
      const url = new URL(req.url ?? "/", "http://127.0.0.1");
      res.writeHead(200, { "content-type": "application/json" });
      if (url.pathname === "/admin/promote") {
        clonePromoted = true;
        res.end(JSON.stringify({ machine_id: cloneId, from_point: "pnt_test", allowed_routes: ["prod"], promoted_at_unix: 100, reason: "verify" }));
      } else if (url.pathname === "/admin/revoke") {
        parentEpoch += 1;
        res.end(
          JSON.stringify({
            machine_id: parentId,
            new_token_epoch: parentEpoch,
            guest_pushed: true,
            guest_result: {
              scrubbed_files: 4,
              zeroized_bytes: 900,
              re_attested: true,
              new_spiffe_id: `spiffe://virtax.local/mch/${parentId}`,
              new_token_epoch: parentEpoch,
              duration_ms: 11,
            },
            reason: null,
            detail: null,
          }),
        );
      } else {
        res.end(JSON.stringify({ ok: true }));
      }
    });
    await new Promise<void>((r) => adminSrv!.listen(0, "127.0.0.1", () => r()));
    const { port } = adminSrv.address() as AddressInfo;

    const client = await connect({ endpoint: "127.0.0.1", apiKey: "test-key" });
    // virtax/testing's Machine.Create hardcodes ["metrics"] as the only valid guest service.
    // Assert verifier requests "seal-guest" and map it to "metrics" for the in-memory fake.
    const requestedServices: unknown[] = [];
    const origCreate = client.machine.create.bind(client.machine);
    client.machine.create = ((spec: Parameters<typeof origCreate>[0]) => {
      if ("services" in spec && spec.services) {
        requestedServices.push(...spec.services);
        return origCreate({
          ...spec,
          services: spec.services.map((s) => (s.service === "seal-guest" ? { ...s, service: "metrics" } : s)),
        });
      }
      return origCreate(spec);
    }) as typeof client.machine.create;
    const admin = new SealAdminClient(`http://127.0.0.1:${port}`, "verify-tok");

    const report = await runMoneyShotVerification({ client, admin, cleanup: true });
    await client.close();

    expect(requestedServices).toEqual([{ service: "seal-guest" }]);
    expect(report.passed).toBe(true);
    expect(report.steps).toHaveLength(11);
    expect(report.steps.every((s) => s.passed)).toBe(true);
  });
});
