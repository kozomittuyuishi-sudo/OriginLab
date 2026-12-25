# ADES Mark I Data and Knowledge Architecture

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System)  
**Document:** Data, knowledge/evidence, contract, consistency, audit, and reporting architecture  
**Version:** 1.0 — proposed architecture  
**Date:** 2026-12-25  
**Status:** Proposed for architecture review and owner approval. Phase 01 is not approved; M1.0 implementation is not authorized; no implementation or source writes are performed.

**Scope:** ADES-owned data, knowledge/evidence model, shared contracts C-01–C-10, versioning/integrity, consistency/freshness/CDC, audit/report manifests, privacy/retention, and data lifecycle across Phases 01–06.

**Owner direction incorporated:** Knowledge-, evidence-, and deterministic-rule-driven intelligence first. No LLM runtime until a stronger security system is established and the owner separately authorizes LLM integration. No LLM-generated content may enter the trusted knowledge base without independent validation and approval.

**Restrictions observed:** No source database writes, speculative federation, LLM runtime, installations, system changes, broad implementation, deletion/overwrite of historical records, or declaration that Phase 01 is approved.

---

## 1. Data architecture principles

1. **Sources are external and untrusted.** Adapters observe; they do not authorize findings or mutate ADES knowledge.
2. **ADES-owned state is separate from inspected source data.** ADES uses its own metadata store; source data is not copied into ADES by default.
3. **Evidence before fact.** Facts reference evidence; provenance is never erased.
4. **Version and freeze what matters.** Snapshots, capability profiles, rule packs, knowledge packs, findings, reports, and audit events carry exact versions.
5. **No silent rewrite.** Re-evaluation creates new versions; history remains available.
6. **Default deny / fail closed.** Missing, stale, incompatible, or ambiguous data cannot silently satisfy a rule or authorization.
7. **No invented consistency.** Every observation/report states actual consistency/freshness/limitations.
8. **Privacy-safe by default.** Avoid row values, secrets, and sensitive bind values; use locators/hashes/privacy-safe references where possible.
9. **No speculative federation.** Cross-source coordination is a future, gated design; CDC/replay is not an M1.0 dependency.
10. **Contract-first.** C-01–C-10 are the shared data/knowledge boundary; serialization/DTO details are anti-corruption concerns.

---

## 2. ADES-owned data stores

M1.0 uses an ADES-owned SQLite metadata store, separate from inspected source data. Later implementations may use another local store, but the boundaries remain.

| Store / area | Purpose | Sensitivity / notes |
|---|---|---|
| Source registry | SourceDescriptor, Engine/Adapter identity, permission mode, safe connection reference, registration/last-observed | Non-secret references only; credential storage deferred |
| Snapshots | ObservationSnapshot, schema fingerprint, completeness, consistency/freshness, evidence refs | Metadata/summary oriented; avoid raw row copies |
| Capability profiles | Capability claims/profiles with status, preconditions, caveats, test refs | Versioned; no unsupported overclaims |
| Evidence/facts | EvidenceRecord, Fact, derivation, provenance, validity/dependencies, status | Privacy-safe values/references; no secrets |
| Rule packs | RuleDefinition, compatibility, fixtures, provenance/review | Versioned/immutable once released; activation/rollback |
| Findings/recommendations | Finding versions, recommendation refs, abstentions, uncertainty, limitations | Evidence-linked; no recommendation without evidence |
| Audit | Append-only AuditEvent, hash chain, verification, redaction | Tamper-evident, not tamper-proof against privileged store replacement |
| Report manifests | ReportManifest, exact versions, refs, integrity/schema | Reproducibility inputs recorded |
| Evaluation data | Task corpora/gold labels/control outputs (versioned, permissioned) | Separate from production knowledge; no contamination/self-grading |

**Source data handling:** capture metadata/schema/plan observations and non-sensitive summaries. Do not copy table rows or sensitive values by default. If a future use case requires raw data, it needs an explicit, approved, access-controlled, retention-limited design. Credentials are references to a future secret store, not values in contracts/logs/reports.

**ADES-owned metadata store:** local SQLite in M1.0; schema/migrations, atomic writes, backup/restore, crash-safe writes, and integrity checks are operational requirements. The store must not become a source database or a generic data lake.

