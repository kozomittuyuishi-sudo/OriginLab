# ADES Mark I System Architecture

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System)  
**Document:** System architecture for the complete Mark I target across Phases 01–06  
**Version:** 1.0 — proposed architecture  
**Date:** 2026-12-25  
**Status:** Proposed for architecture review and owner approval. Phase 01 is **not approved**, M1.0 implementation is **not authorized**, and no broad feature implementation is started.

**Scope:** Complete Mark I target, not only M1.0 or SQLite. This document establishes the system-level architecture, cross-phase behavior, shared-contract priorities, and the relationship to the restored Phase 01 baseline, audits 01–05, and Architecture Blueprint 1.0.

**Owner direction incorporated:** Knowledge-, evidence-, and deterministic-rule-driven intelligence first. No LLM runtime until a stronger security system is established and the owner separately authorizes LLM integration. LLM output, even in a future authorized state, must not be authoritative evidence, policy authority, or an execution bypass.

**Restrictions observed:** No source database writes, no speculative federation implementation, no LLM runtime, no installation, no system configuration changes, no broad feature implementation, no deletion/overwrite of historical records, and no declaration that Phase 01 is approved.

---

## 1. Purpose and reading rules

This is the system-level architecture for ADES Mark I. It answers:

- What system is being built across Phases 01–06?
- How do the phases depend on each other and on shared contracts?
- What is the M1.0 vertical slice versus the full Mark I destination?
- What are the stable contract priorities and non-negotiable boundaries?
- What remains owner-approved, deferred, or unresolved?

It does not replace the Phase 01 requirements/architecture baseline, the corrective audit, the blueprint, or any ADR. It reconciles them into a coherent target.

**Reading rules:**

- **Specified** means a requirement/contract is documented, not implemented.
- **Implemented** means code exists and is integrated.
- **Verified** means repeatable evidence demonstrates the implementation satisfies the requirement.
- A design statement never establishes implementation or verification.
- “Deferred” means an explicit owner/engine/security decision is pending. Deferred items are not silently selected.
- “Proposed” means architecture-team judgment; it is not owner approval.

---

## 2. Source inspection and reconciliation basis

### 2.1 Documents inspected

| Document | Use |
|---|---|
| `ADES_MARK_I_PHASE_01_REQUIREMENTS_AND_ARCHITECTURE.md` | Requirements, FRs/NFRs, layers/contracts, consistency, R0–R3, ADRs, roadmap, evaluation, acceptance criteria. |
| `01 — PHASE_01_ARCHITECTURE_AUDIT.md` and corrective addendum | Prior findings and baseline-impact dispositions. |
| `02 — PHASE_01_DECISION_REGISTER.md` and corrective addendum | D-001–D-20 and corrected dispositions. |
| `03 — PHASE_01_OPEN_QUESTIONS.md` and corrective addendum | 95 prior questions and remaining open items. |
| `04 — PHASE_01_REVISED_ARCHITECTURE_PROPOSAL.md` and corrective addendum | Candidate target architecture and improvements. |
| `05 — PHASE_01_CORRECTIVE_AUDIT.md` | Finding dispositions, new N-01–N-08, prerequisites. |
| `ADES_MARK_I_ARCHITECTURE_BLUEPRINT_1.0.md` | Blueprint 1.0: complete Mark I target, M1.0 slice, contracts, security, increments, workstreams. |
| `TASK-001-LOCAL-MACHINE-RECONNAISSANCE.md` / `TASK-001-EXPERIMENT-VERIFICATION.md` | Machine and SQLite E3 evidence; not architecture authorities. |
| `Mark I phases.pdf` | Image-based, unreadable with the available model/toolchain; content unverified. |

**Absent:** A separate OpenCode independent-review file and a separate ADES Mark I roadmap file were not found in the repository. The roadmap content is represented by the Phase 01 baseline §13 and Blueprint §17. The OpenCode review is therefore treated as an external/required review step, not a document that can be cited. This is recorded in the reconciliation report.

