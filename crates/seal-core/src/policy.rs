use crate::crypto::spiffe_id;
use crate::error::SealError;
use crate::proto::hosted::Placed;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProxyRouteConfig {
    pub name: String,
    pub upstream: String,
    pub secret_env: String,
    #[serde(default = "default_header_name")]
    pub header_name: String,
    #[serde(default = "default_header_prefix")]
    pub header_prefix: String,
    #[serde(default)]
    pub required_labels: HashMap<String, String>,
    #[serde(default)]
    pub allow_forked: bool,
}

fn default_header_name() -> String {
    "Authorization".to_owned()
}

fn default_header_prefix() -> String {
    "Bearer ".to_owned()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KnownMachineRecord {
    pub machine_id: String,
    pub first_seen_from: Option<String>,
    pub first_seen_at_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PromotionRecord {
    pub machine_id: String,
    pub from_point: String,
    pub allowed_routes: Vec<String>,
    pub promoted_at_unix: u64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EnclaveOwnerRecord {
    pub key_name: String,
    pub owner_machine_id: String,
    pub public_key_b64: String,
    pub exclusive: bool,
    pub created_at_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuditEvent {
    pub seq: u64,
    pub at_unix: u64,
    pub node: String,
    pub kind: String,
    pub machine_id: Option<String>,
    pub from_point: Option<String>,
    pub detail: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CallerContext {
    pub machine_id: String,
    pub name: String,
    pub from_point: Option<String>,
    pub spiffe_id: String,
    pub is_forked: bool,
    pub is_promoted: bool,
    pub quarantined: bool,
    pub token_epoch: u64,
}

pub fn evaluate_caller(
    placed: &Placed,
    known: Option<&KnownMachineRecord>,
    promotion: Option<&PromotionRecord>,
    token_epoch: u64,
    trust_domain: &str,
) -> CallerContext {
    // Latch semantics: once first_seen_from is recorded, a waking original VM's temporary
    // Placed.from never overwrites None, and a Running clone's cleared Placed.from never clears Some(pnt).
    let effective_from = match known {
        Some(record) => record.first_seen_from.clone(),
        None => placed.from.clone(),
    };
    let is_forked = effective_from.is_some();
    let promoted_by_store = match (&effective_from, promotion) {
        (Some(pnt), Some(promo)) => promo.machine_id == placed.id && promo.from_point == *pnt,
        _ => false,
    };
    let promoted_by_label = match (&effective_from, placed.labels.get("seal.promote")) {
        (Some(pnt), Some(label_pnt)) => label_pnt == pnt,
        _ => false,
    };
    let is_promoted = is_forked && (promoted_by_store || promoted_by_label);
    let quarantined = is_forked && !is_promoted;
    let spiffe = spiffe_id(trust_domain, &placed.id, effective_from.as_deref());

    CallerContext {
        machine_id: placed.id.clone(),
        name: placed.name.clone(),
        from_point: effective_from,
        spiffe_id: spiffe,
        is_forked,
        is_promoted,
        quarantined,
        token_epoch,
    }
}

pub fn route_allowed_by_promotion(
    placed: &Placed,
    effective_from: &str,
    promotion: Option<&PromotionRecord>,
    route_name: &str,
) -> bool {
    if let Some(promo) = promotion {
        if promo.machine_id == placed.id && promo.from_point == effective_from {
            if promo.allowed_routes.iter().any(|r| r == "*" || r == route_name) {
                return true;
            }
        }
    }
    if placed.labels.get("seal.promote").map(String::as_str) == Some(effective_from) {
        match placed.labels.get("seal.routes") {
            None => return true,
            Some(list) => {
                if list
                    .split(',')
                    .map(str::trim)
                    .any(|r| r == "*" || r == route_name)
                {
                    return true;
                }
            }
        }
    }
    false
}

pub fn evaluate_proxy_route(
    ctx: &CallerContext,
    placed: &Placed,
    promotion: Option<&PromotionRecord>,
    routes: &[ProxyRouteConfig],
    route_name: &str,
) -> Result<ProxyRouteConfig, SealError> {
    let route = routes
        .iter()
        .find(|r| r.name == route_name)
        .cloned()
        .ok_or_else(|| SealError::route_not_found(route_name))?;

    for (k, expected) in &route.required_labels {
        if placed.labels.get(k) != Some(expected) {
            return Err(SealError::missing_label(k, expected));
        }
    }

    if ctx.is_forked && !route.allow_forked {
        let allowed = match ctx.from_point.as_deref() {
            Some(pnt) => route_allowed_by_promotion(placed, pnt, promotion, route_name),
            None => false,
        };
        if !allowed {
            return Err(SealError::fork_quarantined(
                &ctx.machine_id,
                ctx.from_point.clone(),
                format!("proxy route '{route_name}'"),
            ));
        }
    }

    Ok(route)
}

/// Returns Ok(true) if caller should create a new owner record, Ok(false) if caller already owns it.
pub fn evaluate_enclave_create(
    ctx: &CallerContext,
    existing: Option<&EnclaveOwnerRecord>,
    exclusive: bool,
) -> Result<bool, SealError> {
    if ctx.quarantined && exclusive {
        return Err(SealError::fork_quarantined(
            &ctx.machine_id,
            ctx.from_point.clone(),
            "exclusive enclave key creation",
        ));
    }
    match existing {
        Some(owner) if owner.owner_machine_id == ctx.machine_id => Ok(false),
        Some(owner) => Err(SealError::clone_signing_blocked(
            &owner.key_name,
            &owner.owner_machine_id,
            &ctx.machine_id,
            ctx.from_point.clone(),
        )),
        None => Ok(true),
    }
}

pub fn evaluate_enclave_sign(
    ctx: &CallerContext,
    owner: Option<&EnclaveOwnerRecord>,
) -> Result<(), SealError> {
    let owner = match owner {
        Some(o) => o,
        None => return Err(SealError::key_not_found("<unknown>")),
    };
    if owner.owner_machine_id != ctx.machine_id {
        return Err(SealError::clone_signing_blocked(
            &owner.key_name,
            &owner.owner_machine_id,
            &ctx.machine_id,
            ctx.from_point.clone(),
        ));
    }
    if owner.exclusive && ctx.quarantined {
        return Err(SealError::fork_quarantined(
            &ctx.machine_id,
            ctx.from_point.clone(),
            format!("enclave key '{}'", owner.key_name),
        ));
    }
    Ok(())
}