---

## 3. Knowledge categories and governance

### 3.1 Knowledge categories

1. **Engine knowledge:** product family, versions, features, documented limitations.
2. **Capability knowledge:** what an adapter/engine can do under explicit preconditions.
3. **Semantic knowledge:** type coercion, collation, null behavior, ordering, transaction/isolation semantics.
4. **Schema knowledge:** objects, columns, constraints, indexes, relationships.
5. **Workload knowledge:** observed query patterns, plans, frequency/latency metrics only when authorized/available.
6. **Diagnostic knowledge:** deterministic rules, preconditions, evidence requirements, limitations.
7. **Operational knowledge:** safe access patterns, failure modes, recovery, supported procedures.

### 3.2 Knowledge governance

- Knowledge packs are versioned and immutable once released.
- Updates are staged, validated, then atomically activated.
- Each pack declares compatibility with ADES, schema, adapter, and rule versions.
- Findings retain the exact pack versions used.
- Invalid/incompatible packs cannot activate.
- Rollback returns to a previously validated version.
- Ownership, review, provenance, and signing/key management are explicit future security workstreams; they are not silently decided here.
- No LLM-generated knowledge enters the trusted knowledge base without independent validation and approval.
- Controlled evolution only: ADES does not self-modify its own code/architecture.

---

## 4. Evidence/fact lifecycle

1. An adapter observes a source under a declared operation and consistency contract.
2. The adapter returns raw metadata/observations plus warnings/completeness.
3. Normalization validates shape, types, identifiers, and engine/version context.
4. Evidence records capture origin, observation time, derivation method, and snapshot.
5. Facts reference evidence; they do not erase provenance.
6. Rules declare required facts, compatibility constraints, and evidence conditions.
7. Findings reference exact rule-pack and knowledge versions.
8. Schema/engine changes invalidate or stale dependent facts.
9. Re-evaluation creates a new finding version; it does not silently rewrite history.

**Status semantics:** observed, derived, stale, contradicted, invalidated. Missing required facts are not false facts. Stale/incompatible evidence cannot silently satisfy a rule. Conflicting evidence is surfaced.

**Integrity/versioning:** immutable versions/epochs; atomic activation; hash-linked audit; hash chaining is tamper-evident against casual modification, not tamper-proof against a privileged actor replacing the entire store. Signing/key management is future/owner-gated. Backup/restore and recovery drills are required before relying on recovery; backup restore is not automatically transaction rollback.

---

## 5. Shared contracts C-01–C-10

Priority is stabilization order, not dependency order. C-09 is referenced by C-03/C-04 but is stabilized as a dedicated contract after the core observation/capability contracts. Exact Rust structs/serialization require schema design; these are semantic contracts.

### C-01 — SourceDescriptor

**Purpose:** Identify and configure a source without exposing credentials or implying universal capability.

**Fields:** stable source ID; engine family/version constraints; adapter ID/version; non-secret connection reference; permission mode; safe display label; registration/last-observed timestamps; status; owner/curator if applicable.

**Invariants:** source ID stable/unique; no secrets/values in the descriptor; permission mode explicit; adapter/version must be compatible with engine/capability profile; source registration and observation are distinct states.

**Consumers:** fabric, application, knowledge, adapter, audit, reporting.

**Lifecycle:** registered → validated → active → stale/retired; versioned changes; registration does not imply observation success.

**Persistence/serialization:** source registry in ADES-owned metadata store; connection reference is opaque/non-secret; no source data rows.

**Open:** credential storage/rotation mechanism; exact source registration workflow; ownership.

### C-02 — EngineIdentity and AdapterIdentity

**Purpose:** Precisely identify engine/version/edition/mode and the adapter/contract/capability version.

**EngineIdentity fields:** engine family/vendor; major/minor/version; edition; mode (embedded/client/server); protocol/driver; architecture/OS context where relevant.

**AdapterIdentity fields:** adapter name/version; contract version; capability profile version; supported engine scope; compatibility status.

**Invariants:** adapter version maps to a scoped engine/contract/capability version; no silent substitution; version changes are explicit; unsupported combinations are represented, not coerced.

**Consumers:** adapters, fabric, knowledge, audit, reporting, policy.

