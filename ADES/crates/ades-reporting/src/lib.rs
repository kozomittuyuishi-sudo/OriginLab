use ades_domain::*;
use ades_domain::AppResult;

pub struct ReportRenderer;

impl ReportRenderer {
    pub fn render_text(
        diagnosis: &DiagnosisResult,
        source: &SourceDescriptor,
        snapshot: &ObservationSnapshot,
        pack: &RulePack,
        manifest: &ReportManifest,
    ) -> String {
        let mut out = String::new();
        out.push_str("ADES Mark I M1.0 Diagnosis Report\n");
        out.push_str("=================================\n\n");
        out.push_str(&format!("Report ID: {}\n", manifest.report_id));
        out.push_str(&format!("Version: {}\n", manifest.version));
        out.push_str(&format!("Generated: {}\n", manifest.created_at));
        out.push_str(&format!("ADES version: {}\n", manifest.ades_version));
        out.push_str(&format!("Source: {} ({})\n", source.display_label, source.source_id));
        out.push_str(&format!("Snapshot: {}\n", snapshot.snapshot_id));
        out.push_str(&format!("Completeness: {:?}\n", snapshot.completeness));
        out.push_str(&format!("Schema fingerprint: {}\n", snapshot.schema_fingerprint));
        out.push_str(&format!("Rule pack: {} {}\n", pack.pack_id, pack.version));
        out.push_str(&format!("Findings: {}\n", diagnosis.findings.len()));
        out.push_str(&format!("Recommendations: {}\n", diagnosis.recommendations.len()));
        out.push_str("\nConsistency / non-guarantees:\n");
        for g in &snapshot.consistency.guarantees {
            out.push_str(&format!("  - guaranteed: {g}\n"));
        }
        for g in &snapshot.consistency.non_guarantees {
            out.push_str(&format!("  - NOT guaranteed: {g}\n"));
        }
        out.push_str(&format!("  - failure behavior: {}\n", snapshot.consistency.failure_behavior));
        out.push_str("\nRule evaluations:\n");
        for e in &diagnosis.evaluations {
            out.push_str(&format!(
                "  - {} {} -> {:?}; missing={}; conflicting={}; stale={}\n",
                e.rule_id,
                e.rule_version,
                e.result,
                e.missing_facts.len(),
                e.conflicting_facts.len(),
                e.stale_facts.len()
            ));
        }
        out.push_str("\nFindings:\n");
        if diagnosis.findings.is_empty() {
            out.push_str("  (none)\n");
        } else {
            for f in &diagnosis.findings {
                out.push_str(&format!(
                    "  - [{}] {} ({}) finding={}\n    statement: {}\n    explanation: {}\n    evidence: {}\n    limitations: {}\n",
                    format!("{:?}", f.severity),
                    f.category,
                    f.rule_id,
                    f.finding_id,
                    f.statement,
                    f.explanation,
                    f.supporting_evidence.join(", "),
                    f.limitations.join(" | ")
                ));
                if let Some(a) = &f.abstention {
                    out.push_str(&format!("    abstention: {} — {}\n", a.reason_code, a.message));
                }
            }
        }
        out.push_str("\nRecommendations:\n");
        if diagnosis.recommendations.is_empty() {
            out.push_str("  (none)\n");
        } else {
            for r in &diagnosis.recommendations {
                out.push_str(&format!(
                    "  - {} for finding {} (confidence {})\n    rationale: {}\n    assumptions: {}\n    expected impact: {}\n    limitations: {}\n",
                    r.action_type,
                    r.finding_id,
                    r.confidence,
                    r.rationale,
                    r.assumptions.join(" | "),
                    r.expected_impact,
                    r.limitations.join(" | ")
                ));
            }
        }
        out.push_str("\nAudit/report integrity:\n");
        out.push_str(&format!("  manifest integrity digest: {}\n", manifest.integrity_digest));
        out.push_str("  Audit hash chain is tamper-evident against casual modification; it is not tamper-proof against privileged replacement of the entire metadata store, and has no external anchoring in M1.0.\n");
        out
    }

    pub fn render_json(
        diagnosis: &DiagnosisResult,
        source: &SourceDescriptor,
        snapshot: &ObservationSnapshot,
        pack: &RulePack,
        manifest: &ReportManifest,
    ) -> AppResult<String> {
        let value = serde_json::json!({
            "report_id": manifest.report_id,
            "version": manifest.version,
            "created_at": manifest.created_at,
            "ades_version": manifest.ades_version,
            "source": {
                "source_id": source.source_id,
                "engine_family": source.engine_family,
                "engine_version": source.engine_version,
                "adapter_id": source.adapter_id,
                "adapter_version": source.adapter_version,
                "permission_mode": format!("{:?}", source.permission_mode),
                "display_label": source.display_label,
            },
            "snapshot": {
                "snapshot_id": snapshot.snapshot_id,
                "schema_fingerprint": snapshot.schema_fingerprint,
                "completeness": format!("{:?}", snapshot.completeness),
                "source_sha256_before": snapshot.source_sha256_before,
                "source_sha256_after": snapshot.source_sha256_after,
            },
            "consistency": {
                "guarantees": snapshot.consistency.guarantees,
                "non_guarantees": snapshot.consistency.non_guarantees,
                "failure_behavior": snapshot.consistency.failure_behavior,
            },
            "rule_pack": {
                "pack_id": pack.pack_id,
                "version": pack.version,
                "name": pack.name,
            },
            "diagnosis": {
                "evaluations": diagnosis.evaluations,
                "findings": diagnosis.findings,
                "recommendations": diagnosis.recommendations,
            },
            "manifest_integrity_digest": manifest.integrity_digest,
            "audit_guarantee_note": "Hash-linked audit is tamper-evident against casual modification; it is not tamper-proof against privileged replacement of the entire metadata store, and M1.0 has no external anchoring.",
        });
        Ok(serde_json::to_string_pretty(&value)?)
    }
}