### 2.2 Reconciliation decisions

1. **Adopt the Blueprint 1.0 target** as the complete Mark I architecture, because it preserves the heterogeneous destination, defines M1.0 as a vertical slice, and incorporates the owner’s no-LLM-first direction.
2. **Correct the Blueprint §5.1 dependency direction.** Its Mermaid arrows read as compile-time dependencies from domain to application/ports, which is not clean architecture. The corrected rule is: `ades-ports` depends on `ades-domain`; `ades-application` depends on domain + ports + pure reasoning/policy/reporting; infrastructure crates implement ports; `ades-cli` composes them. Domain must not depend on application, ports, adapters, or infrastructure.
3. **Consolidate `ades-evidence` into `ades-domain` + `ades-knowledge`.** A separate evidence crate would duplicate the evidence model/lifecycle boundary. EvidenceRecord/Fact remain domain contracts; persistence/versioning/invalidation live in `ades-knowledge`.
4. **Treat `ades-domain` as the shared-contract core.** C-01–C-10 are domain contracts. Serialization/DTO boundaries are anti-corruption concerns in knowledge/reporting/CLI, not hidden domain dependencies.
5. **Do not select deferred engine or security choices.** PostgreSQL and DuckDB remain candidates/deferred; PostgreSQL has a version/install/test gate; secret storage, signing/key management, federation engine, GUI timing, packaging/update channel, and quantitative thresholds remain owner/engine decisions.
6. **Preserve the heterogeneous Mark I destination.** M1.0 is SQLite-only by deliberate scope, not a reduction of Mark I. M1.1–M1.7 and Phases 02–06 remain in scope.

---

## 3. Product intent and scope

### 3.1 Product intent

ADES is a local-first, knowledge-driven database expert system. It understands a curated set of heterogeneous database technologies, collects source-specific facts and evidence, reasons over those facts with explicit knowledge and deterministic inference, and produces explainable diagnoses, recommendations, and bounded plans.

The intelligence foundation is:

1. Knowledge and evidence.
2. Source/capability semantics.
3. Deterministic rules and explicit abstention.
4. Traceability, uncertainty, and policy boundaries.
5. Later, only if separately authorized and security-gated, non-authoritative LLM assistance.

This is not a database connector, a SQL chatbot, a metadata reporter, or a generic query engine. It may use external planners/federation technology only when representative workloads justify it.

### 3.2 Mark I vs M1.0

- **Mark I** is the complete destination across Phases 01–06: heterogeneous fabric, knowledge/evidence, deterministic reasoning, workload/schema intelligence, query intelligence/orchestration, and bounded action governance.
- **M1.0** is a vertical slice crossing the minimum of Phases 02–04: read-only SQLite inspection → normalized observations/facts → evidence-backed deterministic rules → explainable finding → versioned report/audit.
- M1.0 is **not** all of Phase 02, 03, or 04, and is **not** the Mark I product. It proves the core path.
- M1.0 includes Rust CLI, read-only SQLite adapter, schema/object/column/key/FK/index discovery, validated `EXPLAIN QUERY PLAN` inspection, separate ADES-owned metadata store, minimal fact/evidence/rule/finding model, deterministic rules/abstention, text/JSON reports, hash-linked audit with stated limits, and negative/stale/unsupported/failure tests.
- M1.0 excludes PostgreSQL/DuckDB adapters, federation, CDC/telemetry, source writes/DDL, GUI/cloud/microservices/Docker/WSL, LLM runtime, and autonomous R1/R2/R3 actions.
- Mark I increments M1.1–M1.7 remain planned: PostgreSQL adapter, freshness/schema drift/rule packs, workload/query-plan analysis, federation evaluation, advisory recommendations, action governance/recovery drills, and limited R1 actuation only if justified.

### 3.3 Explicit non-goals

