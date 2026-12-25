# OriginLab — ADES Mark I, Phase 01
## Requirements & System Architecture

**Creation:** 001 — Autonomous Database Expert System (ADES)  
**Phase:** Mark I / 01 — Requirements & System Architecture  
**Status:** Architecture baseline prepared; requirements are proposed for controlled approval  
**Deployment target:** Local-first, Windows, single host  
**Primary implementation language:** Rust  
**Initial application shape:** Modular monolith / one executable  
**Initial operational mode:** Read-only inspection and advisory reasoning

---

# 1. Purpose and Phase 01 outcome

The Mark I roadmap defines Phase 01 as **Requirements & System Architecture**: define functional requirements, constraints and the high-level architecture.

This document turns the Phase 00 research conclusion into a coherent system blueprint for the whole Mark I, while separating the complete Mark I destination from the first deliverable, M1.0.

Phase 01 is successful when the project has:

1. a bounded and testable Mark I product definition;
2. functional and non-functional requirements with stable identifiers;
3. explicit operating, data, safety and consistency constraints;
4. a high-level architecture and component responsibilities;
5. defined data contracts and boundaries between components;
6. a staged implementation map from M1.0 through the remaining Mark I capabilities;
7. acceptance gates that prevent premature claims of federation, expertise or autonomy.

**Important distinction:** This is a design baseline. It does not mean the repository has been implemented or that every later Mark I capability is already validated.

# 2. Product definition

## 2.1 ADES in one sentence

ADES is a local-first, knowledge-driven database expert system that inspects heterogeneous database technologies, represents their capabilities and operational semantics, reasons over evidence and workload requirements, and produces explainable, policy-constrained database recommendations and execution plans.

## 2.2 What ADES is

- An expert system whose conclusions are supported by explicit knowledge, observed facts and traceable reasoning.
- A database technology intelligence layer that understands differences between supported engines instead of assuming one universal SQL/database model.
- A coordinator that can eventually use existing database and federation technologies rather than replacing them unnecessarily.
- A system that distinguishes facts, assumptions, inferred conclusions, recommendations and permitted actions.
- A local-first application that can operate without a mandatory cloud service.

## 2.3 What ADES is not

- Not merely a SQL chatbot or natural-language-to-SQL wrapper.
- Not a database engine intended to replace PostgreSQL, SQLite or other source systems.
- Not a generic federation engine built from scratch.
- Not an LLM with unrestricted database credentials.
- Not a cross-database ACID transaction manager.
- Not an unrestricted self-modifying or self-administering system.

## 2.4 Mark I product objective

Mark I — **Smart Database** — should deliver a functioning expert database system capable of:

- understanding a curated set of heterogeneous database technologies;
- collecting and normalising source metadata and capability information;
- maintaining a versioned knowledge base and evidence catalogue;
- reasoning about database structure, capabilities and workload requirements;
- identifying query and schema observations with appropriate caveats;
- producing explainable recommendations and bounded execution plans;
- coordinating only those operations allowed by the current safety and approval policy.

Mark I does not need to support every database engine or every database operation. It must demonstrate genuine, measurable expert value on a defined set of tasks.

# 3. Users, operating context and trust boundaries

## 3.1 Primary actor

**Database operator / ADES owner** — configures local sources, requests inspections, reviews diagnoses, accepts or rejects recommendations and authorises any later controlled action.

## 3.2 System actors

- **ADES runtime:** local application and internal services.
- **Source database:** an independently managed database that ADES inspects or, in later milestones, queries through a controlled adapter.
- **Knowledge store:** ADES-owned metadata, rules, capability profiles, observations and findings.
- **Optional external execution technology:** a selected federation/planning engine integrated through an adapter if evidence justifies it.

## 3.3 Trust boundaries

1. The inspected database is an external source of truth; ADES must not assume it is correct, current or harmless.
2. Source adapters are the only components permitted to communicate with database engines.
3. The reasoning subsystem may propose findings and recommendations but cannot directly execute source operations.
4. The policy/action boundary decides whether an operation is allowed; the reasoning system cannot bypass it.
5. The local knowledge store is ADES-owned state and must remain separate from source database files and schemas.
6. External LLMs, cloud APIs and network listeners are not required for Mark I operation.

