# ADES Mark I Workstream Plan

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System)  
**Document:** Workstream ownership, shared-file ownership, integration checkpoints, verification states, and phase gates  
**Version:** 1.0 — proposed governance  
**Date:** 2026-12-25  
**Status:** Proposed for owner approval. Phase 01 is not approved; M1.0 implementation is not authorized; no implementation or source writes are performed.

**Scope:** Workstream definitions and ownership, shared-file/contract ownership, parallel-development rules, integration checkpoints, verification states, phase gates, milestones, and escalation across Phases 01–06.

**Owner direction incorporated:** Knowledge-, evidence-, and deterministic-rule-driven intelligence first. No LLM runtime until a stronger security system is established and the owner separately authorizes LLM integration.

**Restrictions observed:** No implementation, installs, system changes, source writes, speculative federation, LLM runtime, deletion/overwrite of historical records, or declaration that Phase 01 is approved. Deferred engine/security choices remain explicit.

---

## 1. Governance principles

1. **One owner per shared file/contract at a time.** Other workstreams submit proposals or review patches; they do not concurrently edit the same shared files.
2. **Contract-first.** Workstreams design against stable contracts; implementation waits for contract approval and integration checkpoints.
3. **Evidence over claims.** Verification states distinguish specified/designed/implemented/verified/owner-accepted/deferred/rejected.
4. **No silent deferred decisions.** Engine, security, federation, GUI/packaging, and threshold choices remain owner/engine decisions.
5. **No bypassing gates.** A workstream cannot merge/implement across a gate without the required artifacts/evidence.
6. **Change control.** Contract/dependency changes require impact analysis, ADR/register updates, and consumer review.
7. **Security/safety review.** Any action/execution/secret/signing/retention change requires security review and owner approval where required.
8. **No LLM runtime.** LLM work remains outside this plan until the separate security gate and owner authorization.

---

## 2. Workstreams

| ID | Workstream | Scope | Owner/lead | Primary outputs | Dependencies | Parallel rule | Integration checkpoint |
|---|---|---|---|---|---|---|---|
| WS-A | Architecture and contracts | System/component/data/security architecture, C-01–C-10, crate/module boundaries, ADRs, dependency map, phase gates | Architecture owner | Architecture docs, contract catalog, ADRs, dependency/governance plans | Phase 01 baseline/audits/blueprint | Single architecture owner; others propose/review | IC-01 contract freeze |
| WS-B | Heterogeneous database fabric | Source registry, adapter port, SQLite adapter, capability profiles, conformance, PostgreSQL/DuckDB readiness (not selected) | Fabric lead | Source/adapter design, capability profiles, conformance suite/test plan, SQLite implementation plan | WS-A C-01–C-04 | Design after contract freeze; implementation after conformance plan | IC-02 adapter conformance |
| WS-C | Knowledge base and evidence | KB/evidence schema, ontology/curation, persistence/versioning/invalidation/activation/rollback, fixtures, recovery/backup design | Knowledge lead | KB/evidence design, data model, versioning/integrity/recovery plan, fixtures | WS-A C-01–C-05/C-09; WS-B observation design | Design after contract freeze; implementation after knowledge contract/fixtures | IC-03 knowledge/evidence |
| WS-D | Expert reasoning and inference | Rule model/semantics, deterministic evaluation, conflicts, uncertainty/abstention, traces/explanation, rule packs | Reasoning lead | Reasoning design, evaluation semantics, trace/abstention spec, rule-pack fixtures | WS-A C-05/C-06; WS-C design | Design after contracts; implementation after rule/fact contracts | IC-04 reasoning |
| WS-E | Workload and schema intelligence | Schema/workload observation models, diagnostic taxonomy, measurement discipline, evidence-backed recommendations | Workload/schema lead | Observation/diagnostic design, taxonomy, measurement plan, recommendation criteria | WS-A C-03/C-05/C-07; WS-B/C/D design | Design after contracts; implementation after observation/evidence contracts + measurement protocol | IC-05 workload/schema |
| WS-F | Query intelligence and execution orchestration | Query-plan/observation models, capability semantics, planning/execution boundaries, federation evaluation (not implementation), policy-gated orchestration | Query/orchestration lead | Query/plan design, capability/policy boundary, orchestration/evaluation plan; no federation engine | WS-A C-03/C-04/C-07/C-08/C-09; WS-B/C/E design | Design after contracts; execution/orchestration gated by policy/adapter/action contracts | IC-06 query/orchestration |
| WS-G | Security and evaluation | Threat/risk/approval/recovery design, secret/signing deferral, audit integrity, evaluation taxonomy/controls/corpora/thresholds | Security/evaluation lead | Security design, risk/approval/recovery plan, evaluation plan/corpora, metrics/thresholds (provisional) | WS-A; cross-cutting | Cross-cutting review; no bypass of core contracts | IC-01/IC-07/IC-08 inputs |
| WS-H | Delivery, CLI, and composition | CLI/commands, composition root, output/wiring, packaging/update input, build/CI input | Delivery/CLI lead | CLI/composition design, command surface, packaging/build/CI plan, integration tests | WS-A; WS-B/C/D/E/F design; WS-G review | Late/design after application/infrastructure contracts | IC-07/IC-08 |