- Replacing source engines or supporting every engine/dialect.
- Claiming universal SQL/type semantic equivalence.
- Cross-source ACID, global ordering, or global snapshots by default.
- Building a new general-purpose federation engine.
- Autonomous destructive administration or autonomous R3 actions.
- Mandatory cloud, GPU, Java service, local LLM, or network listener.
- Treating an LLM as source of truth, policy authority, or unrestricted executor.
- Broad feature implementation before contract freeze/owner approval.

---

## 4. Architectural principles

1. **Evidence before conclusion.** Material findings identify observations/evidence.
2. **Knowledge before LLM.** Explicit knowledge, semantics, evidence, and deterministic reasoning are the foundation. LLM is deferred behind a security gate and separate owner authorization.
3. **Engine semantics explicit.** Do not flatten database behavior into misleading universal abstractions.
4. **Adapters are the source boundary.** Drivers/engine behavior stay behind adapter contracts.
5. **Reasoning cannot execute.** Findings/recommendations are separate from policy authorization and execution.
6. **Default deny.** Unsupported/ambiguous/stale/unsafe operations fail closed.
7. **Read-only first.** M1.0 inspects; it does not mutate sources.
8. **No invented consistency.** Every observation/report states actual consistency/freshness limits.
9. **No generic federation engine from scratch.** Use existing technology only when justified.
10. **Modular monolith first.** One deployable Rust application until measured needs justify process separation.
11. **Version everything material.** Adapter, schema snapshot, capability profile, knowledge pack, rule pack, evaluation corpus, and report schema versions must be identifiable.
12. **Controlled evolution only.** No self-modification of code/architecture; knowledge/rule updates require validation, versioning, audit, rollback.
13. **Contract-first.** Stable shared contracts and dependency boundaries precede implementation.
14. **No silent deferred decisions.** Deferred engine/security choices remain explicit owner/engine decisions.

---

## 5. Logical architecture

### 5.1 Layers and responsibilities

| Layer | Responsibility | Key rule |
|---|---|---|
| Interface/CLI | Parse commands, validate safe references, invoke use cases, render text/JSON | No drivers, no expert rules, no direct writes |
| Application/use cases | Orchestrate workflows, transaction boundaries, policy/execution coordination | No engine semantics or rule logic reimplementation |
| Domain core | Stable IDs, contracts, invariants, consistency, action/policy types | No drivers, CLI, filesystem, or serialization dependency |
| Ports | Define source/knowledge/audit/reporting/time interfaces | No implementations or engine assumptions |
| Knowledge/evidence | ADES-owned persistence, snapshots, facts/evidence, rule packs, versioning, invalidation | No source writes; no LLM-generated trusted facts without validation |
| Reasoning | Deterministic rule evaluation, conflicts, abstention, explanations | No drivers, execution, policy changes, or active-pack mutation |
| Policy | Evaluate typed operation requests, R0–R3, approval/recovery requirements | No execution; no free-form instructions |
| Execution (later) | Execute only policy-authorized typed requests | M1.0 has no write execution endpoint |
| Audit/provenance | Append-only hash-linked events, verification, redaction | Tamper-evident, not tamper-proof against privileged store replacement |
| Reporting | Text/JSON rendering, report manifests, redaction | Exact versions/evidence/consistency references |
| Fabric/source registry | Source registration, adapter selection, capability comparison, composite behavior | No engine-specific behavior; no speculative federation |

The domain remains at the center. Infrastructure implements ports; application orchestrates; CLI/composition wires implementations. The Blueprint’s “domain remains at the centre” intent is preserved; the corrected dependency direction is defined in the component architecture.

### 5.2 Cross-phase architecture

Phases are engineering ownership/maturity views of one integrated system, not six applications.