# 4. Scope boundaries

## 4.1 Whole Mark I scope

| Capability | Mark I target | Notes |
|---|---|---|
| Local-first execution | Included | Single Windows host initially. |
| Heterogeneous database adapters | Included, curated | Add sources incrementally; no universal support promise. |
| Database capability profiles | Included | Engine/version/feature/semantic constraints. |
| Metadata and evidence catalogue | Included | Provenance, timestamps, freshness and versioning. |
| Deterministic expert reasoning | Included | Explainable and testable. |
| Workload and schema intelligence | Included progressively | Start with read-only observations. |
| Query intelligence | Included progressively | Plan analysis and bounded orchestration. |
| Existing federation/planning integration | Conditional | Select only after comparative validation. |
| Advisory recommendations | Included | Abstention required when evidence is insufficient. |
| Controlled actions | Limited and gated | Not part of M1.0; action-specific approval and drills required. |
| Cross-source ACID | Excluded | No global atomicity/isolation claim. |
| Universal semantic unification | Excluded | Support only tested semantics for selected adapters. |
| Fully autonomous administration | Excluded from Mark I baseline | Any later actuation is narrowly bounded. |
| Self-evolving architecture | Mark II/III | Mark I does not modify its own source code or architecture. |

## 4.2 M1.0 scope — first implementation slice

M1.0 implements:

**Read-only SQLite inspection → normalised facts → deterministic diagnosis → explainable finding → provenance and audit record.**

Included:

- Rust command-line application;
- SQLite read-only source adapter;
- schema, key, foreign-key and index metadata discovery;
- first deterministic diagnostic rule pack;
- query-plan observation using SQLite `EXPLAIN QUERY PLAN` for a validated read-only query;
- ADES-owned local metadata store;
- versioned rule packs, findings, evidence and hash-linked audit entries;
- text and JSON reports;
- explicit abstention when evidence does not justify a conclusion.

Excluded from M1.0:

- PostgreSQL server installation or adapter;
- DuckDB, Neo4j, Redis or other database installation;
- Calcite, Trino or other federation engine integration;
- CDC and continuous workload telemetry;
- Rete, Drools, CLIPS or an LLM runtime;
- source database writes, index creation/drop or schema changes;
- GUI, cloud, microservices, Docker and WSL.

M1.0 is a vertical slice to validate the expert-system foundation. It is not the complete Mark I product.

# 5. Functional requirements

Priority labels: **M** = mandatory for Mark I; **M1** = mandatory for M1.0; **L** = later Mark I milestone; **D** = deferred beyond Mark I unless separately approved.

## 5.1 Source management and discovery

| ID | Requirement | Priority |
|---|---|---|
| FR-SRC-001 | Register a database source with a stable source identifier and non-secret connection reference. | M |
| FR-SRC-002 | Identify engine family, engine version and adapter version for each source. | M1 |
| FR-SRC-003 | Open SQLite source databases explicitly read-only for M1.0 inspection. | M1 |
| FR-SRC-004 | Enumerate supported schema metadata: objects, columns, keys, foreign keys and indexes. | M1 |
| FR-SRC-005 | Capture schema version/fingerprint and observation timestamp. | M1 |
| FR-SRC-006 | Provide a common adapter contract for later engine integrations without implementing generic federation. | M1 |
| FR-SRC-007 | Support PostgreSQL as the first planned server-database adapter, subject to a separate test/install gate. | L |
| FR-SRC-008 | Report unsupported source features explicitly rather than silently approximating them. | M |

## 5.2 Knowledge and evidence

