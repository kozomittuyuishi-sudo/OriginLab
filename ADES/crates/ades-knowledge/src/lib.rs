use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use ades_audit::compute_hash;
use ades_domain::*;
use ades_ports::*;
use rusqlite::Connection;

pub struct SqliteKnowledgeStore {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteKnowledgeStore {
    pub fn open<P: AsRef<Path>>(path: P) -> AppResult<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(BOOTSTRAP_SCHEMA)?;
        let store = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        store.seed_default_rule_pack()?;
        Ok(store)
    }

    fn lock(&self) -> AppResult<MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| AppError::Config("metadata lock poisoned".to_string()))
    }

    pub fn seed_default_rule_pack(&self) -> AppResult<()> {
        let pack = default_rule_pack(&now());
        KnowledgeStore::save_rule_pack(self, &pack)
    }
}

fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

const BOOTSTRAP_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS schema_version(version INTEGER PRIMARY KEY);
INSERT OR IGNORE INTO schema_version(version) VALUES (1);

CREATE TABLE IF NOT EXISTS sources(
    source_id TEXT PRIMARY KEY,
    payload TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS observations(
    snapshot_id TEXT PRIMARY KEY,
    source_id TEXT NOT NULL,
    payload TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS evidence(
    evidence_id TEXT PRIMARY KEY,
    snapshot_id TEXT NOT NULL,
    payload TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS facts(
    fact_id TEXT PRIMARY KEY,
    snapshot_id TEXT NOT NULL,
    payload TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS rule_packs(
    pack_id TEXT NOT NULL,
    version TEXT NOT NULL,
    payload TEXT NOT NULL,
    created_at TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY(pack_id, version)
);

CREATE TABLE IF NOT EXISTS diagnoses(
    diagnosis_id TEXT PRIMARY KEY,
    source_id TEXT NOT NULL,
    snapshot_id TEXT NOT NULL,
    rule_pack_id TEXT NOT NULL,
    rule_pack_version TEXT NOT NULL,
    payload TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS reports(
    report_id TEXT PRIMARY KEY,
    snapshot_id TEXT NOT NULL,
    payload TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_events(
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    event_id TEXT UNIQUE NOT NULL,
    timestamp TEXT NOT NULL,
    actor TEXT NOT NULL,
    action TEXT NOT NULL,
    source_id TEXT,
    snapshot_id TEXT,
    policy_decision_id TEXT,
    proposal_id TEXT,
    outcome TEXT NOT NULL,
    before_ref TEXT,
    after_ref TEXT,
    details_json TEXT NOT NULL,
    schema_version TEXT NOT NULL,
    redaction_status TEXT NOT NULL,
    prev_hash TEXT NOT NULL,
    hash TEXT NOT NULL
);
"#;

fn json<T: serde::Serialize>(value: &T) -> AppResult<String> {
    Ok(serde_json::to_string(value)?)
}

fn from_json<T: for<'de> serde::Deserialize<'de>>(value: &str) -> AppResult<T> {
    Ok(serde_json::from_str(value)?)
}

impl KnowledgeStore for SqliteKnowledgeStore {
    fn register_source(&self, descriptor: &SourceDescriptor) -> AppResult<()> {
        let conn = self.lock()?;
        let payload = json(descriptor)?;
        conn.execute(
            "INSERT INTO sources(source_id, payload, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(source_id) DO UPDATE SET payload=excluded.payload, updated_at=excluded.updated_at",
            rusqlite::params![descriptor.source_id, payload, now()],
        )?;
        Ok(())
    }

    fn load_source(&self, source_id: &str) -> AppResult<Option<SourceDescriptor>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT payload FROM sources WHERE source_id = ?1")?;
        let mut rows = stmt.query(rusqlite::params![source_id])?;
        match rows.next()? {
            Some(row) => Ok(Some(from_json(&row.get::<_, String>(0)?)? )),
            None => Ok(None),
        }
    }

    fn save_observation(
        &self,
        snapshot: &ObservationSnapshot,
        evidence: &[EvidenceRecord],
        facts: &[Fact],
    ) -> AppResult<()> {
        let conn = self.lock()?;
        let tx = conn.unchecked_transaction()?;
        let snapshot_payload = json(snapshot)?;
        tx.execute(
            "INSERT INTO observations(snapshot_id, source_id, payload, created_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                snapshot.snapshot_id,
                snapshot.source_id,
                snapshot_payload,
                now()
            ],
        )?;
        for item in evidence {
            tx.execute(
                "INSERT INTO evidence(evidence_id, snapshot_id, payload, created_at) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![item.evidence_id, snapshot.snapshot_id, json(item)?, now()],
            )?;
        }
        for item in facts {
            tx.execute(
                "INSERT INTO facts(fact_id, snapshot_id, payload, created_at) VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![item.fact_id, snapshot.snapshot_id, json(item)?, now()],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    fn load_latest_observation(&self, source_id: &str) -> AppResult<Option<ObservationSnapshot>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT payload FROM observations WHERE source_id = ?1 ORDER BY rowid DESC LIMIT 1",
        )?;
        let mut rows = stmt.query(rusqlite::params![source_id])?;
        match rows.next()? {
            Some(row) => Ok(Some(from_json(&row.get::<_, String>(0)?)? )),
            None => Ok(None),
        }
    }

    fn load_evidence(&self, snapshot_id: &str) -> AppResult<Vec<EvidenceRecord>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT payload FROM evidence WHERE snapshot_id = ?1 ORDER BY rowid ASC",
        )?;
        let mut rows = stmt.query(rusqlite::params![snapshot_id])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(from_json(&row.get::<_, String>(0)?)?);
        }
        Ok(out)
    }

    fn load_facts(&self, snapshot_id: &str) -> AppResult<Vec<Fact>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT payload FROM facts WHERE snapshot_id = ?1 ORDER BY rowid ASC",
        )?;
        let mut rows = stmt.query(rusqlite::params![snapshot_id])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(from_json(&row.get::<_, String>(0)?)?);
        }
        Ok(out)
    }

    fn save_rule_pack(&self, pack: &RulePack) -> AppResult<()> {
        let conn = self.lock()?;
        let tx = conn.unchecked_transaction()?;
        tx.execute("UPDATE rule_packs SET active = 0", [])?;
        tx.execute(
            "INSERT INTO rule_packs(pack_id, version, payload, created_at, active)
             VALUES (?1, ?2, ?3, ?4, 1)
             ON CONFLICT(pack_id, version) DO UPDATE SET payload=excluded.payload, active=1",
            rusqlite::params![pack.pack_id, pack.version, json(pack)?, now()],
        )?;
        tx.commit()?;
        Ok(())
    }

    fn load_active_rule_pack(&self) -> AppResult<Option<RulePack>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT payload FROM rule_packs WHERE active = 1 ORDER BY rowid DESC LIMIT 1",
        )?;
        let mut rows = stmt.query([])?;
        match rows.next()? {
            Some(row) => Ok(Some(from_json(&row.get::<_, String>(0)?)? )),
            None => Ok(None),
        }
    }

    fn save_diagnosis(&self, diagnosis: &DiagnosisResult) -> AppResult<()> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO diagnoses(diagnosis_id, source_id, snapshot_id, rule_pack_id, rule_pack_version, payload, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                format!("diag-{}", uuid::Uuid::new_v4()),
                diagnosis.source_id,
                diagnosis.snapshot_id,
                diagnosis.rule_pack_id,
                diagnosis.rule_pack_version,
                json(diagnosis)?,
                now()
            ],
        )?;
        Ok(())
    }

    fn load_latest_diagnosis(&self, source_id: &str) -> AppResult<Option<DiagnosisResult>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT payload FROM diagnoses WHERE source_id = ?1 ORDER BY rowid DESC LIMIT 1",
        )?;
        let mut rows = stmt.query(rusqlite::params![source_id])?;
        match rows.next()? {
            Some(row) => Ok(Some(from_json(&row.get::<_, String>(0)?)? )),
            None => Ok(None),
        }
    }

    fn save_report(&self, manifest: &ReportManifest, payload: &str) -> AppResult<()> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO reports(report_id, snapshot_id, payload, created_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![manifest.report_id, manifest.snapshot_id, payload, now()],
        )?;
        Ok(())
    }
}

