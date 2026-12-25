# 04 — PHASE_01_REVISED_ARCHITECTURE_PROPOSAL

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System), Mark I  
**Phase:** 01 — Requirements & System Architecture Audit  
**Date:** 2026-12-25  
**Status:** Revised proposal for justified improvements only. The original Phase 01 baseline is preserved. This document is not an implementation plan and does not approve Phase 01, M1.0, or any decision. Owner approval is required before adoption.

**Evidence classes:** **E1** authoritative documentation/standards; **E2** credible research/practice; **E3** verified experimentally/inspected; **E4** engineering hypothesis/recommendation; **E5** unresolved/insufficient evidence. “P01” is the Phase 01 assignment; “RECON” and “EXPERIMENT” are the Task 001 reports; “REPO” is direct repository inspection.

**Why a revised proposal is warranted:** The audit found that the proposed baseline is absent, the PDF is unreadable, and critical safety/evaluation/consistency/contract artifacts are missing. The proposal below therefore starts with a baseline/governance layer and only then defines a target architecture that preserves the project’s apparent direction: local-first, Rust, modular monolith, source adapters, a safety-critical knowledge/evidence subsystem, deterministic reasoning first, and read-only M1.0. It does not silently replace existing decisions.

---

## 1. Design stance

1. **Prove the architecture before scaling the product.** M1.0 should be an architectural seam and safety spike, not a broad feature demo.
2. **Local-first and minimal.** Prefer a Rust modular monolith, local libraries/embedded storage, and existing OS capabilities. Avoid microservices, distributed transactions, and heavyweight services unless a use case and evaluation justify them.
3. **Capability-based heterogeneity.** Adapters should advertise what they can do, not merely accept a SQL string. Semantic differences and missing capabilities must be explicit.
4. **Knowledge and safety are core.** The KB/evidence subsystem and action safety are not plugins; they are first-class, safety-critical subsystems with versioning, provenance, audit, rollback, and recovery.
5. **Deterministic by default.** Rules, constraints, policy, and final validation should be deterministic and explainable. LLM output is non-authoritative support, never evidence or a policy bypass.
6. **Use existing components where justified.** Do not rebuild Trino/Calcite-style federation/query planning. Use an external planner/engine/foreign-data layer only when a concrete use case and evaluation show incremental value.
7. **Read-only first.** M1.0 should be read-only. Any future write requires proposal/execution separation, policy re-validation, audit, dry-run, and tested undo/recovery.
8. **Evidence over assertion.** Every significant architectural claim should be tied to a document, test, measurement, or explicit owner decision. No invented benchmarks or guarantees.

---

## 2. Governance and baseline-first layer (justified improvement)

The first architectural component is not code; it is a reliable baseline and decision trail.

**Proposed components:**

- **Requirements/scope charter:** problem, users, tasks, decision catalog, non-goals, measurable outcomes, M1.0/Mark I boundaries, assumptions, constraints.
- **Architecture decision records (ADRs):** context, options, decision, consequences, status, owner, date. Include the modular monolith, adapter contract, KB safety model, reasoning approach, action taxonomy, consistency model, evaluation approach, and deployment/dependency choices.
- **Document register:** authoritative documents, versions, hashes, owners, review status, and superseded/approved flags. Resolve the absent Phase 01/Phase 00/M1.0/Kilo artifacts or formally mark them out of scope.
- **Decision register and open-questions log:** track decisions, revisions, deferrals, owner approvals, and unresolved risks.
- **Conformance/test plan:** adapter contract tests, KB recovery tests, reasoning/LLM boundary tests, action-safety tests, query equivalence tests, evaluation baselines, and security/safety tests.
- **Threat model and safety case:** trust boundaries, assets, adversaries, abuse cases, controls, residual risks, and approval/incident processes.
- **Evaluation plan:** task taxonomy, gold data, baselines, metrics, scoring/statistics, human review, reproducibility, and acceptance thresholds.
- **Document/PDF remediation:** convert or annotate the image-based PDF, or explicitly exclude it; provide accessible text for anything that will be cited.

**Justification:** Without this layer, architecture review and implementation contracting depend on absent or unreadable artifacts. The audit’s critical findings C-01–C-05 are governance/evidence gaps as much as technical ones. **E1/E4/E5**.

**Dependencies:** Project-owner provision/approval of documents and scope; architecture/security/evaluation review; version control and document conventions.

**Consequences:** Upfront cost and delay; reduced risk of rework and false progress. This is a gate, not an optional polish step.

---

## 3. Target logical architecture

A revised target, subject to owner approval and later refinement:

