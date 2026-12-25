# ADES Mark I Architecture Blueprint Reconciliation Report

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System)  
**Document:** Reconciliation of Architecture Blueprint 1.0 with the Phase 01 baseline, audits 01–05, and the Mark I target  
**Version:** 1.0 — proposed reconciliation  
**Date:** 2026-12-25  
**Status:** Proposed for architecture review and owner approval. Phase 01 is not approved; M1.0 implementation is not authorized; no implementation or source writes are performed.

**Scope:** Compare Blueprint 1.0 with the restored Phase 01 requirements/architecture baseline, audits 01–05 and corrective addenda, and the Mark I target; identify contradictions, omissions, duplicated responsibilities, and unresolved decisions; preserve the complete heterogeneous Mark I destination; incorporate the owner’s knowledge/evidence-first, no-LLM-runtime-until-secured direction; list changes and unresolved decisions.

**Owner direction incorporated:** Knowledge-, evidence-, and deterministic-rule-driven intelligence first. No LLM runtime until a stronger security system is established and the owner separately authorizes LLM integration. LLM output must not be authoritative evidence, policy authority, or an execution bypass.

**Restrictions observed:** No modification of the original Phase 01 baseline; no deletion/overwrite of historical audit records; no implementation, installs, system changes, source writes, speculative federation, LLM runtime, broad feature work, or declaration that Phase 01 is approved.

---

## 1. Documents inspected and evidence gaps

| Document | Status / use |
|---|---|
| `ADES_MARK_I_ARCHITECTURE_BLUEPRINT_1.0.md` | Blueprint 1.0; complete Mark I target; primary reconciliation source. |
| `docs/phase-01/ADES_MARK_I_PHASE_01_REQUIREMENTS_AND_ARCHITECTURE.md` | Phase 01 baseline; requirements/FRs/NFRs/layers/contracts/consistency/R0–R3/roadmap/evaluation. |
| `docs/phase-01/audit/01`–`05` and corrective addenda | Prior findings, decision register, open questions, revised proposal, corrective dispositions/N-01–N-08. |
| `TASK-001-LOCAL-MACHINE-RECONNAISSANCE.md` / `TASK-001-EXPERIMENT-VERIFICATION.md` | Machine/SQLite E3 evidence; not architecture authorities. |
| `Mark I phases.pdf` | Image-based; unreadable with the available model/toolchain; content unverified. |

**Absent:** A separate OpenCode independent-review file and a separate ADES Mark I roadmap file were not found in the repository. The roadmap content is represented by Phase 01 baseline §13 and Blueprint §17. The OpenCode review is treated as a required external review step, not a citable document. This remains an evidence gap for the reconciliation.

**No baseline/audit files were modified.** New architecture documents and ADRs were created under `docs/architecture/`.

---

## 2. Reconciliation summary

Blueprint 1.0 is adopted as the complete Mark I target because it preserves heterogeneity, defines M1.0 as a bounded vertical slice, separates control/data plane and policy/execution, and incorporates the no-LLM-first direction. The reconciliation corrects architectural/process gaps rather than rejecting the blueprint.

**Main changes:**

1. Corrected the Blueprint §5.1 compile-time dependency direction. Domain must not depend on application/ports; ports depend on domain; application depends on domain/ports/pure cores; infrastructure implements ports; CLI composes.
2. Consolidated `ades-evidence` into `ades-domain` + `ades-knowledge`; no separate evidence crate. EvidenceRecord/Fact remain domain contracts; persistence/versioning/invalidation live in knowledge.
3. Made `ades-domain` the shared-contract core for C-01–C-10, with explicit priority order and version/compatibility rules. Serialization/DTO/anti-corruption boundaries are moved to knowledge/reporting/CLI/composition as needed.
4. Added a gated crate/create order and “no empty crates” rule; clarified crate responsibilities and dependency restrictions.
5. Added application-service boundaries, adapter interfaces, knowledge/reasoning interfaces, and policy/execution boundaries.
6. Added cross-phase dependency/parallel-development rules, integration checkpoints, verification states, and phase gates.
7. Added workstream WS-H (delivery/CLI/composition) and detailed shared-file/contract ownership.
8. Added new ADRs ADR-013–ADR-022 for integrated architecture, no-LLM direction, crate boundaries/contracts, M1.0 read-only slice, adapter-first fabric, policy/execution separation, parallel governance, evaluation controls, and security/LLM gate.
9. Preserved all deferred engine/security choices: PostgreSQL/DuckDB selection, federation engine, secret storage, signing/key management, GUI, packaging/update, thresholds, R1 action, and future LLM authorization remain open or deferred.
10. Recorded evidence gaps: no OpenCode review file, no separate roadmap file, unreadable PDF, absent external/Phase 00/M1.0/Kilo records.

