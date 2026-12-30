import type { Client, Machine, OciMachine, Point } from "virtax";
import type { AdminStateResponse, SealAdminClient } from "./admin-client.js";
import {
  decodeRefreshResponse,
  decodeStatusResponse,
  encodeRefreshRequest,
  encodeStatusRequest,
} from "./agent-codec.js";

export interface SealCtlDeps {
  client: Client;
  admin: SealAdminClient;
  stdout: (line: string) => void;
  stderr: (line: string) => void;
}

function flagValue(args: readonly string[], flag: string): string | undefined {
  const idx = args.indexOf(flag);
  return idx >= 0 ? args[idx + 1] : undefined;
}

export function formatLineageTree(
  machines: readonly Machine[],
  points: readonly Point[],
  state: AdminStateResponse,
): string {
  const lines: string[] = [
    `Trust domain: ${state.trust_domain}  CA kid: ${state.ca_kid}  Node: ${state.node}`,
  ];
  const pointById = new Map<string, Point>(points.map((p) => [p.id, p]));
  for (const m of machines) {
    const known = state.known_machines[m.id];
    const fromPoint = known?.first_seen_from ?? null;
    const promo = state.promotions[m.id];
    const epoch = state.revocations[m.id] ?? 0;
    let badge = "ORIGINAL";
    if (fromPoint) {
      badge = promo && promo.from_point === fromPoint ? `PROMOTED(${promo.allowed_routes.join(",")})` : "QUARANTINED";
    }
    const parentOfPoint = fromPoint ? pointById.get(fromPoint)?.of : undefined;
    const lineage = fromPoint
      ? `  <- ${fromPoint}${parentOfPoint ? ` (of ${parentOfPoint})` : ""}`
      : "";
    lines.push(
      `- ${m.id} (${m.name || "unnamed"}) [${m.phase}] [${badge}] ep=${epoch}${lineage}`,
    );
  }
  return lines.join("\n");
}