| ID | Requirement | Priority |
|---|---|---|
| FR-KB-001 | Maintain versioned engine capability profiles. | M |
| FR-KB-002 | Store facts with source, adapter, version, observation time and provenance. | M1 |
| FR-KB-003 | Distinguish observed facts from inferred conclusions and recommendations. | M1 |
| FR-KB-004 | Track evidence freshness and schema/version compatibility. | M1 |
| FR-KB-005 | Invalidate or mark schema-derived knowledge stale when the source fingerprint changes. | M1 |
| FR-KB-006 | Version rule packs and preserve the exact rule-pack version used for each finding. | M1 |
| FR-KB-007 | Keep ADES-owned metadata outside inspected source databases. | M1 |
| FR-KB-008 | Support future signed knowledge-pack distribution; signing/key management is not required in M1.0. | L |

## 5.3 Expert reasoning and diagnosis

| ID | Requirement | Priority |
|---|---|---|
| FR-EXP-001 | Evaluate explicit, deterministic rules against normalised facts. | M1 |
| FR-EXP-002 | Emit a finding only when all mandatory preconditions and evidence requirements are met. | M1 |
| FR-EXP-003 | Abstain with a machine-readable reason when evidence is missing, stale, conflicting or unsupported. | M1 |
| FR-EXP-004 | Explain each finding with matched conditions, evidence identifiers and rule identifiers. | M1 |
| FR-EXP-005 | Support engine-specific rules without pretending all engines share identical semantics. | M |
| FR-EXP-006 | Keep uncertainty/confidence separate from deterministic policy approval. | M |
| FR-EXP-007 | Add probabilistic/Bayesian reasoning only when a concrete diagnosis task and evaluation corpus justify it. | L |
| FR-EXP-008 | Support a bounded rule/decision language that can be reviewed, versioned and tested. | M |

## 5.4 Workload and schema intelligence

| ID | Requirement | Priority |
|---|---|---|
| FR-WRK-001 | Observe schema properties and relevant database metadata without mutating the source. | M1 |
| FR-WRK-002 | Report query-plan observations separately from performance conclusions. | M1 |
| FR-WRK-003 | Avoid inferring workload frequency, selectivity or speedup without measurements. | M1 |
| FR-WRK-004 | Later collect explicitly authorised workload statistics with source-specific freshness contracts. | L |
| FR-WRK-005 | Correlate schema and workload evidence only when timestamps and versions are compatible. | L |

## 5.5 Query intelligence and orchestration

| ID | Requirement | Priority |
|---|---|---|
| FR-QRY-001 | Analyse query plans using source-native explain facilities where supported. | M1 |
| FR-QRY-002 | Represent source-specific pushdown capabilities as tested adapter contracts, not unqualified booleans. | L |
| FR-QRY-003 | Identify pushed and residual operations when a federation integration supports them. | L |
| FR-QRY-004 | Verify semantic equivalence for supported pushdown operations, including collation, null ordering and type coercion. | L |
| FR-QRY-005 | Delegate federation execution to an existing engine when one is selected; do not build a generic planner from scratch. | L |
| FR-QRY-006 | Explain orchestration decisions and fallback reasons. | L |
| FR-QRY-007 | Make no cross-source ACID, snapshot or isolation guarantees unless a selected technology demonstrably provides them. | M |

## 5.6 Policy, action and governance

| ID | Requirement | Priority |
|---|---|---|
| FR-POL-001 | Separate diagnosis/recommendation from permission to execute an action. | M1 |
| FR-POL-002 | Classify operations as R0–R3 by reversibility, impact and external side effects. | M1 |
| FR-POL-003 | Permit only read-only R0 operations in M1.0. | M1 |
| FR-POL-004 | Require a tested undo/recovery procedure before any R1 action can be automated. | M |
| FR-POL-005 | Require explicit approval and recovery drill for R2 actions. | M |
| FR-POL-006 | Prohibit autonomous R3 operations in the Mark I baseline. | M |
| FR-POL-007 | Enforce policy in code at the action boundary, not in prompts or documentation alone. | M |
| FR-POL-008 | Record the requested intent, decision, policy result and outcome for every later action. | M |

## 5.7 Reporting and audit