**No implementation, crates, source code, or database writes were created.**

---

## 3. Blueprint vs baseline/audits: reconciliation decisions

| Blueprint area | Baseline/audit status | Reconciliation decision |
|---|---|---|
| §1 principles/non-goals | Baseline §1–4/§6–11; audits found missing baseline earlier, now restored | Adopt; align with owner no-LLM direction; keep non-goals. |
| §2 capability map/M1.0 | Baseline §4.1/§4.2/§13; corrective audit M-01 | Adopt; M1.0 is a vertical slice, not Mark I; preserve M1.1–M1.7. |
| §3 context/trust boundaries | Baseline §3/§7.3/§10/§14; security audit H-19/H-20 | Adopt; security architecture elaborates trust boundaries. |
| §4 logical components | Baseline §7.1–7.3; component proposal 04 | Adopt; component architecture adds crate/module/service boundaries. |
| §5 workspace/dependency | Blueprint Mermaid vs text inconsistency; baseline §7/§8/§12 | Correct dependency direction; consolidate evidence crate; add create order/no empty crates. |
| §6 data flow/evidence lifecycle | Baseline §6/§8/§9; data architecture | Adopt; data/knowledge architecture details contracts/lifecycle. |
| §7 contracts | Baseline §8.1–8.6; audit H-04/H-07/H-10/H-18 | Adopt C-01–C-10; add IDs/priority, invariants, lifecycle, compatibility; clarify domain vs serialization. |
| §8 knowledge governance | Baseline §8/§9.3; audit H-07/H-08/H-09/M-06/M-07 | Adopt; data architecture adds KB categories/governance/open decisions. |
| §9 deterministic reasoning | Baseline §5.3/§8.5/§9; audit H-10/H-11/H-12/M-08/M-09 | Adopt; reasoning is deterministic; no engine/LLM selection; rule-pack/formalism deferred. |
| §10 fabric/adapter | Baseline §5.1/§8.3/§9; audit H-04/H-05/H-06/M-04/M-05/M-07 | Adopt; PostgreSQL/DuckDB deferred; capability profiles/conformance requirements; no generic federation. |
| §11 workload/schema | Baseline §5.4/§5.5; audit H-13/H-14/M-10/M-11 | Adopt; no inferred workload/performance; measurement discipline. |
| §12 query/orchestration | Baseline §5.5/§9.2/§13; audit H-15/H-16/H-17 | Adopt; staged; no generic federation; policy/execution boundary; no M1.0 writes. |
| §13 consistency/CDC | Baseline §9.1–9.3; audit C-05/H-16/H-17/M-12/M-13 | Adopt; no cross-source ACID/global snapshot; CDC/replay gate; fail closed. |
| §14 security/R0–R3/LLM gate | Baseline §10/§14; audit C-03/H-18–H-21/M-14/M-15 | Adopt; R0–R3; M1.0 read-only; LLM gate; deferred secret/signing/risk/incident choices. |
| §15 deployment/ops | Baseline §6/§11/§12; audit M-18/M-19/M-20/L-02/L-03 | Adopt; local-first/minimal; build/CI/packaging/resource budget deferred/open. |
| §16 evaluation | Baseline §14/§15; audit C-04/H-22/H-23/M-16/M-17 | Adopt; baselines/metrics; metadata-only control; thresholds/corpora still required (N-02). |
| §17 increments | Baseline §13; audit M-01 | Adopt; M1.0–M1.7 planned; not unconditional. |
| §18 ADRs | Baseline §12 ADR-001–009; audit D-001–D-20 | Add ADR-013–022; preserve existing ADRs; mark new ones proposed/pending owner approval. |
| §19 workstreams | Audit 04/05; corrective | Adopt WS-A–WS-G + WS-H; add shared-file ownership/checkpoints/verification states/gates. |
| §20 sequence | Corrective audit prerequisites | Use as integration/workstream guidance; no implementation before IC-01/owner approval. |
| §21 open decisions | Corrective audit N-01–N-08; baseline §16 | Preserve; do not silently decide engine/security/federation/GUI/packaging/threshold choices. |
| §22 status | Corrective audit revised verdict | Proposed, not approved; Phase 01 not approved; M1.0 not authorized. |

