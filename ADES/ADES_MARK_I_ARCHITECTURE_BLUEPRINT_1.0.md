# OriginLab — ADES Mark I Architecture Blueprint 1.0

**Creation:** 001 — Autonomous Database Expert System (ADES)  
**Architecture scope:** Complete Mark I target across Phases 01–06  
**Status:** Working architecture blueprint — proposed, not yet owner-approved  
**Implementation baseline:** Rust modular monolith, local-first Windows x64, CLI-first  
**Intelligence foundation:** Knowledge-, evidence- and deterministic-rule-driven  
**LLM policy:** No LLM runtime in M1.0 or the initial Mark I foundation. Reconsider only after a separately reviewed security architecture is established and the owner explicitly authorizes it.

---

## 0. Document control

This blueprint expands the existing `ADES_MARK_I_PHASE_01_REQUIREMENTS_AND_ARCHITECTURE.md`. It does not replace or silently modify that baseline, the corrective audit, or the independent review history.

It is an architecture target for the whole Mark I. It is not a claim that all components are implemented, that every engine is selected, or that Phase 01 has been formally approved.

Requirement lifecycle states must remain distinct:

- **Specified:** a requirement and its contract are documented.
- **Implemented:** code exists and is integrated.
- **Verified:** repeatable evidence demonstrates the implementation satisfies the requirement.

A design statement alone never establishes implementation or verification.

## 1. Product intent and architectural principles

ADES is a local-first, knowledge-driven database expert system. It understands a curated set of heterogeneous database technologies, collects source-specific facts and evidence, reasons over those facts using explicit knowledge and deterministic inference, and produces explainable diagnoses, recommendations and bounded plans.

### 1.1 Architectural principles

1. **Evidence before conclusion.** Every material finding must identify the observations and evidence that support it.
2. **Knowledge before LLM.** The expert foundation is explicit knowledge, source semantics, evidence and deterministic reasoning. LLM integration is deferred until a stronger security system exists and passes a separate review.
3. **Engine semantics remain explicit.** Do not flatten different database behaviours into misleading universal abstractions.
4. **Adapters are the only source boundary.** Database drivers and engine-specific behaviour stay behind adapter contracts.
5. **Reasoning cannot execute.** Diagnosis and recommendation are separate from policy authorization and execution.
6. **Default deny.** Unsupported, ambiguous, stale or unsafe operations fail closed.
7. **Read-only first.** M1.0 inspects; it does not mutate source databases.
8. **No invented consistency.** Every observation and query/report states its actual consistency and freshness limitations.
9. **No generic federation engine from scratch.** Evaluate and integrate existing planner/federation technology only when representative workloads justify it.
10. **Modular monolith first.** Keep one deployable Rust application until measured operational needs justify process separation.
11. **Version everything material.** Adapter, schema snapshot, capability profile, knowledge pack, rule pack, evaluation corpus and report schema versions must be identifiable.
12. **Controlled evolution only.** Mark I does not self-modify its own code or architecture. Future knowledge/rule updates require validation, versioning, audit and rollback.

### 1.2 Explicit non-goals

- Replacing source database engines.
- Supporting every database technology or SQL dialect.
- Claiming universal SQL or type semantic equivalence.
- Providing cross-source ACID transactions or global snapshots by default.
- Building a new general-purpose federation engine.
- Autonomous destructive administration.
- Mandatory cloud, GPU, Java service, local LLM or network listener for the initial system.
- Treating an LLM as a source of truth, policy authority or unrestricted tool operator.

## 2. Mark I capability map

Mark I is one integrated system with six capability domains. The phases describe engineering ownership and maturity, not six independent applications.

| Phase | Capability domain | Mark I responsibility | Core output |
|---|---|---|---|
| 01 | Requirements & System Architecture | Shared contracts, boundaries, governance and architecture | Approved system blueprint and decision register |
| 02 | Heterogeneous Database Fabric | Source registration, engine adapters, discovery and capability profiles | Normalised source observations |
| 03 | Knowledge Base & Database Intelligence | Facts, evidence, metadata catalogue, semantics and versioned knowledge | Traceable knowledge state |
| 04 | Expert Reasoning & Inference Engine | Deterministic rules, inference, conflicts, confidence and abstention | Explainable findings |
| 05 | Workload & Schema Intelligence | Schema diagnostics, workload observations, patterns and calibrated recommendations | Workload/schema assessments |
| 06 | Query Intelligence & Execution Orchestration | Query-plan interpretation, source-aware planning and bounded orchestration | Explainable query plans and permitted execution requests |