impl AuditStore for SqliteKnowledgeStore {
    fn append_event(&self, event: &AuditEvent) -> AppResult<()> {
        let conn = self.lock()?;
        let mut event = event.clone();
        let prev: String = conn
            .query_row("SELECT hash FROM audit_events ORDER BY seq DESC LIMIT 1", [], |row| {
                row.get(0)
            })
            .unwrap_or_else(|_| ades_audit::AUDIT_GENESIS_HASH.to_string());
        event.prev_hash = prev.clone();
        event.hash = compute_hash(&event);
        conn.execute(
            "INSERT INTO audit_events(event_id, timestamp, actor, action, source_id, snapshot_id,
             policy_decision_id, proposal_id, outcome, before_ref, after_ref, details_json,
             schema_version, redaction_status, prev_hash, hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            rusqlite::params![
                event.event_id,
                event.timestamp,
                event.actor,
                event.action,
                event.source_id,
                event.snapshot_id,
                event.policy_decision_id,
                event.proposal_id,
                event.outcome,
                event.before_ref,
                event.after_ref,
                event.details_json,
                event.schema_version,
                event.redaction_status,
                event.prev_hash,
                event.hash
            ],
        )?;
        Ok(())
    }

    fn load_events(&self) -> AppResult<Vec<AuditEvent>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT event_id, timestamp, actor, action, source_id, snapshot_id, policy_decision_id,
             proposal_id, outcome, before_ref, after_ref, details_json, schema_version,
             redaction_status, prev_hash, hash
             FROM audit_events ORDER BY seq ASC",
        )?;
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let event = AuditEvent {
                event_id: row.get(0)?,
                timestamp: row.get(1)?,
                actor: row.get(2)?,
                action: row.get(3)?,
                source_id: row.get(4)?,
                snapshot_id: row.get(5)?,
                policy_decision_id: row.get(6)?,
                proposal_id: row.get(7)?,
                outcome: row.get(8)?,
                before_ref: row.get(9)?,
                after_ref: row.get(10)?,
                details_json: row.get(11)?,
                schema_version: row.get(12)?,
                redaction_status: row.get(13)?,
                prev_hash: row.get(14)?,
                hash: row.get(15)?,
            };
            out.push(event);
        }
        Ok(out)
    }
}