```
                ┌──────────────────────────────────────────────┐
                │ Interfaces: CLI / local UI / API (read-only)  │
                └──────────────────────┬───────────────────────┘
                                       │ intents, queries, proposals
                ┌──────────────────────▼───────────────────────┐
                │ Control plane                                 │
                │  intake/normalization · policy/security       │
                │  knowledge/evidence · reasoning/traces        │
                │  planning/recommendation · action proposal    │
                │  audit/observability                          │
                └───────┬───────────────────────┬───────────────┘
                        │ capabilities/plans    │ validated proposals
                ┌───────▼────────┐     ┌─────────▼──────────┐
                │ Knowledge/     │     │ Action/execution   │
                │ evidence store │     │ service (gated)    │
                │ versions/      │     │ policy re-check    │
                │ provenance/    │     │ audit/undo/recovery│
                │ rules/rule packs│    └─────────┬──────────┘
                └───────┬────────┘              │
                        │ contracts/capabilities│
                ┌───────▼──────────────────────▼───────────────┐
                │ Data plane: adapters/executors                 │
                │  source connections · query/metadata execution │
                │  transactions/consistency · streaming/errors   │
                └───────┬───────────────────────┬───────────────┘
                        │                       │
              SQLite/embedded            PostgreSQL/DuckDB/curated engines
                        │
                Future optional federation/planning layer
                (external planner/engine; no generic from-scratch engine)
```

**Important:** This is a logical view, not a mandated service topology. The data plane can be in-process libraries in M1.0; separate processes/services should be deferred.

### 3.1 Interfaces

- Local-first CLI/TUI or local API, read-only in M1.0.
- Clear intent types: inspect, explain, query, analyze, recommend, propose action.
- No direct source-write intent from an LLM or unstructured natural-language input; actions require a validated proposal and policy/execution path.
- Output includes evidence references, confidence/uncertainty, abstention, and trace/explanation links where applicable.

### 3.2 Control plane

Responsibilities:

- **Intake/normalization:** parse/validate user intent and queries; distinguish read-only analysis from action proposals.
- **Policy/security:** default-deny, source/operation/capability grants, least privilege, read-only enforcement, approval checks, LLM tool boundaries.
- **Knowledge/evidence:** retrieve versioned knowledge, evidence, provenance, freshness, conflicts; assert what is known/unknown.
- **Reasoning/traces:** deterministic rules/decision tables/constraints; engine abstraction if needed; traces, uncertainty, abstention.
- **Planning/recommendation:** formulate analysis/optimization options; do not reimplement a full query planner unless justified; coordinate with an external planner/execution engine if used.
- **Action proposal:** create typed, scoped, expiring proposals with rationale, evidence, risk, reversibility, and approval requirements.
- **Audit/observability:** record decisions, inputs/outputs, evidence IDs, policy decisions, proposals, execution outcomes, and failures.

### 3.3 Knowledge/evidence store

A safety-critical store, not a loose document cache.

Proposed content domains:

- **Capabilities:** engine/version/edition/mode capabilities, limits, semantics, support status.
- **Observations:** source metadata, schema, workload/plan observations, health/freshness, with provenance.
- **Facts/knowledge:** domain facts, assumptions, runbook knowledge, constraints, relationships, with evidence/grading.
- **Rules/rule packs:** versioned rule/decision-table/constraint artifacts, applicability, dependencies, tests, expected results.
- **Provenance/source registry:** source, collector, method, time, scope, confidence/evidence grade, reviewer, invalidation status.
- **Audit/action state:** proposals, decisions, execution results, before/after state, undo/recovery references.

Properties:

- Immutable versions/epochs; atomic commits; references by version/hash.
- Evidence grades/uncertainty; validity/freshness; conflict/supersession/revocation.
- Backup/restore; access control; audit; retention/privacy.
- Rule-pack tests/compatibility; signing/integrity only after a trust model is defined.
- LLM ingestion only through controlled validation/provenance/human review where appropriate.

**Justification:** The audit found the KB safety-critical requirements are necessary but unspecified. A versioned/provenance-rich model supports rollback, audit, and evaluation. **E2/E4**.

### 3.4 Data plane and adapters

- Adapter contract: identity/provenance; capability profile; execution; semantics; consistency/freshness; safety/actions; operations; conformance.
- Capability-based, versioned; per engine/version/edition/mode. Mandatory vs optional capabilities explicit.
- Semantic mapping: types, null/collation, dates/timezones, numeric precision, JSON/arrays, binary/LOB, functions, identifiers, errors.
- Execution: binding, result streaming, cancellation/timeouts, pagination, error mapping, plan/statistics access where available.
- Consistency: transaction/isolation/snapshot support, freshness/watermark, CDC/replay only if in scope, fail-closed behavior.
- Safety: read-only enforcement at multiple layers; write/DDL capability explicit; undo/transaction capability; affected rows; authorization.
- Operations: health, latency/error classification, connection/pooling, retry/idempotency policy, audit events, secret references only.

