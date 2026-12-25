# ADES Mark I Component Architecture

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System)  
**Document:** Component, module, crate, application-service, adapter, and policy/execution architecture  
**Version:** 1.0 — proposed architecture  
**Date:** 2026-12-25  
**Status:** Proposed for architecture review and owner approval. Phase 01 is not approved; M1.0 implementation is not authorized; no crates or source code are created by this document.

**Scope:** Logical modules, Rust workspace/crate boundaries, dependency direction, shared contracts, application-service boundaries, adapter interfaces, knowledge/evidence and reasoning interfaces, policy/execution boundaries, target repository structure, and crate create order.

**Owner direction incorporated:** Knowledge-, evidence-, and deterministic-rule-driven intelligence first. No LLM runtime until a stronger security system is established and the owner separately authorizes LLM integration.

**Restrictions observed:** No implementation, installs, system changes, source writes, speculative federation, LLM runtime, deletion/overwrite of historical records, or declaration that Phase 01 is approved.

---

## 1. Existing repository inspection

- Repository root: `D:\Projects\OriginLab\ADES`.
- Git root: `D:\Projects\OriginLab`; the ADES folder is the project workspace.
- Existing content: Blueprint 1.0, Phase 01 baseline, audits 01–05 with corrective addenda, Task 001 reconnaissance/experiment reports, and the image-based `Mark I phases.pdf`.
- No `Cargo.toml`, Rust workspace, crates, source code, tests, CI, or implementation exists.
- `docs/architecture/` and `docs/architecture/decision-records/` are created for this architecture work.
- The Blueprint’s `ades/` workspace root is mapped to the existing repository root `ADES/` to avoid moving or reorganizing existing documentation. If the team later prefers a nested `ades/` directory, that is an owner/repository-policy decision, not a silent move.

**No empty crates are created now.** The target crate list is a gated design; a crate is created only when its contracts/tests justify it.

---

## 2. Target Rust workspace

```text
ADES/
├── Cargo.toml
├── rust-toolchain.toml
├── crates/
│   ├── ades-domain/
│   ├── ades-ports/
│   ├── ades-reasoning/
│   ├── ades-policy/
│   ├── ades-reporting/
│   ├── ades-application/
│   ├── ades-fabric/
│   ├── ades-adapter-sqlite/
│   ├── ades-knowledge/
│   ├── ades-audit/
│   └── ades-cli/
├── tests/
│   ├── architecture/
│   ├── fixtures/
│   ├── integration/
│   ├── conformance/
│   ├── evaluation/
│   └── security/
├── docs/
│   ├── architecture/
│   ├── phase-01/
│   └── decisions/
└── data/
    └── .gitkeep
```

**Notes:**

- No `ades-evidence` crate is created. EvidenceRecord/Fact are domain contracts; persistence, versioning, invalidation, and lifecycle are in `ades-knowledge`.
- No separate `ades-contracts` crate is created in the first target. `ades-domain` owns the semantic shared contracts. Versioned serialization/DTO/anti-corruption boundaries are handled in `ades-knowledge`, `ades-reporting`, and CLI/composition as needed; a future `ades-contracts` crate may be introduced only if serialization divergence requires it.
- The Blueprint’s crate list is otherwise preserved, with `ades-evidence` consolidated and the dependency direction corrected.
- `tests/` and `data/` are targets; no empty crates or test harnesses are created now.

---

## 3. Crate responsibilities and dependency restrictions