### 2.1 M1.0 vertical slice

M1.0 deliberately crosses the minimum parts of Phases 02–04:

**Read-only SQLite inspection → normalised observations/facts → evidence-backed deterministic rules → explainable finding → versioned report and audit record.**

M1.0 is not “all of Phase 02, 03 or 04”. It proves the core vertical path.

M1.0 includes:
- Rust CLI application.
- SQLite source adapter opened explicitly read-only.
- Schema/object/column/key/foreign-key/index discovery.
- Validated read-only query-plan inspection using SQLite `EXPLAIN QUERY PLAN`.
- Separate ADES-owned local metadata store.
- Minimal versioned fact/evidence/rule/finding model.
- Deterministic rules and explicit abstention.
- Text and versioned JSON reports.
- Hash-linked local audit records with accurately stated tamper-evidence limits.
- Tests for normal, negative, stale, unsupported and failure cases.

M1.0 excludes:
- PostgreSQL adapter or server installation.
- DuckDB or other additional engines.
- Federation planner integration.
- CDC or continuous telemetry.
- Source writes or schema/index mutation.
- GUI, cloud, microservices, Docker and WSL.
- LLM runtime.
- Autonomous R1/R2/R3 actions.

## 3. System context and trust boundaries

```mermaid
flowchart TB
    OP[Database Operator / Owner]
    CLI[ADES CLI]
    APP[Application Use Cases]
    CORE[ADES Domain Core]
    POLICY[Policy Enforcement Boundary]
    ADAPTERS[Source Adapter Boundary]
    DB1[(SQLite Source)]
    DB2[(Future PostgreSQL)]
    DBN[(Other Curated Engines)]
    KNOW[(ADES Knowledge & Evidence Store)]
    AUDIT[(Audit / Provenance)]
    REPORT[Explanation & Reporting]

    OP --> CLI --> APP --> CORE
    CORE <--> KNOW
    CORE --> POLICY
    POLICY --> ADAPTERS
    ADAPTERS --> DB1
    ADAPTERS -. later .-> DB2
    ADAPTERS -. later .-> DBN
    CORE --> AUDIT
    POLICY --> AUDIT
    ADAPTERS --> AUDIT
    CORE --> REPORT --> CLI
```

Trust boundaries:

- Source databases are external systems and may be stale, malformed, unavailable or hostile.
- Only adapters communicate with database engines.
- Adapter output is untrusted input to the domain until validated and normalised.
- Reasoning consumes facts/evidence and emits findings; it has no direct driver or execution capability.
- Policy evaluates requested operations independently of reasoning.
- The executor accepts only policy-authorized, typed operation requests.
- ADES-owned metadata is stored separately from inspected source data.
- No external LLM or cloud service is required by the initial architecture.

## 4. Logical architecture and component responsibilities

### 4.1 User and interface layer

**Responsibilities**
- Parse CLI commands and arguments.
- Validate user input and resolve safe source references.
- Invoke application use cases.
- Render text or versioned JSON results.
- Never open database drivers directly or contain expert rules.

**Initial commands (proposed)**
- `ades source add`
- `ades source list`
- `ades source inspect`
- `ades schema show`
- `ades rules list`
- `ades diagnose`
- `ades finding show`
- `ades report export`
- `ades audit verify`
- `ades version`

Command names are proposals pending CLI usability review.

### 4.2 Application/use-case layer

Coordinates complete workflows and transactions across domain services and ports.

Initial use cases:
- RegisterSource
- InspectSource
- PersistObservation
- DeriveFacts
- EvaluateRulePack
- CreateFinding
- ExplainFinding
- ExportReport
- VerifyAuditChain

