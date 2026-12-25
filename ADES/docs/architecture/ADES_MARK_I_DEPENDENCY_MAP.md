# ADES Mark I Dependency Map

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System)  
**Document:** Crate, contract, phase, workstream, and integration dependency map  
**Version:** 1.0 — proposed architecture  
**Date:** 2026-12-25  
**Status:** Proposed for architecture review and owner approval. Phase 01 is not approved; M1.0 implementation is not authorized; no implementation or source writes are performed.

**Scope:** Compile-time crate dependencies, forbidden dependencies, cycle rules, phase dependencies, contract dependencies, workstream dependencies, parallel-development constraints, integration checkpoints, and phase gates across Phases 01–06.

**Owner direction incorporated:** Knowledge-, evidence-, and deterministic-rule-driven intelligence first. No LLM runtime until a stronger security system is established and the owner separately authorizes LLM integration.

**Restrictions observed:** No implementation, installs, system changes, source writes, speculative federation, LLM runtime, deletion/overwrite of historical records, or declaration that Phase 01 is approved. Deferred engine/security choices remain explicit.

---

## 1. Dependency rules

1. **Domain is dependency-free** of ADES crates, drivers, CLI, filesystem, serialization frameworks, clocks, and networks.
2. **Ports depend on domain only.** Ports define behavior; implementations live elsewhere.
3. **Pure cores depend on domain only:** reasoning, policy, reporting.
4. **Application depends on domain, ports, reasoning, policy, and reporting.** It must not depend on concrete adapters, fabric, knowledge, or audit implementations.
5. **Infrastructure/coordination depends on domain and ports:** fabric, adapter-sqlite, knowledge, audit. They must not depend on application (no cycles).
6. **CLI is the composition root** and may depend on application plus infrastructure implementations for wiring. It contains no domain logic.
7. **No adapter depends on application.** Adapters implement ports; they do not orchestrate use cases.
8. **No knowledge/audit/fabric dependency on reasoning/policy/application** unless explicitly approved through a non-cyclic interface.
9. **No cycles.** A crate may depend on lower-level crates only; dependency direction must be acyclic.
10. **Deferred choices are not dependencies.** PostgreSQL/DuckDB adapters, federation engines, secret stores, and signing/key-management services are not selected dependencies until owner/engine decisions.

**Forbidden dependency examples:**

- `ades-domain` → any ADES crate, driver, CLI, filesystem, serialization, clock, or network.
- `ades-ports` → concrete adapter/knowledge/audit implementations or drivers.
- `ades-reasoning`/`ades-policy`/`ades-reporting` → ports, adapters, knowledge, audit, or application.
- `ades-application` → `ades-adapter-sqlite`, `ades-knowledge`, `ades-audit`, or `ades-fabric` implementations.
- `ades-adapter-sqlite`/`ades-knowledge`/`ades-audit` → `ades-application`.
- `ades-fabric` → a specific engine adapter (it should remain engine-agnostic via ports).
- `ades-cli` → domain logic or expert rules (composition/delivery only).

---

## 2. Crate dependency graph

Compile-time dependencies only:

```text
ades-domain
  ^
  |
ades-ports
  |
  +--> ades-reasoning
  +--> ades-policy
  +--> ades-reporting
  +--> ades-application
          ^
          |
          +--> (uses reasoning/policy/reporting/ports)

ades-fabric ----------> domain, ports
ades-adapter-sqlite --> domain, ports
ades-knowledge ------> domain, ports
ades-audit ----------> domain, ports

ades-cli --> ades-application
ades-cli --> ades-reporting
ades-cli --> ades-fabric
ades-cli --> ades-adapter-sqlite
ades-cli --> ades-knowledge
ades-cli --> ades-audit
```

**Interpretation:**

- `ades-domain` has no outgoing ADES dependencies.
- `ades-ports` is the first implementation boundary.
- Reasoning/policy/reporting are pure application-support cores.
- `ades-application` orchestrates through ports and pure cores; it does not import infrastructure.
- Fabric/adapter/knowledge/audit are implementations/coordination, wired by the CLI/composition root.
- `ades-cli` may depend on implementations because it is the composition/delivery edge, not a domain/application dependency.

**Cycle rule:** if adding a dependency creates a cycle, stop and redesign the port/interface; do not “fix” it by depending upward.

---

## 3. Contract dependency graph

Priority is stabilization order, not dependency order.

