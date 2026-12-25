use ades_domain::*;
use uuid::Uuid;

pub struct RuleEngine;

impl RuleEngine {
    pub fn evaluate(
        &self,
        pack: &RulePack,
        facts: &[Fact],
        snapshot_id: &str,
        source_id: &str,
        snapshot_complete: bool,
        created_at: &str,
    ) -> DiagnosisResult {
        let mut evaluations = Vec::new();
        let mut findings = Vec::new();
        let mut recommendations = Vec::new();

        for rule in &pack.rules {
            let evaluation_id = format!("eval-{}", Uuid::new_v4());
            let mut missing = Vec::new();
            let mut conflicting = Vec::new();
            let mut stale = Vec::new();
            let mut matched_conditions = Vec::new();

            if !snapshot_complete {
                missing.push("observation.complete".to_string());
            }

            let mut relevant: Vec<&Fact> = Vec::new();
            for predicate in &rule.required_predicates {
                let mut found = false;
                for fact in facts.iter() {
                    if fact.predicate == *predicate {
                        found = true;
                        if fact.status == FactStatus::Invalidated || fact.status == FactStatus::Contradicted {
                            conflicting.push(fact.fact_id.clone());
                        } else if fact.status == FactStatus::Stale {
                            stale.push(fact.fact_id.clone());
                        } else {
                            relevant.push(fact);
                        }
                    }
                }
                if !found {
                    missing.push(predicate.clone());
                }
            }

            let result = if !snapshot_complete || !missing.is_empty() {
                EvaluationResult::Abstain
            } else {
                match rule.logic {
                    RuleLogic::ObservationComplete => EvaluationResult::NoMatch,
                    RuleLogic::TableNoPrimaryKey => {
                        if relevant.iter().any(|f| f.predicate == "table.has_primary_key" && f.value.get("has_primary_key").and_then(|v| v.as_bool()) == Some(false))
                        {
                            matched_conditions.push("table.has_primary_key=false".to_string());
                            EvaluationResult::Match
                        } else {
                            EvaluationResult::NoMatch
                        }
                    }
                    RuleLogic::ForeignKeyTargetNotUnique => {
                        if relevant.iter().any(|f| f.predicate == "foreign_key.target_unique" && f.value.get("target_unique").and_then(|v| v.as_bool()) == Some(false))
                        {
                            matched_conditions.push("foreign_key.target_unique=false".to_string());
                            EvaluationResult::Match
                        } else {
                            EvaluationResult::NoMatch
                        }
                    }
                    RuleLogic::TableNoIndexes => {
                        if relevant.iter().any(|f| f.predicate == "table.has_indexes" && f.value.get("has_indexes").and_then(|v| v.as_bool()) == Some(false))
                        {
                            matched_conditions.push("table.has_indexes=false".to_string());
                            EvaluationResult::Match
                        } else {
                            EvaluationResult::NoMatch
                        }
                    }
                    RuleLogic::NoUserTables => {
                        let has_tables = facts.iter().any(|f| f.predicate == "table.exists");
                        if has_tables {
                            EvaluationResult::NoMatch
                        } else {
                            matched_conditions.push("table.exists absent".to_string());
                            EvaluationResult::Match
                        }
                    }
                }
            };

            evaluations.push(RuleEvaluation {
                evaluation_id,
                rule_id: rule.rule_id.clone(),
                rule_version: rule.version.clone(),
                snapshot_id: snapshot_id.to_string(),
                result,
                missing_facts: missing.clone(),
                conflicting_facts: conflicting.clone(),
                stale_facts: stale.clone(),
                matched_conditions: matched_conditions.clone(),
                trace: format!(
                    "rule={} version={} logic={:?} result={:?} missing={} conflicting={} stale={}",
                    rule.rule_id,
                    rule.version,
                    rule.logic,
                    result,
                    missing.len(),
                    conflicting.len(),
                    stale.len()
                ),
            });

            if result == EvaluationResult::Match {
                let supporting: Vec<String> = relevant
                    .iter()
                    .flat_map(|f| f.evidence_ids.iter().cloned())
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .collect();
                let finding_id = format!("find-{}", Uuid::new_v4());
                let recommendation_id = rule
                    .recommendation_template
                    .as_ref()
                    .map(|_| format!("rec-{}", Uuid::new_v4()));

                findings.push(Finding {
                    finding_id: finding_id.clone(),
                    version: "1.0".to_string(),
                    rule_id: rule.rule_id.clone(),
                    rule_version: rule.version.clone(),
                    snapshot_id: snapshot_id.to_string(),
                    source_id: source_id.to_string(),
                    severity: rule.severity,
                    category: rule.finding_template.category.clone(),
                    statement: rule.finding_template.statement.clone(),
                    explanation: rule.finding_template.explanation.clone(),
                    supporting_evidence: supporting.clone(),
                    contradicting_evidence: conflicting.clone(),
                    matched_conditions: matched_conditions.clone(),
                    freshness: "observed in current snapshot".to_string(),
                    uncertainty: "deterministic rule match; no probabilistic confidence".to_string(),
                    limitations: rule.limitations.clone(),
                    abstention: None,
                    recommendation_id: recommendation_id.clone(),
                    created_at: created_at.to_string(),
                });

                if let Some(template) = &rule.recommendation_template {
                    if let Some(recommendation_id) = recommendation_id {
                        recommendations.push(Recommendation {
                            recommendation_id,
                            version: "1.0".to_string(),
                            finding_id,
                            action_type: template.action_type.clone(),
                            rationale: template.rationale.clone(),
                            assumptions: template.assumptions.clone(),
                            expected_impact: template.expected_impact.clone(),
                            confidence: template.confidence.clone(),
                            evidence_ids: supporting.clone(),
                            limitations: template.limitations.clone(),
                            created_at: created_at.to_string(),
                        });
                    }
                }
            }
        }

        DiagnosisResult {
            source_id: source_id.to_string(),
            snapshot_id: snapshot_id.to_string(),
            rule_pack_id: pack.pack_id.clone(),
            rule_pack_version: pack.version.clone(),
            evaluations,
            findings,
            recommendations,
            generated_at: created_at.to_string(),
        }
    }
}