Later use cases:
- ObserveWorkload
- AnalyseSchema
- AnalyseQueryPlan
- CompareCapabilityProfiles
- EvaluateFederationPlan
- ProposeAction
- AuthorizeAction
- ExecuteApprovedAction

Application services orchestrate; they do not reimplement database semantics or rule logic.

### 4.3 Domain core

Owns stable, driver-independent concepts and invariants:
- SourceId, SnapshotId, EvidenceId, FactId, FindingId, RuleId, RulePackId.
- EngineIdentity and AdapterIdentity.
- SourceDescriptor and ConnectionReference.
- ObservationWindow and ConsistencyStatement.
- SchemaSnapshot and SchemaFingerprint.
- CapabilityClaim and CapabilityProfile.
- Fact, EvidenceRecord and Derivation.
- RuleDefinition, RulePack and RuleEvaluation.
- Finding, Recommendation and Abstention.
- WorkloadObservation and QueryPlanObservation.
- ActionProposal, ActionClass and PolicyDecision.
- AuditEvent and ReportManifest.

Domain types must not depend on rusqlite, tokio-postgres, CLI frameworks, filesystem layout or a specific serialization library.

### 4.4 Adapter layer

Each adapter owns:
- Driver lifecycle and connection options.
- Engine/version identification.
- Native metadata discovery.
- Native query-plan retrieval.
- Read-only enforcement mechanisms.
- Engine-specific type, collation, null and transaction semantics.
- Error translation and capability declarations.
- Completeness, freshness and consistency statements.

Adapters must not:
- Decide expert findings.
- Author or mutate the knowledge base.
- Bypass policy.
- Claim unsupported capabilities.
- Silently approximate unsupported metadata or semantics.

### 4.5 Knowledge and evidence layer

Stores ADES-owned:
- Source registrations and safe connection references.
- Engine/version capability profiles.
- Observation snapshots and schema fingerprints.
- Normalised facts and evidence references.
- Rule packs and compatibility metadata.
- Findings and explanations.
- Evaluation runs and report manifests.
- Audit events.

The store must avoid copying table rows or sensitive values by default.

### 4.6 Reasoning layer

Consumes validated facts and evidence. Produces:
- Rule matches and non-matches.
- Findings and severity classifications.
- Evidence-linked explanations.
- Contradiction records.
- Abstention results with machine-readable reasons.
- Recommendations only when the rule's evidence requirements are satisfied.

It cannot:
- Access database drivers.
- Execute queries.
- authorize actions.
- change policy.
- alter active knowledge/rule packs.

### 4.7 Policy and execution layer

Policy evaluates a typed operation request against:
- Operation class.
- Source permission mode.
- User authorization.
- Scope and target.
- Preconditions.
- Risk class R0–R3.
- Approval requirement.
- Expiry and idempotency requirements.
- Recovery/undo evidence where applicable.

The executor receives only an authorized request. It does not accept free-form instructions from the reasoning engine.

For M1.0, the only allowed source operations are approved read-only inspection and validated read-only query-plan inspection.

### 4.8 Reporting, audit and observability

Reports must preserve:
- Source and adapter identity/version.
- Observation and snapshot identifiers.
- Schema fingerprint.
- Consistency/freshness statement.
- Knowledge/rule-pack version.
- Evidence and derivation references.
- Finding and abstention state.
- Warnings, unsupported features and limitations.
- ADES build/version and report schema version.

Local hash chaining is tamper-evident against casual record modification, not tamper-proof against a privileged actor replacing the entire store.

## 5. Proposed Rust workspace and dependency boundaries

The following is a target decomposition to validate before creating crates. Avoid creating empty crates solely to mirror the diagram.

```text
ades/
├── Cargo.toml
├── rust-toolchain.toml
├── crates/
│   ├── ades-domain/
│   ├── ades-application/
│   ├── ades-ports/
│   ├── ades-fabric/
│   ├── ades-adapter-sqlite/
│   ├── ades-knowledge/
│   ├── ades-evidence/
│   ├── ades-reasoning/
│   ├── ades-policy/
│   ├── ades-audit/
│   ├── ades-reporting/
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
│   ├── decisions/
│   ├── phase-01/
│   └── phase-02/
└── data/
    └── .gitkeep
```