**Lifecycle:** immutable versions; new version on change; compatibility/deprecation metadata.

**Persistence/serialization:** registry/profile references; no binary engine state in contracts.

**Open:** exact engine list/version matrix; PostgreSQL install/test gate; DuckDB role; support levels.

### C-03 — ObservationSnapshot

**Purpose:** Capture a bounded, identifiable observation with completeness and consistency context.

**Fields:** snapshot ID/source ID; start/end timestamps; engine/adapter versions; schema fingerprint; completeness state; consistency/freshness statement; evidence references; unsupported features/warnings; operation/scope.

**Invariants:** immutable; evidence references valid; completeness explicit (no silent partial data); consistency/freshness explicit; snapshot is not a claim of global correctness; snapshot version.

**Consumers:** knowledge, reasoning, policy, reporting, audit.

**Lifecycle:** created → validated → active/stale/superseded; retention/privacy policy.

**Persistence/serialization:** snapshot metadata/summary; raw data only if explicitly approved/limited; no source row copies by default.

**Open:** retention/privacy; size limits; snapshot scope/query semantics.

### C-04 — CapabilityProfile

**Purpose:** Declare what an adapter/engine can do under explicit preconditions, without boolean overclaims.

**Fields:** profile ID/version; engine/adapter scope; capabilities with ID/operation class; status supported/unsupported/conditional/not tested/temporarily unavailable; preconditions; semantic caveats; conformance test ID/date; origin (docs/runtime probe/experiment); confidence/verification status.

**Invariants:** boolean alone insufficient for semantics-sensitive capabilities; claims scoped to engine/version; unsupported explicit; no silent approximation; profile versioned.

**Consumers:** fabric, application, policy, reasoning, reporting.

**Lifecycle:** versioned, validated, deprecated; incompatible profiles cannot be assumed.

**Persistence/serialization:** capability registry/profiles; conformance references.

**Open:** full capability ontology/conformance suite; test corpus; version/edition matrix.

### C-05 — EvidenceRecord and Fact

**Purpose:** Preserve provenance and typed knowledge without erasing derivation.

**EvidenceRecord fields:** evidence ID; source/snapshot IDs; origin locator (metadata path/query identifier, not sensitive value); observation timestamp; engine/schema context; derivation method/version; completeness/freshness; integrity digest where applicable.

**Fact fields:** fact ID/predicate/type; typed value or privacy-safe value reference; evidence references; derivation/version; validity interval; dependency set; status observed/derived/stale/contradicted/invalidated.

**Invariants:** facts reference evidence; missing facts are not false; stale/incompatible cannot silently satisfy; contradictions surfaced; provenance retained; privacy-safe values/references; no secrets/row values by default.

**Consumers:** reasoning, knowledge, policy, reporting, audit.

**Lifecycle:** derive/validate → active/stale/contradicted/invalidated; append-only versions; invalidation on dependencies/schema changes.

**Persistence/serialization:** evidence/fact stores; references/locators/hashes; raw data only if explicitly approved.

**Open:** full ontology/schema; ownership/curation; evidence-grading rubric; privacy/retention; derivation/versioning details.

### C-06 — RuleDefinition and RuleEvaluation

**Purpose:** Version explicit diagnostic logic and make evaluation reproducible/auditable.

**RuleDefinition fields:** stable rule ID/semantic version; description; engine/version scope; required facts/preconditions; deterministic predicate/expression; required evidence quality/freshness; output finding template/severity; limitations/test fixtures.

**RuleEvaluation fields:** evaluation ID; rule-pack version; input fact-set/snapshot IDs; matched conditions; missing/conflicting/stale inputs; result match/no-match/abstain/error; deterministic trace.

**Invariants:** missing required fact is not false; stale/incompatible evidence cannot satisfy; conflicting evidence surfaced; reproducible for canonical inputs/versions; no side effects; no execution/policy changes/active-pack mutation.

**Consumers:** reasoning, knowledge, application, reporting, audit.

**Lifecycle:** rule packs versioned/immutable/released/activated/rolled back; findings retain versions; re-evaluation creates new versions.

**Persistence/serialization:** rule pack repository/versioning; fixtures; no trusted active mutation by runtime.

