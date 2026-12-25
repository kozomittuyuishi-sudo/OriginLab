use ades_domain::*;
use uuid::Uuid;

pub const POLICY_VERSION: &str = "m1-0-readonly-1";

pub struct OperationRequest {
    pub operation: OperationKind,
    pub source_id: String,
    pub permission_mode: PermissionMode,
    pub read_only: bool,
    pub actor: String,
    pub timestamp: String,
}

pub struct ReadOnlyPolicy;

impl ReadOnlyPolicy {
    pub fn evaluate(&self, request: &OperationRequest) -> PolicyDecision {
        let decision_id = format!("pol-{}", Uuid::new_v4());
        let allowed = matches!(
            request.operation,
            OperationKind::InspectSchema | OperationKind::InspectQueryPlan
        ) && (request.read_only || request.permission_mode == PermissionMode::ReadOnly);

        let (decision, reasons) = if allowed {
            (
                PolicyDecisionType::Allow,
                vec!["read-only inspection is permitted within configured source permissions".to_string()],
            )
        } else if matches!(
            request.operation,
            OperationKind::InspectSchema | OperationKind::InspectQueryPlan
        ) {
            (
                PolicyDecisionType::Deny,
                vec!["source permission is not read-only and no write executor is available".to_string()],
            )
        } else {
            (
                PolicyDecisionType::Deny,
                vec!["M1.0 has no write, delete, DDL, or autonomous action executor".to_string()],
            )
        };

        PolicyDecision {
            decision_id,
            decision,
            policy_version: POLICY_VERSION.to_string(),
            actor: request.actor.clone(),
            source_id: request.source_id.clone(),
            action_type: format!("{:?}", request.operation),
            scope: "M1.0 read-only inspection".to_string(),
            reasons,
            created_at: request.timestamp.clone(),
            expires_at: None,
        }
    }
}
