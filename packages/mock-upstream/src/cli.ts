import { startMockUpstream } from "./server.js";

const host = process.env["MOCK_UPSTREAM_HOST"] ?? "127.0.0.1";
const port = Number(process.env["MOCK_UPSTREAM_PORT"] ?? "9500");
const prodApiKey = process.env["UPSTREAM_PROD_API_KEY"] ?? "";
const sandboxApiKey = process.env["UPSTREAM_SANDBOX_API_KEY"] ?? "";

if (!prodApiKey || !sandboxApiKey) {
  console.error("UPSTREAM_PROD_API_KEY and UPSTREAM_SANDBOX_API_KEY must be set");
  process.exit(1);
}

const running = await startMockUpstream({ host, port, prodApiKey, sandboxApiKey });
console.log(`mock-upstream listening on ${running.url}`);

const shutdown = async () => {
  await running.close();
  process.exit(0);
};
process.on("SIGINT", shutdown);
process.on("SIGTERM", shutdown);