### 5.1 Dependency direction

```mermaid
flowchart BT
    DOMAIN[domain]
    PORTS[ports]
    APP[application]
    FABRIC[fabric]
    KNOW[knowledge / evidence]
    REASON[reasoning]
    POLICY[policy]
    AUDIT[audit]
    REPORT[reporting]
    SQLITE[sqlite adapter]
    CLI[cli]

    DOMAIN --> PORTS
    DOMAIN --> APP
    PORTS --> APP
    APP --> FABRIC
    APP --> KNOW
    APP --> REASON
    APP --> POLICY
    APP --> AUDIT
    APP --> REPORT
    SQLITE --> PORTS
    CLI --> APP
```

Interpretation: arrows indicate compile-time dependency direction, not runtime call direction. The domain remains at the centre. Infrastructure implements ports; application services orchestrate.

Proposed constraints:
- `ades-domain` has no database-driver or CLI dependencies.
- `ades-ports` defines interfaces consumed by application/domain services.
- `ades-application` owns use-case orchestration.
- Adapters implement source ports.
- `ades-reasoning` receives domain facts and emits domain findings.
- `ades-policy` independently evaluates operation requests.
- `ades-cli` is a delivery mechanism only.
- Avoid circular crate dependencies.
- Do not split into processes/services until measured need exists.

## 6. Core data flow

### 6.1 Inspection-to-finding pipeline

```mermaid
flowchart TD
    A[Operator requests inspection]
    B[CLI validates request]
    C[Application use case]
    D[Policy checks read-only scope]
    E[SQLite adapter opens read-only]
    F[Collect metadata and query-plan observations]
    G[Validate and normalise adapter output]
    H[Create observation snapshot]
    I[Derive facts and evidence references]
    J[Persist versioned knowledge state]
    K[Evaluate deterministic rule pack]
    L{Evidence sufficient and compatible?}
    M[Create explainable finding]
    N[Abstain with reason]
    O[Write audit event and report manifest]
    P[Render text / JSON report]

    A --> B --> C --> D --> E --> F --> G --> H --> I --> J --> K --> L
    L -->|Yes| M --> O
    L -->|No| N --> O
    O --> P
```

### 6.2 Evidence lifecycle

1. An adapter observes a source under a declared operation and consistency contract.
2. The adapter returns raw metadata/observations plus warnings and completeness.
3. Normalisation validates shape, types, identifiers and engine/version context.
4. Evidence records capture origin, observation time, derivation method and snapshot.
5. Facts reference evidence; they do not erase provenance.
6. Rules declare required facts, compatibility constraints and evidence conditions.
7. Findings reference exact rule-pack and knowledge versions.
8. Schema/engine changes invalidate or stale dependent facts.
9. Re-evaluation creates a new finding version; it does not silently rewrite history.

## 7. Core domain contracts

These are semantic contracts; exact Rust structs and serialization formats require a separate schema design.

### 7.1 SourceDescriptor

- Stable source ID.
- Engine family and version constraints.
- Adapter ID and version.
- Non-secret connection reference.
- Permission mode.
- Safe display label.
- Registration and last-observed timestamps.

### 7.2 ObservationSnapshot

- Snapshot ID and source ID.
- Start/end timestamps.
- Engine and adapter versions.
- Schema fingerprint.
- Completeness state.
- Consistency/freshness statement.
- Evidence references.
- Unsupported features and warnings.

### 7.3 CapabilityClaim

- Capability identifier and operation class.
- Supported / unsupported / conditional status.
- Engine/version scope.
- Preconditions and semantic caveats.
- Validation test ID and date.
- Claim origin: official documentation, runtime probe, or experiment.
- Confidence/verification status.

A boolean alone is insufficient for semantics-sensitive capabilities.

### 7.4 EvidenceRecord and Fact

EvidenceRecord:
- Evidence ID.
- Source and snapshot IDs.
- Origin locator (metadata path/query identifier, not sensitive value).
- Observation timestamp.
- Engine/schema context.
- Derivation method and version.
- Completeness/freshness state.
- Integrity digest where appropriate.

