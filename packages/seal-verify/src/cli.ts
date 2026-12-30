#!/usr/bin/env node
import { connect } from "virtax";
import { SealAdminClient } from "@virtax-seal/seal-ctl";
import { runMoneyShotVerification } from "./verifier.js";

const adminUrl = process.env["SEAL_ADMIN_URL"] ?? "http://127.0.0.1:9400";
const adminToken = process.env["SEAL_ADMIN_TOKEN"] ?? "";

const client = await connect();
const admin = new SealAdminClient(adminUrl, adminToken);

try {
  const report = await runMoneyShotVerification({
    client,
    admin,
    cleanup: !process.argv.includes("--keep"),
  });
  for (const s of report.steps) {
    const tag = s.passed ? "PASS" : "FAIL";
    console.log(`[${tag}] Step ${s.step}: ${s.name} (${s.durationMs}ms) — ${s.detail}`);
  }
  if (report.passed) {
    console.log("ALL 11 INVARIANTS PASSED");
    process.exitCode = 0;
  } else {
    console.error("VERIFICATION FAILED");
    process.exitCode = 1;
  }
} finally {
  await client.close();
}