```text
C-01 SourceDescriptor
C-02 EngineIdentity/AdapterIdentity
        |
        +--> C-03 ObservationSnapshot
        +--> C-04 CapabilityProfile
                    |
                    +--> C-05 EvidenceRecord/Fact
                                |
                                +--> C-06 RuleDefinition/RuleEvaluation
                                            |
                                            +--> C-07 Finding/Recommendation
                                                        |
                                                        +--> C-08 ActionProposal/PolicyDecision
C-09 ConsistencyStatement  (referenced by C-03/C-04; stabilized separately)
C-10 AuditEvent/ReportManifest  (cross-cutting; references versions/contracts)
```

- C-09 is referenced early by C-03/C-04 but is a dedicated contract stabilized after core observation/capability models.
- C-10 is cross-cutting; audit/manifest schemas must reference exact versions of contracts/packs/observations.
- C-08 depends on domain/policy concepts and later execution; it is not implemented in M1.0.
- C-05/C-06/C-07 are the knowledge/reasoning/finding spine.
- C-01/C-02 are identity/registry foundations.

**Compatibility rule:** a contract change is reviewed for consumers across crates; additive changes require compatibility metadata, breaking changes require a new major version and migration plan. No silent semantic changes.

---

## 4. Phase dependencies and parallel interfaces

Phases are ownership/maturity views of one integrated system, not independent applications.

| Phase | Main outputs | Consumes | Enables | Parallel-development rule |
|---|---|---|---|---|
| 01 | Requirements/architecture, contracts, governance, evaluation plan | Baseline/audits/blueprint | C-01–C-10, crate/module boundaries, ADRs, workstreams/gates | Gate 0; no later implementation before contract baseline |
| 02 | Source fabric, adapter ports, SQLite/PostgreSQL design, capability profiles | C-01/C-02/C-03/C-04, Phase 01 | Normalized observations, adapter conformance, Phase 03/05/06 inputs | Design can proceed after contract freeze; adapter implementation gated by conformance plan |
| 03 | Knowledge/evidence, metadata catalogue, semantics, versioning/integrity | C-01–C-05/C-09, Phase 02 observations | Facts/evidence, rule packs, findings, versioned knowledge | Design can proceed; implementation gated by knowledge/evidence contracts and Phase 02 observation fixtures |
| 04 | Deterministic reasoning, evaluation semantics, abstention/explanation | C-05/C-06, Phase 03 knowledge | Rule evaluations, findings, recommendations, traces | Design can proceed; implementation gated by rule/fact contracts and Phase 03 fixtures |
| 05 | Schema/workload intelligence, diagnostics, measurement discipline | C-03/C-05/C-07, Phases 02/03 | Schema/workload assessments, evidence-backed recommendations | Design can proceed; implementation waits for observation/evidence contracts and measurement protocol |
| 06 | Query-plan interpretation, source-aware planning, bounded orchestration | C-03/C-04/C-07/C-08/C-09, Phases 02/05 | Explainable plans, execution requests, policy-gated orchestration | Design can proceed; execution/orchestration gated by policy/adapter contracts and action/safety gates |

**Feedback:** Phase 06 may produce plan/workload observations that feed later knowledge versions in Phase 03/05. This is a controlled feedback loop through new versions/observations, not a synchronous compile-time or runtime cycle. No phase may bypass contracts or write directly to another phase’s authoritative store.

**M1.0:** crosses the minimum of Phases 02–04; it is a vertical slice, not all of any phase. M1.1–M1.7 map to later increments and are not unconditional commitments.

---

## 5. Workstream dependencies

| Workstream | Depends on | May design in parallel? | Implementation gate |
|---|---|---|---|
| WS-A Architecture/contracts | Baseline/audits/blueprint | — | Gate 0; contract freeze |
| WS-B Fabric | WS-A C-01/C-02/C-03/C-04 | Yes, after contract freeze | Adapter conformance plan/SQLite contract |
| WS-C Knowledge/evidence | WS-A C-01–C-05/C-09 | Yes, after contract freeze | Knowledge/evidence contract + fixtures |
| WS-D Reasoning | WS-A C-05/C-06, WS-C design | Yes, after contracts | Rule evaluation/abstention contract |
| WS-E Workload/schema | WS-A C-03/C-05/C-07, WS-B/C design | Yes, after contracts | Observation/evidence contracts + measurement protocol |
| WS-F Query/orchestration | WS-A C-03/C-04/C-07/C-08/C-09, WS-B/C/E design | Yes, after contracts | Policy/adapter/query contracts; no federation implementation |
| WS-G Security/evaluation | WS-A, cross-cutting | Yes, as review | Risk/approval/recovery/eval design; no bypass |
| WS-H Delivery/CLI/composition | WS-A, WS-B/WS-C/WS-F design | Yes, late | Application/infrastructure contracts; composition root |

