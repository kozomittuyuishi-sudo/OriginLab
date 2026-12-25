use std::path::Path;

use ades_audit::verify_events;
use ades_domain::*;
use ades_fabric::Fabric;
use ades_knowledge::SqliteKnowledgeStore;
use ades_ports::*;
use ades_reporting::ReportRenderer;
use serde_json::json;
use sha2::{Digest, Sha256};

pub struct Application {
    knowledge: SqliteKnowledgeStore,
    fabric: std::sync::Arc<Fabric>,
    policy: ades_policy::ReadOnlyPolicy,
    reasoning: ades_reasoning::RuleEngine,
}

pub struct InspectionResult {
    pub source: SourceDescriptor,
    pub snapshot: ObservationSnapshot,
    pub table_names: Vec<String>,
    pub evidence_count: usize,
    pub fact_count: usize,
}

pub struct ReportOutput {
    pub diagnosis: DiagnosisResult,
    pub manifest: ReportManifest,
    pub text: String,
    pub json: String,
}

pub struct RunResult {
    pub inspection: InspectionResult,
    pub diagnosis: DiagnosisResult,
    pub report: ReportOutput,
}

impl Application {
    pub fn open<P: AsRef<Path>>(metadata_path: P) -> AppResult<Self> {
        let knowledge = SqliteKnowledgeStore::open(metadata_path)?;
        Ok(Self {
            knowledge,
            fabric: std::sync::Arc::new(Fabric::new()),
            policy: ades_policy::ReadOnlyPolicy,
            reasoning: ades_reasoning::RuleEngine,
        })
    }

    pub fn inspect(&self, db_path: &Path) -> AppResult<InspectionResult> {
        let descriptor = self.source_descriptor(db_path)?;
        let policy_decision = self.policy.evaluate(&ades_policy::OperationRequest {
            operation: OperationKind::InspectSchema,
            source_id: descriptor.source_id.clone(),
            permission_mode: descriptor.permission_mode,
            read_only: true,
            actor: "ades-cli".to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        });
        if policy_decision.decision != PolicyDecisionType::Allow {
            return Err(AppError::ReadOnlyViolation(
                policy_decision.reasons.join("; "),
            ));
        }
        let adapter = self.fabric.sqlite();
        let observation = adapter.inspect_schema(&descriptor)?;
        let mut descriptor = descriptor;
        descriptor.engine_version = observation.engine.engine_version.clone();
        descriptor.last_observed_at = Some(observation.consistency.observation_end.clone());

        let snapshot_id = format!("snap-{}", uuid::Uuid::new_v4());
        let evidence = build_evidence(&descriptor, &snapshot_id, &observation);
        let facts = build_facts(&snapshot_id, &observation, &evidence);
        let snapshot = ObservationSnapshot {
            snapshot_id: snapshot_id.clone(),
            source_id: descriptor.source_id.clone(),
            source_path: descriptor.connection_reference.clone(),
            started_at: observation.consistency.observation_start.clone(),
            ended_at: observation.consistency.observation_end.clone(),
            engine: observation.engine.clone(),
            adapter: observation.adapter.clone(),
            schema_fingerprint: observation.consistency.schema_fingerprint.clone(),
            completeness: observation.completeness,
            consistency: observation.consistency.clone(),
            evidence_ids: evidence.iter().map(|e| e.evidence_id.clone()).collect(),
            unsupported: observation.unsupported.clone(),
            warnings: observation.warnings.clone(),
            source_sha256_before: observation.source_sha256_before.clone(),
            source_sha256_after: observation.source_sha256_after.clone(),
        };

        self.knowledge.register_source(&descriptor)?;
        self.knowledge
            .save_observation(&snapshot, &evidence, &facts)?;
        let details = json!({
            "action": "source.observed",
            "policy_decision_id": policy_decision.decision_id,
            "source_id": descriptor.source_id,
            "snapshot_id": snapshot.snapshot_id,
            "table_count": observation.tables.len(),
            "evidence_count": evidence.len(),
            "fact_count": facts.len(),
            "schema_fingerprint": snapshot.schema_fingerprint,
            "completeness": format!("{:?}", snapshot.completeness),
        });
        self.append_audit(
            "ades-cli",
            "source.observed",
            Some(descriptor.source_id.clone()),
            Some(snapshot.snapshot_id.clone()),
            "success",
            details,
        )?;

        Ok(InspectionResult {
            source: descriptor,
            snapshot,
            table_names: observation.tables.iter().map(|t| t.name.clone()).collect(),
            evidence_count: evidence.len(),
            fact_count: facts.len(),
        })
    }