**Notes:**

- WS-B/C/D/E/F design can proceed in parallel only against frozen/approved contracts and explicit seams; implementation is gated.
- WS-G is cross-cutting and must review safety/security/evaluation, not bypass core contracts.
- WS-H is delivery/composition; it does not own domain logic or expert rules.
- No workstream may create empty crates or implement broad features before its gate.

---

## 3. Shared-file and contract ownership

- **Shared contracts C-01–C-10:** architecture owner (WS-A) owns the canonical contract catalog; domain/knowledge/reasoning/policy owners propose changes; consumers review impact.
- **Crate/module boundaries:** WS-A owns the dependency map/crate boundaries; WS-B/C/D/E/F/H propose implementation-local changes.
- **Knowledge schema/rule format:** WS-C/WS-D own drafts; WS-A owns cross-contract compatibility; WS-G reviews security/privacy.
- **Adapter/conformance:** WS-B owns; WS-G reviews security/read-only; WS-F reviews query/capability semantics.
- **Evaluation corpora/thresholds:** WS-G owns the evaluation framework; WS-B/C/D/E/F supply domain fixtures; owner approves thresholds.
- **Security/secret/signing/retention:** WS-G owns the security design; WS-A/B/C/D/E/F/H provide impact inputs; owner/security approval required.
- **CLI/composition:** WS-H owns; WS-A/B/C/D/E/F/G provide interfaces/requirements; no domain logic in CLI.
- **Change process:** propose → impact analysis → contract/ADR/register update → review → integration checkpoint → implementation. No concurrent edits to the same shared file/contract.

---

## 4. Integration checkpoints

| IC | Name | Required evidence / exit |
|---|---|---|
| IC-01 | Contract freeze | C-01–C-10 reviewed; crate/module boundaries/dependency rules; ADRs; workstream/shared-file ownership; phase-gate criteria; owner decisions recorded |
| IC-02 | Adapter conformance | SQLite adapter/conformance plan and results; capability profiles; semantic/error/completeness/failure/read-only cases; PostgreSQL gate plan (not selection) |
| IC-03 | Knowledge/evidence | KB/evidence schema/invariants; versioning/activation/rollback; invalidation; fixtures; backup/restore/recovery design; privacy/retention inputs |
| IC-04 | Reasoning | Rule semantics/evaluation; missing/stale/conflicting/abstain/error; deterministic traces; rule-pack fixtures; recommendation/invariant tests |
| IC-05 | Workload/schema | Observation/diagnostic models; taxonomy; measurement protocol; evidence-backed recommendation criteria; no unsupported performance claims |
| IC-06 | Query/orchestration | Plan/capability/policy boundary; explainable plan outputs; no generic federation implementation; action/execution boundary (if later) |
| IC-07 | M1.0 vertical slice | End-to-end read-only SQLite inspection → facts → rules → finding → report/audit; negative/stale/unsupported/failure tests; no source writes; owner acceptance |
| IC-08 | Mark I readiness | Contracts/conformance/evaluation/safety/security gates; deferred decisions resolved or explicitly out of scope; owner review |

Checkpoints require evidence, not design claims. A checkpoint can be deferred with an owner decision; it cannot be skipped silently.

---

## 5. Verification states

| State | Meaning | Evidence required |
|---|---|---|
| Draft | Working note/proposal | Author/reviewer |
| Specified | Requirement/contract documented | Document/ADR/contract reference |
| Contract-approved | Contract reviewed by affected owners/consumer | Review/approval record |
| Designed | Component/interface design complete | Design doc/interfaces |
| Implemented | Code exists and is integrated | Build/tests/run evidence |
| Verified | Repeatable evidence demonstrates requirement | Tests/conformance/measurements/results |
| Owner-accepted | Owner approves scope/exit/action/security decision | Owner decision record |
| Deferred | Explicit pending decision | Owner/engine decision record |
| Rejected | Decision not adopted | Decision record/rationale |

Design statements never grant Implemented/Verified. Deferred/Rejected are explicit terminal states, not silent gaps.

---

## 6. Phase gates