Fact:
- Fact ID and predicate/type.
- Typed value or privacy-safe value reference.
- Evidence references.
- Derivation/version.
- Validity interval and dependency set.
- Status: observed, derived, stale, contradicted or invalidated.

### 7.5 RuleDefinition and RuleEvaluation

RuleDefinition:
- Stable rule ID and semantic version.
- Description and applicable engine/version scope.
- Required facts and preconditions.
- Deterministic predicate/expression.
- Required evidence quality/freshness.
- Output finding template and severity.
- Known limitations and test fixture references.

RuleEvaluation:
- Evaluation ID.
- Rule-pack version.
- Input fact-set/snapshot identifiers.
- Matched conditions.
- Missing/conflicting/stale inputs.
- Result: match, no-match, abstain, error.
- Deterministic trace.

### 7.6 Finding

- Finding ID and version.
- Rule ID and rule-pack version.
- Severity/category.
- Statement and explanation.
- Supporting and contradicting evidence.
- Matched conditions.
- Freshness/uncertainty state.
- Limitations and abstention status.
- Recommendation reference, if justified.
- Source/schema context and timestamps.

### 7.7 ActionProposal and PolicyDecision

An action proposal is not an execution. It includes:
- Action ID/type and intended effect.
- Source and target scope.
- R0–R3 class.
- Preconditions and expected postconditions.
- Policy evaluation reference.
- Required approval.
- Recovery/undo procedure reference, if applicable.
- Expiry and idempotency key.

PolicyDecision includes:
- Allow / deny / require approval.
- Applicable policy version.
- Evaluated actor, source, action and scope.
- Reasons and satisfied/failed preconditions.
- Decision timestamp and expiry.

## 8. Knowledge architecture

### 8.1 Knowledge categories

1. **Engine knowledge:** product family, versions, features and documented limitations.
2. **Capability knowledge:** what an adapter/engine can do under explicit preconditions.
3. **Semantic knowledge:** type coercion, collation, null behaviour, ordering, transaction and isolation semantics.
4. **Schema knowledge:** objects, columns, constraints, indexes and relationships.
5. **Workload knowledge:** observed query patterns, plans, frequency/latency metrics when authorized and available.
6. **Diagnostic knowledge:** deterministic rules, preconditions, evidence requirements and limitations.
7. **Operational knowledge:** safe access patterns, failure modes, recovery and supported procedures.

### 8.2 Knowledge governance

- Knowledge packs are versioned and immutable once released.
- Updates are staged, validated, then atomically activated.
- Each pack declares compatibility with ADES, schema, adapter and rule versions.
- Findings retain the exact pack versions used.
- Invalid or incompatible packs cannot activate.
- Rollback returns to a previously validated version.
- Ownership, review, provenance and signing/key management are explicit future security workstreams.
- No LLM-generated knowledge enters the trusted knowledge base without independent validation and approval.

## 9. Deterministic expert reasoning

Initial reasoning is a bounded deterministic rule system, not a general-purpose theorem prover.

### 9.1 Evaluation semantics

- Rules declare mandatory preconditions.
- Missing required facts do not become false facts.
- Stale or incompatible evidence cannot silently satisfy a rule.
- Conflicting evidence is surfaced.
- A rule may return match, no-match, abstain or evaluation-error.
- Confidence/uncertainty is distinct from policy permission.
- Rule evaluation must be reproducible for the same canonical input snapshot and versions.

### 9.2 Rule-pack structure (conceptual)

A rule pack contains:
- Manifest and version.
- Supported ADES/domain schema versions.
- Engine and adapter compatibility.
- Rule definitions.
- Required fact predicates.
- Evidence freshness requirements.
- Explanation templates.
- Positive, negative, boundary and abstention fixtures.
- Provenance and review record.

Do not choose a heavyweight rules engine until task benchmarks show that the bounded implementation is insufficient.

## 10. Database fabric and adapter architecture

### 10.1 Adapter port responsibilities

A source adapter should expose typed operations such as:
- IdentifyEngine
- ValidateConnection
- InspectCapabilities
- CaptureSchemaSnapshot
- InspectQueryPlan (where supported)
- CloseConnection

