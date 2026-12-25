# ADR-021 — Evaluation Controls, Metadata-Only Control, and No Unsupported Superiority Claims

**Status:** Proposed — pending owner approval; thresholds/corpora remain provisional/open  
**Date:** 2026-12-25  
**Decision owners:** Evaluation/security owner; project owner approval required  
**Related:** Blueprint 1.0 §16; Phase 01 baseline §14/§15; corrective audit 05/C-04/H-22/H-23/M-16/M-17/N-02; workstream plan

## Context

Accuracy/metadata coverage alone cannot distinguish an expert system from a metadata-reporting tool. Evaluation needs task taxonomy, gold data, controls, metrics, reproducibility, safety/action metrics, and thresholds. The baseline has baselines/metrics but lacks thresholds/corpora (N-02).

## Decision

Adopt a task-based evaluation framework with controls: native inspection, deterministic runbook, metadata-only control, existing advisor/planner where relevant, and ADES. Measure correctness/completeness, FP/FN, abstention precision/coverage, evidence/provenance/freshness, explanation traces, semantic equivalence, reproducibility, runtime/memory/storage, audit completeness, blocked unauthorized operations, and recovery/undo success (later). Gold labels/task definitions/corpus/rule/engine/data versions/commands/evaluator method must be recorded. Thresholds remain provisional until representative measurements/owner approval. No unsupported superiority claims; no LLM self-grading/contamination.

## Consequences

- Evaluation is a first-class workstream/artifact, not an afterthought.
- Metadata-only control exposes the expert-system delta.
- Thresholds/corpora must be defined before value claims.

## Alternatives considered

Feature-count/metadata-coverage metrics; single ADES-vs-advisor comparison; informal manual review. Rejected for weak discrimination/reproducibility.

## Dependencies

Task taxonomy/gold data/corpora; baseline implementations; metrics/thresholds; security/action tests; owner approval.

## Approval

Project owner required for evaluation framework/thresholds. This ADR is proposed, not an approval.