| Phase | Primary contribution | Consumes | Produces for later phases |
|---|---|---|---|
| 01 | Requirements, architecture, contracts, governance, evaluation | Requirements/baseline/audits | C-01–C-10, crate/module boundaries, ADRs, workstreams, gates |
| 02 | Source fabric, adapter ports, SQLite/PostgreSQL design, capability profiles | Domain/ports, C-01/C-02/C-03/C-04 | Normalized observations, capability profiles, adapter conformance |
| 03 | Knowledge/evidence, metadata catalogue, semantics, versioning/integrity | C-01–C-05, C-09, Phase 02 observations | Facts/evidence, rule packs, findings, versioned knowledge |
| 04 | Deterministic reasoning, evaluation semantics, abstention/explanation | C-05/C-06, Phase 03 knowledge | Rule evaluations, findings, recommendations, traces |
| 05 | Schema/workload intelligence, diagnostics, measurement discipline | C-03/C-05/C-07, Phase 02/03 observations | Schema/workload assessments, evidence-backed recommendations |
| 06 | Query-plan interpretation, source-aware planning, bounded orchestration | C-03/C-04/C-07/C-08/C-09, Phases 02/05 | Explainable plans, execution requests, policy-gated orchestration |

**Dependency principle:** later phases may design against stable contracts in parallel, but implementation waits for contract approval and integration checkpoints. Phase 01 gates the contract baseline; Phase 02 gates adapter conformance; Phase 03 gates knowledge/evidence; Phase 04 gates reasoning; Phase 05 gates workload/schema; Phase 06 gates query/orchestration and any execution proposal.

### 5.3 M1.0 vertical slice

`Read-only SQLite inspection → normalized observations/facts → evidence-backed deterministic rules → explainable finding → versioned report/audit.`

M1.0 uses the domain/ports/application/reasoning/policy/reporting/audit path and the SQLite adapter. It does not require PostgreSQL, federation, CDC, GUI, LLM, or write execution. It must demonstrate the contract boundaries and negative/failure cases, not just a happy path.

### 5.4 Shared-contract priorities

The ten priority contracts are:

1. C-01 SourceDescriptor
2. C-02 EngineIdentity and AdapterIdentity
3. C-03 ObservationSnapshot
4. C-04 CapabilityProfile
5. C-05 EvidenceRecord and Fact
6. C-06 RuleDefinition and RuleEvaluation
7. C-07 Finding and Recommendation
8. C-08 ActionProposal and PolicyDecision
9. C-09 ConsistencyStatement
10. C-10 AuditEvent and ReportManifest

Priority is stabilization order, not dependency order. C-09 is referenced by C-03/C-04 but is stabilized as a dedicated contract after the core observation/capability contracts. Detailed semantics, invariants, lifecycle, and open questions are in the data/knowledge architecture.

### 5.5 Repository/workspace and governance summary

The target Rust workspace is rooted at the existing repository root `ADES/` (the Blueprint’s `ades/` root is mapped here to avoid moving existing documentation). The target crate set and create order are in the component architecture; the dependency map and workstream plan are separate documents. No crates are created now; the target is a gated decomposition, not a set of empty directories.

Governance: one owner per shared file/contract; parallel design where contracts allow; implementation gated by integration checkpoints and phase gates; verification states distinguish specified/designed/implemented/verified/owner-accepted/deferred/rejected. Full detail is in the workstream plan.

### 5.6 Security and evaluation summary

Security is detailed in the security architecture: trust boundaries, R0–R3, M1.0 read-only/no-network/no-LLM posture, secret and signing deferral, policy/execution separation, audit integrity, threat considerations, and a future LLM eligibility gate. Evaluation is detailed in the workstream/evaluation plan: task taxonomy, controls including a metadata-only control, metrics, gold data/thresholds, reproducibility, and no unsupported superiority claims.

---

## 6. Cross-phase interfaces for parallel development

Parallel development is allowed only against stable contracts and explicit seams. Required interfaces:

