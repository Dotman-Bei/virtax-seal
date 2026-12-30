#!/usr/bin/env node
import { connect } from "virtax";
import { SealAdminClient } from "./admin-client.js";
import { runSealCtlCommand } from "./commands.js";

const adminUrl = process.env["SEAL_ADMIN_URL"] ?? "http://127.0.0.1:9400";
const adminToken = process.env["SEAL_ADMIN_TOKEN"] ?? "";

const client = await connect();
const admin = new SealAdminClient(adminUrl, adminToken);

try {
  const code = await runSealCtlCommand(process.argv.slice(2), {
    client,
    admin,
    stdout: (l) => console.log(l),
    stderr: (l) => console.error(l),
  });
  process.exitCode = code;
} finally {
  await client.close();
}