**Open:** rule-pack format/formalism/compatibility/signing; longer-term reasoning formalism; conformance fixtures.

### C-07 — Finding and Recommendation

**Purpose:** Produce explainable, evidence-linked findings and conditional recommendations.

**Finding fields:** finding ID/version; rule/rule-pack version; severity/category; statement/explanation; supporting/contradicting evidence; matched conditions; freshness/uncertainty; limitations/abstention status; recommendation reference if justified; source/schema context/timestamps.

**Recommendation fields:** recommendation ID/version; finding reference; action/analysis type; rationale; assumptions; expected impact/trade-offs; confidence/uncertainty; evidence references; policy/action reference if applicable; limitations.

**Invariants:** recommendation only when evidence requirements are satisfied; no recommendation on abstain/error; explanations traceable; no LLM authority; no unsupported claims; recommendation references exact versions.

**Consumers:** reasoning, application, reporting, audit.

**Lifecycle:** finding versions; recommendations attached/reviewed; invalidation on evidence changes.

**Persistence/serialization:** finding/recommendation stores; versioning; report manifests reference them.

**Open:** recommendation policy/calibration; human review thresholds; action linkage.

### C-08 — ActionProposal and PolicyDecision

**Purpose:** Separate proposals from authorization and execution; keep M1.0 read-only.

**ActionProposal fields:** action ID/type/intended effect; source/target scope; R0–R3 class; preconditions/expected postconditions; policy evaluation reference; required approval; recovery/undo procedure reference if applicable; expiry/idempotency key; requestor/evidence.

**PolicyDecision fields:** allow/deny/require approval; policy version; evaluated actor/source/action/scope; reasons/satisfied-failed preconditions; timestamp/expiry.

**Invariants:** proposal is not execution; no free-form instructions; executor revalidates authorization/capability/state/expiry; M1.0 no writes; R1 gated by action-specific tests; R2 explicit approval/recovery drill; R3 no autonomous execution; expiry/idempotency enforced.

**Consumers:** application, policy, executor (later), audit, reporting.

**Lifecycle:** proposed → policy evaluated → approved/denied/require approval → executed/denied/expired; audit every transition.

**Persistence/serialization:** proposal/decision stores; expiry/idempotency; no execution in M1.0.

**Open:** R1 action selection; approval workflow; executor/recovery design; secret/security gate; which actions are safe/valuable.

### C-09 — ConsistencyStatement

**Purpose:** State actual per-source consistency/freshness/limitations without inventing global guarantees.

**Fields:** source/engine version; observation start/end; isolation/snapshot semantics where known; schema fingerprint; completeness; freshness/watermark; CDC lag if applicable; guarantees/non-guarantees; staleness; failure behavior.

**Invariants:** no implied cross-source ACID/global ordering/global snapshot; per-source statements explicit; unknown/unsafe behavior fails closed; statement attached to observations/reports/actions; versioned.

**Consumers:** observation/knowledge, reasoning, policy, reporting, audit.

**Lifecycle:** attached to snapshots/reports/proposals; updated/invalidated with source/schema/observation changes.

**Persistence/serialization:** consistency metadata with snapshots/reports; no separate hidden global state.

**Open:** CDC/replay full design; multi-source query/report-class policy; staleness thresholds; fail-closed semantics.

### C-10 — AuditEvent and ReportManifest

**Purpose:** Provide tamper-evident provenance and reproducible report provenance.

**AuditEvent fields:** event ID/timestamp; actor/requestor; action/command; source/adapter/knowledge/rule versions; policy decision/proposal/execution references; outcome; before/after references; integrity digest/prev hash; schema version; redaction status.

**ReportManifest fields:** report ID/version; subject/source/snapshot; knowledge/rule/adapter/ADES versions; finding/recommendation refs; abstentions/warnings; consistency statement; schema version; integrity digest; reproducibility inputs (commands, corpus/rule versions, data snapshot).

**Invariants:** append-only/hash-linked; tamper-evident, not tamper-proof against privileged store replacement; no secrets/row values; manifest preserves exact versions; audit verification available; no silent omission.

**Consumers:** audit, knowledge, reporting, application, CLI.

**Lifecycle:** append/verify/retention/export; future anchoring/key management owner-gated.

