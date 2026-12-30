use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SvidMaterial {
    pub spiffe_id: String,
    pub machine_id: String,
    pub from_point: Option<String>,
    pub quarantined: bool,
    pub token_epoch: u64,
    pub expires_at_unix: u64,
    pub jti: String,
    pub cert_pem: String,
    pub ca_cert_pem: String,
    pub private_key_pem: String,
    pub jwt: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScrubReport {
    pub scrubbed_files: u32,
    pub zeroized_bytes: u64,
}

pub fn write_svid_bundle(run_dir: &Path, mat: &SvidMaterial) -> Result<(), String> {
    fs::create_dir_all(run_dir)
        .map_err(|e| format!("create run_dir {}: {e}", run_dir.display()))?;
    let _ = fs::set_permissions(run_dir, fs::Permissions::from_mode(0o755));

    let chain_pem = format!("{}\n{}", mat.cert_pem.trim_end(), mat.ca_cert_pem.trim_end());
    atomic_write(&run_dir.join("svid.crt"), chain_pem.as_bytes(), 0o644)?;
    atomic_write(&run_dir.join("svid.key"), mat.private_key_pem.as_bytes(), 0o600)?;
    atomic_write(&run_dir.join("svid.jwt"), mat.jwt.as_bytes(), 0o600)?;

    let identity = json!({
        "machine_id": mat.machine_id,
        "spiffe_id": mat.spiffe_id,
        "from_point": mat.from_point,
        "quarantined": mat.quarantined,
        "token_epoch": mat.token_epoch,
        "jti": mat.jti,
        "expires_at_unix": mat.expires_at_unix,
    });
    let id_bytes =
        serde_json::to_vec_pretty(&identity).map_err(|e| format!("serialize identity.json: {e}"))?;
    atomic_write(&run_dir.join("identity.json"), &id_bytes, 0o644)?;
    Ok(())
}

pub fn svid_files_present(run_dir: &Path) -> bool {
    run_dir.join("svid.crt").exists()
        && run_dir.join("svid.key").exists()
        && run_dir.join("svid.jwt").exists()
}

pub fn pre_capture_files_absent(run_dir: &Path) -> bool {
    !run_dir.join("svid.key").exists() && !run_dir.join("svid.jwt").exists()
}

pub fn scrub_run_dir(run_dir: &Path) -> Result<ScrubReport, String> {
    let mut report = ScrubReport::default();

    for name in ["svid.key", "svid.jwt", "svid.crt", "entropy.seed"] {
        let path = run_dir.join(name);
        match zeroize_and_unlink(&path) {
            Ok(Some(bytes)) => {
                report.scrubbed_files += 1;
                report.zeroized_bytes = report.zeroized_bytes.saturating_add(bytes);
            }
            Ok(None) => {}
            Err(e) => return Err(e),
        }
    }

    let id_path = run_dir.join("identity.json");
    match fs::remove_file(&id_path) {
        Ok(()) => report.scrubbed_files += 1,
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(format!("unlink {}: {e}", id_path.display())),
    }

    Ok(report)
}

fn zeroize_and_unlink(path: &Path) -> Result<Option<u64>, String> {
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("stat {}: {e}", path.display())),
    };
    let len = meta.len();
    if len > 0 {
        let mut f = OpenOptions::new()
            .write(true)
            .open(path)
            .map_err(|e| format!("open for zeroize {}: {e}", path.display()))?;
        let zeros = vec![0u8; len as usize];
        f.write_all(&zeros)
            .map_err(|e| format!("zeroize write {}: {e}", path.display()))?;
        f.sync_all()
            .map_err(|e| format!("zeroize sync {}: {e}", path.display()))?;
    }
    match fs::remove_file(path) {
        Ok(()) => Ok(Some(len)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("unlink {}: {e}", path.display())),
    }
}

pub fn rotate_machine_id(machine_id_path: &Path, entropy: &[u8]) -> Result<String, String> {
    let digest = Sha256::digest(entropy);
    let new_id = hex::encode(&digest[..16]);
    let content = format!("{new_id}\n");

    let parent = machine_id_path
        .parent()
        .ok_or_else(|| "machine_id_path has no parent directory".to_owned())?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("create parent dir {}: {e}", parent.display()))?;
    let tmp = parent.join(format!(".machine-id.seal-tmp.{}", std::process::id()));
    let mut f = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)
        .map_err(|e| format!("create temp machine-id {}: {e}", tmp.display()))?;
    f.write_all(content.as_bytes())
        .map_err(|e| format!("write temp machine-id: {e}"))?;
    f.sync_all()
        .map_err(|e| format!("sync temp machine-id: {e}"))?;
    drop(f);
    fs::set_permissions(&tmp, fs::Permissions::from_mode(0o444))
        .map_err(|e| format!("chmod temp machine-id: {e}"))?;
    fs::rename(&tmp, machine_id_path).map_err(|e| {
        format!(
            "rename {} -> {}: {e}",
            tmp.display(),
            machine_id_path.display()
        )
    })?;
    Ok(new_id)
}

/// Stirs `/dev/urandom` (best-effort, non-fatal; Virtax v0.1.27 handles kernel CRNG reseeding
/// on fork, plain writes stir pool state without crediting kernel entropy counts) and atomically
/// writes `<run_dir>/entropy.seed` (0600) for userspace PRNGs.
pub fn stir_entropy_and_seed(
    run_dir: &Path,
    urandom_path: &Path,
    entropy: &[u8],
) -> Result<(), String> {
    fs::create_dir_all(run_dir)
        .map_err(|e| format!("create run_dir {}: {e}", run_dir.display()))?;
    if let Ok(mut f) = OpenOptions::new().write(true).open(urandom_path) {
        let _ = f.write_all(entropy);
    }
    atomic_write(&run_dir.join("entropy.seed"), entropy, 0o600)?;
    Ok(())
}

pub fn signal_registered_pids(run_dir: &Path) -> u32 {
    let path = run_dir.join("pids.list");
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(_) => return 0,
    };
    let mut signaled = 0u32;
    for line in raw.lines() {
        if let Ok(pid) = line.trim().parse::<i32>() {
            if pid > 1 {
                // SAFETY: Sending SIGHUP to a positive registered workload PID on Linux.
                let rc = unsafe { libc::kill(pid, libc::SIGHUP) };
                if rc == 0 {
                    signaled += 1;
                }
            }
        }
    }
    signaled
}

fn atomic_write(path: &Path, bytes: &[u8], mode: u32) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| format!("path {} has no parent", path.display()))?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("invalid file name {}", path.display()))?;
    let tmp = parent.join(format!(".{file_name}.tmp.{}", std::process::id()));

    let mut f = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(mode)
        .open(&tmp)
        .map_err(|e| format!("open temp {}: {e}", tmp.display()))?;
    f.write_all(bytes)
        .map_err(|e| format!("write temp {}: {e}", tmp.display()))?;
    f.sync_all()
        .map_err(|e| format!("sync temp {}: {e}", tmp.display()))?;
    drop(f);
    fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))
        .map_err(|e| format!("chmod temp {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path)
        .map_err(|e| format!("rename {} -> {}: {e}", tmp.display(), path.display()))?;
    Ok(())
}