| Crate | Responsibility | Depends on | Restrictions / rules | Create order / gate |
|---|---|---|---|---|
| `ades-domain` | Pure domain model: IDs, C-01–C-10 contracts, enums, invariants, value objects, consistency/action/policy types, domain vocabulary. No business orchestration. | Nothing outside the crate | No ADES crates, drivers, CLI, filesystem, serialization framework, clock, or network. No source/engine assumptions. Behavior is expressed through types/invariants and documented semantics. | 1 — after contract freeze/design review |
| `ades-ports` | Traits/interfaces: source adapter, knowledge/evidence, audit, reporting/manifests, support/time/id generation. Defines what the application may require. | `ades-domain` only | No implementations, drivers, CLI, filesystem, or concrete engine assumptions. Ports must not leak driver types. | 2 — after domain contract freeze |
| `ades-reasoning` | Deterministic rule evaluation, missing/stale/conflicting input handling, abstention, deterministic traces, finding/recommendation construction from domain inputs. | `ades-domain` only | No drivers, ports, execution, policy changes, active-pack mutation, or I/O. Receives parsed rule/fact inputs; no side effects. | 3 — after rule/fact contracts |
| `ades-policy` | Policy evaluation for typed operation requests, R0–R3, preconditions, approval/recovery requirements, allow/deny/require-approval decisions. | `ades-domain` only | No execution, drivers, source access, or free-form instruction handling. No side effects. | 3 — after action/policy contracts |
| `ades-reporting` | Text/JSON rendering, report manifests, redaction, schema-version handling, presentation of findings/recommendations/audit references. | `ades-domain` only | No source access, audit writes, policy decisions, or domain logic beyond formatting/rendering. | 3 — after finding/manifest contracts |
| `ades-application` | Use-case orchestration, workflow/transaction boundaries, coordination of knowledge/reasoning/policy/reporting, proposal/execution separation, audit event coordination. | `ades-domain`, `ades-ports`, `ades-reasoning`, `ades-policy`, `ades-reporting` | No direct drivers/adapters/knowledge/audit/fabric implementations. No engine semantics or rule logic. No source writes in M1.0. No action execution. | 4 — after ports and pure cores; contract checkpoints |
| `ades-fabric` | Source registry/registration, adapter selection, capability comparison, composite/multi-source behavior, safe source references. | `ades-domain`, `ades-ports` | No engine-specific drivers; no speculative federation planner; no source writes; no credential values. It is a coordination/adapter implementation, not application logic. | 5 — after source/port contracts |
| `ades-adapter-sqlite` | SQLite source adapter: read-only connection, identity, capability probe, schema/metadata capture, bounded validated query-plan inspection, error mapping, completeness/consistency. | `ades-domain`, `ades-ports` | rusqlite only behind the adapter; no application/knowledge/reasoning/policy logic; no generic SQL execution; no writes/DDL; no secret values. | 6 — after source/port contracts and SQLite conformance plan |
| `ades-knowledge` | ADES-owned metadata store, persistence, snapshots, facts/evidence, rule packs, findings, versioning/invalidation/activation/rollback, audit-event storage if assigned. | `ades-domain`, `ades-ports` | rusqlite/SQLite only for ADES-owned metadata; no source engine access; no reasoning/policy logic; no silent rewrites of history; no LLM ingestion without validation. | 7 — after knowledge/evidence contracts; may parallel with adapter |
| `ades-audit` | Append-only hash-linked audit events, verification, redaction, event storage/retrieval. | `ades-domain`, `ades-ports` | rusqlite/SQLite only for ADES-owned audit storage; no source access; no policy/execution decisions; no secrets/row values. | 8 — after audit contracts; may parallel with knowledge |
| `ades-cli` | CLI/commands, composition root/wiring, input validation, output rendering orchestration, error/exit behavior. | `ades-application`, `ades-reporting`, `ades-fabric`, `ades-adapter-sqlite`, `ades-knowledge`, `ades-audit` | Composition/delivery only; no domain logic, expert rules, engine semantics, or policy decisions. No direct source writes. | 9 — after application/infrastructure contracts |

**Dependency rules:**

- `ades-domain` must remain dependency-free of ADES crates and infrastructure.
- `ades-ports` defines behavior; implementations live in fabric/adapter/knowledge/audit.
- `ades-application` depends on ports, not implementations. Composition happens in CLI/composition root.
- Reasoning/policy/reporting are pure cores and must not depend on ports or infrastructure.
- `ades-fabric`, `ades-adapter-sqlite`, `ades-knowledge`, and `ades-audit` are implementations/coordination crates; they must not depend on `ades-application` (no cycles).
- `ades-cli` is the composition root and may depend on application plus infrastructure implementations.
- No crate may depend on a crate above it in the dependency order. No cycles.