    pub fn diagnose(&self, db_path: &Path) -> AppResult<DiagnosisResult> {
        let descriptor = self.source_descriptor(db_path)?;
        let snapshot = match self.knowledge.load_latest_observation(&descriptor.source_id)? {
            Some(s) => s,
            None => {
                let inspection = self.inspect(db_path)?;
                inspection.snapshot
            }
        };
        let facts = self.knowledge.load_facts(&snapshot.snapshot_id)?;
        let pack = self
            .knowledge
            .load_active_rule_pack()?
            .ok_or_else(|| AppError::Config("no active rule pack".to_string()))?;
        let created_at = chrono::Utc::now().to_rfc3339();
        let diagnosis = self.reasoning.evaluate(
            &pack,
            &facts,
            &snapshot.snapshot_id,
            &descriptor.source_id,
            snapshot.completeness == CompletenessState::Complete,
            &created_at,
        );
        self.knowledge.save_diagnosis(&diagnosis)?;
        let details = json!({
            "action": "diagnosis.created",
            "source_id": descriptor.source_id,
            "snapshot_id": diagnosis.snapshot_id,
            "rule_pack_id": diagnosis.rule_pack_id,
            "rule_pack_version": diagnosis.rule_pack_version,
            "evaluation_count": diagnosis.evaluations.len(),
            "finding_count": diagnosis.findings.len(),
            "recommendation_count": diagnosis.recommendations.len(),
        });
        self.append_audit(
            "ades-cli",
            "diagnosis.created",
            Some(descriptor.source_id),
            Some(diagnosis.snapshot_id.clone()),
            "success",
            details,
        )?;
        Ok(diagnosis)
    }

    pub fn report(&self, db_path: &Path) -> AppResult<ReportOutput> {
        let descriptor = self.source_descriptor(db_path)?;
        let snapshot = self
            .knowledge
            .load_latest_observation(&descriptor.source_id)?
            .ok_or_else(|| AppError::SourceNotFound(descriptor.source_id.clone()))?;
        let diagnosis = self
            .knowledge
            .load_latest_diagnosis(&descriptor.source_id)?
            .ok_or_else(|| AppError::SourceNotFound("no diagnosis".to_string()))?;
        let pack = self
            .knowledge
            .load_active_rule_pack()?
            .ok_or_else(|| AppError::Config("no active rule pack".to_string()))?;
        let manifest = self.manifest(&snapshot, &pack, &diagnosis)?;
        let text = ReportRenderer::render_text(
            &diagnosis,
            &descriptor,
            &snapshot,
            &pack,
            &manifest,
        );
        let json = ReportRenderer::render_json(
            &diagnosis,
            &descriptor,
            &snapshot,
            &pack,
            &manifest,
        )?;
        self.knowledge.save_report(&manifest, &json)?;
        let details = json!({
            "action": "report.exported",
            "source_id": descriptor.source_id,
            "snapshot_id": snapshot.snapshot_id,
            "report_id": manifest.report_id,
            "finding_count": diagnosis.findings.len(),
        });
        self.append_audit(
            "ades-cli",
            "report.exported",
            Some(descriptor.source_id),
            Some(snapshot.snapshot_id),
            "success",
            details,
        )?;
        Ok(ReportOutput {
            diagnosis,
            manifest,
            text,
            json,
        })
    }