| ID | Requirement | Priority |
|---|---|---|
| FR-AUD-001 | Provide human-readable findings and versioned JSON output. | M1 |
| FR-AUD-002 | Record source, schema fingerprint, rule-pack version, evidence and observation time. | M1 |
| FR-AUD-003 | Maintain a hash-linked audit sequence for M1.0. | M1 |
| FR-AUD-004 | Detect modified, missing or reordered audit records during verification. | M1 |
| FR-AUD-005 | Explain that local hash chaining is tamper-evident, not protection against a privileged administrator replacing the entire store. | M1 |
| FR-AUD-006 | Support future export/anchoring of audit evidence outside the local host. | D |

# 6. Non-functional requirements

| ID | Requirement | Design implication |
|---|---|---|
| NFR-LOC-001 | Core Mark I functions operate locally without mandatory cloud access. | No cloud dependency in core use cases. |
| NFR-PLT-001 | Windows x64 is the initial supported platform. | Build and test on the user's Windows/MSVC environment. |
| NFR-RES-001 | Runtime must fit a 24 GB RAM development machine alongside Windows and database processes. | Bounded memory; avoid unnecessary JVM/ML services in M1.0. |
| NFR-RES-002 | GPU is optional, not required for core database reasoning. | No CUDA/PyTorch dependency in M1.0. |
| NFR-STO-001 | Support configurable ADES data/cache locations. | Keep large datasets/build outputs off the constrained system volume when appropriate. |
| NFR-SEC-001 | Source databases are read-only by default. | Explicit driver flags and fail-closed behaviour. |
| NFR-SEC-002 | No secrets, row data or sensitive bind values in ordinary logs. | Structured redacted logging. |
| NFR-SEC-003 | No network listener in M1.0. | Local CLI process only. |
| NFR-COR-001 | Same inputs, source snapshot and rule-pack version yield deterministic findings. | Stable canonicalisation and rule evaluation. |
| NFR-EXP-001 | Every finding is explainable and traceable to evidence. | Required evidence and rule trace fields. |
| NFR-SAF-001 | Insufficient evidence produces abstention, not a guessed result. | Explicit abstention states. |
| NFR-MOD-001 | Components have explicit internal contracts. | Modular monolith with adapter boundaries. |
| NFR-VER-001 | Build, rules and output schemas are versioned. | Version metadata and compatibility checks. |
| NFR-TEST-001 | Every diagnostic rule has deterministic fixtures and negative/abstention tests. | Golden and integration tests. |
| NFR-OBS-001 | Failures identify source, stage and safe remediation without exposing secrets. | Typed error model and structured diagnostics. |

No production latency or throughput SLO is assigned in Phase 01. Baselines must be measured on representative workloads before numerical SLOs are adopted.

# 7. System context and high-level architecture

## 7.1 Logical architecture

```mermaid
flowchart TB
    OP[Database Operator]
    CLI[Local CLI / later local UI]
    APP[Application Use-Case Layer]
    DOMAIN[ADES Domain Core]
    ADAPT[Source Adapter Boundary]
    SQLITE[SQLite Adapter]
    PG[Future PostgreSQL Adapter]
    OTHER[Future Curated Adapters]
    KB[Knowledge & Evidence Store]
    REASON[Deterministic Reasoning]
    POLICY[Policy & Action Boundary]
    EXEC[Read-Only Query / Inspection Execution]
    AUDIT[Audit & Provenance]
    REPORT[Explanation & Reporting]

    OP --> CLI --> APP --> DOMAIN
    DOMAIN --> ADAPT
    ADAPT --> SQLITE
    ADAPT -. later .-> PG
    ADAPT -. later .-> OTHER
    DOMAIN <--> KB
    DOMAIN --> REASON --> POLICY
    POLICY --> EXEC
    EXEC --> ADAPT
    REASON --> AUDIT
    EXEC --> AUDIT
    AUDIT --> KB
    REASON --> REPORT
    REPORT --> CLI
```

The diagram represents logical responsibilities. It does not require separate processes or services. M1.0 is one Rust executable with internal modules.

## 7.2 Architectural layers

### Layer 1 — User interaction

- M1.0: CLI commands and text/JSON output.
- Later Mark I: an optional local interface may call the same application use cases.
- UI must not contain database logic or bypass application/policy services.

### Layer 2 — Application services