**Corrected dependency direction** (compile-time):

```text
ades-domain -> (none)
ades-ports -> ades-domain
ades-reasoning -> ades-domain
ades-policy -> ades-domain
ades-reporting -> ades-domain
ades-application -> ades-domain, ades-ports, ades-reasoning, ades-policy, ades-reporting
ades-fabric -> ades-domain, ades-ports
ades-adapter-sqlite -> ades-domain, ades-ports
ades-knowledge -> ades-domain, ades-ports
ades-audit -> ades-domain, ades-ports
ades-cli -> ades-application, ades-reporting, ades-fabric, ades-adapter-sqlite, ades-knowledge, ades-audit
```

The Blueprint §5.1 Mermaid arrows are not used as compile-time dependency declarations; they described logical/runtime relationships. The corrected direction above is authoritative for crate boundaries.

---

## 4. Domain/module boundaries

`ades-domain` is organized by contract family, not by engine or database:

- **Identity/registry:** `SourceId`, `SnapshotId`, `EvidenceId`, `FactId`, `RuleId`, `RulePackId`, `FindingId`, `RecommendationId`, `ActionProposalId`, `PolicyDecisionId`, `AuditEventId`, `ReportManifestId`, `EngineIdentity`, `AdapterIdentity`.
- **Source/observation:** `SourceDescriptor`, `ConnectionReference`, `ObservationSnapshot`, `ObservationWindow`, `ConsistencyStatement`, `CompletenessState`, `FreshnessState`, `SchemaFingerprint`.
- **Capability:** `CapabilityClaim`, `CapabilityProfile`, `CapabilityStatus`, semantic caveats, verification/test references.
- **Knowledge/evidence:** `EvidenceRecord`, `Fact`, `Derivation`, `FactStatus`, `ValidityInterval`, dependency sets, provenance/evidence references, privacy-safe values.
- **Rules:** `RuleDefinition`, `RulePackRef`, `RuleEvaluation`, evaluation result/abstain/error, deterministic trace references.
- **Findings/recommendations:** `Finding`, `Recommendation`, `Abstention`, severity/category, uncertainty/limitations, evidence refs.
- **Actions/policy:** `ActionProposal`, `ActionClass`/R0–R3, `PolicyDecision`, approval/recovery requirements, expiry/idempotency.
- **Audit/reporting:** `AuditEvent`, `ReportManifest`, integrity references, schema versions.

Domain invariants include: facts reference evidence; missing facts are not false; stale/incompatible evidence cannot silently satisfy rules; contradictions are surfaced; proposals are not executions; policy decisions are not execution; audit/report manifests preserve exact versions; no secrets/row values in shared contracts.

Detailed contract semantics are in `ADES_MARK_I_DATA_AND_KNOWLEDGE_ARCHITECTURE.md`.

---

## 5. Application-service boundaries

Application services orchestrate complete use cases; they do not reimplement engine semantics or rule logic.

