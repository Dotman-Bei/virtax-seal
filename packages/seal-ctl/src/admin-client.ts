export interface AdminHealthResponse {
  ok: boolean;
  trust_domain: string;
  ca_kid: string;
  node: string;
  enclave_key_count: number;
  promotion_count: number;
  revocation_count: number;
  audit_count: number;
}

export interface KnownMachineRecord {
  machine_id: string;
  first_seen_from: string | null;
  first_seen_at_unix: number;
}

export interface EnclaveOwnerRecord {
  key_name: string;
  owner_machine_id: string;
  public_key_b64: string;
  exclusive: boolean;
  created_at_unix: number;
}

export interface PromotionRecord {
  machine_id: string;
  from_point: string;
  allowed_routes: string[];
  promoted_at_unix: number;
  reason: string;
}

export interface PublicRouteSummary {
  name: string;
  upstream: string;
  secret_env: string;
  header_name: string;
  required_labels: Record<string, string>;
  allow_forked: boolean;
}

export interface AdminStateResponse {
  node: string;
  trust_domain: string;
  ca_kid: string;
  known_machines: Record<string, KnownMachineRecord>;
  enclave_keys: Record<string, EnclaveOwnerRecord>;
  promotions: Record<string, PromotionRecord>;
  revocations: Record<string, number>;
  routes: PublicRouteSummary[];
}

export interface AuditEvent {
  seq: number;
  at_unix: number;
  node: string;
  kind: string;
  machine_id: string | null;
  from_point: string | null;
  detail: Record<string, unknown>;
}

export interface AuditPageResponse {
  events: AuditEvent[];
  next_seq: number;
}

export interface RevokeAdminResponse {
  machine_id: string;
  new_token_epoch: number;
  guest_pushed: boolean;
  guest_result: {
    scrubbed_files: number;
    zeroized_bytes: number;
    re_attested: boolean;
    new_spiffe_id: string;
    new_token_epoch: number;
    duration_ms: number;
  } | null;
  reason: string | null;
  detail: string | null;
}

export class SealAdminClient {
  private readonly baseUrl: string;

  constructor(
    baseUrl: string,
    private readonly adminToken: string,
  ) {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
  }

  private headers(): Record<string, string> {
    return {
      authorization: `Bearer ${this.adminToken}`,
      "content-type": "application/json",
    };
  }

  private async requestJson<T>(path: string, init?: RequestInit): Promise<T> {
    const resp = await fetch(`${this.baseUrl}${path}`, init);
    const text = await resp.text();
    if (!resp.ok) {
      throw new Error(`seal-host admin ${path} failed (${resp.status}): ${text}`);
    }
    return JSON.parse(text) as T;
  }

  health(): Promise<AdminHealthResponse> {
    return this.requestJson<AdminHealthResponse>("/admin/health");
  }

  state(): Promise<AdminStateResponse> {
    return this.requestJson<AdminStateResponse>("/admin/state", { headers: this.headers() });
  }

  audit(sinceSeq = 0, limit = 100): Promise<AuditPageResponse> {
    return this.requestJson<AuditPageResponse>(
      `/admin/audit?since_seq=${sinceSeq}&limit=${limit}`,
      { headers: this.headers() },
    );
  }

  promote(
    machineId: string,
    fromPoint: string,
    allowedRoutes: readonly string[],
    reason = "operator_promote",
  ): Promise<PromotionRecord> {
    return this.requestJson<PromotionRecord>("/admin/promote", {
      method: "POST",
      headers: this.headers(),
      body: JSON.stringify({
        machine_id: machineId,
        from_point: fromPoint,
        allowed_routes: allowedRoutes,
        reason,
      }),
    });
  }

  revoke(
    machineId: string,
    reason = "operator_revoke",
    reAttest = true,
  ): Promise<RevokeAdminResponse> {
    return this.requestJson<RevokeAdminResponse>("/admin/revoke", {
      method: "POST",
      headers: this.headers(),
      body: JSON.stringify({
        machine_id: machineId,
        reason,
        re_attest: reAttest,
      }),
    });
  }
}