    pub fn run(&self, db_path: &Path) -> AppResult<RunResult> {
        let inspection = self.inspect(db_path)?;
        let diagnosis = self.diagnose(db_path)?;
        let report = self.report(db_path)?;
        Ok(RunResult {
            inspection,
            diagnosis,
            report,
        })
    }

    pub fn plan(&self, db_path: &Path, query: &str) -> AppResult<QueryPlanResult> {
        let descriptor = self.source_descriptor(db_path)?;
        let policy_decision = self.policy.evaluate(&ades_policy::OperationRequest {
            operation: OperationKind::InspectQueryPlan,
            source_id: descriptor.source_id.clone(),
            permission_mode: descriptor.permission_mode,
            read_only: true,
            actor: "ades-cli".to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        });
        if policy_decision.decision != PolicyDecisionType::Allow {
            return Err(AppError::ReadOnlyViolation(
                policy_decision.reasons.join("; "),
            ));
        }
        let adapter = self.fabric.sqlite();
        let result = adapter.inspect_query_plan(&descriptor, query)?;
        let details = json!({
            "action": "query_plan.inspect",
            "policy_decision_id": policy_decision.decision_id,
            "source_id": descriptor.source_id,
            "query": result.query,
            "step_count": result.steps.len(),
            "completeness": format!("{:?}", result.completeness),
        });
        self.append_audit(
            "ades-cli",
            "query_plan.inspect",
            Some(descriptor.source_id),
            None,
            "success",
            details,
        )?;
        Ok(result)
    }

    pub fn audit_verify(&self) -> AppResult<Vec<AuditEvent>> {
        let events = self.knowledge.load_events()?;
        verify_events(&events)?;
        Ok(events)
    }

    pub fn active_rule_pack(&self) -> AppResult<Option<RulePack>> {
        self.knowledge.load_active_rule_pack()
    }

    fn source_descriptor(&self, db_path: &Path) -> AppResult<SourceDescriptor> {
        let canonical = std::fs::canonicalize(db_path)
            .map_err(|_| AppError::SourceNotFound(db_path.display().to_string()))?;
        let canonical_string = canonical.display().to_string();
        let mut hasher = Sha256::new();
        hasher.update(canonical_string.as_bytes());
        let source_id = format!("sqlite-{}", hex::encode(hasher.finalize()));
        let label = canonical
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("sqlite-source")
            .to_string();
        Ok(SourceDescriptor {
            source_id,
            engine_family: "SQLite".to_string(),
            engine_version: "unknown".to_string(),
            adapter_id: "ades-adapter-sqlite".to_string(),
            adapter_version: "0.1.0".to_string(),
            connection_reference: canonical_string,
            permission_mode: PermissionMode::ReadOnly,
            display_label: label,
            registered_at: chrono::Utc::now().to_rfc3339(),
            last_observed_at: None,
        })
    }