pub fn default_rule_pack(created_at: &str) -> RulePack {
    RulePack {
        pack_id: "ades-core-schema".to_string(),
        version: "1.0.0".to_string(),
        name: "Core schema diagnostics".to_string(),
        ades_schema_version: "m1-0-contract-1".to_string(),
        engine_scope: "SQLite".to_string(),
        rules: vec![
            RuleDefinition {
                rule_id: "observation.complete".to_string(),
                version: "1.0.0".to_string(),
                name: "Observation completeness".to_string(),
                description: "Abstain unless the observation is complete." .to_string(),
                logic: RuleLogic::ObservationComplete,
                required_predicates: Vec::new(),
                severity: Severity::Info,
                finding_template: FindingTemplate {
                    category: "observation".to_string(),
                    statement: "Observation is not complete.".to_string(),
                    explanation: "The source observation was incomplete; conclusions are abstained.".to_string(),
                },
                recommendation_template: None,
                limitations: vec!["No conclusion is drawn from an incomplete observation.".to_string()],
                test_fixtures: vec!["incomplete".to_string()],
            },
            RuleDefinition {
                rule_id: "schema.table_no_primary_key".to_string(),
                version: "1.0.0".to_string(),
                name: "Table lacks primary key".to_string(),
                description: "Flag user tables without a primary key.".to_string(),
                logic: RuleLogic::TableNoPrimaryKey,
                required_predicates: vec!["table.has_primary_key".to_string()],
                severity: Severity::Medium,
                finding_template: FindingTemplate {
                    category: "schema".to_string(),
                    statement: "One or more user tables lack a primary key.".to_string(),
                    explanation: "Tables without a primary key may have duplicate rows and ambiguous identity.".to_string(),
                },
                recommendation_template: Some(RecommendationTemplate {
                    action_type: "schema_review".to_string(),
                    rationale: "Evaluate whether a primary key or unique identity is required.".to_string(),
                    assumptions: vec!["The table is a persistent user table.".to_string()],
                    expected_impact: "Improved identity and referential clarity.".to_string(),
                    confidence: "high".to_string(),
                    limitations: vec!["Absence of a primary key does not prove duplicate rows.".to_string()],
                }),
                limitations: vec!["A primary key may be intentionally omitted for a append-only or mapping table.".to_string()],
                test_fixtures: vec!["no_pk".to_string()],
            },
            RuleDefinition {
                rule_id: "schema.foreign_key_target_not_unique".to_string(),
                version: "1.0.0".to_string(),
                name: "Foreign key target lacks unique/PK".to_string(),
                description: "Flag foreign keys whose target columns are not covered by a primary key or unique index.".to_string(),
                logic: RuleLogic::ForeignKeyTargetNotUnique,
                required_predicates: vec!["foreign_key.target_unique".to_string()],
                severity: Severity::High,
                finding_template: FindingTemplate {
                    category: "schema".to_string(),
                    statement: "One or more foreign keys reference non-unique target columns.".to_string(),
                    explanation: "SQLite foreign-key semantics expect the parent key to be unique; this may indicate a schema or enforcement issue.".to_string(),
                },
                recommendation_template: Some(RecommendationTemplate {
                    action_type: "schema_review".to_string(),
                    rationale: "Verify the referenced target key and unique constraints.".to_string(),
                    assumptions: vec!["The foreign key is intended to be enforced.".to_string()],
                    expected_impact: "Correct referential integrity semantics.".to_string(),
                    confidence: "high".to_string(),
                    limitations: vec!["Unique constraints may be added later or enforced by the application.".to_string()],
                }),
                limitations: vec!["SQLite may allow schema creation depending on enforcement settings.".to_string()],
                test_fixtures: vec!["fk_non_unique".to_string()],
            },
            RuleDefinition {
                rule_id: "schema.table_no_indexes".to_string(),
                version: "1.0.0".to_string(),
                name: "Table lacks indexes".to_string(),
                description: "Informally flag user tables without indexes.".to_string(),
                logic: RuleLogic::TableNoIndexes,
                required_predicates: vec!["table.has_indexes".to_string()],
                severity: Severity::Low,
                finding_template: FindingTemplate {
                    category: "schema".to_string(),
                    statement: "One or more user tables have no indexes.".to_string(),
                    explanation: "Unindexed tables may affect lookup and constraint performance; this is informational.".to_string(),
                },
                recommendation_template: None,
                limitations: vec!["Small tables may not benefit from indexes.".to_string()],
                test_fixtures: vec!["no_indexes".to_string()],
            },
            RuleDefinition {
                rule_id: "schema.no_user_tables".to_string(),
                version: "1.0.0".to_string(),
                name: "No user tables".to_string(),
                description: "Flag a source with no user tables.".to_string(),
                logic: RuleLogic::NoUserTables,
                required_predicates: Vec::new(),
                severity: Severity::Info,
                finding_template: FindingTemplate {
                    category: "schema".to_string(),
                    statement: "The source contains no user tables.".to_string(),
                    explanation: "There are no user tables to inspect beyond SQLite internal objects.".to_string(),
                },
                recommendation_template: None,
                limitations: vec!["The database may be intentionally empty.".to_string()],
                test_fixtures: vec!["empty".to_string()],
            },
        ],
        provenance: "M1.0 built-in rule pack generated by ADES".to_string(),
        created_at: created_at.to_string(),
    }
}