---

## 4. Contradictions, omissions, duplicated responsibilities, and corrections

### 4.1 Contradictions

1. **Blueprint §5.1 dependency direction.** The Mermaid arrows read as domain → ports/application and application → infrastructure, which conflicts with clean architecture and the text “domain remains at the centre / infrastructure implements ports.” Correction: ports → domain; application → domain/ports/pure cores; infrastructure → domain/ports; CLI composition. This is recorded in the component/dependency documents.
2. **Blueprint §7 “exact Rust structs/serialization require separate schema design” vs domain ownership.** Correction: domain owns semantic contracts; versioned serialization/DTO/anti-corruption boundaries live in knowledge/reporting/CLI/composition as needed. Domain must not depend on serialization libraries.
3. **Blueprint §5 crate list vs “avoid empty crates.”** Correction: `ades-evidence` is consolidated; create order/gating and no-empty-crates rule added.

### 4.2 Omissions

- No stable contract IDs/priorities; added C-01–C-10 with invariants/lifecycle/compatibility.
- No crate create order/gating or explicit no-empty-crates rule; added.
- No application-service boundary list/M1.0 vs later; added.
- No detailed adapter/knowledge/reasoning/policy/execution interface contracts; added.
- No shared-file/contract ownership, integration checkpoints, verification states, or phase gates; added.
- No repository/workspace root mapping or create order; added.
- No explicit evaluation corpus/threshold governance or metadata-only control requirements; added as open/prerequisite (N-02).
- No explicit adapter conformance suite/test IDs/version matrix; added as prerequisite (N-03).
- No explicit secret/signing/risk/incident/backup-drill completion; deferred/open (N-04/N-05).
- No explicit build/CI/packaging/resource budget; deferred/open (N-06).
- No explicit engine matrix/DuckDB placement/PostgreSQL gate; deferred/open (N-07).
- No document register/PDF/HDD verification; evidence gap (N-01/N-08).

### 4.3 Duplicated responsibilities and resolution

| Potential duplication | Resolution |
|---|---|
| `ades-evidence` vs `ades-knowledge` | EvidenceRecord/Fact are domain contracts; persistence/versioning/invalidation/lifecycle are `ades-knowledge`. No separate evidence crate. |
| `ades-fabric` vs application/adapters | Fabric owns source registry/selection/comparison/coordination; adapters implement engine-specific ports; application orchestrates via ports. |
| `ades-audit` vs knowledge/reporting | Audit owns append-only events/hash chain/verification; knowledge owns business/evidence state; reporting owns manifests/rendering. Cross-references, not duplicated writes. |
| `ades-reporting` vs CLI | Reporting owns rendering/manifests/redaction; CLI owns commands/composition/output handling. |
| Reasoning vs policy | Reasoning produces findings/recommendations; policy evaluates typed operation requests; execution (later) executes only authorized requests. |

---

## 5. Cross-phase and contract dependency summary

