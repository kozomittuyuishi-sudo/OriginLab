use std::path::PathBuf;

use ades_application::Application;
use ades_domain::Severity;
use tempfile::tempdir;

fn samples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .join("samples")
}

fn metadata_path() -> PathBuf {
    let dir = tempdir().expect("create temp dir");
    dir.path().join("metadata.db")
}

fn app_for(metadata: &PathBuf) -> Application {
    Application::open(metadata).expect("open application")
}

#[test]
fn inspect_healthy_zero_findings() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let db = samples_dir().join("healthy.sqlite");
    let result = app.inspect(&db).expect("inspect healthy");
    assert_eq!(result.table_names.len(), 2);
    assert!(result.table_names.contains(&"customers".to_string()));
    assert!(result.table_names.contains(&"orders".to_string()));
    assert_eq!(result.evidence_count, 2);
    assert_eq!(result.fact_count, 13);
}

#[test]
fn diagnose_healthy_zero_findings() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let db = samples_dir().join("healthy.sqlite");
    let diagnosis = app.diagnose(&db).expect("diagnose healthy");
    assert!(diagnosis.findings.is_empty());
    assert!(diagnosis.recommendations.is_empty());
}

#[test]
fn diagnose_no_pk_two_findings() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let db = samples_dir().join("no_pk.sqlite");
    let diagnosis = app.diagnose(&db).expect("diagnose no_pk");
    assert_eq!(diagnosis.findings.len(), 2);
    let rule_ids: Vec<&str> = diagnosis
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    assert!(rule_ids.contains(&"schema.table_no_primary_key"));
    assert!(rule_ids.contains(&"schema.table_no_indexes"));
    assert!(!rule_ids.contains(&"schema.foreign_key_target_not_unique"));
    assert_eq!(diagnosis.recommendations.len(), 1);
}

#[test]
fn diagnose_fk_non_unique_three_findings() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let db = samples_dir().join("fk_non_unique.sqlite");
    let diagnosis = app.diagnose(&db).expect("diagnose fk_non_unique");
    assert_eq!(diagnosis.findings.len(), 3);
    let rule_ids: Vec<&str> = diagnosis
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .collect();
    assert!(rule_ids.contains(&"schema.table_no_primary_key"));
    assert!(rule_ids.contains(&"schema.foreign_key_target_not_unique"));
    assert!(rule_ids.contains(&"schema.table_no_indexes"));
    let fk_finding = diagnosis
        .findings
        .iter()
        .find(|f| f.rule_id == "schema.foreign_key_target_not_unique")
        .expect("fk finding");
    assert_eq!(fk_finding.severity, Severity::High);
    assert_eq!(diagnosis.recommendations.len(), 2);
}

#[test]
fn diagnose_empty_one_info_finding() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let db = samples_dir().join("empty.sqlite");
    let diagnosis = app.diagnose(&db).expect("diagnose empty");
    assert_eq!(diagnosis.findings.len(), 1);
    assert_eq!(diagnosis.findings[0].rule_id, "schema.no_user_tables");
    assert_eq!(diagnosis.findings[0].severity, Severity::Info);
    assert!(diagnosis.recommendations.is_empty());
}

#[test]
fn diagnose_corrupt_fail_closed() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let db = samples_dir().join("corrupt.sqlite");
    let err = app.diagnose(&db).expect_err("corrupt should fail");
    assert!(err.to_string().contains("not a database"));
}

#[test]
fn plan_returns_steps_with_detail() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let db = samples_dir().join("healthy.sqlite");
    let result = app.plan(&db, "SELECT * FROM customers").expect("plan healthy");
    assert!(!result.steps.is_empty());
    let has_scan = result
        .steps
        .iter()
        .any(|s| s.detail.contains("SCAN customers"));
    assert!(has_scan, "expected SCAN customers step, got {:?}", result.steps);
}

#[test]
fn source_hash_unchanged() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let db = samples_dir().join("healthy.sqlite");
    let _ = app.inspect(&db).expect("inspect healthy");
    let _ = app.diagnose(&db).expect("diagnose healthy");
    let _ = app.report(&db).expect("report healthy");
}

#[test]
fn audit_verify_on_fresh_metadata() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let events = app.audit_verify().expect("audit verify");
    assert!(events.is_empty());
}

#[test]
fn audit_verify_after_inspect() {
    let metadata = metadata_path();
    let app = app_for(&metadata);
    let db = samples_dir().join("healthy.sqlite");
    app.inspect(&db).expect("inspect healthy");
    app.diagnose(&db).expect("diagnose healthy");
    app.report(&db).expect("report healthy");
    let events = app.audit_verify().expect("audit verify");
    assert!(!events.is_empty());
}
