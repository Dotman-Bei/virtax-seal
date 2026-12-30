const encoder = new TextEncoder();
const decoder = new TextDecoder();

export interface GuestHookRecord {
  moment: string;
  atUnix: number;
  durationMs: number;
  scrubbedFiles: number;
  zeroizedBytes: number;
  preCaptureFilesAbsent: boolean;
  note: string;
}

export interface GuestStatus {
  machineId: string;
  machineIdFile: string;
  spiffeId: string;
  svidPresent: boolean;
  svidExpiresUnix: number;
  tokenEpoch: number;
  entropyReseededCount: number;
  revokedCount: number;
  hookHistory: GuestHookRecord[];
}

export interface GuestRefresh {
  spiffeId: string;
  svidExpiresUnix: number;
  tokenEpoch: number;
  durationMs: number;
}

export interface GuestRevoke {
  scrubbedFiles: number;
  zeroizedBytes: number;
  reAttested: boolean;
  newSpiffeId: string;
  newTokenEpoch: number;
  durationMs: number;
}

function writeVarint(out: number[], value: number | bigint): void {
  let v = typeof value === "bigint" ? value : BigInt(value);
  if (v < 0n) v = 0n;
  while (v >= 0x80n) {
    out.push(Number((v & 0x7fn) | 0x80n));
    v >>= 7n;
  }
  out.push(Number(v));
}

function writeTag(out: number[], field: number, wireType: number): void {
  writeVarint(out, (field << 3) | wireType);
}

function writeString(out: number[], field: number, value: string): void {
  if (!value) return;
  const bytes = encoder.encode(value);
  writeTag(out, field, 2);
  writeVarint(out, bytes.length);
  for (const b of bytes) out.push(b);
}

function writeBytes(out: number[], field: number, bytes: Uint8Array): void {
  writeTag(out, field, 2);
  writeVarint(out, bytes.length);
  for (const b of bytes) out.push(b);
}

function writeUint(out: number[], field: number, value: number): void {
  if (!value) return;
  writeTag(out, field, 0);
  writeVarint(out, value);
}

function writeBool(out: number[], field: number, value: boolean): void {
  if (!value) return;
  writeTag(out, field, 0);
  out.push(1);
}

class Reader {
  pos = 0;
  constructor(private readonly buf: Uint8Array) {}
  eof(): boolean {
    return this.pos >= this.buf.length;
  }
  varint(): bigint {
    let result = 0n;
    let shift = 0n;
    while (this.pos < this.buf.length) {
      const byte = this.buf[this.pos++]!;
      result |= BigInt(byte & 0x7f) << shift;
      if ((byte & 0x80) === 0) return result;
      shift += 7n;
    }
    throw new Error("truncated protobuf varint");
  }
  bytes(): Uint8Array {
    const len = Number(this.varint());
    const slice = this.buf.subarray(this.pos, this.pos + len);
    this.pos += len;
    return slice;
  }
  string(): string {
    return decoder.decode(this.bytes());
  }
  skip(wireType: number): void {
    if (wireType === 0) {
      this.varint();
    } else if (wireType === 1) {
      this.pos += 8;
    } else if (wireType === 2) {
      this.bytes();
    } else if (wireType === 5) {
      this.pos += 4;
    } else {
      throw new Error(`unsupported protobuf wire type ${wireType}`);
    }
  }
}

export function encodeStatusRequest(): Uint8Array {
  return new Uint8Array(0);
}

export function encodeRefreshRequest(reason: string): Uint8Array {
  const out: number[] = [];
  writeString(out, 1, reason);
  return new Uint8Array(out);
}

export function encodeRevokeRequest(reason: string, reAttest: boolean): Uint8Array {
  const out: number[] = [];
  writeString(out, 1, reason);
  writeBool(out, 2, reAttest);
  return new Uint8Array(out);
}

function decodeHookRecord(bytes: Uint8Array): GuestHookRecord {
  const r = new Reader(bytes);
  const rec: GuestHookRecord = {
    moment: "",
    atUnix: 0,
    durationMs: 0,
    scrubbedFiles: 0,
    zeroizedBytes: 0,
    preCaptureFilesAbsent: false,
    note: "",
  };
  while (!r.eof()) {
    const tag = Number(r.varint());
    const field = tag >>> 3;
    const wt = tag & 7;
    if (field === 1 && wt === 2) rec.moment = r.string();
    else if (field === 2 && wt === 0) rec.atUnix = Number(r.varint());
    else if (field === 3 && wt === 0) rec.durationMs = Number(r.varint());
    else if (field === 4 && wt === 0) rec.scrubbedFiles = Number(r.varint());
    else if (field === 5 && wt === 0) rec.zeroizedBytes = Number(r.varint());
    else if (field === 6 && wt === 0) rec.preCaptureFilesAbsent = r.varint() !== 0n;
    else if (field === 7 && wt === 2) rec.note = r.string();
    else r.skip(wt);
  }
  return rec;
}