The initial port must not expose arbitrary SQL execution as a generic method. Query-plan inspection must use a narrowly defined validated operation.

### 10.2 Capability matrix

Each adapter publishes a version-scoped capability profile. Capability entries distinguish:
- supported;
- unsupported;
- conditional;
- not tested;
- temporarily unavailable.

Each claim includes semantic constraints and a conformance test reference.

### 10.3 Engine curation strategy

- SQLite: M1.0 implementation target.
- PostgreSQL: first planned server adapter, gated by version/install/test decision.
- DuckDB: candidate for analytical/local workload evaluation; placement remains open until a use case and conformance scope are defined.
- Other engines: added only where a Mark I task requires them and a testable adapter contract can be maintained.

Do not commit to a fixed maximum engine count without evidence. Mark I support is a curated, tested set, not a logo list.

## 11. Workload and schema intelligence

Progressively build from read-only observations.

Capabilities may include:
- Schema topology and constraint analysis.
- Index and key metadata analysis.
- Query-plan structure and operator interpretation.
- Workload classification when measured workload data is available.
- Pattern detection across observations.
- Statistics freshness and schema drift analysis.
- Evidence-backed diagnostic recommendations.

Rules:
- A query plan is not proof of actual runtime performance.
- Estimated rows are not measured rows.
- Do not claim frequency, selectivity, speedup or bottlenecks without appropriate measurements.
- Recommendations must state assumptions and expected trade-offs.
- Source-specific semantics and version constraints travel with each observation.

## 12. Query intelligence and orchestration

Phase 06 should be staged:

1. Parse/normalise query intent or supplied query using a defined supported subset.
2. Identify referenced sources, objects and required operations.
3. Consult engine capability and semantic profiles.
4. Build a logical operation description.
5. Evaluate pushdown eligibility using tested capability claims.
6. Distinguish pushed operations from residual operations.
7. State consistency/freshness limitations.
8. Produce an explainable plan.
9. Require policy approval before execution.
10. Delegate federation execution to a selected external engine only after comparative workload testing.

No generic federation planner is built from scratch. Calcite, Trino, PostgreSQL FDW or another option remains an evidence-based decision, not a preselected dependency.

## 13. Consistency, freshness and CDC

### 13.1 Per-source contract

Every observation/report declares:
- source identity and engine version;
- observation start/end;
- isolation/snapshot semantics where known;
- schema fingerprint;
- completeness;
- freshness;
- warnings and limitations.

### 13.2 Multi-source reports

Permitted report classes may include:
- per-source current reads;
- source-native snapshots;
- CDC-derived views with declared lag;
- best-effort cross-source reports with no global snapshot guarantee.

Never imply cross-source ACID, global ordering or global snapshot isolation without proof from the selected technologies and configuration.

### 13.3 CDC/replay design gate

Before CDC implementation, specify:
- snapshot plus streaming handoff;
- source log positions/offsets;
- duplicate and replay handling;
- idempotency keys;
- ordering guarantees and partition scope;
- schema evolution;
- deletes/tombstones;
- connector failure and restart;
- lag measurement;
- retention and recovery;
- source-specific consistency contract.

CDC is not an M1.0 dependency.

## 14. Security and safety architecture

### 14.1 Security layers

- Local process and filesystem boundary.
- Source adapter permission boundary.
- Connection/secret boundary.
- Knowledge-pack integrity boundary.
- Policy decision boundary.
- Execution boundary.
- Audit/report redaction boundary.

### 14.2 R0–R3

| Class | Meaning | Mark I policy |
|---|---|---|
| R0 | Read-only observation/query | Allowed only within configured source permissions |
| R1 | Low-impact, genuinely reversible action | Candidate for later limited automation after action-specific tests and approval |
| R2 | Material impact or recovery requiring backup/restore | Explicit human approval and successful recovery drill |
| R3 | Irreversible or external side effect without reliable compensation | No autonomous execution in Mark I |

Reversibility must be demonstrated by a successful undo/recovery drill. Backup restore is not automatically equivalent to transaction rollback.