export async function runSealCtlCommand(
  args: readonly string[],
  deps: SealCtlDeps,
): Promise<number> {
  const jsonMode = args.includes("--json");
  const cmd = args[0];

  if (!cmd || cmd === "--help" || cmd === "help") {
    deps.stdout(
      "Usage: seal-ctl <status|lineage|guest-status|guest-refresh|promote|revoke|audit|watch> [options]",
    );
    return 0;
  }

  if (cmd === "status") {
    const [health, state, machines] = await Promise.all([
      deps.admin.health(),
      deps.admin.state(),
      deps.client.machine.list(),
    ]);
    if (jsonMode) {
      deps.stdout(JSON.stringify({ health, state, machine_count: machines.length }, null, 2));
    } else {
      deps.stdout(
        `seal-host OK node=${health.node} trust_domain=${health.trust_domain} ca_kid=${health.ca_kid} machines=${machines.length} enclave_keys=${health.enclave_key_count} promotions=${health.promotion_count} revocations=${health.revocation_count} audit=${health.audit_count}`,
      );
    }
    return 0;
  }

  if (cmd === "lineage") {
    const [machines, points, state] = await Promise.all([
      deps.client.machine.list(),
      deps.client.point.list(),
      deps.admin.state(),
    ]);
    if (jsonMode) {
      deps.stdout(JSON.stringify({ machines, points, state }, null, 2));
    } else {
      deps.stdout(formatLineageTree(machines, points, state));
    }
    return 0;
  }

  if (cmd === "guest-status") {
    const machineId = args[1];
    if (!machineId) {
      deps.stderr("Usage: seal-ctl guest-status <machine_id> [--json]");
      return 2;
    }
    const raw = await deps.client.machine
      .service(machineId as unknown as OciMachine, "seal-guest")
      .unary("/seal.guest.v1.Agent/Status", encodeStatusRequest());
    const status = decodeStatusResponse(raw);
    if (jsonMode) {
      deps.stdout(JSON.stringify(status, null, 2));
    } else {
      deps.stdout(
        `machine=${status.machineId} spiffe=${status.spiffeId} svid_present=${status.svidPresent} epoch=${status.tokenEpoch} machine_id_file=${status.machineIdFile} hooks=${status.hookHistory.length}`,
      );
      for (const h of status.hookHistory) {
        deps.stdout(
          `  hook=${h.moment} ms=${h.durationMs} scrubbed=${h.scrubbedFiles} zeroized=${h.zeroizedBytes} pre_absent=${h.preCaptureFilesAbsent} note=${h.note}`,
        );
      }
    }
    return 0;
  }

  if (cmd === "guest-refresh") {
    const machineId = args[1];
    if (!machineId) {
      deps.stderr("Usage: seal-ctl guest-refresh <machine_id> [--reason <text>]");
      return 2;
    }
    const reason = flagValue(args, "--reason") ?? "operator_refresh";
    const raw = await deps.client.machine
      .service(machineId as unknown as OciMachine, "seal-guest")
      .unary("/seal.guest.v1.Agent/Refresh", encodeRefreshRequest(reason));
    const reply = decodeRefreshResponse(raw);
    deps.stdout(
      jsonMode
        ? JSON.stringify(reply, null, 2)
        : `refreshed ${machineId} spiffe=${reply.spiffeId} epoch=${reply.tokenEpoch} ms=${reply.durationMs}`,
    );
    return 0;
  }

  if (cmd === "promote") {
    const machineId = args[1];
    const fromPoint = flagValue(args, "--from");
    const routesRaw = flagValue(args, "--routes");
    const reason = flagValue(args, "--reason") ?? "operator_promote";
    if (!machineId || !fromPoint || !routesRaw) {
      deps.stderr("Usage: seal-ctl promote <machine_id> --from <point_id> --routes <r1,r2>");
      return 2;
    }
    const routes = routesRaw
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    const saved = await deps.admin.promote(machineId, fromPoint, routes, reason);
    deps.stdout(
      jsonMode
        ? JSON.stringify(saved, null, 2)
        : `promoted ${saved.machine_id} (from ${saved.from_point}) routes=[${saved.allowed_routes.join(",")}]`,
    );
    return 0;
  }

  if (cmd === "revoke") {
    const machineId = args[1];
    if (!machineId) {
      deps.stderr("Usage: seal-ctl revoke <machine_id> [--reason <text>] [--no-re-attest]");
      return 2;
    }
    const reason = flagValue(args, "--reason") ?? "operator_revoke";
    const reAttest = !args.includes("--no-re-attest");
    const res = await deps.admin.revoke(machineId, reason, reAttest);
    deps.stdout(
      jsonMode
        ? JSON.stringify(res, null, 2)
        : `revoked ${res.machine_id} epoch=${res.new_token_epoch} guest_pushed=${res.guest_pushed}${res.reason ? ` reason=${res.reason}` : ""}`,
    );
    return 0;
  }

  if (cmd === "audit") {
    const limit = Number(flagValue(args, "--limit") ?? "50");
    const since = Number(flagValue(args, "--since") ?? "0");
    const page = await deps.admin.audit(since, limit);
    if (jsonMode) {
      deps.stdout(JSON.stringify(page, null, 2));
    } else {
      for (const ev of page.events) {
        deps.stdout(
          `#${ev.seq} [${ev.kind}] mch=${ev.machine_id ?? "-"} from=${ev.from_point ?? "-"} ${JSON.stringify(ev.detail)}`,
        );
      }
    }
    return 0;
  }

  if (cmd === "watch") {
    const ac = new AbortController();
    const stop = () => ac.abort();
    process.once("SIGINT", stop);
    process.once("SIGTERM", stop);
    let cursor = 0;

    const pollAudit = async () => {
      while (!ac.signal.aborted) {
        try {
          const page = await deps.admin.audit(cursor, 100);
          cursor = page.next_seq;
          for (const ev of page.events) {
            deps.stdout(
              `[AUDIT #${ev.seq}] ${ev.kind} mch=${ev.machine_id ?? "-"} ${JSON.stringify(ev.detail)}`,
            );
          }
        } catch (err) {
          deps.stderr(`audit poll warning: ${String(err)}`);
        }
        await new Promise((r) => setTimeout(r, 1000));
      }
    };

    const watchCluster = async () => {
      try {
        for await (const ev of deps.client.events.watch({ signal: ac.signal })) {
          deps.stdout(`[CLUSTER #${ev.at}] ${ev.what} ${JSON.stringify(ev)}`);
        }
      } catch (err) {
        if (!ac.signal.aborted) deps.stderr(`cluster event stream ended: ${String(err)}`);
      }
    };

    await Promise.race([pollAudit(), watchCluster()]);
    return 0;
  }

  deps.stderr(`Unknown subcommand: ${cmd}`);
  return 2;
}
