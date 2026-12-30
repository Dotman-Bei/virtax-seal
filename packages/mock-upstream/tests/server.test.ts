import { afterEach, describe, expect, it } from "vitest";
import { startMockUpstream, type RunningMockUpstream } from "../src/server.js";

let running: RunningMockUpstream | undefined;

afterEach(async () => {
  if (running) {
    await running.close();
    running = undefined;
  }
});

describe("mock-upstream", () => {
  it("validates bearer tokens in constant time, echoes attestation headers, and never echoes secrets", async () => {
    running = await startMockUpstream({
      host: "127.0.0.1",
      port: 0,
      prodApiKey: "prod-secret-token-xyz",
      sandboxApiKey: "sandbox-secret-token-abc",
    });

    const health = await fetch(`${running.url}/health`);
    expect(health.status).toBe(200);
    expect(await health.json()).toEqual({ ok: true });

    // Missing auth rejected with 401
    const unauth = await fetch(`${running.url}/prod/charge`, { method: "POST" });
    expect(unauth.status).toBe(401);

    // Valid prod auth succeeds and never echoes raw secret
    const okProd = await fetch(`${running.url}/prod/charge`, {
      method: "POST",
      headers: {
        authorization: "Bearer prod-secret-token-xyz",
        "x-virtax-seal-machine": "mch_parent",
        "x-virtax-seal-spiffe": "spiffe://virtax.local/mch/mch_parent",
        "x-virtax-seal-forked": "false",
      },
      body: JSON.stringify({ amount: 42 }),
    });
    expect(okProd.status).toBe(200);
    const prodText = await okProd.text();
    expect(prodText).not.toContain("prod-secret-token-xyz");
    const prodJson = JSON.parse(prodText) as Record<string, unknown>;
    expect(prodJson["route"]).toBe("prod");
    expect(prodJson["auth_verified"]).toBe(true);
    expect(prodJson["caller_machine"]).toBe("mch_parent");
    expect(prodJson["caller_forked"]).toBe("false");

    // Valid sandbox auth succeeds
    const okSb = await fetch(`${running.url}/sandbox/echo`, {
      headers: {
        authorization: "Bearer sandbox-secret-token-abc",
        "x-virtax-seal-machine": "mch_clone",
        "x-virtax-seal-forked": "true",
      },
    });
    expect(okSb.status).toBe(200);
    const sbJson = (await okSb.json()) as Record<string, unknown>;
    expect(sbJson["route"]).toBe("sandbox");
    expect(sbJson["caller_machine"]).toBe("mch_clone");
  });
});