| Interface | Owner | Consumers | Parallel-development rule |
|---|---|---|---|
| C-01 SourceDescriptor / C-02 identities | Domain/application/fabric | Fabric, knowledge, adapter, audit, reporting | Freeze before adapter implementations; additive changes only after compatibility review |
| C-03 ObservationSnapshot / C-09 ConsistencyStatement | Domain/knowledge | Fabric, knowledge, reasoning, policy, reporting | Snapshot/consistency behavior must be agreed before adapter conformance |
| C-04 CapabilityProfile | Domain/fabric/adapter | Application, policy, reasoning, reporting | Capability ontology/conformance must be agreed before Phase 02 gate |
| C-05 EvidenceRecord/Fact | Domain/knowledge | Knowledge, reasoning, policy | Evidence/fact invariants and lifecycle must be agreed before Phase 03 gate |
| C-06 RuleDefinition/RuleEvaluation | Domain/reasoning | Knowledge, reasoning, application, reporting | Rule syntax/semantics/abstention must be agreed before Phase 04 gate |
| C-07 Finding/Recommendation | Domain/reasoning/reporting | Reasoning, application, reporting | Finding/recommendation invariants must be agreed before Phase 04/05 integration |
| C-08 ActionProposal/PolicyDecision | Domain/policy/application | Policy, executor (later), audit, reporting | Action/policy boundary must be agreed before any action work; M1.0 remains read-only |
| C-10 AuditEvent/ReportManifest | Domain/audit/reporting | Audit, knowledge, reporting, CLI | Audit/manifest schemas and verification rules must be agreed before M1.0 report/audit tests |

**Integration checkpoints:** contract freeze; adapter conformance; knowledge/evidence; reasoning; workload/schema; query/orchestration; M1.0 vertical slice; Mark I readiness. Detailed checkpoints/gates are in the workstream plan.

---

## 7. Unresolved decisions and owner approvals

The following remain unresolved or deferred. This document does not silently decide them:

- Exact curated engine list, versions, editions, support levels, and DuckDB/PostgreSQL placement.
- PostgreSQL version/install/test environment and gated acceptance.
- Federation engine/approach (Calcite/Trino/FDW/materialization/defer) and workload corpus.
- Full capability ontology/conformance suite and adapter conformance requirements.
- Rule-pack format, longer-term reasoning formalism, compatibility/signing.
- Knowledge ownership, curation, signing/key management, retention/privacy.
- Secret storage/rotation for authenticated server sources; approval workflow; risk register/incident response; backup/restore drills.
- CDC connector/replay semantics and multi-source stale/fail-closed policy.
- GUI timing, packaging/update channel, quantitative resource/performance thresholds.
- Which R1 action, if any, has sufficient value and safe recovery; R2 approval/recovery workflow.
- Future LLM eligibility review and separate owner authorization.
- Build/CI/packaging/dependency/resource budget and performance/load/failure test plan.
- Repository/workspace root mapping, contract serialization/DTO strategy, and phase-gate acceptance thresholds.

Owner approval is required for scope, M1.0 exit criteria, action/autonomy levels, KB ownership/curation, evaluation thresholds, security/secret strategy, engine/federation choices, and any implementation authorization.

---

## 8. Architecture status and conclusion

The proposed target is coherent and internally consistent at the system level: one integrated Mark I system across Phases 01–06, M1.0 as a bounded read-only vertical slice, contract-first shared boundaries, adapter isolation, deterministic knowledge/reasoning, explicit policy/execution separation, and deferred engine/security specifics.

It is **not** an approval, an implementation plan, or evidence that components work. Phase 01 remains not approved; M1.0 implementation is not authorized. The next gate is architecture review, owner decisions, contract freeze, and integration checkpoints before any stable-foundation implementation.

**Next recommended milestone (not start):** complete architecture review, record owner decisions, freeze C-01–C-10 and crate boundaries, define adapter conformance/acceptance corpora, and prepare the M1.0 vertical-slice test plan. No broad feature work should begin before that gate.