### 14.3 M1.0 security posture

- No network listener.
- No LLM runtime.
- No source writes.
- Explicit read-only SQLite connection mode.
- Narrow validated query-plan operation.
- No automatic read/write fallback.
- No secrets or row values in ordinary logs.
- Typed errors with safe diagnostics.
- Local audit chain with stated limitations.

### 14.4 Future LLM eligibility gate

LLM integration is deferred until a separate security architecture is established and reviewed. At minimum, that review must address identity, least privilege, credential isolation, sandboxing, tool allowlists, untrusted database content, prompt injection, input/output validation, policy enforcement, audit provenance, monitoring, incident response and recovery.

Even after that gate, an LLM must not become the source of truth, modify trusted knowledge autonomously, authorize operations, or bypass deterministic policy. Owner approval is required for any integration.

## 15. Deployment and operations

### 15.1 Initial deployment

- Windows x64.
- Rust native executable.
- Local CLI.
- ADES-owned SQLite metadata store.
- No mandatory service, cloud, container runtime, GPU or LLM.
- Configurable data/cache/report directories.

### 15.2 Operational requirements to detail during build

- Build profiles and reproducible build metadata.
- Dependency inventory and license review.
- CI compile/test/lint/format gates.
- Installer/package strategy.
- Upgrade and migration strategy for ADES metadata.
- Backup/restore procedure for ADES-owned state.
- Structured logging and redaction.
- Crash-safe writes and atomic knowledge activation.
- Resource measurement under representative workloads.

Do not invent performance SLOs before representative benchmark data exists.

## 16. Evaluation architecture

ADES must demonstrate expert value against controls, not merely produce metadata.

### 16.1 Task taxonomy

Build a curated task corpus across:
- source/engine identification;
- schema and constraint interpretation;
- capability/semantic compatibility;
- evidence freshness and schema drift;
- deterministic diagnosis;
- query-plan interpretation;
- workload classification when measured inputs exist;
- safe recommendation and abstention;
- multi-source consistency and semantic equivalence in later milestones.

### 16.2 Evaluation controls

Compare applicable tasks against:
1. Native database inspection.
2. Hand-written deterministic runbook.
3. Metadata-only control (same observations without expert rules).
4. Existing database advisor/planner where relevant.
5. ADES knowledge-and-reasoning workflow.

### 16.3 Metrics

- Correctness and completeness.
- False-positive and false-negative rates.
- Abstention precision and coverage.
- Evidence completeness, provenance and freshness correctness.
- Explanation trace completeness.
- Semantic-equivalence pass rate.
- Reproducibility across repeated runs.
- Runtime, memory and storage overhead.
- Audit completeness.
- Unauthorized operation attempts blocked.
- Recovery/undo success for later action classes.

Gold labels, task definitions, corpus version, rule-pack version, engine version, data snapshot, commands and evaluator method must be recorded. Thresholds remain provisional until representative measurements and owner approval.

## 17. Mark I implementation increments

| Increment | Main capabilities | Required gate |
|---|---|---|
| M1.0 | SQLite read-only inspection, minimal knowledge/evidence, deterministic rules, findings, audit | End-to-end reproducible expert slice |
| M1.1 | PostgreSQL read-only adapter, cross-engine capability comparison | Adapter conformance and version/install gate |
| M1.2 | Freshness, schema drift, expanded rule packs | Invalidation and regression corpus |
| M1.3 | Read-only workload observations and query-plan analysis | Representative workload and measurement protocol |
| M1.4 | Federation/planner evaluation and bounded prototype if justified | Semantic-equivalence and consistency tests |
| M1.5 | Advisory query/workload recommendations | Baseline comparison and calibrated evidence |
| M1.6 | Action governance, isolated recovery/undo drills | Security and recovery gate |
| M1.7 | Limited R1 actuation only if justified | Explicit owner authorization and action-specific verification |

These are planned increments, not unconditional commitments. Workstreams may be designed in parallel, but implementation must respect shared contracts and dependency gates.

## 18. Initial decision register for Blueprint 1.0