**Persistence/serialization:** audit store/manifest; hash chain; migration/retention.

**Open:** signing/key management; retention; external anchoring; audit query/verification UX.

---

## 6. Contract version and compatibility rules

- Contracts use semantic versioning; additive compatible changes require review; breaking changes require a new major version and migration/compatibility plan.
- Snapshots/reports/audit/events record contract/rule/knowledge/adapter/ADES versions.
- A consumer must not assume compatibility from a minor version alone; explicit compatibility metadata is required.
- Contract tests cover invariants, invalid/missing/stale/conflicting inputs, serialization round-trips, and version compatibility.
- No silent field/semantic changes; no reuse of IDs across meanings; no mutable shared contract state.
- Serialization/DTO/anti-corruption boundaries are owned by knowledge/reporting/CLI/composition as needed; domain remains independent of serialization libraries.

---

## 7. Consistency, freshness, and CDC

- M1.0: single-source, time-bounded observation; schema/key/FK/index fingerprints; fail closed if locked/changing/inaccessible/unsupported journal; no source data copy; no cross-source snapshot.
- Future report classes: per-source current, source-native snapshot, CDC-derived with declared lag, best-effort cross-source with no global snapshot guarantee. Never imply cross-source ACID/global ordering/global snapshot without proof.
- CDC/replay gate: snapshot/streaming handoff, log positions/offsets, duplicates/replay/idempotency, ordering/partition scope, schema evolution, deletes/tombstones, connector failure/restart, lag, retention/recovery, source consistency contract. CDC is not an M1.0 dependency.
- Stale/unavailable data is a first-class state; fail closed for actions, warn/decline for recommendations depending on risk.

---

## 8. Audit, reporting, and reproducibility

- Audit events are append-only/hash-linked; verification detects missing/reordered/modified records within the chain; privileged replacement of the entire store is not prevented by hashing alone.
- Reports preserve source/adapter versions, snapshot/schema fingerprint, consistency/freshness, knowledge/rule-pack versions, evidence/derivation refs, finding/abstention state, warnings/limitations, ADES/build/report schema versions.
- Manifests record reproducibility inputs; gold/corpus/rule/data versions and commands for evaluation.
- Redaction: no secrets/row values/sensitive bind values in ordinary logs/reports; structured errors/safe diagnostics.
- Future signing/key management/anchoring is owner-gated and not silently implemented.

---

## 9. Privacy, retention, and data classification

- Source data may be sensitive; ADES defaults to metadata/summaries/locators/hashes, not row values.
- No secrets/credentials in contracts, logs, reports, or proposals.
- Access control, retention, and deletion policies are future security/privacy decisions; they are not silently selected.
- If raw data is required, an explicit approved design with scope, access, retention, redaction, and audit is required.
- Evaluation corpora must be permissioned and versioned; avoid contamination and LLM self-grading.

---

## 10. Data/knowledge open decisions and owner approvals

- Full KB ontology/schema, ownership, curation, evidence-grading rubric.
- Rule-pack format/formalism/compatibility/signing/key management.
- Secret storage/rotation; signing/key management; retention/privacy; backup/restore/recovery drills.
- CDC connector/replay semantics; multi-source stale/fail-closed policy.
- Contract serialization/DTO strategy; compatibility/migration policy.
- Audit anchoring/external verification; retention.
- Evaluation corpus storage/versioning and gold-data governance.
- Which R1 action, if any, is justified; R2 approval/recovery workflow; future LLM review/authorization.

Owner approval is required for KB ownership/curation, security/secret/retention strategy, engine/federation choices, evaluation thresholds/corpora, action/autonomy levels, and implementation authorization.

---

## 11. Status and conclusion

The data/knowledge architecture provides a contract-first, provenance-preserving, versioned foundation for Mark I: ADES-owned metadata, source-external evidence, immutable/versioned packs, explicit consistency/freshness, audit/report manifests, and privacy-safe defaults. It preserves the heterogeneous Mark I destination and the no-LLM-first direction.

It is proposed, not approved or implemented. Phase 01 remains not approved; M1.0 implementation is not authorized. The next gate is contract review/freeze, owner decisions on KB/security/retention/signing, and integration checkpoints before stable-foundation work.