| Gate | Phase/exit | Minimum criteria | Owner/security involvement |
|---|---|---|---|
| PG-01 | Phase 01 architecture/contracts | Baseline/audits reconciled; C-01–C-10; crate/module boundaries; ADRs; dependency/workstream/governance; evaluation/security plans; open decisions recorded | Architecture owner; security/evaluation review; owner approval |
| PG-02 | Phase 02 fabric | Adapter port/conformance plan; SQLite implementation/verification path; capability profiles; PostgreSQL gate plan; no engine selection | Architecture/fabric/security review; owner engine decisions |
| PG-03 | Phase 03 knowledge/evidence | KB/evidence schema/invariants; versioning/invalidation/activation/rollback; recovery/backup design; fixtures; privacy/retention inputs | Knowledge/security review; owner KB/security decisions |
| PG-04 | Phase 04 reasoning | Rule semantics/evaluation; abstention/conflicts/traces; rule-pack fixtures; recommendation invariants; no LLM runtime | Reasoning/security/evaluation review; owner decisions |
| PG-05 | Phase 05 workload/schema | Observation/diagnostic models; taxonomy; measurement protocol; recommendation criteria; no unsupported claims | Workload/security/evaluation review; owner decisions |
| PG-06 | Phase 06 query/orchestration | Plan/capability/policy boundary; explainable plans; no generic federation implementation; action/execution boundary if later | Query/security/policy review; owner decisions |
| M1.0 release | M1.0 vertical slice | End-to-end read-only slice verified; negative/failure tests; audit/report; no source writes; contract/conformance/eval evidence | Architecture/security/evaluation review; owner acceptance |
| Mark I release | Mark I readiness | Heterogeneous/curated scope; federation decision (if any); action governance/recovery (if any); evaluation/security gates; deferred decisions resolved or out of scope | Owner/security/evaluation review; final approval |

Gates require evidence; a phase can be “design ready” without implementation authorization. M1.0/Mark I release gates are separate from architecture approval.

---

## 7. Milestones and phase mapping

| Milestone | Phase | Main content | Gate |
|---|---|---|---|
| Architecture baseline/contract freeze | 01 | Reconcile blueprint/baseline/audits; C-01–C-10; crate/module boundaries; ADRs; workstreams/gates | PG-01 |
| Fabric/conformance | 02 | Source/adapter design; SQLite conformance; capability profiles; PostgreSQL gate plan | PG-02/IC-02 |
| Knowledge/evidence | 03 | KB/evidence schema/versioning/integrity/recovery; fixtures | PG-03/IC-03 |
| Reasoning | 04 | Deterministic rule evaluation/abstention/traces; rule packs | PG-04/IC-04 |
| Workload/schema | 05 | Schema/workload observation/diagnostic taxonomy; measurement protocol | PG-05/IC-05 |
| Query/orchestration | 06 | Plan/capability/policy boundary; orchestration/evaluation; no federation implementation | PG-06/IC-06 |
| M1.0 vertical slice | 02–04 minimum | Read-only SQLite end-to-end slice | M1.0 release/IC-07 |
| Mark I readiness | 02–06 | Heterogeneous/curated scope; deferred decisions; evaluation/security | Mark I release/IC-08 |

M1.1–M1.7 increments remain planned and gated; they are not unconditional commitments.

---

## 8. What is ready to begin (planning/design only)

- **WS-A:** architecture review, contract finalization, ADR/register updates, crate/create-order approval, phase-gate criteria. This is the gating workstream.
- **WS-B/C/D/E/F:** design/planning can begin against draft/approved contracts and explicit seams, but implementation waits for contract freeze, fixtures, and integration checkpoints.
- **WS-G:** security/evaluation design, risk/approval/recovery planning, evaluation taxonomy/corpora/threshold drafts (provisional).
- **WS-H:** CLI/composition/packaging/build-CI planning; no implementation until application/infrastructure contracts are stable.

No broad feature implementation, source writes, engine selection, secret/signing implementation, or LLM runtime is authorized. The first implementation milestone, after owner approval and IC-01, is the stable foundation/M1.0 vertical-slice skeleton and test harness—not broad features.

---

## 9. Unresolved decisions and owner approvals

- Engine list/versions/editions/support; PostgreSQL install/version/test gate; DuckDB role.
- Federation engine/approach/workload corpus; capability ontology/conformance suite.
- Rule-pack format/formalism/compatibility/signing; KB ownership/curation/signing/key management.
- Secret storage/rotation; approval workflow; risk register/incident response; backup/restore drills.
- CDC connector/replay semantics; multi-source stale/fail-closed policy.
- GUI timing; packaging/update channel; quantitative thresholds; build/CI/packaging/resource budget.
- R1 action selection/recovery; R2 approval/recovery workflow; future LLM review/authorization.
- Contract serialization/DTO strategy; repository/workspace root mapping; phase-gate acceptance thresholds.

Owner approval is required for scope, M1.0 exit criteria, action/autonomy levels, KB ownership/curation, security/secret/signing/retention strategy, engine/federation choices, evaluation thresholds/corpora, and implementation authorization.

---

## 10. Status and conclusion

The workstream plan provides clear ownership, shared-file/contract control, parallel-design boundaries, integration checkpoints, verification states, and phase gates. It preserves the heterogeneous Mark I destination, M1.0’s read-only vertical slice, and the no-LLM-first direction.

It is proposed, not approved or implemented. Phase 01 remains not approved; M1.0 implementation is not authorized. The next gate is architecture review, owner decisions, IC-01 contract freeze, and approved create-order/gates before stable-foundation work.