**Adapter lifecycle:** reference SQLite implementation → conformance suite → PostgreSQL/DuckDB adapters as separate capability profiles → curated engine policy. Do not add an engine merely for breadth; add it when use cases and evaluation justify it.

### 3.5 Federation/planning integration

- Keep ADES’s expert/evidence/policy/action layer separate from generic federated query planning.
- Define an internal query/plan interface; adapt external planners/engines/foreign-data wrappers/materialization to it.
- Use Calcite/Trino/DuckDB/foreign-data wrappers or a data-copy/materialization approach only when a concrete use case shows value; do not build a generic federation engine from scratch without strong justification.
- If federation is prototyped, make it a separate, explicit experiment with consistency/failure/security/performance boundaries and a comparison against alternatives.
- No M1.0 dependency on a federation engine unless the M1.0 charter requires it.

**Justification:** Avoids duplication and lock-in; preserves the ability to change planners/engines. **E2/E4**.

### 3.6 Reasoning and LLM boundary

- Normative reasoning: deterministic rules/decision tables/constraints, with rule packs as versioned data.
- Engine abstraction: allow Rete/CLIPS/Drools/Datalog/Bayesian/hybrid evaluation later; do not select by sophistication.
- Traces: inputs/versions, rule matches/bindings, conflicts, evidence, uncertainty, decision, abstention, policy/audit references.
- Uncertainty/conflicts: explicit models/thresholds; abstention as a first-class outcome; human review for high-impact/ambiguous cases.
- LLM: non-authoritative extraction/summarization/explanation/proposal drafting only. Schema validation, provenance, tool/permission limits, no direct writes, deterministic final validation/policy, prompt-injection defenses, audit.
- Evaluation: rule correctness, explanation quality, abstention/calibration, safety, and maintenance—not just engine speed.

**Justification:** Preserves transparency/safety while allowing future engine innovation. **E2/E4**.

### 3.7 Query intelligence

- Staged roadmap: safe observability/metadata → schema profiling → workload observation (with consent/redaction) → plan/statistics analysis → recommendations/optimization with validation.
- Engine-specific semantics and plan capabilities as adapter metadata.
- Pushdown/residual execution: treat transformations as hypotheses; require equivalence/result verification and performance measurement; fall back to residual execution when equivalence is not proven.
- External planner boundary: ADES proposes/validates/explains; the planner/executor executes. Do not reimplement a full optimizer unless justified.
- Regression tests for semantic correctness, not only latency; include adversarial/edge cases and sensitive-data redaction.

**Justification:** Avoids a query-engine detour and reduces the risk of unsafe optimization. **E2/E4**.

### 3.8 Consistency and data coordination

- Per-source consistency contract: isolation/snapshot support, transaction scope, freshness/watermark, CDC/replay capability (future), failure semantics.
- Query/report-class matrix: single-source read, multi-source read, snapshot report, operational action; state guarantee, staleness bound, and failure behavior.
- No global ACID/global-snapshot assumption unless a specific architecture provides it. Use as-of times, per-source snapshots, reconciliation, and explicit labeling otherwise.
- CDC/replay: future design with ordering, schema evolution, idempotency, checkpoints, poison messages, replay/recovery; not an M1.0 hidden dependency.
- Stale/unavailable data: first-class states; fail closed for actions, warn/decline for recommendations depending on risk.
- Monitoring/alerting and operational runbooks.

**Justification:** Makes unsupported assumptions explicit and prevents inconsistent evidence from being blended as a single snapshot. **E2/E4**.

### 3.9 Security, safety, and autonomy

- R0–R3 definitions with examples, effects, reversibility, approval levels, enforcement points. Default deny.
- Least privilege, source/operation/capability grants, read-only defense-in-depth, secret references/rotation, no secrets in KB/logs/proposals.
- Trust boundaries and threat model: prompt injection, insider risk, source compromise, audit tampering, credential leakage, policy bypass.
- Proposal/execution separation: typed/scoped/expiring proposals; executor re-validates policy/capability/current source state; audit; dry-run; idempotency; rate limits.
- Human approval matrix: writes, deletes, DDL, credential access, source onboarding, production actions, KB/safety changes. M1.0 read-only; no automated writes without tested undo/recovery.
- Audit: append-only/tamper-evident enough for the threat model; actor, action, target, parameters, evidence, decision, outcome, before/after where possible.
- Safety tests: unauthorized access, policy bypass, partial writes, lock/rollback, audit integrity, LLM misuse, source failure.
- Incident response/escalation and emergency controls.