Coordinates use cases such as `inspect_source`, `evaluate_rules`, `explain_finding`, `list_rules` and later `analyse_workload` or `plan_query`.

### Layer 3 — Domain core

Owns stable types and invariants:

- SourceDescriptor
- EngineIdentity
- SchemaSnapshot
- CapabilityProfile
- Observation
- Fact
- EvidenceReference
- RuleDefinition
- Finding
- Recommendation
- ActionClass / ActionProposal
- ConsistencyStatement

The domain layer must not depend on a specific database driver or CLI framework.

### Layer 4 — Source adapters

Each adapter is responsible for engine-specific discovery and semantics. An adapter must declare:

- engine/version compatibility;
- supported metadata discovery;
- supported query-plan inspection;
- read/write capability of each operation;
- semantic caveats and unsupported features;
- observation completeness and freshness limits.

M1.0 contains SQLite only. PostgreSQL is the first planned server adapter, not part of the first build.

### Layer 5 — Knowledge and evidence

Stores ADES-owned metadata, versioned rules, source snapshots, facts, findings and audit records. It must not copy source table contents by default.

### Layer 6 — Reasoning and policy

Reasoning produces findings and recommendations. Policy independently decides whether an operation is permitted. M1.0 policy permits read-only operations only.

### Layer 7 — Execution and orchestration

M1.0 executes safe metadata inspection and validated `EXPLAIN QUERY PLAN` operations. Later phases may integrate a federation/planning engine. Any future action execution must pass through the policy boundary.

### Layer 8 — Explanation, audit and observability

Every finding and action decision must be reproducible from stored rule/version/evidence references to the degree source data remains available. Audit records must not imply stronger tamper resistance than the local hash chain provides.

## 7.3 Control plane and data plane

- **Control plane:** source registration, capability knowledge, rules, policy, approvals, audit and configuration.
- **Data plane:** source-native inspection, query-plan retrieval and later permitted query execution.

The control plane must not silently mutate the data plane. Source operations are mediated by adapters and policy.

# 8. Core domain contracts

These are conceptual contracts; exact Rust structs are to be finalised during implementation without weakening the semantics.

## 8.1 Source descriptor

- stable source ID;
- engine family and engine version;
- adapter ID and version;
- safe connection reference (not a password or raw secret);
- source location label with path redaction by default;
- configured permission mode;
- registered/last-observed timestamps.

## 8.2 Observation snapshot

- snapshot ID and source ID;
- observation start/end timestamps;
- engine and adapter versions;
- schema version/fingerprint;
- completeness state;
- read consistency/freshness statement;
- evidence references;
- warnings and unsupported features.

## 8.3 Capability profile

A capability must not be represented only as a boolean where semantics matter. It should record:

- operation/predicate class;
- supported/unsupported/conditional status;
- engine and version range;
- relevant type/collation/null/precision conditions;
- prerequisites such as index, statistics or configuration where known;
- validation test ID and last validation time;
- source of the capability claim (official documentation, runtime probe or experiment).

For a small curated adapter set, use explicit per-adapter contracts and allowlists. Do not implement a general capability-negotiation protocol in M1.0.

## 8.4 Fact and evidence

A fact is a normalised statement derived from one or more observations. Evidence must retain:

- evidence ID;
- source snapshot ID;
- observation path/query/metadata key (not raw sensitive values);
- observed time;
- schema/version context;
- derivation method;
- completeness/freshness state.

Facts must be invalidated or marked stale when their dependencies change.

## 8.5 Finding

A finding contains:

- stable finding ID;
- rule ID and rule-pack version;
- severity/category;
- statement;
- matched conditions;
- supporting and contradicting evidence IDs;
- confidence category and freshness status;
- limitations and abstention state;
- advisory recommendation, if justified;
- creation timestamp and schema fingerprint.

## 8.6 Action proposal

An action proposal is not an executed action. It contains:

- action ID/type;
- intended effect;
- source and target scope;
- action class R0–R3;
- preconditions and policy result;
- expected observation after execution;
- tested undo/recovery procedure reference, if applicable;
- approval requirement;
- expiry/cooldown and idempotency key where relevant.

