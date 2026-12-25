use serde::{Deserialize, Serialize};

use crate::contracts::*;
use crate::enums::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionProposal {
    pub action_id: String,
    pub action_type: String,
    pub intended_effect: String,
    pub source_id: String,
    pub scope: String,
    pub action_class: ActionClass,
    pub preconditions: Vec<String>,
    pub expected_postconditions: Vec<String>,
    pub policy_decision_id: Option<String>,
    pub required_approval: bool,
    pub recovery_undo_ref: Option<String>,
    pub expiry: Option<String>,
    pub idempotency_key: String,
    pub requestor: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDecision {
    pub decision_id: String,
    pub decision: PolicyDecisionType,
    pub policy_version: String,
    pub actor: String,
    pub source_id: String,
    pub action_type: String,
    pub scope: String,
    pub reasons: Vec<String>,
    pub created_at: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PolicyDecisionType {
    Allow,
    Deny,
    RequireApproval,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub event_id: String,
    pub timestamp: String,
    pub actor: String,
    pub action: String,
    pub source_id: Option<String>,
    pub snapshot_id: Option<String>,
    pub policy_decision_id: Option<String>,
    pub proposal_id: Option<String>,
    pub outcome: String,
    pub before_ref: Option<String>,
    pub after_ref: Option<String>,
    pub details_json: String,
    pub schema_version: String,
    pub redaction_status: String,
    pub prev_hash: String,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportManifest {
    pub report_id: String,
    pub version: String,
    pub subject: String,
    pub snapshot_id: String,
    pub rule_pack_id: String,
    pub rule_pack_version: String,
    pub knowledge_version: String,
    pub adapter_version: String,
    pub ades_version: String,
    pub finding_ids: Vec<String>,
    pub recommendation_ids: Vec<String>,
    pub consistency: ConsistencyStatement,
    pub schema_version: String,
    pub integrity_digest: String,
    pub created_at: String,
}