**Phases 01–06:** Phase 01 foundations; Phase 02 fabric/observations; Phase 03 knowledge/evidence; Phase 04 reasoning/findings; Phase 05 workload/schema; Phase 06 query/orchestration. Later phases may design against stable contracts in parallel; implementation waits for contract approval and integration checkpoints. Feedback from Phase 06 observations enters later knowledge versions, not synchronous cycles. M1.0 crosses minimum Phases 02–04.

**Contracts:** C-01/C-02 → C-03/C-04 → C-05 → C-06 → C-07 → C-08; C-09 is cross-cutting/referenced early; C-10 is cross-cutting. Freeze order: identities/observation/capability → evidence/fact → rules → findings/recommendations → actions/policy → consistency/audit/manifest. C-08 is not implemented in M1.0.

**Workstreams:** WS-A architecture/contracts gates; WS-B fabric; WS-C knowledge/evidence; WS-D reasoning; WS-E workload/schema; WS-F query/orchestration; WS-G security/evaluation; WS-H delivery/CLI. Design can proceed in parallel after contracts; implementation is gated by IC-01–IC-08 and PG-01–PG-06/M1.0/Mark I release gates.

---

## 6. Changes made

- Created `docs/architecture/ADES_MARK_I_SYSTEM_ARCHITECTURE.md`.
- Created `docs/architecture/ADES_MARK_I_COMPONENT_ARCHITECTURE.md`.
- Created `docs/architecture/ADES_MARK_I_DATA_AND_KNOWLEDGE_ARCHITECTURE.md`.
- Created `docs/architecture/ADES_MARK_I_SECURITY_ARCHITECTURE.md`.
- Created `docs/architecture/ADES_MARK_I_DEPENDENCY_MAP.md`.
- Created `docs/architecture/ADES_MARK_I_WORKSTREAM_PLAN.md`.
- Created `docs/architecture/ADES_MARK_I_BLUEPRINT_RECONCILIATION_REPORT.md` (this report).
- Created `docs/architecture/decision-records/` and new ADRs ADR-013–ADR-022.
- No modification of the Phase 01 baseline, audits 01–05, blueprint, Task 001 reports, PDF, or existing files. No crates/source/tests/CI created.

**ADR index (new):**

- ADR-013: One integrated Mark I architecture across Phases 01–06.
- ADR-014: Knowledge/evidence/deterministic reasoning first; no LLM runtime until security gate and separate owner authorization.
- ADR-015: Rust modular monolith; corrected dependency direction/crate boundaries.
- ADR-016: Contract-first C-01–C-10; domain as contract core; no separate evidence crate; serialization anti-corruption boundary.
- ADR-017: M1.0 read-only SQLite vertical slice; no source writes/execution endpoint.
- ADR-018: Adapter-first fabric/capability profiles; PostgreSQL/DuckDB deferred; no generic federation engine.
- ADR-019: Policy/execution separation and R0–R3; no autonomous writes.
- ADR-020: Parallel design/implementation governance, contract ownership, phase gates.
- ADR-021: Evaluation controls including metadata-only control; no unsupported superiority claims.
- ADR-022: Security architecture/future LLM eligibility gate; deferred secret/signing/identity/retention choices.

All new ADRs are **proposed/pending owner approval** except ADR-014, which records the owner’s no-LLM-first direction and still requires a formal future LLM eligibility review/authorization before any LLM work.

---

## 7. Unresolved decisions