| Use case | Phase | M1.0? | Ports/services | Side effects / notes |
|---|---|---|---|---|
| `RegisterSource` | 02 | Yes | Source registry, connection validation, capability probe | Creates/updates source registration; no source writes |
| `InspectSource` | 02 | Yes | Source adapter, policy/read-only scope, audit | Captures observations; no source mutation |
| `PersistObservation` | 02/03 | Yes | Knowledge/evidence stores | Stores snapshot/evidence; immutable/versioned |
| `DeriveFacts` | 03 | Yes | Knowledge/evidence, reasoning inputs | Derives facts with provenance; no silent overwrite |
| `EvaluateRulePack` | 04 | Yes | Rule repository, reasoning | Evaluations/traces; no active-pack mutation |
| `CreateFinding` | 04 | Yes | Knowledge/finding store, audit | Stores finding version; recommendation only if justified |
| `ExplainFinding` | 04 | Yes | Finding/evidence/knowledge, reporting | Explains references; no new facts unless derived |
| `ExportReport` | 06/04 | Yes | Reporting, manifest, audit | Renders text/JSON; no source access |
| `VerifyAuditChain` | 04/06 | Yes | Audit store/verifier | Read-only verification; reports integrity status |
| `ObserveWorkload` | 05 | Later | Source adapter (where supported), knowledge, audit | Read-only authorized observations; no inferred workload |
| `AnalyseSchema` | 05 | Later | Knowledge/evidence, reasoning, reporting | Diagnostics/recommendations |
| `AnalyseQueryPlan` | 05/06 | Later | Adapter query-plan inspection, knowledge, reasoning | Plan interpretation, no runtime performance claims |
| `CompareCapabilityProfiles` | 02/06 | Later | Fabric/capability knowledge | Comparison/recommendation |
| `EvaluateFederationPlan` | 06 | Later | Capability/fabric/planning interface (if selected) | Evaluation only; no generic federation engine |
| `ProposeAction` | 06 | Later | Policy, action proposal, audit | Creates proposal, not execution |
| `AuthorizeAction` | 06 | Later | Policy/approval workflow, audit | Approval decision; no execution |
| `ExecuteApprovedAction` | 06 | Later / gated | Executor port, policy revalidation, audit, recovery | Only after M1.0/action gates; no M1.0 implementation |

**Boundaries:**

- Application services own orchestration and transaction boundaries, not engine semantics.
- M1.0 has no action/execution use cases or write path.
- Later action use cases are gated by action-specific safety/recovery/owner authorization.
- No use case accepts free-form instructions or bypasses policy.

---

## 6. Adapter interfaces

The source adapter port must expose typed, narrow operations, not arbitrary SQL execution.

Proposed operations:

- `identify_engine(connection/reference)` → `EngineIdentity`, adapter identity, warnings.
- `validate_connection(reference/permission)` → connection/health/read-only status, capabilities draft.
- `inspect_capabilities()` → `CapabilityProfile`/claims with status, preconditions, caveats, test references.
- `capture_schema_snapshot(scope)` → schema/objects/columns/keys/FKs/indexes/constraints, completeness, consistency, warnings.
- `inspect_query_plan(validated_query/scope)` → plan structure/normalized plan, completeness, consistency, no runtime performance claims.
- `close_connection()` → clean shutdown/health.
- Later: `capture_workload_observation(...)` only where supported/authorized, and `probe_capability(...)` for specific claims.

**Rules:**

- The initial port must not expose a generic `execute_sql`/arbitrary write method.
- Query-plan inspection must use a narrowly defined validated operation with a supported/read-only scope.
- Adapters must not decide findings, authorize actions, mutate knowledge, bypass policy, overclaim capabilities, or silently approximate unsupported metadata/semantics.
- Errors, completeness, consistency, and unsupported features are first-class.
- `ades-adapter-sqlite` is the only M1.0 engine adapter. PostgreSQL/DuckDB adapters are deferred, not created.

---

## 7. Knowledge/evidence and reasoning interfaces

**Knowledge/evidence port (proposed):**

- Store/load source registrations, snapshots, capability profiles, evidence/facts, rule packs, findings, and evaluation/report metadata.
- Version/activate/roll back knowledge packs and findings; invalidate/stale on dependency/schema changes.
- Provide immutable history and provenance; no silent rewrites.
- Support backup/restore and audit coordination as separate concerns.
- No source writes; no LLM-generated trusted facts without validation/approval.

**Reasoning interface (proposed):**

- `evaluate(rule_pack, fact_set/snapshot, context) -> evaluations + findings/recommendations/abstentions/traces`.
- Deterministic for the same canonical inputs/versions.
- Missing facts are not false; stale/incompatible evidence cannot satisfy; conflicts are surfaced.
- No side effects, execution, policy changes, or active-pack mutation.
- Application/knowledge provides inputs; reasoning emits results.

**Policy interface (proposed):**

- `evaluate(typed operation request, context) -> PolicyDecision` (allow/deny/require approval).
- Uses R0–R3, source permission, actor authorization, scope, preconditions, expiry, idempotency, recovery/undo evidence.
- Pure/no execution; application coordinates approval and later execution.
- M1.0 policy scope is read-only inspection/query-plan inspection within configured permissions.