| ID | Decision | Current status |
|---|---|---|
| ADR-001 | Rust modular monolith | Existing baseline decision |
| ADR-002 | CLI-first, text/JSON reports | Existing baseline decision |
| ADR-003 | SQLite ADES-owned metadata store for M1.0 | Existing baseline decision |
| ADR-004 | Adapter boundary; SQLite first, PostgreSQL planned | Existing baseline decision |
| ADR-005 | Deterministic versioned rules and separate policy | Existing baseline decision |
| ADR-006 | No home-grown generic federation engine | Existing baseline decision |
| ADR-007 | Per-source consistency; no cross-source ACID claim | Existing baseline decision |
| ADR-008 | Advisory/read-only first; R0–R3; no M1.0 writes | Existing baseline decision |
| ADR-009 | No LLM runtime in M1.0; future integration deferred until stronger security system and explicit owner approval | Updated owner direction to be recorded in formal ADR |
| ADR-010 | Mark I is one integrated architecture spanning Phases 01–06 | Proposed by this blueprint |
| ADR-011 | Knowledge/evidence/deterministic reasoning are the initial intelligence foundation | Proposed and consistent with owner direction |
| ADR-012 | Parallel phase design allowed; implementation concurrency constrained by contract ownership | Proposed development governance |

## 19. Workstream plan

| Workstream | Scope | Parallelism rule |
|---|---|---|
| WS-A Architecture and contracts | System context, domain contracts, dependency rules, ADRs | Single architecture owner |
| WS-B Fabric | Adapter port and SQLite/PostgreSQL design | Must consume approved domain/port contracts |
| WS-C Knowledge/evidence | Ontology, evidence lifecycle, persistence and versioning | Must consume approved domain contracts |
| WS-D Reasoning | Rule model, evaluation semantics, abstention and explanation | Must consume fact/evidence contracts |
| WS-E Workload/schema | Observation models, diagnostic task taxonomy | Design can proceed; implementation waits for evidence contracts |
| WS-F Query/orchestration | Query-plan models, capability semantics, planner evaluation | Design can proceed; execution waits for policy and adapter contracts |
| WS-G Security/evaluation | Threat model, policy tests, gold corpus, evaluation harness | Cross-cutting review; no bypass of core contracts |

One agent owns a shared file or contract at a time. Other agents submit proposals or review patches; they do not concurrently edit the same files.

## 20. Immediate architecture work sequence

1. Reconcile this blueprint with the restored Phase 01 baseline and audit records.
2. Confirm the target workspace/crate boundaries and dependency rules.
3. Finalise the domain glossary and core type contracts.
4. Finalise adapter port contract and SQLite conformance cases.
5. Finalise knowledge/evidence schema and version lifecycle.
6. Finalise deterministic rule evaluation and abstention contract.
7. Finalise policy/action request boundary and M1.0 read-only enforcement design.
8. Define evaluation task taxonomy, fixtures and metadata-only control.
9. Review workload/schema and query-intelligence interfaces against shared contracts.
10. Run independent architecture review.
11. Record owner decisions and update the closure register.
12. Begin implementation of stable foundation components and the M1.0 vertical slice.

## 21. Open decisions — do not guess

- Exact curated engine list and support/version matrix.
- PostgreSQL version and installation/test environment.
- DuckDB role and milestone.
- Federation engine selection and workload corpus.
- Full capability ontology and conformance suite.
- Rule-pack format and longer-term reasoning formalism.
- Knowledge ownership, signing and key management.
- Secret storage and rotation for authenticated server sources.
- CDC connector and replay semantics.
- GUI timing.
- Packaging and update channel.
- Quantitative resource/performance thresholds.
- Which R1 action, if any, has sufficient value and safe recovery.
- Future LLM eligibility review and authorization.

## 22. Architecture status

This blueprint establishes a coherent proposed target for all Mark I phases and a staged route to M1.0. It does not itself grant Phase 01 approval, implementation authorization for later actuation, or approval to add an LLM.

The immediate engineering objective is to stabilise shared contracts and build the read-only knowledge/evidence/reasoning foundation while progressively detailing the later phase interfaces.

**End of ADES Mark I Architecture Blueprint 1.0 — Working Draft**