| Area | Unresolved/deferred decision | Owner/engine/security approval needed |
|---|---|---|
| Engines | Exact curated list/versions/editions/support; PostgreSQL install/version/test gate; DuckDB role/milestone | Owner/engine |
| Federation | Engine/approach (Calcite/Trino/FDW/materialization/defer) and workload corpus | Owner/engine |
| Adapters | Full capability ontology/conformance suite/test IDs/version matrix; semantic/plan-format catalog | Architecture/engine |
| Rules/knowledge | Rule-pack format/formalism/compatibility/signing; KB ontology/ownership/curation/evidence rubric; signing/key management | Owner/architecture/security |
| Security | Secret storage/rotation; signing/key management; identity/MFA/encryption; retention/privacy; risk register/incident response; approval workflow; backup/restore drills | Owner/security |
| Actions | Which R1 action, if any, is justified; R2 approval/recovery workflow; executor design; future LLM eligibility/authorization | Owner/security |
| Consistency | CDC connector/replay semantics; multi-source stale/fail-closed policy; query/report-class thresholds | Owner/architecture/data |
| Evaluation | Task taxonomy/gold data/thresholds/statistics; metadata-only control; safety/action metrics; corpus storage/governance | Owner/evaluation |
| Deployment | GUI timing; packaging/update channel; build/CI/packaging/resource budget; quantitative thresholds; HDD verification | Owner/architecture |
| Contracts/governance | Serialization/DTO strategy; repository/workspace root mapping; phase-gate acceptance thresholds; document register for absent records | Owner/architecture |

These are not silently decided. They remain explicit owner/engine/security decisions.

---

## 8. Contract dependencies and freeze order

- C-01/C-02 (identity/source) → C-03 (observation) / C-04 (capability).
- C-03/C-04 → C-05 (evidence/fact).
- C-05 → C-06 (rules) → C-07 (finding/recommendation).
- C-07/C-08 (actions/policy) are later/gated; C-08 is not M1.0.
- C-09 (consistency) is cross-cutting and referenced early; C-10 (audit/manifest) is cross-cutting.
- C-10 references exact versions of contracts/packs/observations.
- Contract freeze requires consumer impact review, compatibility metadata, and ADR/register updates.

---

## 9. Workstreams ready to begin (planning/design only)

- **WS-A:** architecture review, contract finalization, ADR/register updates, crate/create-order approval, phase-gate criteria. Gating workstream.
- **WS-B/C/D/E/F:** design/planning can begin against draft/approved contracts and explicit seams; implementation waits for contract freeze, fixtures, and integration checkpoints.
- **WS-G:** security/evaluation design, risk/approval/recovery planning, evaluation taxonomy/corpora/threshold drafts (provisional).
- **WS-H:** CLI/composition/packaging/build-CI planning; no implementation until application/infrastructure contracts are stable.

No broad feature implementation, source writes, engine selection, secret/signing implementation, or LLM runtime is authorized.

---

## 10. Items requiring owner approval

1. Adopt/revise the integrated architecture and crate/create order.
2. Approve M1.0 scope/exit criteria and the read-only/no-write boundary.
3. Approve C-01–C-10 contract freeze and compatibility/version policy.
4. Approve engine/federation/PostgreSQL/DuckDB placement or explicit deferral.
5. Approve KB ownership/curation, security/secret/signing/retention strategy, and risk/approval/recovery plan.
6. Approve evaluation framework, corpora, thresholds, and metadata-only control.
7. Approve action/autonomy levels and any R1/R2 path; future LLM eligibility/authorization.
8. Approve build/CI/packaging/resource budget and repository/workspace root mapping.
9. Approve phase-gate criteria and implementation authorization/IC-01.
10. Resolve or formally defer the unresolved decisions above.

---

## 11. Recommended next implementation milestone (not start)

After architecture review, owner decisions, IC-01 contract freeze, and create-order/gate approval: implement the stable foundation and M1.0 read-only vertical-slice skeleton/test harness—domain/ports, pure reasoning/policy/reporting, application orchestration, SQLite adapter/conformance, knowledge/evidence versioning, audit/report, and negative/failure tests. Do not begin broad features, source writes, engine adapters beyond SQLite, federation implementation, secret/signing implementation, or LLM work.

---

## 12. Conclusion

Blueprint 1.0 is a coherent complete Mark I target. The reconciliation preserves its heterogeneous destination and no-LLM-first direction, corrects dependency/contract/process gaps, consolidates unnecessary boundaries, and leaves deferred engine/security choices explicitly unresolved. The result is a proposed architecture for review, not an approval or implementation authorization. Phase 01 remains not approved; M1.0 implementation is not authorized. The next gate is owner/architecture review, IC-01 contract freeze, and approved integration/implementation gates.