**Justification:** The audit found R0–R3, policy, audit, and undo/recovery unspecified; these are gates for any autonomy beyond read-only. **E2/E4**.

### 3.10 Evaluation and verification

- Task-based framework: domain/task taxonomy, gold data/ground truth, representative/adversarial cases.
- Baselines: native inspection, deterministic runbooks, existing database advisors, ADES, and a metadata-only control to expose expert-system delta.
- Metrics: correctness/completeness, false positives/negatives, abstention, evidence quality/citation, semantic correctness, calibration/uncertainty, reproducibility, latency/cost, safety/action incidents, rollback success, unauthorized access.
- Protocol: pre-registered thresholds, human review for high-impact claims, no LLM self-grading/contamination, reproducible artifacts (versions, rule packs, data snapshots, commands), regression.
- Value claim: demonstrated improvement over baselines on defined tasks with acceptable safety/reproducibility/cost—not feature count or metadata coverage.

**Justification:** Addresses the audit’s finding that metrics alone cannot distinguish an expert system from a metadata tool. **E2/E4**.

### 3.11 Deployment and resources

- Rust/Windows x64/local-first; modular monolith with enforced boundaries; in-process data plane in M1.0; defer services/microservices.
- Minimal dependencies; no Docker/WSL/cloud/heavyweight services unless justified; use existing OS/runtime capabilities.
- Dependency/resource budget; build/CI; packaging/install/update; backup/restore; storage layout (use D: for large data/caches; monitor C:).
- GPU/ML optional; 6 GB VRAM/50 W laptop constraints; no large-training assumptions.
- Performance/resource testing on the actual machine; report measured values, not guarantees; verify the “additional internal HDD” claim.
- Security updates, dependency scanning, telemetry/privacy policy.

**Justification:** Fits the documented target and avoids unnecessary complexity. **E2/E3/E4**.

---

## 4. Proposed phasing (not an implementation plan)

1. **Phase 01 baseline completion:** requirements/architecture, ADRs, decision register, open questions, threat model, evaluation plan, conformance/test plan, document/PDF remediation, owner decisions.
2. **M1.0 read-only architectural seam spike:** SQLite reference adapter against the contract; KB/evidence model with versioning/rollback/recovery drill; deterministic rules/traces/abstention; LLM non-authoritative prototype; audit/proposal/execution separation; evaluation baseline design; read-only UI/API. No writes to source databases; no automated ADES writes.
3. **M1.0 evaluation and hardening:** baseline comparisons, safety/security tests, failure/recovery drills, resource/performance measurements, documentation, owner review.
4. **M1.1 second-engine/federation prototype (only if M1.0 exit criteria are met):** PostgreSQL and/or DuckDB adapter capability profiles; semantic/conformance tests; optional federation/planning integration with explicit guarantees; compare against alternatives.
5. **Mark I expansion:** curated engines, consistency/CDC/replay if required, action automation only after proven safety/undo/recovery and owner approval, scale/operations.

These phases are proposals, not approvals. Phase 02/M1.0 implementation must not start until the baseline and decisions are accepted.

---

## 5. What this proposal deliberately does not do

- It does not replace the original Phase 01 baseline; it records justified improvements and gaps.
- It does not select CLIPS/Drools/Rete/Datalog/Bayesian as the final reasoning engine; it defines an abstraction and evaluation path.
- It does not mandate a generic federation engine or a query planner rewrite; it defers/uses existing components when justified.
- It does not authorize automated writes, source writes, installations, service changes, or configuration changes.
- It does not invent performance benchmarks, resource guarantees, or M1.0 acceptance thresholds.
- It does not mark Phase 01 complete or approved.

---

## 6. Decisions required from the project owner

1. Adopt, revise, or reject the baseline-first/governance gate.
2. Approve the product/scope charter and M1.0/Mark I separation.
3. Approve the Rust modular-monolith direction and boundary-enforcement approach (or choose an alternative).
4. Approve the capability-based adapter contract and engine curation/support policy.
5. Approve the KB safety-critical model, versioning/recovery, and curation/ownership.
6. Approve deterministic-first reasoning and the LLM non-authoritative constraint.
7. Approve R0–R3 definitions and the autonomy/approval matrix.
8. Approve per-source/query-class consistency contracts and the CDC/replay deferral.
9. Approve the evaluation framework, baselines, gold-data approach, and acceptance thresholds.
10. Approve the deployment/dependency/resource budget and the M1.0 read-only scope.
11. Decide the document/PDF remediation and repository/commit policy.
12. Approve any experiment/prototype described in the open-questions document before execution.