export function decodeStatusResponse(bytes: Uint8Array): GuestStatus {
  const r = new Reader(bytes);
  const out: GuestStatus = {
    machineId: "",
    machineIdFile: "",
    spiffeId: "",
    svidPresent: false,
    svidExpiresUnix: 0,
    tokenEpoch: 0,
    entropyReseededCount: 0,
    revokedCount: 0,
    hookHistory: [],
  };
  while (!r.eof()) {
    const tag = Number(r.varint());
    const field = tag >>> 3;
    const wt = tag & 7;
    if (field === 1 && wt === 2) out.machineId = r.string();
    else if (field === 2 && wt === 2) out.machineIdFile = r.string();
    else if (field === 3 && wt === 2) out.spiffeId = r.string();
    else if (field === 4 && wt === 0) out.svidPresent = r.varint() !== 0n;
    else if (field === 5 && wt === 0) out.svidExpiresUnix = Number(r.varint());
    else if (field === 6 && wt === 0) out.tokenEpoch = Number(r.varint());
    else if (field === 7 && wt === 0) out.entropyReseededCount = Number(r.varint());
    else if (field === 8 && wt === 0) out.revokedCount = Number(r.varint());
    else if (field === 9 && wt === 2) out.hookHistory.push(decodeHookRecord(r.bytes()));
    else r.skip(wt);
  }
  return out;
}

export function decodeRefreshResponse(bytes: Uint8Array): GuestRefresh {
  const r = new Reader(bytes);
  const out: GuestRefresh = { spiffeId: "", svidExpiresUnix: 0, tokenEpoch: 0, durationMs: 0 };
  while (!r.eof()) {
    const tag = Number(r.varint());
    const field = tag >>> 3;
    const wt = tag & 7;
    if (field === 1 && wt === 2) out.spiffeId = r.string();
    else if (field === 2 && wt === 0) out.svidExpiresUnix = Number(r.varint());
    else if (field === 3 && wt === 0) out.tokenEpoch = Number(r.varint());
    else if (field === 4 && wt === 0) out.durationMs = Number(r.varint());
    else r.skip(wt);
  }
  return out;
}

export function decodeRevokeResponse(bytes: Uint8Array): GuestRevoke {
  const r = new Reader(bytes);
  const out: GuestRevoke = {
    scrubbedFiles: 0,
    zeroizedBytes: 0,
    reAttested: false,
    newSpiffeId: "",
    newTokenEpoch: 0,
    durationMs: 0,
  };
  while (!r.eof()) {
    const tag = Number(r.varint());
    const field = tag >>> 3;
    const wt = tag & 7;
    if (field === 1 && wt === 0) out.scrubbedFiles = Number(r.varint());
    else if (field === 2 && wt === 0) out.zeroizedBytes = Number(r.varint());
    else if (field === 3 && wt === 0) out.reAttested = r.varint() !== 0n;
    else if (field === 4 && wt === 2) out.newSpiffeId = r.string();
    else if (field === 5 && wt === 0) out.newTokenEpoch = Number(r.varint());
    else if (field === 6 && wt === 0) out.durationMs = Number(r.varint());
    else r.skip(wt);
  }
  return out;
}

export function encodeStatusResponseForTest(st: GuestStatus): Uint8Array {
  const out: number[] = [];
  writeString(out, 1, st.machineId);
  writeString(out, 2, st.machineIdFile);
  writeString(out, 3, st.spiffeId);
  writeBool(out, 4, st.svidPresent);
  writeUint(out, 5, st.svidExpiresUnix);
  writeUint(out, 6, st.tokenEpoch);
  writeUint(out, 7, st.entropyReseededCount);
  writeUint(out, 8, st.revokedCount);
  for (const h of st.hookHistory) {
    const hb: number[] = [];
    writeString(hb, 1, h.moment);
    writeUint(hb, 2, h.atUnix);
    writeUint(hb, 3, h.durationMs);
    writeUint(hb, 4, h.scrubbedFiles);
    writeUint(hb, 5, h.zeroizedBytes);
    writeBool(hb, 6, h.preCaptureFilesAbsent);
    writeString(hb, 7, h.note);
    writeBytes(out, 9, new Uint8Array(hb));
  }
  return new Uint8Array(out);
}
