use serde::{Deserialize, Serialize};

use crate::enums::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceDescriptor {
    pub source_id: String,
    pub engine_family: String,
    pub engine_version: String,
    pub adapter_id: String,
    pub adapter_version: String,
    pub connection_reference: String,
    pub permission_mode: PermissionMode,
    pub display_label: String,
    pub registered_at: String,
    pub last_observed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineIdentity {
    pub engine_family: String,
    pub engine_version: String,
    pub edition: Option<String>,
    pub mode: Option<String>,
    pub driver: Option<String>,
    pub architecture: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterIdentity {
    pub adapter_id: String,
    pub adapter_version: String,
    pub contract_version: String,
    pub capability_profile_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsistencyStatement {
    pub source_id: String,
    pub engine_version: String,
    pub observation_start: String,
    pub observation_end: String,
    pub isolation: Option<String>,
    pub schema_fingerprint: String,
    pub completeness: CompletenessState,
    pub freshness: String,
    pub guarantees: Vec<String>,
    pub non_guarantees: Vec<String>,
    pub failure_behavior: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservationSnapshot {
    pub snapshot_id: String,
    pub source_id: String,
    pub source_path: String,
    pub started_at: String,
    pub ended_at: String,
    pub engine: EngineIdentity,
    pub adapter: AdapterIdentity,
    pub schema_fingerprint: String,
    pub completeness: CompletenessState,
    pub consistency: ConsistencyStatement,
    pub evidence_ids: Vec<String>,
    pub unsupported: Vec<String>,
    pub warnings: Vec<String>,
    pub source_sha256_before: String,
    pub source_sha256_after: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityClaim {
    pub capability_id: String,
    pub operation_class: String,
    pub status: CapabilityStatus,
    pub preconditions: Option<String>,
    pub caveats: Option<String>,
    pub test_id: Option<String>,
    pub observed_at: String,
    pub origin: String,
    pub confidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityProfile {
    pub profile_id: String,
    pub profile_version: String,
    pub engine_scope: String,
    pub adapter_scope: String,
    pub claims: Vec<CapabilityClaim>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceRecord {
    pub evidence_id: String,
    pub source_id: String,
    pub snapshot_id: String,
    pub origin_locator: String,
    pub observed_at: String,
    pub engine_schema_context: String,
    pub derivation_method: String,
    pub derivation_version: String,
    pub completeness: CompletenessState,
    pub freshness: String,
    pub integrity_digest: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fact {
    pub fact_id: String,
    pub predicate: String,
    pub value: serde_json::Value,
    pub evidence_ids: Vec<String>,
    pub derivation: String,
    pub derivation_version: String,
    pub valid_from: String,
    pub valid_to: Option<String>,
    pub dependencies: Vec<String>,
    pub status: FactStatus,
    pub snapshot_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingTemplate {
    pub category: String,
    pub statement: String,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationTemplate {
    pub action_type: String,
    pub rationale: String,
    pub assumptions: Vec<String>,
    pub expected_impact: String,
    pub confidence: String,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleDefinition {
    pub rule_id: String,
    pub version: String,
    pub name: String,
    pub description: String,
    pub logic: RuleLogic,
    pub required_predicates: Vec<String>,
    pub severity: Severity,
    pub finding_template: FindingTemplate,
    pub recommendation_template: Option<RecommendationTemplate>,
    pub limitations: Vec<String>,
    pub test_fixtures: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RulePack {
    pub pack_id: String,
    pub version: String,
    pub name: String,
    pub ades_schema_version: String,
    pub engine_scope: String,
    pub rules: Vec<RuleDefinition>,
    pub provenance: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleEvaluation {
    pub evaluation_id: String,
    pub rule_id: String,
    pub rule_version: String,
    pub snapshot_id: String,
    pub result: EvaluationResult,
    pub missing_facts: Vec<String>,
    pub conflicting_facts: Vec<String>,
    pub stale_facts: Vec<String>,
    pub matched_conditions: Vec<String>,
    pub trace: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Abstention {
    pub reason_code: String,
    pub message: String,
    pub missing_facts: Vec<String>,
    pub conflicting_facts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub finding_id: String,
    pub version: String,
    pub rule_id: String,
    pub rule_version: String,
    pub snapshot_id: String,
    pub source_id: String,
    pub severity: Severity,
    pub category: String,
    pub statement: String,
    pub explanation: String,
    pub supporting_evidence: Vec<String>,
    pub contradicting_evidence: Vec<String>,
    pub matched_conditions: Vec<String>,
    pub freshness: String,
    pub uncertainty: String,
    pub limitations: Vec<String>,
    pub abstention: Option<Abstention>,
    pub recommendation_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub recommendation_id: String,
    pub version: String,
    pub finding_id: String,
    pub action_type: String,
    pub rationale: String,
    pub assumptions: Vec<String>,
    pub expected_impact: String,
    pub confidence: String,
    pub evidence_ids: Vec<String>,
    pub limitations: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosisResult {
    pub source_id: String,
    pub snapshot_id: String,
    pub rule_pack_id: String,
    pub rule_pack_version: String,
    pub evaluations: Vec<RuleEvaluation>,
    pub findings: Vec<Finding>,
    pub recommendations: Vec<Recommendation>,
    pub generated_at: String,
}
