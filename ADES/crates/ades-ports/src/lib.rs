use serde::{Deserialize, Serialize};

use ades_domain::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub notnull: bool,
    pub default_value: Option<String>,
    pub pk_position: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForeignKeyInfo {
    pub id: i64,
    pub target_table: String,
    pub from_columns: Vec<String>,
    pub to_columns: Vec<String>,
    pub on_update: String,
    pub on_delete: String,
    pub match_rule: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexInfo {
    pub name: String,
    pub unique: bool,
    pub origin: String,
    pub partial: bool,
    pub columns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaTable {
    pub name: String,
    pub columns: Vec<ColumnInfo>,
    pub primary_key: Vec<String>,
    pub foreign_keys: Vec<ForeignKeyInfo>,
    pub indexes: Vec<IndexInfo>,
}

#[derive(Debug, Clone)]
pub struct SchemaObservation {
    pub tables: Vec<SchemaTable>,
    pub engine: EngineIdentity,
    pub adapter: AdapterIdentity,
    pub completeness: CompletenessState,
    pub consistency: ConsistencyStatement,
    pub source_sha256_before: String,
    pub source_sha256_after: String,
    pub unsupported: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryPlanStep {
    pub id: i64,
    pub parent: i64,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct QueryPlanResult {
    pub query: String,
    pub steps: Vec<QueryPlanStep>,
    pub engine: EngineIdentity,
    pub adapter: AdapterIdentity,
    pub completeness: CompletenessState,
    pub consistency: ConsistencyStatement,
    pub warnings: Vec<String>,
}

pub trait SourceAdapter: Send + Sync {
    fn engine_identity(&self) -> EngineIdentity;
    fn adapter_identity(&self) -> AdapterIdentity;
    fn inspect_schema(&self, descriptor: &SourceDescriptor) -> AppResult<SchemaObservation>;
    fn inspect_query_plan(
        &self,
        descriptor: &SourceDescriptor,
        query: &str,
    ) -> AppResult<QueryPlanResult>;
}

pub trait KnowledgeStore: Send + Sync {
    fn register_source(&self, descriptor: &SourceDescriptor) -> AppResult<()>;
    fn load_source(&self, source_id: &str) -> AppResult<Option<SourceDescriptor>>;
    fn save_observation(
        &self,
        snapshot: &ObservationSnapshot,
        evidence: &[EvidenceRecord],
        facts: &[Fact],
    ) -> AppResult<()>;
    fn load_latest_observation(&self, source_id: &str) -> AppResult<Option<ObservationSnapshot>>;
    fn load_evidence(&self, snapshot_id: &str) -> AppResult<Vec<EvidenceRecord>>;
    fn load_facts(&self, snapshot_id: &str) -> AppResult<Vec<Fact>>;
    fn save_rule_pack(&self, pack: &RulePack) -> AppResult<()>;
    fn load_active_rule_pack(&self) -> AppResult<Option<RulePack>>;
    fn save_diagnosis(&self, diagnosis: &DiagnosisResult) -> AppResult<()>;
    fn load_latest_diagnosis(
        &self,
        source_id: &str,
    ) -> AppResult<Option<DiagnosisResult>>;
    fn save_report(&self, manifest: &ReportManifest, payload: &str) -> AppResult<()>;
}

pub trait AuditStore: Send + Sync {
    fn append_event(&self, event: &AuditEvent) -> AppResult<()>;
    fn load_events(&self) -> AppResult<Vec<AuditEvent>>;
}