    fn manifest(
        &self,
        snapshot: &ObservationSnapshot,
        pack: &RulePack,
        diagnosis: &DiagnosisResult,
    ) -> AppResult<ReportManifest> {
        let report_id = format!("rpt-{}", uuid::Uuid::new_v4());
        let knowledge_version = "m1-0-knowledge-1".to_string();
        let consistency = snapshot.consistency.clone();
        let digest_input = json!({
            "report_id": report_id,
            "version": "1.0",
            "subject": "M1.0 SQLite diagnosis",
            "snapshot_id": snapshot.snapshot_id,
            "schema_fingerprint": snapshot.schema_fingerprint,
            "rule_pack_id": pack.pack_id,
            "rule_pack_version": pack.version,
            "knowledge_version": knowledge_version,
            "adapter_version": snapshot.adapter.adapter_version,
            "ades_version": "0.1.0",
            "finding_ids": diagnosis.findings.iter().map(|f| f.finding_id.clone()).collect::<Vec<_>>(),
            "recommendation_ids": diagnosis.recommendations.iter().map(|r| r.recommendation_id.clone()).collect::<Vec<_>>(),
            "non_guarantees": consistency.non_guarantees.clone(),
        });
        let digest_input = serde_json::to_vec(&digest_input)?;
        let integrity_digest = hex::encode(Sha256::digest(digest_input));
        Ok(ReportManifest {
            report_id,
            version: "1.0".to_string(),
            subject: "M1.0 SQLite diagnosis".to_string(),
            snapshot_id: snapshot.snapshot_id.clone(),
            rule_pack_id: pack.pack_id.clone(),
            rule_pack_version: pack.version.clone(),
            knowledge_version,
            adapter_version: snapshot.adapter.adapter_version.clone(),
            ades_version: "0.1.0".to_string(),
            finding_ids: diagnosis.findings.iter().map(|f| f.finding_id.clone()).collect(),
            recommendation_ids: diagnosis.recommendations.iter().map(|r| r.recommendation_id.clone()).collect(),
            consistency,
            schema_version: "m1-0-report-1".to_string(),
            integrity_digest,
            created_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    fn append_audit(
        &self,
        actor: &str,
        action: &str,
        source_id: Option<String>,
        snapshot_id: Option<String>,
        outcome: &str,
        details: serde_json::Value,
    ) -> AppResult<()> {
        let details_json = serde_json::to_string(&details)?;
        let event = AuditEvent {
            event_id: format!("evt-{}", uuid::Uuid::new_v4()),
            timestamp: chrono::Utc::now().to_rfc3339(),
            actor: actor.to_string(),
            action: action.to_string(),
            source_id,
            snapshot_id,
            policy_decision_id: None,
            proposal_id: None,
            outcome: outcome.to_string(),
            before_ref: None,
            after_ref: None,
            details_json,
            schema_version: "m1-0-audit-1".to_string(),
            redaction_status: "no-secrets-no-row-values".to_string(),
            prev_hash: String::new(),
            hash: String::new(),
        };
        self.knowledge.append_event(&event)
    }
}

fn build_evidence(
    descriptor: &SourceDescriptor,
    snapshot_id: &str,
    observation: &ades_ports::SchemaObservation,
) -> Vec<EvidenceRecord> {
    let now = chrono::Utc::now().to_rfc3339();
    let inventory_locator =
        "sqlite_master + pragma_table_info/foreign_key_list/index_list (read-only transaction)";
    let fingerprint_locator = "normalized schema fingerprint + source SHA-256 before/after";
    let inventory_digest = digest_text(&format!(
        "{}|{}|{}",
        inventory_locator, descriptor.source_id, observation.consistency.schema_fingerprint
    ));
    let fingerprint_digest = digest_text(&format!(
        "{}|{}|{}",
        fingerprint_locator,
        observation.source_sha256_before,
        observation.source_sha256_after
    ));
    vec![
        EvidenceRecord {
            evidence_id: format!("evt-{}", uuid::Uuid::new_v4()),
            source_id: descriptor.source_id.clone(),
            snapshot_id: snapshot_id.to_string(),
            origin_locator: inventory_locator.to_string(),
            observed_at: now.clone(),
            engine_schema_context: format!(
                "SQLite {}; adapter {} {}",
                observation.engine.engine_version, observation.adapter.adapter_id, observation.adapter.adapter_version
            ),
            derivation_method: "schema-inventory".to_string(),
            derivation_version: "1.0".to_string(),
            completeness: observation.completeness,
            freshness: "observed at observation time".to_string(),
            integrity_digest: Some(inventory_digest),
        },
        EvidenceRecord {
            evidence_id: format!("evt-{}", uuid::Uuid::new_v4()),
            source_id: descriptor.source_id.clone(),
            snapshot_id: snapshot_id.to_string(),
            origin_locator: fingerprint_locator.to_string(),
            observed_at: now,
            engine_schema_context: format!("SQLite {}; schema fingerprint", observation.engine.engine_version),
            derivation_method: "fingerprint/hash".to_string(),
            derivation_version: "1.0".to_string(),
            completeness: observation.completeness,
            freshness: "observed at observation time".to_string(),
            integrity_digest: Some(fingerprint_digest),
        },
    ]
}

fn build_facts(
    snapshot_id: &str,
    observation: &ades_ports::SchemaObservation,
    evidence: &[EvidenceRecord],
) -> Vec<Fact> {
    let now = chrono::Utc::now().to_rfc3339();
    let evidence_ids: Vec<String> = evidence.iter().map(|e| e.evidence_id.clone()).collect();
    let mut facts = Vec::new();
    for table in &observation.tables {
        let table_evidence = evidence_ids.clone();
        facts.push(Fact {
            fact_id: format!("fac-{}", uuid::Uuid::new_v4()),
            predicate: "table.exists".to_string(),
            value: json!(table.name),
            evidence_ids: table_evidence.clone(),
            derivation: "schema-inventory".to_string(),
            derivation_version: "1.0".to_string(),
            valid_from: now.clone(),
            valid_to: None,
            dependencies: Vec::new(),
            status: FactStatus::Observed,
            snapshot_id: snapshot_id.to_string(),
        });
        facts.push(Fact {
            fact_id: format!("fac-{}", uuid::Uuid::new_v4()),
            predicate: "table.has_primary_key".to_string(),
            value: json!({
                "table": table.name,
                "has_primary_key": !table.primary_key.is_empty()
            }),
            evidence_ids: table_evidence.clone(),
            derivation: "schema-inventory".to_string(),
            derivation_version: "1.0".to_string(),
            valid_from: now.clone(),
            valid_to: None,
            dependencies: Vec::new(),
            status: FactStatus::Observed,
            snapshot_id: snapshot_id.to_string(),
        });
        facts.push(Fact {
            fact_id: format!("fac-{}", uuid::Uuid::new_v4()),
            predicate: "table.has_indexes".to_string(),
            value: json!({
                "table": table.name,
                "has_indexes": !table.indexes.is_empty()
            }),
            evidence_ids: table_evidence.clone(),
            derivation: "schema-inventory".to_string(),
            derivation_version: "1.0".to_string(),
            valid_from: now.clone(),
            valid_to: None,
            dependencies: Vec::new(),
            status: FactStatus::Observed,
            snapshot_id: snapshot_id.to_string(),
        });
        for column in &table.columns {
            facts.push(Fact {
                fact_id: format!("fac-{}", uuid::Uuid::new_v4()),
                predicate: "column.exists".to_string(),
                value: json!({"table": table.name, "column": column.name}),
                evidence_ids: table_evidence.clone(),
                derivation: "schema-inventory".to_string(),
                derivation_version: "1.0".to_string(),
                valid_from: now.clone(),
                valid_to: None,
                dependencies: Vec::new(),
                status: FactStatus::Observed,
                snapshot_id: snapshot_id.to_string(),
            });
        }
        for fk in &table.foreign_keys {
            let target_unique = target_unique(fk, observation);
            facts.push(Fact {
                fact_id: format!("fac-{}", uuid::Uuid::new_v4()),
                predicate: "foreign_key.target_unique".to_string(),
                value: json!({
                    "table": table.name,
                    "target_table": fk.target_table,
                    "from_columns": fk.from_columns,
                    "to_columns": fk.to_columns,
                    "target_unique": target_unique
                }),
                evidence_ids: table_evidence.clone(),
                derivation: "schema-inventory/unique-index-check".to_string(),
                derivation_version: "1.0".to_string(),
                valid_from: now.clone(),
                valid_to: None,
                dependencies: Vec::new(),
                status: FactStatus::Observed,
                snapshot_id: snapshot_id.to_string(),
            });
        }
    }
    facts
}

fn target_unique(
    fk: &ades_ports::ForeignKeyInfo,
    observation: &ades_ports::SchemaObservation,
) -> bool {
    let Some(target) = observation.tables.iter().find(|t| t.name == fk.target_table) else {
        return false;
    };
    if target.primary_key == fk.to_columns {
        return true;
    }
    target.indexes.iter().any(|index| index.unique && index.columns == fk.to_columns)
}

fn digest_text(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    hex::encode(digest)
}
