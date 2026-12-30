import { timingSafeEqual } from "node:crypto";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";

export interface MockUpstreamOptions {
  host?: string;
  port?: number;
  prodApiKey: string;
  sandboxApiKey: string;
}

export interface RunningMockUpstream {
  readonly url: string;
  readonly port: number;
  close(): Promise<void>;
}

function bearerMatches(authHeader: string | undefined, expectedSecret: string): boolean {
  if (!authHeader || !authHeader.startsWith("Bearer ")) return false;
  const presented = Buffer.from(authHeader.slice("Bearer ".length), "utf8");
  const expected = Buffer.from(expectedSecret, "utf8");
  if (presented.length !== expected.length || expected.length === 0) return false;
  return timingSafeEqual(presented, expected);
}

function sendJson(res: ServerResponse, status: number, body: unknown): void {
  const payload = JSON.stringify(body);
  res.writeHead(status, {
    "content-type": "application/json",
    "content-length": Buffer.byteLength(payload),
  });
  res.end(payload);
}

async function readBody(req: IncomingMessage): Promise<string> {
  const chunks: Buffer[] = [];
  for await (const chunk of req) {
    chunks.push(typeof chunk === "string" ? Buffer.from(chunk) : chunk);
  }
  return Buffer.concat(chunks).toString("utf8");
}

export async function startMockUpstream(
  options: MockUpstreamOptions,
): Promise<RunningMockUpstream> {
  const host = options.host ?? "127.0.0.1";
  const port = options.port ?? 9500;

  const server = createServer(async (req, res) => {
    const url = new URL(req.url ?? "/", `http://${host}`);
    if (url.pathname === "/health") {
      sendJson(res, 200, { ok: true });
      return;
    }

    const auth = req.headers["authorization"];
    const callerMachine = String(req.headers["x-virtax-seal-machine"] ?? "");
    const callerSpiffe = String(req.headers["x-virtax-seal-spiffe"] ?? "");
    const callerForked = String(req.headers["x-virtax-seal-forked"] ?? "");
    const callerPromoted = String(req.headers["x-virtax-seal-promoted"] ?? "");

    if (url.pathname.startsWith("/prod")) {
      if (!bearerMatches(auth, options.prodApiKey)) {
        sendJson(res, 401, { error: "UpstreamUnauthorized", route: "prod" });
        return;
      }
      const rawBody = await readBody(req);
      sendJson(res, 200, {
        route: "prod",
        path: url.pathname,
        method: req.method ?? "GET",
        auth_verified: true,
        caller_machine: callerMachine,
        caller_spiffe: callerSpiffe,
        caller_forked: callerForked,
        caller_promoted: callerPromoted,
        body_bytes: Buffer.byteLength(rawBody),
      });
      return;
    }

    if (url.pathname.startsWith("/sandbox")) {
      if (!bearerMatches(auth, options.sandboxApiKey)) {
        sendJson(res, 401, { error: "UpstreamUnauthorized", route: "sandbox" });
        return;
      }
      const rawBody = await readBody(req);
      sendJson(res, 200, {
        route: "sandbox",
        path: url.pathname,
        method: req.method ?? "GET",
        auth_verified: true,
        caller_machine: callerMachine,
        caller_spiffe: callerSpiffe,
        caller_forked: callerForked,
        caller_promoted: callerPromoted,
        body_bytes: Buffer.byteLength(rawBody),
      });
      return;
    }

    sendJson(res, 404, { error: "NotFound", path: url.pathname });
  });

  await new Promise<void>((resolve, reject) => {
    server.once("error", reject);
    server.listen(port, host, () => resolve());
  });
  const bound = server.address() as AddressInfo;

  return {
    url: `http://${host}:${bound.port}`,
    port: bound.port,
    close: () =>
      new Promise<void>((resolve, reject) => {
        server.close((err) => (err ? reject(err) : resolve()));
      }),
  };
}