M1.0 may report that a proposed action is prohibited; it must not provide an execution endpoint for writes.

# 9. Consistency, freshness and recovery contracts

## 9.1 M1.0

- Each SQLite inspection is a time-bounded observation of one source.
- Schema fingerprints identify whether schema-derived facts remain current.
- ADES must not describe a cross-source snapshot because M1.0 has no federation.
- If a database is locked, changing, inaccessible or uses an unsupported journal scenario, ADES fails closed and reports the limitation.
- Source database data is not copied into ADES's knowledge store.

## 9.2 Future multi-source Mark I

Every query/report class must declare its consistency contract, for example:

- source-current read under the engine's documented isolation semantics;
- snapshot observed at a recorded point;
- CDC-derived view with a measured/declared lag bound;
- best-effort cross-source report with no global snapshot guarantee.

Never imply cross-source ACID, global ordering or global snapshot isolation unless the selected execution system and source configuration actually guarantee it.

CDC-derived facts must include source log position/offset where available, observation timestamp, connector version, snapshot/streaming state and lag/freshness. Consumers must handle duplicate/replayed events idempotently.

## 9.3 Knowledge-base integrity

- Rule packs are versioned and validated before activation.
- A knowledge/rule update is atomic from the running application's perspective.
- Findings retain the exact knowledge/rule versions used.
- M1.0 audit chaining is tamper-evident, not tamper-proof.
- Signing and external anchoring are later security milestones.

# 10. Security and safety architecture

## 10.1 Default-deny source access

- Read-only is the default source permission.
- Source adapters use native read-only options where supported.
- User-supplied query-plan analysis must use a read-only authorizer or equivalent statement validation.
- No automatic fallback from read-only to read/write is permitted.
- Unsupported safety semantics must result in a refusal/abstention.

## 10.2 Action classification

| Class | Definition | Policy |
|---|---|---|
| R0 | Read-only observation/query | Permitted within configured source permissions. |
| R1 | Low-impact and genuinely reversible, with a tested undo | Candidate for later bounded automation after an action-specific gate. |
| R2 | Recovery requires backup/restore or may cause bounded service/data impact | Explicit human approval and successful recovery drill required. |
| R3 | Irreversible or external side effect without reliable compensation | Prohibited from autonomous execution in Mark I baseline. |

The label “reversible” is earned only after an undo drill succeeds. A backup restore is recovery, not necessarily rollback of one action.

## 10.3 Threats considered in the baseline

- malicious or malformed database files;
- malicious schema identifiers and query strings;
- compromised or stale knowledge/rule packs;
- overbroad database credentials;
- accidental write execution;
- audit omission or tampering;
- stale metadata after schema/engine changes;
- sensitive row/value leakage through logs or reports;
- untrusted LLM output in later milestones.

M1.0 mitigates the highest-priority threats through read-only handles, query validation, adapter isolation, minimal permissions, evidence provenance, typed errors and no network/LLM path.

# 11. Deployment and resource architecture

## 11.1 Target machine baseline

Verified Kilo reconnaissance:

- AMD Ryzen 7 7435HS, 8 cores / 16 threads;
- 24 GB installed RAM (about 23.69 GiB visible to Windows);
- NVIDIA RTX 4050 Laptop GPU, 6 GB VRAM;
- 512 GB NVMe SSD, with C: and D: partitions;
- additional internal HDD reported by the user as 500 GB total with approximately 250 GB free; drive letter and performance not yet verified;
- Windows 11 Home Single Language, build 26300 / 26H2 according to Kilo's report;
- Rust/Cargo, Python, Node and Git available;
- no PostgreSQL, DuckDB, Java, Docker or configured WSL at reconnaissance time.

## 11.2 Resource strategy

- No GPU is required for Mark I's deterministic database reasoning foundation.
- Keep the M1.0 runtime lightweight; avoid a Java runtime, local LLM and multiple database servers in the initial build.
- Use NVMe for active builds and latency-sensitive database tests.
- Use the internal HDD for bulk archives, long-term datasets and backup copies after confirming its drive letter and health.
- Do not treat storage capacity as a major system constraint now that the additional HDD is accounted for; continue monitoring C: free space.
- Measure RAM and disk use during real multi-engine tests before setting resource SLOs.

