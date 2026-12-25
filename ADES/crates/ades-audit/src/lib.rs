use ades_domain::{AppError, AppResult, AuditEvent};
use serde::Serialize;
use sha2::{Digest, Sha256};

pub const AUDIT_GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Serialize)]
struct AuditHashInput<'a> {
    event_id: &'a str,
    timestamp: &'a str,
    actor: &'a str,
    action: &'a str,
    source_id: Option<&'a str>,
    snapshot_id: Option<&'a str>,
    policy_decision_id: Option<&'a str>,
    proposal_id: Option<&'a str>,
    outcome: &'a str,
    before_ref: Option<&'a str>,
    after_ref: Option<&'a str>,
    details_json: &'a str,
    schema_version: &'a str,
    redaction_status: &'a str,
    prev_hash: &'a str,
}

pub fn compute_hash(event: &AuditEvent) -> String {
    let input = AuditHashInput {
        event_id: &event.event_id,
        timestamp: &event.timestamp,
        actor: &event.actor,
        action: &event.action,
        source_id: event.source_id.as_deref(),
        snapshot_id: event.snapshot_id.as_deref(),
        policy_decision_id: event.policy_decision_id.as_deref(),
        proposal_id: event.proposal_id.as_deref(),
        outcome: &event.outcome,
        before_ref: event.before_ref.as_deref(),
        after_ref: event.after_ref.as_deref(),
        details_json: &event.details_json,
        schema_version: &event.schema_version,
        redaction_status: &event.redaction_status,
        prev_hash: &event.prev_hash,
    };
    let payload = serde_json::to_string(&input).unwrap_or_else(|_| "invalid".to_string());
    let digest = Sha256::digest(payload.as_bytes());
    hex::encode(digest)
}

pub fn verify_events(events: &[AuditEvent]) -> AppResult<()> {
    let mut prev = AUDIT_GENESIS_HASH.to_string();
    for event in events {
        if event.prev_hash != prev {
            return Err(AppError::Audit(format!(
                "audit prev-hash mismatch at event {}: expected {}, got {}",
                event.event_id, prev, event.prev_hash
            )));
        }
        let actual = compute_hash(event);
        if actual != event.hash {
            return Err(AppError::Audit(format!(
                "audit hash mismatch at event {}: expected {}, got {}",
                event.event_id, event.hash, actual
            )));
        }
        prev = event.hash.clone();
    }
    Ok(())
}