**Recommendation:** Treat this proposal as a candidate engineering contract, not an approved one. Require owner decisions and a re-audit before Phase 01 is marked ready for independent review or before M1.0 implementation begins.

---

## 7. Corrective addendum — baseline restored 2026-12-25

**Supersession notice:** This proposal was written when the baseline was absent. The restored baseline now exists at `docs/phase-01/ADES_MARK_I_PHASE_01_REQUIREMENTS_AND_ARCHITECTURE.md` (35,325 B). This addendum preserves the proposal and records its relationship to the baseline. The baseline is now the primary reference; this proposal is a candidate improvement set, not a replacement.

### What the baseline now resolves

The baseline aligns closely with this proposal’s target architecture:

- It defines the expert-system identity, M1.0/Mark I separation, users/trust, and scope/exclusions (§2–§4).
- It defines layers 1–8, control/data-plane separation, contracts, capability profiles, KB/evidence, rule packs, R0–R3, threats, ADRs, roadmap, evaluation, acceptance criteria, and open decisions (§5–§17).
- It preserves the no-generic-federation, no-cross-source-ACID, no-LLM-authority, read-only-M1.0, and minimal-dependency directions.
- It defines PostgreSQL as the first planned server adapter and conditional federation, rather than reducing Mark I to SQLite.

The prior audit’s “baseline missing” premise is no longer true for the architecture itself. The corrective audit (`05 — PHASE_01_CORRECTIVE_AUDIT.md`) records the disposition of every prior finding and the new gaps.

### Remaining justified improvements to this proposal

1. **Make conformance/test corpora explicit.** The baseline defines contract fields and some FRs, but N-03 requires an adapter conformance suite, mandatory/optional capability matrix, semantic/version/edition cases, and failure/read-only tests before a second engine. This proposal’s §3.4 adapter lifecycle should be read with that prerequisite.
2. **Add measurable acceptance thresholds and evaluation corpora.** The baseline §14/§15 still lacks task taxonomy, gold data, thresholds, statistics, and a metadata-only control. This proposal’s §3.10 should include those as closure prerequisites, not optional detail (**N-02**).
3. **Add document register/traceability.** The baseline §17 cites absent Phase 00/M1.0/Kilo/external records; this proposal’s §2 document-register component is necessary, but the records must be provided or explicitly marked out of scope (**N-01/N-08**).
4. **Clarify KB ontology/ownership/recovery.** The baseline §8.4/§9.3 defines versioning/integrity/invalidation but lacks full schema/ownership/curation, backup/restore/recovery drills, and rule-pack format/compatibility/signing (**N-04**).
5. **Add governance/secret/incident/risk detail.** The baseline §10.1–10.3 defines R0–R3/threats/audit but leaves secret storage, full approval workflow, incident response, risk register/abuse cases, and recovery drills open (**N-05**).
6. **Add build/CI/packaging/resource budget and engine matrix.** The baseline §6/§11/§12/§16 provides resource strategy and defers engine specifics; N-06/N-07 require build/CI/packaging/dependency budget, performance/load/failure test plan, engine matrix/DuckDB placement, and PostgreSQL install/version/test gate.
7. **Full CDC/replay and rule maintenance/conflict.** The baseline §9.2 has CDC metadata/idempotency but not full replay/checkpoints/poison/schema evolution; §9.3/§5.3 have rule versioning but not maintenance/conflict policy. These remain partial.
8. **PDF/HDD provenance.** The PDF remains image-based/unreadable, and the HDD fact remains unverified; convert/annotate the PDF and verify the drive letter/performance or record explicit out-of-scope decisions (**N-08**).

### Revised proposal status

The target architecture in §3 is a valid candidate and largely overlaps the baseline. It should not be treated as a replacement for the baseline. The baseline-first governance layer in §2 is now partially satisfied by the restored baseline; the remaining need is a document register, acceptance/corpora/conformance closure, and owner decisions. The phasing in §4 remains a proposal, not an implementation plan; M1.0 is already bounded in the baseline as a read-only SQLite vertical slice, and M1.1–M1.7 increments are specified.

**Corrected verdict:** The baseline is **conditionally approvable for independent architecture review; not approved; not ready for Phase 02/M1.0 implementation**. This proposal remains a candidate set of justified improvements and open questions. Closure of N-01–N-07, owner acceptance, and a re-audit are prerequisites before any approval or implementation. No implementation, installation, service change, source write, or baseline modification was performed.