# 12. Technology baseline and decision records

## ADR-001 — Application architecture

**Decision:** Rust modular monolith, single executable for the initial system.  
**Reason:** Strong typed domain boundaries, local native execution and existing Rust/MSVC toolchain.  
**Revisit when:** A measured need for separate processes, plugins or service isolation exists.

## ADR-002 — Initial user interface

**Decision:** CLI first; reports in text and versioned JSON.  
**Reason:** Allows the knowledge/reasoning core to be validated before UI complexity.  
**Revisit when:** Core use cases and result schema stabilise.

## ADR-003 — Local ADES metadata store

**Decision:** SQLite for ADES-owned local metadata in M1.0.  
**Reason:** Embedded, local, low operational burden and already available for immediate experimentation.  
**Constraint:** The inspected source database remains separate and read-only.

## ADR-004 — Source integration

**Decision:** Adapter boundary with SQLite first; PostgreSQL planned as first server database.  
**Reason:** Engine semantics must remain explicit; avoid speculative universal abstraction.  
**Revisit when:** Candidate engines and workloads are selected for the next adapter milestone.

## ADR-005 — Reasoning and policy

**Decision:** Deterministic, versioned decision/rule logic for M1.0; separate policy enforcement.  
**Reason:** Reproducibility, explainability and safe abstention. No Rete/Drools/CLIPS/LLM dependency until a task benchmark justifies one.

## ADR-006 — Federation

**Decision:** Do not build a generic federation engine. Integrate a proven planner/execution engine if a later requirement justifies it.  
**Reason:** Existing systems already provide federation; ADES's candidate value is source-aware knowledge, semantic constraints and explainable decisions.  
**Open choice:** Calcite vs Trino vs PostgreSQL FDW remains deferred pending a concrete source/query workload.

## ADR-007 — Consistency

**Decision:** Per-source consistency and freshness contracts; no cross-source ACID claim.  
**Reason:** Source engines and CDC mechanisms have different guarantees.

## ADR-008 — Autonomy

**Decision:** Advisory/read-only first. Classify actions R0–R3; automate no write action in M1.0.  
**Reason:** Undo/recovery is action-specific and must be tested before actuation.

## ADR-009 — LLM usage

**Decision:** No LLM authority or mandatory LLM dependency in M1.0.  
**Reason:** Core conclusions must be derivable from explicit evidence and deterministic rules. A later LLM may assist language interpretation or explanation but cannot bypass policy or invent evidence.

# 13. Mark I implementation roadmap and phase gates

| Roadmap phase | Name | Output / exit gate |
|---|---|---|
| 00 | Research & Feasibility | Evidence-backed feasibility assessment and bounded scope. Completed with conditional/bounded pass. |
| 01 | Requirements & System Architecture | Approved requirements, boundaries, logical architecture, contracts and ADRs. This document is the proposed baseline. |
| 02 | Heterogeneous Database Fabric | Source registry, adapter contracts and curated engine connections; prove engine-specific discovery and safe access. |
| 03 | Knowledge Base & Database Intelligence | Capability profiles, metadata catalogue, fact/evidence provenance, versioning and freshness. |
| 04 | Expert Reasoning & Inference Engine | Deterministic diagnosis, constraints, explanation traces, abstention and evaluation corpus. |
| 05 | Workload & Schema Intelligence | Read-only workload/schema observations, pattern detection, resource context and calibrated recommendations. |
| 06 | Query Intelligence & Execution Orchestration | Bounded plan analysis, source-aware execution decisions, pushdown/residual accounting and approved orchestration. |

### M1.0 placement

M1.0 is the first end-to-end engineering slice spanning the minimum portions of Phases 02–04 needed to prove the system: SQLite read-only adapter, minimal knowledge/evidence model, deterministic rules, explainable findings and audit. It does not complete those whole roadmap phases.

### Suggested later Mark I increments

