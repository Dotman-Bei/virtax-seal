use seal_core::policy::{
    AuditEvent, EnclaveOwnerRecord, KnownMachineRecord, PromotionRecord,
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;
use std::time::{SystemTime, UNIX_EPOCH};

const KNOWN_FILE: &str = "known-machines.json";
const ENCLAVE_FILE: &str = "enclave-owners.json";
const PROMOTIONS_FILE: &str = "promotions.json";
const REVOCATIONS_FILE: &str = "revocations.json";
const AUDIT_FILE: &str = "audit.jsonl";

#[derive(Debug, Clone, Serialize)]
pub struct StoreSnapshot {
    pub known_machines: BTreeMap<String, KnownMachineRecord>,
    pub enclave_keys: BTreeMap<String, EnclaveOwnerRecord>,
    pub promotions: BTreeMap<String, PromotionRecord>,
    pub revocations: BTreeMap<String, u64>,
    pub audit_count: usize,
}

#[derive(Default)]
struct InnerState {
    known_machines: BTreeMap<String, KnownMachineRecord>,
    enclave_keys: BTreeMap<String, EnclaveOwnerRecord>,
    promotions: BTreeMap<String, PromotionRecord>,
    revocations: BTreeMap<String, u64>,
    audit_events: Vec<AuditEvent>,
    next_seq: u64,
}

pub struct DataStore {
    data_dir: PathBuf,
    node: String,
    inner: RwLock<InnerState>,
    tmp_seq: AtomicU64,
}

impl DataStore {
    pub fn open(data_dir: PathBuf, node: String) -> Result<Self, String> {
        fs::create_dir_all(&data_dir)
            .map_err(|e| format!("create data dir {}: {e}", data_dir.display()))?;

        let known_machines: BTreeMap<String, KnownMachineRecord> =
            load_json_or_default(&data_dir.join(KNOWN_FILE))?;
        let enclave_keys: BTreeMap<String, EnclaveOwnerRecord> =
            load_json_or_default(&data_dir.join(ENCLAVE_FILE))?;
        let promotions: BTreeMap<String, PromotionRecord> =
            load_json_or_default(&data_dir.join(PROMOTIONS_FILE))?;
        let revocations: BTreeMap<String, u64> =
            load_json_or_default(&data_dir.join(REVOCATIONS_FILE))?;
        let audit_events = load_audit_jsonl(&data_dir.join(AUDIT_FILE))?;
        let next_seq = audit_events.iter().map(|e| e.seq).max().unwrap_or(0);

        Ok(Self {
            data_dir,
            node,
            inner: RwLock::new(InnerState {
                known_machines,
                enclave_keys,
                promotions,
                revocations,
                audit_events,
                next_seq,
            }),
            tmp_seq: AtomicU64::new(1),
        })
    }

    pub fn latch_machine(
        &self,
        machine_id: &str,
        placed_from: Option<String>,
        hook_moment: Option<&str>,
    ) -> Result<KnownMachineRecord, String> {
        let mut guard = self.inner.write().map_err(|_| "store lock poisoned".to_owned())?;
        if let Some(existing) = guard.known_machines.get(machine_id).cloned() {
            return Ok(existing);
        }
        let latched_from = match (placed_from, hook_moment) {
            (Some(pnt), _) => Some(pnt),
            (None, Some("after-start-from-point")) => Some("hook-detected".to_owned()),
            (None, _) => None,
        };
        let record = KnownMachineRecord {
            machine_id: machine_id.to_owned(),
            first_seen_from: latched_from,
            first_seen_at_unix: now_unix(),
        };
        guard
            .known_machines
            .insert(machine_id.to_owned(), record.clone());
        if let Err(err) = self.write_json_atomic(KNOWN_FILE, &guard.known_machines) {
            guard.known_machines.remove(machine_id);
            return Err(err);
        }
        Ok(record)
    }

    pub fn get_known_machine(&self, machine_id: &str) -> Option<KnownMachineRecord> {
        self.inner
            .read()
            .ok()?
            .known_machines
            .get(machine_id)
            .cloned()
    }

    pub fn get_promotion(&self, machine_id: &str) -> Option<PromotionRecord> {
        self.inner
            .read()
            .ok()?
            .promotions
            .get(machine_id)
            .cloned()
    }

    pub fn upsert_promotion(&self, record: PromotionRecord) -> Result<PromotionRecord, String> {
        let mut guard = self.inner.write().map_err(|_| "store lock poisoned".to_owned())?;
        let key = record.machine_id.clone();
        let prev = guard.promotions.insert(key.clone(), record.clone());
        if let Err(err) = self.write_json_atomic(PROMOTIONS_FILE, &guard.promotions) {
            match prev {
                Some(old) => {
                    guard.promotions.insert(key, old);
                }
                None => {
                    guard.promotions.remove(&key);
                }
            }
            return Err(err);
        }
        Ok(record)
    }

    pub fn get_epoch(&self, machine_id: &str) -> u64 {
        self.inner
            .read()
            .ok()
            .and_then(|g| g.revocations.get(machine_id).copied())
            .unwrap_or(0)
    }

    pub fn bump_epoch(&self, machine_id: &str) -> Result<u64, String> {
        let mut guard = self.inner.write().map_err(|_| "store lock poisoned".to_owned())?;
        let prev = guard.revocations.get(machine_id).copied();
        let next = prev.unwrap_or(0).saturating_add(1);
        guard.revocations.insert(machine_id.to_owned(), next);
        if let Err(err) = self.write_json_atomic(REVOCATIONS_FILE, &guard.revocations) {
            match prev {
                Some(old) => {
                    guard.revocations.insert(machine_id.to_owned(), old);
                }
                None => {
                    guard.revocations.remove(machine_id);
                }
            }
            return Err(err);
        }
        Ok(next)
    }

    pub fn get_enclave_owner(&self, key_name: &str) -> Option<EnclaveOwnerRecord> {
        self.inner
            .read()
            .ok()?
            .enclave_keys
            .get(key_name)
            .cloned()
    }

    pub fn insert_enclave_owner(&self, record: EnclaveOwnerRecord) -> Result<(), String> {
        let mut guard = self.inner.write().map_err(|_| "store lock poisoned".to_owned())?;
        let key = record.key_name.clone();
        let prev = guard.enclave_keys.insert(key.clone(), record);
        if let Err(err) = self.write_json_atomic(ENCLAVE_FILE, &guard.enclave_keys) {
            match prev {
                Some(old) => {
                    guard.enclave_keys.insert(key, old);
                }
                None => {
                    guard.enclave_keys.remove(&key);
                }
            }
            return Err(err);
        }
        Ok(())
    }

    pub fn append_audit(
        &self,
        kind: &str,
        machine_id: Option<String>,
        from_point: Option<String>,
        detail: Value,
    ) -> Result<AuditEvent, String> {
        let mut guard = self.inner.write().map_err(|_| "store lock poisoned".to_owned())?;
        let seq = guard.next_seq.saturating_add(1);
        let event = AuditEvent {
            seq,
            at_unix: now_unix(),
            node: self.node.clone(),
            kind: kind.to_owned(),
            machine_id,
            from_point,
            detail,
        };
        let mut line = serde_json::to_string(&event)
            .map_err(|e| format!("serialize audit event: {e}"))?;
        line.push('\n');

        let path = self.data_dir.join(AUDIT_FILE);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| format!("open audit log {}: {e}", path.display()))?;
        file.write_all(line.as_bytes())
            .map_err(|e| format!("write audit log: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("sync audit log: {e}"))?;
        guard.next_seq = seq;
        guard.audit_events.push(event.clone());
        Ok(event)
    }

    pub fn query_audit(&self, since_seq: u64, limit: usize) -> (Vec<AuditEvent>, u64) {
        let capped = limit.clamp(1, 1000);
        let guard = match self.inner.read() {
            Ok(g) => g,
            Err(_) => return (Vec::new(), since_seq),
        };
        let events: Vec<AuditEvent> = guard
            .audit_events
            .iter()
            .filter(|e| e.seq > since_seq)
            .take(capped)
            .cloned()
            .collect();
        let next_seq = events.last().map(|e| e.seq).unwrap_or(since_seq);
        (events, next_seq)
    }

    pub fn snapshot(&self) -> StoreSnapshot {
        let guard = self.inner.read().expect("store lock poisoned");
        StoreSnapshot {
            known_machines: guard.known_machines.clone(),
            enclave_keys: guard.enclave_keys.clone(),
            promotions: guard.promotions.clone(),
            revocations: guard.revocations.clone(),
            audit_count: guard.audit_events.len(),
        }
    }

    fn write_json_atomic<T: Serialize>(&self, filename: &str, value: &T) -> Result<(), String> {
        let seq = self.tmp_seq.fetch_add(1, Ordering::Relaxed);
        let tmp_name = format!("{filename}.tmp.{}.{seq}", std::process::id());
        let tmp_path = self.data_dir.join(tmp_name);
        let target_path = self.data_dir.join(filename);
        let bytes = serde_json::to_vec_pretty(value)
            .map_err(|e| format!("serialize {filename}: {e}"))?;
        let mut f = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&tmp_path)
            .map_err(|e| format!("open temp {}: {e}", tmp_path.display()))?;
        if let Err(err) = f
            .write_all(&bytes)
            .map_err(|e| format!("write temp {}: {e}", tmp_path.display()))
            .and_then(|()| {
                f.sync_all()
                    .map_err(|e| format!("sync temp {}: {e}", tmp_path.display()))
            })
        {
            drop(f);
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }
        drop(f);
        if let Err(e) = fs::rename(&tmp_path, &target_path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!(
                "rename {} -> {}: {e}",
                tmp_path.display(),
                target_path.display()
            ));
        }
        Ok(())
    }
}

fn load_json_or_default<T: DeserializeOwned + Default>(path: &Path) -> Result<T, String> {
    if !path.exists() {
        return Ok(T::default());
    }
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("read {}: {e}", path.display()))?;
    if raw.trim().is_empty() {
        return Ok(T::default());
    }
    serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", path.display()))
}

fn load_audit_jsonl(path: &Path) -> Result<Vec<AuditEvent>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let f = fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut out = Vec::new();
    for line in BufReader::new(f).lines() {
        let l = line.map_err(|e| format!("read line {}: {e}", path.display()))?;
        if l.trim().is_empty() {
            continue;
        }
        let ev: AuditEvent = serde_json::from_str(&l)
            .map_err(|e| format!("parse audit line in {}: {e}", path.display()))?;
        out.push(ev);
    }
    Ok(out)
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