**Shared-file/contract ownership:** one owner per shared file/contract at a time. Other workstreams submit proposals/review patches; they do not concurrently edit the same shared files. Contract changes require ADR/register update and consumer impact review.

---

## 6. Integration checkpoints and phase gates

**Integration checkpoints (IC):**

- **IC-01 Contract freeze:** C-01–C-10, crate boundaries, dependency rules, ADRs, workstream ownership.
- **IC-02 Adapter conformance:** SQLite adapter/conformance suite; capability profile; failure/read-only/semantic cases; PostgreSQL gate later.
- **IC-03 Knowledge/evidence:** schema/versioning/invalidation/activation/rollback; evidence/fact invariants; recovery/backup design.
- **IC-04 Reasoning:** rule evaluation semantics, missing/stale/conflicting handling, abstention, traces, rule-pack fixtures.
- **IC-05 Workload/schema:** observation models, diagnostic taxonomy, measurement protocol, evidence-backed recommendations.
- **IC-06 Query/orchestration:** plan/capability/policy boundary, explainable plans, no generic federation implementation.
- **IC-07 M1.0 vertical slice:** end-to-end read-only SQLite inspection → facts → rules → finding → report/audit; negative/failure tests.
- **IC-08 Mark I readiness:** contracts/conformance/evaluation/safety/security gates; owner review.

**Phase gates (PG):**

- **PG-01:** Phase 01 architecture/contracts/governance approved; Phase 02 design ready.
- **PG-02:** Phase 02 fabric/conformance ready; Phase 03 knowledge design ready.
- **PG-03:** Phase 03 knowledge/evidence ready; Phase 04 reasoning ready.
- **PG-04:** Phase 04 reasoning ready; Phase 05 workload/schema ready.
- **PG-05:** Phase 05 workload/schema ready; Phase 06 query/orchestration design ready.
- **PG-06:** Phase 06 query/orchestration ready; M1.0/Mark I readiness review.
- **M1.0 release gate:** end-to-end read-only vertical slice verified; negative/failure tests; audit/report; no source writes; owner acceptance.
- **Mark I release gate:** heterogeneous/curated scope, federation decision (if any), action governance/recovery (if any), evaluation/security gates; owner approval.

Gates require evidence, not design claims. Verification states: Draft → Specified → Contract-approved → Implemented → Verified → Owner-accepted; Deferred/Rejected are explicit terminal states for a decision. A design statement alone never grants Implemented/Verified.

---

## 7. Parallel-development rules

- Design in parallel only against stable contracts and explicit seams.
- Implementation waits for contract approval, fixtures/conformance, and integration checkpoints.
- No concurrent edits to the same shared file/contract; proposals/review patches only.
- Cross-workstream changes require impact analysis and ADR/register update.
- Do not add a crate/contract/engine/security dependency just to parallelize; use ports/versions.
- Deferred engine/security/federation choices remain blocked until owner/engine decisions.
- Tests/fixtures are contract artifacts; they are not downstream implementation.

---

## 8. Unresolved/deferred dependencies

- Exact engine list/versions/editions/support; PostgreSQL install/version/test gate; DuckDB role.
- Federation engine/approach/workload corpus; capability ontology/conformance suite.
- Rule-pack format/formalism/compatibility/signing; KB ownership/curation/signing/key management.
- Secret storage/rotation; approval workflow; risk register/incident response; backup/restore drills.
- CDC connector/replay semantics; multi-source stale/fail-closed policy.
- GUI timing; packaging/update channel; quantitative thresholds; build/CI/packaging/resource budget.
- R1 action selection/recovery; R2 approval/recovery workflow; future LLM review/authorization.
- Contract serialization/DTO strategy; repository/workspace root mapping; phase-gate acceptance thresholds.

Owner/engine approval is required before these become dependencies or implementations.

---

## 9. Status and conclusion

The dependency map provides an acyclic, contract-first structure: domain → ports → pure cores/application, with infrastructure implementations wired by CLI, and controlled cross-phase feedback through new versions/observations. It preserves the heterogeneous Mark I destination, M1.0’s read-only vertical slice, and the no-LLM-first direction.

It is proposed, not approved or implemented. Phase 01 remains not approved; M1.0 implementation is not authorized. The next gate is architecture review, owner decisions, contract freeze, IC-01, and integration checkpoints before stable-foundation work.