- **M1.0:** SQLite read-only knowledge/reasoning foundation.
- **M1.1:** PostgreSQL read-only adapter and cross-engine capability profile comparison.
- **M1.2:** Evidence freshness, schema drift handling and more diagnostic rule packs.
- **M1.3:** Read-only workload observation and query-plan analysis for selected workloads.
- **M1.4:** Federation/planner integration evaluation and bounded prototype, if justified.
- **M1.5:** Advisory query/workload recommendations with baseline comparisons.
- **M1.6:** Action safety framework and isolated undo/recovery drills; no automation until gates pass.
- **M1.7:** Limited R1 actuation only if evidence, testing and explicit approval justify it.

These increments are planning targets, not promises that each feature will be implemented regardless of findings.

# 14. Evaluation strategy

ADES must be evaluated against relevant baselines, not only against its own previous version.

For each expert task, compare where applicable:

1. native database inspection / no ADES;
2. hand-written deterministic runbook;
3. existing database advisor or semantic/federation engine;
4. ADES knowledge-and-reasoning workflow;
5. an LLM-assisted baseline only if it can be evaluated safely and fairly.

Measure:

- diagnostic correctness;
- false-positive and false-negative rates;
- abstention precision and coverage;
- evidence completeness and freshness correctness;
- explanation trace completeness;
- consistency/semantic-equivalence test pass rate;
- runtime and memory overhead;
- audit completeness;
- time-to-undo and undo success rate for later actions.

Do not claim ADES is novel or superior until a defined task shows a measurable advantage.

# 15. Phase 01 acceptance criteria

Phase 01 can be marked complete when:

- [x] Mark I purpose and non-goals are explicitly stated.
- [x] Phase 00 research findings are translated into bounded design constraints.
- [x] M1.0 is distinguished from the full Mark I destination.
- [x] Functional requirements have stable identifiers and priorities.
- [x] Non-functional requirements cover local-first operation, security, explainability, determinism and resource limits.
- [x] Logical components and trust boundaries are defined.
- [x] Core domain contracts are specified.
- [x] Consistency, freshness and recovery expectations are stated.
- [x] Action safety classes and M1.0 read-only restriction are defined.
- [x] Architecture decisions and deferred choices are recorded.
- [x] Mark I phases have output gates.
- [ ] User reviews and accepts the Phase 01 baseline.

**Phase 01 decision:** The architecture baseline is prepared. User approval is required before treating the requirements and architecture as locked. Once accepted, proceed to Phase 02 planning while M1.0 implementation proceeds under its separate build specification.

# 16. Open decisions intentionally not guessed

1. Exact list and maximum number of supported database engines by Mark I release.
2. Which federation/planning engine, if any, is selected after a representative workload test.
3. Whether a local GUI is needed during Mark I or CLI/report output is sufficient.
4. Exact PostgreSQL version and installation method for the first server adapter test.
5. Secret storage mechanism for saved database credentials if/when authenticated server connections are added.
6. Exact HDD drive letter, performance and health; capacity is reported by the user but not independently measured.
7. Numeric performance and resource SLOs, which require representative repeated benchmarks.
8. Whether a rule engine, Datalog implementation or hand-authored decision tables are best beyond the M1.0 bounded rule set.
9. Which R1 operation, if any, is safe and valuable enough for limited Mark I automation.

# 17. Research and project records used

- `ADES_PHASE_00_FINAL_DECISIONS.md`
- `ADES_MARK_I_M1_0_BUILD_SPEC.md`
- `KILO_M1_0_IMPLEMENTATION_TASK.md`
- `TASK-001-LOCAL-MACHINE-RECONNAISSANCE.md`
- `TASK-001-EXPERIMENT-VERIFICATION.md`
- Perplexity: ADES Phase 00 Primary Research Report.
- Perplexity: Supplementary Technical Research Report.
- Perplexity: Final targeted verification findings for RS-03/04/05/06 and RS-01/02.
- DeepSeek: ADES Phase 00 Independent Technical Review.
- Mark I roadmap PDF, page 1: Phase 01 — Requirements & System Architecture.

---

**End of Phase 01 architecture baseline.**