**Execution boundary (later, not M1.0):**

- A separate executor receives only a policy-authorized, typed operation request.
- The executor must revalidate authorization/capability/current source state/expiry at the execution boundary.
- It does not accept free-form instructions from reasoning/LLM.
- M1.0 has no write executor; read-only operations remain through the adapter under policy/read-only scope.

---

## 8. Policy and execution boundaries

- **Reasoning:** consumes facts/evidence; emits findings/recommendations/abstentions; cannot execute, authorize, change policy, or mutate active packs.
- **Policy:** evaluates typed requests independently; returns decisions; cannot execute.
- **Execution (later):** executes only policy-authorized typed requests; revalidates; cannot invent policy or accept free-form instructions.
- **M1.0:** read-only only. No source writes/DDL, no R1/R2/R3 execution, no executor for writes.
- **Audit:** records intent/policy/proposal/execution/outcome where applicable; M1.0 records read-only inspections/observations/reports/verification.
- **LLM:** absent. If later authorized, it may propose/extract/summarize/explain only; it cannot be authoritative evidence, policy authority, or an execution bypass.

---

## 9. Blueprint reconciliation and component changes

| Blueprint item | Disposition |
|---|---|
| §5 workspace/crate list | Adopt target crates, but consolidate `ades-evidence` into domain/knowledge; remove it as a separate crate. |
| §5.1 dependency Mermaid | Correct compile-time direction as above; do not treat arrows as domain→application/ports dependencies. |
| §5.1 “domain remains at centre” | Preserve intent; enforce ports→domain, application→ports/pure cores, infrastructure→ports, CLI composition. |
| §7 contracts | Adopt C-01–C-10 as domain contracts; clarify domain semantic ownership vs serialization/DTO anti-corruption. |
| §18 ADR-009 | Record owner no-LLM direction in ADR-014; no LLM runtime. |
| §18 ADR-010/011/012 | Record as ADR-013/014/020; proposed, pending owner approval. |
| §19 workstreams | Adopt WS-A–WS-G and add WS-H delivery/CLI; add shared-file ownership/integration checkpoints/verification states/phase gates. |
| §21 open decisions | Preserve; do not silently select engine/security/federation/GUI/packaging/threshold choices. |
| §22 status | Blueprint is proposed; this component architecture is proposed; Phase 01 remains not approved. |

---

## 10. Unresolved decisions and owner approvals

- Engine list/versions/editions/support; PostgreSQL version/install/test gate; DuckDB role/milestone.
- Federation engine/approach/workload corpus; capability ontology/conformance suite.
- Rule-pack format/formalism/compatibility/signing; KB ownership/curation/signing/key management.
- Secret storage/rotation; approval workflow; risk register/incident response; backup/restore drills.
- CDC connector/replay semantics; multi-source stale/fail-closed policy.
- GUI timing; packaging/update channel; quantitative thresholds; build/CI/packaging/resource budget.
- Which R1 action, if any, is justified; R2 approval/recovery workflow; future LLM review/authorization.
- Contract serialization/DTO strategy; repository/workspace root mapping; phase-gate acceptance thresholds.

Owner approval is required for scope, M1.0 exit criteria, action/autonomy levels, KB ownership/curation, security/secret strategy, engine/federation choices, evaluation thresholds, and implementation authorization.

---

## 11. Status and conclusion

The component architecture provides a coherent, gated target: a dependency-free domain contract core; ports; pure reasoning/policy/reporting; an orchestrating application; infrastructure implementations for fabric/SQLite/knowledge/audit; and a CLI composition root. It preserves the heterogeneous Mark I destination, M1.0’s read-only vertical slice, and the owner’s no-LLM-first direction.

It is proposed, not approved or implemented. Phase 01 remains not approved; M1.0 implementation is not authorized. The next gate is architecture review, owner decisions, contract freeze, crate/create-order approval, and integration checkpoints before any stable-foundation work.
