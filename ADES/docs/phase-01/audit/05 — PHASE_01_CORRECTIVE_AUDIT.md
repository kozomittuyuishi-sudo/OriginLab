# 05 — PHASE_01_CORRECTIVE_AUDIT

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System), Mark I  
**Phase:** 01 — Requirements & System Architecture Audit  
**Date:** 2026-12-25  
**Type:** Corrective architecture audit against the restored baseline  
**Status:** Corrective audit complete. The prior rejection verdict is provisional and is reassessed below. Phase 01 is **not approved** and is **not ready for Phase 02/M1.0 implementation**. This document is not an implementation plan.

**Evidence classes:** **E1** authoritative documentation/standards; **E2** credible research/practice; **E3** verified experimentally/inspected; **E4** engineering hypothesis/recommendation; **E5** unresolved/insufficient evidence.  
**References:** **P01** = Phase 01 assignment/current request; **BASELINE** = `docs/phase-01/ADES_MARK_I_PHASE_01_REQUIREMENTS_AND_ARCHITECTURE.md`; **RECON** and **EXPERIMENT** = the two Task 001 reports; **AUDIT-01..04** = the four prior audit documents; **REPO** = direct repository inspection on 2026-12-25.

**Correction principle:** The prior audit was correct to refuse approval without a baseline, but it assessed an incomplete repository snapshot. The restored baseline is now the primary object of review. Prior findings remain preserved where valid; this corrective audit adds dispositions, corrections, and new gaps rather than deleting prior records.

---

## 1. Executive summary and revised verdict

The restored Phase 01 baseline is substantially more complete than the prior audit assumed. It defines the expert-system identity, Mark I scope, M1.0 scope and exclusions, functional/non-functional requirements, layer/contract architecture, consistency behavior, R0–R3 actions, threat considerations, ADRs, a phased Mark I roadmap, an evaluation strategy with baselines/metrics, acceptance criteria, open decisions, and source records.

The prior audit’s **overall rejection of the current submission is provisional and largely superseded** for the architecture itself. The baseline is coherent, technically plausible, and explicitly avoids several dangerous shortcuts: generic federation from scratch, cross-source ACID/global snapshots, LLM authority, autonomous R3 actions, and M1.0 writes. It also correctly limits M1.0 to a read-only SQLite vertical slice while preserving a heterogeneous Mark I roadmap.

However, the baseline is **not fully approvable** and **must not be marked approved**. Key residual gaps are:

- The baseline cites Phase 00 final decisions, an M1.0 build specification, and a Kilo implementation task, but those documents are not present in the repository. External research records and the PDF page are also not independently checkable.
- The baseline has a self-checked acceptance checklist, but no measurable M1.0/Mark I acceptance thresholds, task taxonomy, gold data, or test corpora.
- The baseline defines adapter contract fields and capability profiles, but not a complete adapter conformance suite, test IDs, semantic-equivalence cases, version/edition matrix, or failure/read-only test corpus.
- Secret management, full approval workflow, incident response, formal risk register, backup/restore/recovery drills, build/CI/packaging, and dependency/resource budgets are only partially specified or deferred.
- The engine matrix is not explicit; DuckDB’s Mark I placement is not clear; exact PostgreSQL version/install/test gate is deferred.
- Full CDC/replay design, rule maintenance/conflict resolution, formal threat modeling, and load/bottleneck/performance analysis remain partial.
- The PDF remains image-based/unreadable; the HDD fact reported in the baseline remains unverified against reconnaissance.

**Revised architecture verdict:** **Conditionally approvable for independent architecture review; not approved; not ready to begin Phase 02/M1.0 implementation.** The baseline should proceed to a corrective closure pass and owner acceptance, not to implementation.

---

## 2. What the previous audit got right

1. **It refused to approve without a baseline.** This was the correct governing decision. The prior audit correctly treated the absence of the baseline as a blocking evidence problem, not as a technical rejection of ADES. **E1/E3**.
2. **It correctly emphasized M1.0 versus Mark I.** The concern that a SQLite-only slice could be mistaken for the product was valid in principle. The baseline now explicitly separates M1.0 from the whole Mark I destination and lists later increments. **BASELINE §4.1, §4.2, §13; E1**.
3. **It correctly prioritized safety and action autonomy.** The prior audit’s insistence on R0–R3 definitions, default-deny, proposal/execution separation, human approval, and tested undo/recovery before automated writes is directly reflected in baseline §8.6, §9.3, §10.1–10.3, FR-POL-001–008, and ADR-008/009. **E1**.
4. **It correctly challenged generic federation and cross-source ACID assumptions.** The baseline explicitly defers generic federation, requires a comparative validation gate, and prohibits cross-source ACID/global snapshot claims unless a selected technology demonstrably provides them. **BASELINE §2.3, §4.1, §5.5, §9.2, §13, ADR-006/007; E1**.
5. **It correctly treated the knowledge base and deterministic reasoning as safety-critical design areas.** The baseline defines fact/evidence/provenance/versioning/invalidation/integrity/rule packs and mandates deterministic rules first, with no LLM authority and no premature Rete/Drools/CLIPS selection. **BASELINE §5.2/5.3, §8.4/8.5, §9.3, ADR-003/005/009; E1**.
6. **It correctly insisted on adapter capability profiles and semantic differences.** The baseline defines capability profiles, engine/version identity, semantic caveats, source descriptors, observations/facts, and per-source consistency behavior. **BASELINE §8.1–8.4, §9.1–9.2, ADR-004; E1**.
7. **It correctly identified evaluation risks.** The prior concern that metrics alone cannot distinguish an expert system from a metadata tool remains valid; the baseline now includes baselines and metrics, but still lacks task taxonomy/gold data/thresholds. **BASELINE §14/§15; E1/E4**.
8. **It preserved evidence discipline and the no-implementation boundary.** The prior audit did not fabricate results, did not start implementation, and correctly required owner approval. Those constraints remain appropriate. **E1**.

---

## 3. What the prior audit missed because the baseline was absent

1. **It treated all referenced decisions as nonexistent rather than cited-but-restored.** The baseline now exists and contains many of the proposals the prior audit assumed absent. Some prior findings were therefore premature or overstated. **AUDIT-01 §3; E1/E5**.
2. **It did not map findings to baseline requirements/FRs/ADRs/NFRs.** The corrective audit can now show that many high/critical findings are addressed by specific baseline sections, rather than remaining generic gaps. **BASELINE §5–§17; E1**.
3. **It did not distinguish design-level addressing from implementation/verification.** The baseline defines requirements, contracts, ADRs, and acceptance criteria, but no implementation exists. A finding can be “addressed by the baseline” without being “verified in code.” The prior audit conflated these at times. **E4/E5**.
4. **It did not recognize the baseline’s explicit self-checked acceptance criteria.** Baseline §15 is largely a checklist with only user review unchecked. That is a self-attestation, not independent verification, and it still lacks numeric thresholds/corpora. The prior audit’s “no acceptance criteria” finding was too broad. **BASELINE §15; E1/E4**.
5. **It did not note the baseline’s open decisions and exclusions.** The baseline explicitly defers engine list, federation engine, GUI, PostgreSQL version/install, secret storage, HDD, SLOs, rule engine, and R1 operation. The prior audit treated some of these as pure gaps rather than documented deferrals. **BASELINE §16; E1**.
6. **It did not assess the baseline against the actual Mark I roadmap.** The baseline includes M1.1–M1.7 increments, heterogeneous adapters, conditional federation, workload/schema intelligence, query optimization, limited controlled actions, and scale/operations. The prior audit’s “SQLite-only slice is too narrow” concern is largely addressed by the scope separation, though M1.0 proof obligations/thresholds remain. **BASELINE §4.1/§4.2/§13; E1**.
7. **It did not identify the baseline’s new document-traceability gap:** §17 cites Phase 00 decisions, M1.0 spec, Kilo task, external research reports, and PDF page 1, but only RECON/EXPERIMENT are present; the PDF is image-based/unreadable. This is a new corrective finding. **REPO/E1/E5**.
8. **It did not distinguish “not specified” from “intentionally deferred.”** Some items are deliberately deferred to later phases with reasons. The corrective audit labels these as open decisions rather than unresolved defects. **BASELINE §16; E1/E4**.

---

## 4. Baseline document inventory, reference gaps, and repository state

### 4.1 Present and inspected

| Artifact | State | Use in this audit |
|---|---|---|
| `docs/phase-01/ADES_MARK_I_PHASE_01_REQUIREMENTS_AND_ARCHITECTURE.md` | Present; 35,325 B; text-based | Primary baseline; read completely. |
| `docs/phase-01/audit/01 — PHASE_01_ARCHITECTURE_AUDIT.md` | Present; prior audit | Source of prior findings C-01–C-05, H-01–H-23, M-01–M-20, L-01–L-03. |
| `docs/phase-01/audit/02 — PHASE_01_DECISION_REGISTER.md` | Present; prior register | D-001–D-20 assessments. |
| `docs/phase-01/audit/03 — PHASE_01_OPEN_QUESTIONS.md` | Present; prior open questions | 95 questions and experiment/prototype list. |
| `docs/phase-01/audit/04 — PHASE_01_REVISED_ARCHITECTURE_PROPOSAL.md` | Present; prior proposal | Prior target architecture and owner decisions. |
| `ADES\TASK-001-LOCAL-MACHINE-RECONNAISSANCE.md` | Present | Machine facts; not an ADES architecture baseline. |
| `ADES\TASK-001-EXPERIMENT-VERIFICATION.md` | Present | SQLite E3 evidence; not an ADES architecture baseline. |
| `ADES\Mark I phases.pdf` | Present; image-based, 3 pages, no text layer | Cited by baseline §17 page 1; content unverifiable with this model/toolchain. |

### 4.2 Referenced but absent

The baseline §17 states it used:

- `ADES_PHASE_00_FINAL_DECISIONS.md`
- `ADES_MARK_I_M1_0_BUILD_SPEC.md`
- `KILO_M1_0_IMPLEMENTATION_TASK.md`
- External Perplexity/DeepSeek research reports
- `Mark I phases.pdf`, page 1

Only the two Task 001 reports are present. The Phase 00/M1.0/Kilo documents and external research reports are not in the repository. The PDF is image-based and has no text layer; this model cannot view images and no OCR tool is installed. This is a document-traceability gap, not proof that the baseline’s content is false. It does mean the baseline’s provenance and M1.0 implementation handoff cannot be independently verified. **REPO/E1/E5**.

### 4.3 Repository state

- Git root: `D:\Projects\OriginLab`; branch `main`; HEAD `52fda9f78e011c3049b682dd4a10a1ce532150e0`.
- Tracked file: `README.md` only (prior audit).
- ADES files, baseline, and audit documents are untracked. The new corrective audit and any addenda are new untracked files.
- No source code, manifests, tests, CI, or implementation exists.
- No existing files were modified, renamed, or deleted for this corrective audit. The baseline is preserved.

---

## 5. Finding disposition matrix: critical, high, and medium findings

Statuses:

- **Already addressed by baseline** — the baseline contains a direct design/requirement that resolves the finding; implementation/verification may remain.
- **Partially addressed** — the baseline adds relevant design/requirements, but key elements (thresholds, conformance, schema details, drills, etc.) remain missing.
- **Still unresolved** — the baseline does not address the core issue.
- **Incorrect/superseded** — the prior finding was based on the absent baseline and is contradicted or materially outdated by the restored baseline.

### 5.1 Critical findings

| ID | Prior finding | Disposition | Baseline evidence / notes |
|---|---|---|---|
| C-01 | No measurable product outcomes or acceptance criteria. | **Partially addressed** | Baseline §2.4 defines the Mark I objective and functionality; §14 defines evaluation metrics; §15 provides acceptance checkboxes. However, §15 is largely self-checked, and there are no numeric acceptance thresholds, task taxonomy, gold data, or M1.0 exit criteria with measurable targets. **N-02**. |
| C-02 | Phase 01 baseline, Phase 00 decisions, M1.0 spec, and Kilo task are absent. | **Incorrect in part / Partially addressed** | The Phase 01 baseline is now present. The Phase 00 decisions, M1.0 build spec, and Kilo task are still absent; §17 cites them but the repository does not contain them. This is a traceability/M1.0 handoff gap. **N-01**. |
| C-03 | No safety/threat model, action taxonomy, or audit/credential design. | **Already addressed by baseline (design-level)** | Baseline §8.6, §9.3, §10.1–10.3, FR-POL-001–008, NFR-SEC-001–006, ADR-008/009 define default-deny, R0–R3, proposal/execution separation, audit/hash chaining, threat considerations, and safe credential references. Residual: secret-storage mechanism, full approval workflow, risk register/incident response, and implementation/tests remain. **N-05**. |
| C-04 | No evaluation framework, gold data, or baselines; expert-system value is unestablished. | **Partially addressed** | Baseline §14 defines baselines, metrics, and a no-unsupported-superiority rule; §15 has acceptance criteria. However, there is no task taxonomy, gold data, acceptance thresholds, statistical plan, or metadata-only control specification. **N-02**; **H-22/H-23**. |
| C-05 | No consistency contracts or query/report-class guarantees; cross-source ACID assumptions are unsupported. | **Already addressed by baseline (design-level)** | Baseline §9.1/§9.2 defines M1.0 single-source/fail-closed behavior, future query/report classes, no global ACID/snapshot/ordering, CDC metadata/idempotency, and no source data copy. FR-QRY-007 and ADR-007 enforce the prohibition. Residual: full CDC/replay design and multi-source stale/fail-closed details. **M-12**. |

### 5.2 High findings

| ID | Prior finding | Disposition | Baseline evidence / notes |
|---|---|---|---|
| H-01 | Product/scope ambiguity: advisor vs reasoning engine vs action executor. | **Already addressed by baseline** | Baseline §2.1–2.4 defines ADES as a database expert system, what it is/is not, Mark I objective, and M1.0 scope; §3 defines users/trust; §4.1/§4.2 define scope/exclusions. Residual: decision catalog completeness and measurable outcomes. **C-01**. |
| H-02 | Module boundaries, ownership, dependency rules, and data ownership unspecified. | **Partially addressed** | Baseline §7.1/§7.2 defines layers 1–8, §7.3 defines control/data plane, §8 defines contracts, ADR-001 records the modular-monolith decision, and NFR-MOD-001 requires enforced boundaries. However, there is no explicit component ownership map, dependency-rule set, CI enforcement mechanism, or data-ownership matrix. |
| H-03 | Missing architectural components (control plane, data plane, KB, reasoning, policy/action executor, audit, config/secrets, observability, evaluation, backup/recovery, migration). | **Incorrect in part / Partially addressed** | Baseline §7.2 defines eight layers and §7.3 control/data plane; §8 covers contracts; §9 covers consistency/KB integrity; §10 covers security/safety; §11 covers deployment; §12 covers ADRs. Most named components now exist. Residual: explicit ownership/runbooks for config/secret, backup/restore/recovery, evaluation harness, migration, and observability are not fully specified. |
| H-04 | No adapter contract or capability model; heterogeneity risk unmanaged. | **Partially addressed** | Baseline §8.1–8.4 defines source descriptors, capability profiles, observation snapshots, fact/evidence models, and semantic caveats; §5.1 FR-SRC-006 requires a common contract; ADR-004 records the adapter approach; Layer 4 covers adapters/executors. Residual: no conformance suite, test IDs, mandatory/optional capability matrix, semantic-equivalence cases, version/edition matrix, or failure/read-only test corpus. **N-03**. |
| H-05 | Engine/version-specific semantics and differences not represented; SQL-standard assumption risk. | **Partially addressed** | Baseline §8.1 requires engine/version/edition/mode; §8.3 capability profiles are conditional; §5.3/§5.5 require engine-specific behavior and no universal speedup; §9.1/§9.2 address per-source consistency; ADR-004. Residual: no semantic-mapping matrix, dialect/plan-format catalog, or per-engine examples. |
| H-06 | Federation/planning boundary undefined; duplication with Trino/Calcite risk. | **Already addressed by baseline (direction-level)** | Baseline §2.3 excludes generic federation; §4.1 includes conditional federation; §5.5 FR-QRY-005 delegates to an existing engine and requires comparison; ADR-006 records the choice; §13 includes M1.4. Residual: alternatives analysis/engine selection is an open decision (§16.2). |
| H-07 | KB schema, evidence grading, provenance, freshness, conflict resolution, and ownership undefined. | **Partially addressed** | Baseline §8.4 defines facts/evidence/provenance/versioning/invalidation; §9.3 defines integrity/recovery/signing; FR-KB-001–008; ADR-003. Residual: full ontology/schema, ownership/curation workflow, conflict-resolution policy, and recovery drills are not fully specified. |
| H-08 | Atomic updates, integrity, rollback, backup/restore, and recovery not specified. | **Partially addressed** | Baseline §9.3 defines atomic updates from the application perspective, hash-linked audit, rule-pack versioning/validation, retention, and future signing; §8.4/§8.5 define versioning/evidence. Residual: storage/transaction model, backup/restore/recovery drill design, and operational recovery procedures are not fully specified. |
| H-09 | Rule-pack testing, compatibility, versioning, and future signing not defined. | **Partially addressed** | Baseline §8.5 defines versioned rule packs, validation before activation, exact versions, dependencies, limitations, and contradictions; §9.3 covers integrity/recovery/signing; FR-KB-006/FR-EXP-008; §10.3 covers compromised/stale packs; NFR-TEST-001. Residual: rule-pack format, compatibility matrix, test corpus, and signing/key-management plan. |
| H-10 | Reasoning approach, rule representation, execution model, and engine abstraction undefined. | **Already addressed by baseline (design-level)** | Baseline §5.3 mandates deterministic, versioned, reviewable rule/decision logic; §8.5 defines rule packs and contradictions; ADR-005 selects deterministic/no external engine for M1.0; §10.2 defines policy; §13 places rule packs in M1.0. Residual: exact rule format/engine abstraction and implementation. |
| H-11 | Reasoning traces, uncertainty, conflicting evidence, and abstention policies not defined. | **Already addressed by baseline (design-level)** | Baseline §8.5 defines finding fields, evidence IDs, confidence/freshness, limitations/abstention, and separate uncertainty from policy; §5.3 FR-EXP-003/004/006; §9.3; §10.2. Residual: trace schema, calibration/thresholds, and human-review workflow. |
| H-12 | LLM boundary not implemented as an architectural constraint. | **Already addressed by baseline** | Baseline §2.3 excludes LLM with credentials and requires external LLM only as later non-authoritative assist; §3.3 does not require an LLM; ADR-009 prohibits LLM authority/policy bypass; §10.3 treats LLM output as untrusted; §5.3 limits reasoning. Residual: later LLM tool/permission/provenance policy if used. |
| H-13 | Workload/schema/plan intelligence roadmap and data-collection boundaries undefined. | **Partially addressed** | Baseline §5.4/§5.5 define progressive schema/workload/plan work, no inferred workload without measurements, later authorized stats, plan analysis, pushdown L, and no cross-source ACID; §11.2/§10.3 cover resource/security; §13 M1.3/M1.4. Residual: observability/consent/retention policy and detailed pipeline. |
| H-14 | Engine-specific query semantics and plan formats not modeled. | **Partially addressed** | Baseline §8.1/§8.3 define engine/version and capability conditions; §5.3/§5.5 require engine-specific explain/statistics and comparison; §10.3. Residual: dialect/plan-format model and semantic-mapping matrix. |
| H-15 | Pushdown/residual/semantic-equivalence validation not specified. | **Already addressed by baseline (requirements-level)** | Baseline §5.5 FR-QRY-002–005/007 requires capability profiles, tested plans, pushed/residual identification, semantic equivalence including collation/null/type coercion, and delegation/comparison; §9.2. Residual: equivalence test suite/criteria and implementation. |
| H-16 | Consistency contracts and query/report-class guarantees undefined. | **Already addressed by baseline (design-level)** | Baseline §9.1/§9.2 defines M1.0 source-current/single-source behavior, future query/report classes, freshness/lag, CDC metadata/idempotency, and no cross-source ACID/snapshot/ordering; FR-QRY-007; ADR-007. Residual: full CDC/replay design and multi-source stale policy. |
| H-17 | Implicit cross-source ACID/global snapshot/real-time freshness assumptions. | **Already addressed by baseline** | Baseline §2.3 excludes cross-database ACID; §4.1 excludes global snapshots; §9.2 never implies cross-source ACID/order/snapshot; FR-QRY-007; ADR-007. |
| H-18 | R0–R3 definitions and enforcement absent. | **Already addressed by baseline (design-level)** | Baseline §10.2 defines R0–R3, effects/reversibility/policy, §8.6 defines action proposal/policy, §10.1 defines policy boundary/defaults, FR-POL-001–008, and ADR-008. Residual: implementation/tests and full approval matrix. |
| H-19 | Default-deny, least privilege, read-only enforcement, credentials, trust boundaries, audit integrity not specified. | **Already addressed by baseline (design-level)** | Baseline §3.3 trust boundary, §10.1/§10.3 defaults/threats, §8.1/§8.6 safe descriptors/audit, §9.3 hash-linked audit, NFR-SEC-001–006, FR-POL/FR-AUD, ADR-008/009. Residual: secret-storage mechanism, implementation, and tests. **N-05**. |
| H-20 | Action proposal/execution separation not designed; LLM authority risk. | **Already addressed by baseline (design-level)** | Baseline §8.6 defines proposal vs execution/policy, §5.6 FR-POL-001/007, §10.1/§10.2, §3.3, ADR-008/009. M1.0 has no execution endpoint for writes. Residual: tests/drills and any future LLM proposal path. |
| H-21 | Tested undo/recovery before automated write not evidenced; no automated writes M1.0. | **Already addressed by baseline (design/plan)** | Baseline §4.2 excludes writes, §5.6 FR-POL-004/005/006 requires undo before R1 automation, approval/drill for R2, prohibits autonomous R3, §8.6, ADR-008, §13 M1.6/M1.7. Residual: drills/implementation. |
| H-22 | Proposed metrics insufficient; no task taxonomy/gold data/baselines/scoring. | **Partially addressed** | Baseline §14 defines baselines/metrics and §15 acceptance criteria. Residual: task taxonomy, gold data, acceptance thresholds, statistical plan, and metadata-only control. **N-02**; **H-23**. |
| H-23 | No method to distinguish expert-system capability from metadata reporting. | **Partially addressed** | Baseline §14 includes baselines and prohibits unsupported superiority claims; §2.4 defines measurable expert value. Residual: explicit metadata-only control, task taxonomy, gold data, and discrimination metrics. **N-02**. |

### 5.3 Medium findings

| ID | Prior finding | Disposition | Baseline evidence / notes |
|---|---|---|---|
| M-01 | SQLite-only slice may be too narrow unless defined as an architectural seam test. | **Already addressed by baseline (scope)** | Baseline §4.1 defines whole Mark I; §4.2 defines M1.0 as a read-only SQLite vertical slice to validate the expert-system foundation, not complete Mark I; §13 includes M1.1–M1.7 increments. Residual: explicit M1.0 proof obligations/exit criteria. |
| M-02 | Control-plane/data-plane separation not documented. | **Incorrect (superseded)** | Baseline §7.3 defines control plane and data plane; §7.2 layers. |
| M-03 | Potential bottlenecks/scalability (synchronous calls, KB contention, rule cost, audit contention, single process/DB). | **Partially addressed** | Baseline §6 NFR-RES, §7.3, §11.2 resource strategy, §13 roadmap. Residual: no load/failure/scalability test plan, bottleneck analysis, or concurrency/throughput assumptions. |
| M-04 | Curated engine/support policy absent (engines/versions/editions/modes/support). | **Partially addressed** | Baseline §4.1 curated; §5.1 FR-SRC-007/008; §8.3 capability profiles; §16.1 defers exact engine list/count. Residual: engine matrix, DuckDB placement, PostgreSQL version/install/test gate, support levels. |
| M-05 | PostgreSQL/SQLite/DuckDB differ in consistency/transaction/deployment/performance; one abstraction hides differences. | **Partially addressed** | Baseline §8.3 capability profiles, §9.1/§9.2 per-source contracts, §5.1/§5.5. Residual: no engine comparison matrix or explicit DuckDB scope. |
| M-06 | KB invalidation/freshness not tied to source changes/re-verification. | **Already addressed by baseline (design-level)** | Baseline §8.4 invalidates facts when dependencies/schema fingerprints change; §9.1 fingerprints/fail-closed; FR-KB-004/005; §9.3. Residual: invalidation policy details/TTL/re-verification. |
| M-07 | Relationship between capability profiles and KB facts/observations unclear. | **Partially addressed** | Baseline §8.3/§8.4/§9.3 and FR-KB-001–005 connect capabilities, schema/version context, observations, facts, and invalidation. Residual: explicit capability-to-fact/observation mapping and ownership. |
| M-08 | Evaluation plan does not distinguish rule correctness from engine performance/explanation quality. | **Partially addressed** | Baseline §14 includes diagnostic correctness, runtime/memory, explanation trace, and consistency/equivalence metrics; §5.3/§13. Residual: evaluation design separating dimensions and thresholds. |
| M-09 | Rule maintenance/conflict resolution not addressed; unmaintainable rule collection risk. | **Partially addressed** | Baseline §9.3 versioned/validated rule packs, contradictions in findings, §5.3 FR-EXP-005/008, §16.8. Residual: rule maintenance/conflict-resolution policy and ownership. |
| M-10 | Boundary with external query planner unclear; duplication with Calcite/Trino. | **Incorrect (superseded)** | Baseline §5.5 FR-QRY-005 delegates to existing engine and requires comparison; §2.3/§4.1; ADR-006; §13 M1.4. Residual: alternatives analysis/engine selection open. |
| M-11 | Privacy/security of query/workload data (redaction/retention/consent) not addressed. | **Partially addressed** | Baseline §8.1 path redaction, NFR-SEC-002 no secrets/row data/sensitive bind values in logs, §10.3 sensitive leakage, §5.4 authorized stats, §9.2. Residual: retention/consent/observability policy. |
| M-12 | CDC/replay/schema evolution/ordering/duplicates/checkpoints/poison messages not designed. | **Partially addressed** | Baseline §9.2 defines CDC-derived facts, log position, timestamp, connector version, state, lag, duplicates/replayed idempotent; FR-QRY-007. Residual: full CDC/replay design, checkpoints, poison messages, schema evolution, replay/recovery. |
| M-13 | Fail-closed behavior when source stale/unavailable not defined. | **Incorrect (superseded) for M1.0/general; partially for multi-source** | Baseline §9.1 fails closed on locked/changing/inaccessible/unsupported journal; §10.1 refusal/abstention; §9.2 never implies cross-source consistency. Residual: multi-source stale/unavailable policy details. |
| M-14 | Human-approval matrix/irreversible-action list not defined. | **Partially addressed** | Baseline §10.2 R2 explicit approval/recovery drill, R3 prohibited; §5.6 FR-POL-005/006; §8.6; §13 M1.6/M1.7. Residual: full action/approval matrix and irreversible-action list. |
| M-15 | Threat model, abuse cases, insider risk, incident response missing. | **Partially addressed** | Baseline §10.3 lists threats/mitigations, §10.1/§10.2, §3.3, §9.3, NFR-SEC. Residual: formal risk register, abuse cases, insider threat, incident response, security test plan. **N-05**. |
| M-16 | FP/FN, abstention, calibration, evidence quality, semantic correctness, reproducibility metrics need definitions/procedures. | **Partially addressed** | Baseline §14 defines metrics; §15 acceptance. Residual: precise definitions, calibration, measurement procedures, statistics, and gold data. **N-02**. |
| M-17 | Safety/action evaluation metrics (false action rate, rollback success, unauthorized access) absent. | **Partially addressed** | Baseline §14 includes time-to-undo/undo success; §10.2/§9.3. Residual: false action rate, unauthorized access, and safety incident metrics. |
| M-18 | Dependency/resource/deployment budget absent. | **Partially addressed** | Baseline §6 NFR-RES, §11.1/§11.2 target/storage strategy, §12 ADRs, §13. Residual: dependency budget, build/CI/packaging, resource budget, performance test plan. **N-06**. |
| M-19 | Unnecessary dependencies/heavyweight services risk (microservices, Docker/WSL, cloud, JVM rules engines, generic federation, vector stores). | **Incorrect (superseded)** | Baseline §2.3/§4.1/§11.2/§12/§13 explicitly exclude or defer many of these; §4.2 M1.0 excludes GUI/cloud/Docker/WSL/microservices/LLM runtime; §11.2 avoids JVM/local LLM/multiple DB servers. |
| M-20 | GPU/ML scope undefined; 6 GB/50 W limits. | **Partially addressed** | Baseline §6 NFR-RES-002 GPU optional, §11.1/§11.2 no GPU required/no M1.0 CUDA/PyTorch, §2.4. Residual: Mark I ML scope, VRAM/power analysis, GPU validation plan. |

### 5.4 Low findings (retained for completeness)

| ID | Prior finding | Disposition | Notes |
|---|---|---|---|
| L-01 | PDF image-based/unreadable; content cannot be cited. | **Still unresolved** | Baseline §17 cites PDF page 1. The PDF remains image-based/no text layer; content remains unverified. This is a provenance gap, not a blocker for the text baseline. |
| L-02 | “Additional internal HDD” not confirmed by RECON. | **Incorrect in part / Still unresolved (fact)** | Baseline §11.1/§11.2/§16.6 records the user-reported 500 GB/~250 GB HDD, notes drive letter/performance unverified, and defers verification. RECON found only one 512 GB NVMe disk with C:/D:. The discrepancy is documented, but the HDD fact remains unverified. |
| L-03 | C: free space tighter than D:. | **Addressed/acknowledged** | Baseline §11.2 says continue monitoring C:; RECON measured C: ~27.23 GiB free / D: ~235.69 GiB at the verification point. |

### 5.5 New corrective findings

| ID | Priority | Finding | Status / required action |
|---|---|---|---|
| N-01 | High | Baseline §17 cites absent Phase 00/M1.0/Kilo artifacts, external research reports, and PDF page 1; only RECON/EXPERIMENT are present, and the PDF is unreadable. | **Still unresolved / traceability gap.** Provide the missing records or explicitly mark them out of scope; add a document register with versions/hashes/owners; make the PDF accessible or exclude it. This affects M1.0 build readiness and independent review. |
| N-02 | High | No measurable acceptance thresholds, task taxonomy, or gold/test corpora for M1.0/Mark I; §15 is largely self-checked; §14 has metrics but no targets/statistics. | **Still unresolved.** Add measurable M1.0/Mark I exit criteria, task taxonomy, gold data, rule fixtures, negative/abstention cases, evaluation protocol, and pre-registered thresholds. |
| N-03 | High | Adapter conformance requirements are incomplete: no conformance suite/test IDs, mandatory/optional capability matrix, semantic-equivalence cases, version/edition matrix, or failure/read-only/timeout/cancellation/schema/type-mapping corpus. | **Still unresolved.** Define adapter conformance requirements and a test plan before adding a second engine; include negative, semantic-equivalence, failure, and read-only enforcement cases. |
| N-04 | Medium | KB full ontology/ownership/curation, backup/restore/recovery drills, rule-pack format/compatibility matrix, and signing plan are not fully specified. | **Partially addressed / still open.** Define the KB schema/ownership, recovery drills, rule-pack format/compatibility, and future signing/trust model. |
| N-05 | Medium | Secret management mechanism, full approval workflow, incident response, formal risk register/abuse cases, and backup/restore drills are not fully specified. | **Partially addressed / still open.** Define secret references/storage/rotation, approval workflow, risk register/incident response, and recovery drills. |
| N-06 | Medium | Build/CI/packaging/dependency/resource budget and performance test plan/bottleneck analysis are not specified. | **Partially addressed / still open.** Define build/CI, packaging, dependency/resource budget, performance/load/failure tests, and HDD verification. |
| N-07 | Medium | Engine matrix/DuckDB placement and exact PostgreSQL version/install/test gate/curation/support policy are not explicit; baseline defers via §16.1/§16.4. | **Open by design; clarify.** Add an engine matrix and Mark I placement, PostgreSQL install/version/test gate, and support/curation policy. |
| N-08 | Low | PDF content and HDD fact remain unverified; baseline citations to external records are not independently checkable. | **Still unresolved (provenance).** Convert/annotate the PDF, verify the HDD/drive letter/performance, and record source availability/hashes. |

---

## 6. Area-specific corrections

### 6.1 M1.0 versus full Mark I

The baseline correctly treats M1.0 as a bounded read-only SQLite vertical slice, not the product:

- M1.0 includes deterministic diagnostic rule/decision logic, metadata/key/FK/index/schema facts, query-plan observation for a validated read-only query, a versioned diagnostic rule pack, findings/evidence/audit, hash-linked audit, and text/JSON reports with abstention.
- M1.0 excludes source writes/DDL/autonomous actions, cross-source ACID/global snapshots, generic federation, Rete/Drools/CLIPS/LLM runtime, GUI, microservices, Docker/WSL, cloud, and full optimization.
- Whole Mark I includes heterogeneous adapters, curated engines, conditional federation, schema/workload/plan analysis, optimization, limited controlled actions, scale/operations, and M1.1–M1.7 increments.

**Correction:** The prior M-01 concern is largely resolved by the scope separation. However, M1.0 proof obligations and exit criteria still need measurable thresholds and an explicit “what M1.0 does not prove” list beyond the exclusions. **N-02**.

### 6.2 R0–R3 action classification

The baseline now defines a concrete taxonomy:

- **R0:** read-only/local operations within explicit permissions; M1.0 allowed.
- **R1:** low-impact reversible in-system changes; candidate for later bounded automation only after an action-specific gate and tested undo.
- **R2:** recovery-required changes; explicit human approval and a successful recovery drill before use; elevated impact.
- **R3:** irreversible/external side effects without reliable compensation; prohibited autonomous in Mark I.

It also defines the policy boundary: R0 permitted, R1 candidate for later automation, R2 approval/drill, R3 prohibition; enforcement in code at the action boundary, not prompts/docs; proposal vs execution; audit. **This resolves H-18, H-20, H-21, M-14 at design level.** Residual: implementation, approval matrix, and drills. **N-05**.

### 6.3 Consistency and freshness contracts

The baseline now distinguishes:

- M1.0: single-source, time-bounded observation; schema/key/FK/index fingerprints; fail closed if locked/changing/inaccessible/unsupported journal; no source data copy; no cross-source snapshot.
- Future: query/report classes with source-current, snapshot, CDC-derived with lag, and best-effort labels; never imply cross-source ACID/global ordering/global snapshot; CDC metadata/log position/idempotency; no source data copy.
- KB integrity: rule packs versioned/validated before activation; findings retain versions; audit hash-linked (tamper-evident, not tamper-proof against privileged admin); signing future.

**Correction:** H-16/H-17/M-13 are addressed at design level. M-12 is only partially addressed: full CDC/replay design, checkpoints, poison messages, schema evolution, and replay/recovery remain open. **N-04/N-05** cover related governance/recovery gaps.

### 6.4 Evaluation metrics and baselines

The baseline now defines five baselines (native inspection, deterministic runbook, existing advisor, ADES, LLM assist) and metrics (diagnostic correctness, false positives/negatives, abstention precision/coverage, evidence completeness/freshness, explanation trace completeness, consistency/equivalence, runtime/memory, audit coverage, time-to-undo/undo success). It also states no production latency/throughput SLO and no unsupported superiority claims.

**Correction:** H-22/H-23 and C-04 are partially addressed. The baseline still lacks a task taxonomy, gold data, acceptance thresholds, statistical plan, metadata-only control, and safety/action metrics such as false action rate/unauthorized access. **N-02**. The prior audit’s core concern—that metrics alone cannot distinguish an expert system from a metadata tool—remains valid and is now partially mitigated by baselines/no-superiority language.

### 6.5 Adapter responsibilities and capability profiles

The baseline defines source descriptors, capability profiles (read-only, introspection, execution, transactions/isolation, streaming/cancellation, pushdown, DDL/DML, CDC/replay, etc.), semantic caveats, observation snapshots, fact/evidence models, and source-specific explain/statistics. It requires PostgreSQL as the first planned server adapter with a separate test/install gate and explicit unsupported-feature reporting.

**Correction:** H-04/H-05 are partially addressed. The baseline has the conceptual contract but not the conformance suite, mandatory/optional matrix, semantic-equivalence cases, version/edition matrix, or failure/read-only test corpus. **N-03** is a direct prerequisite for adding a second engine. H-06/M-10 are resolved at direction level; alternatives/engine selection remains an open decision.

### 6.6 Knowledge-base versioning and integrity

The baseline defines fact/evidence/provenance/versioning/invalidation, schema fingerprints, rule-pack versioning/validation, atomic application-level updates, hash-linked audit, retention, and future signing. It prohibits unvalidated LLM output and requires unsupported/deprecated feature handling.

**Correction:** H-07/H-08/H-09 and M-06/M-07 are partially addressed. The baseline has versioning/integrity/invalidation concepts but lacks the full KB ontology/schema, ownership/curation workflow, recovery drills, rule-pack format/compatibility matrix, and signing/key-management plan. **N-04**.

### 6.7 Multi-engine support and future federation integration

The baseline preserves a heterogeneous Mark I vision, not an SQLite-only product:

- Curated heterogeneous adapters; SQLite for M1.0; PostgreSQL as the first planned server adapter with a separate gate; generic federation deferred; conditional federation after comparative validation; no generic federation from scratch; no cross-source ACID.
- ADR-004 covers adapter/semantic contracts; ADR-006 covers federation selection; ADR-007 covers consistency; §13 includes M1.1/M1.4 and later increments.

**Correction:** H-06/M-10 are addressed at direction level. M-04/M-05/M-07 remain partial because the engine matrix, DuckDB placement, exact PostgreSQL version/install/test gate, support/curation policy, and full federation alternatives analysis are not explicit. **N-07**. The prior audit’s concern that M1.0 might reduce Mark I to SQLite is resolved by the scope/roadmap, not by changing M1.0’s deliberate SQLite-only scope.

---

## 7. Missing measurable acceptance thresholds, test corpora, and adapter conformance requirements

### 7.1 Acceptance thresholds and exit criteria

The baseline §15 is a self-checked checklist, not an independent acceptance test. Add:

- M1.0 exit criteria with measurable or explicitly qualitative acceptance conditions, including what M1.0 proves and does not prove.
- Mark I milestone criteria for each M1.1–M1.7 increment, with owner sign-off.
- Evaluation acceptance thresholds per task class: correctness, completeness, abstention, evidence quality, semantic correctness, reproducibility, latency/cost, safety/action incidents, rollback success, unauthorized access.
- Performance/resource thresholds only after baseline measurement; the baseline correctly defers numerical SLOs.
- Safety/action acceptance criteria: proposal/execution separation tests, approval/recovery drills, undo/partial-failure tests, audit integrity tests, unauthorized-access tests.
- KB acceptance criteria: atomic update/rollback, backup/restore, version/hash integrity, invalidation, rule-pack compatibility, recovery drills.
- Adapter acceptance criteria: capability conformance, semantic equivalence, failure/timeout/cancellation, read-only enforcement, schema/type mapping, version/edition matrix.

### 7.2 Test corpora

Define and maintain:

- M1.0 metadata/schema corpus (SQLite): tables, keys, FKs, indexes, constraints, triggers, views, generated columns, collations, type edge cases.
- Query-plan/statistics corpus: read-only queries, joins, aggregates, predicates, indexes, missing indexes, plan variability, EXPLAIN outputs, row counts, and expected semantic results.
- Diagnostic rule/rule-pack corpus: positive/negative cases, conflicting evidence, stale/missing data, abstention, uncertainty, and expected outputs.
- Adapter conformance corpus: mandatory/optional capabilities, version/edition variants, semantic edge cases, errors, timeouts, cancellation, read-only enforcement, transactions, and unsupported features.
- Evaluation corpus: task taxonomy, gold answers/evidence, baseline outputs, adversarial/edge cases, permissioned/production-like data, and reproducibility metadata.
- Safety/action corpus: valid/rejected actions, partial failures, locks, rollbacks, approval paths, audit tampering, credential leakage, and LLM/tool misuse.
- CDC/replay future corpus: ordering, duplicates, schema evolution, checkpoints, poison messages, lag, and recovery.

### 7.3 Adapter conformance requirements

At minimum, define:

- Capability ontology and mandatory/optional matrix per engine/version/edition/mode.
- Source identity/version/support and unsupported-feature reporting.
- Semantic mapping and equivalence tests for types, nulls, collation, dates/timezones, numeric precision, JSON/arrays, binary/LOB, functions, identifiers, and errors.
- Query execution/results: binding, streaming, pagination, cancellation, timeouts, row limits, error mapping, plan/statistics access.
- Transactions/consistency: isolation/snapshot support, rollback, savepoints, fail-closed behavior, and freshness/watermark.
- Safety: read-only enforcement at account/connection/query/adapter layers; write/DDL capability; undo/transaction capability; authorization; affected rows.
- Operations: health, latency/error classification, pooling, retry/idempotency, audit, secret references.
- Conformance suite with positive/negative cases, semantic-equivalence checks, version/edition matrix, failure/retry tests, and acceptance evidence.

---

## 8. Corrections to prior audit findings

The prior audit’s rejection verdict is provisional. Specific corrections:

1. **C-02:** The claim that the Phase 01 baseline is absent is no longer true. The baseline exists. The claim that Phase 00/M1.0/Kilo are absent remains true; that is a separate traceability gap (N-01).
2. **H-03:** The list of “missing architectural components” is overstated. The baseline defines eight layers and contracts covering most components. Residual ownership/runbook details remain.
3. **H-10/H-11/H-12:** Reasoning/trace/uncertainty/LLM findings are substantially addressed by baseline §5.3, §8.5, §9.3, ADR-005/009, and §10.2/§10.3. Residual implementation/schema details remain.
4. **H-18/H-19/H-20/H-21:** R0–R3, default-deny, audit/credentials, proposal/execution separation, and undo/recovery are now defined in baseline §8.6, §9.3, §10.1–10.3, FR-POL/FR-AUD, ADR-008/009. Implementation/testing remains.
5. **M-02:** Control/data-plane separation is now documented in §7.3; the prior finding is superseded.
6. **M-10:** The external planner boundary is addressed by §5.5/ADR-006; the prior finding is superseded at direction level.
7. **M-13:** Fail-closed behavior is addressed by §9.1/§10.1; the prior finding is superseded for M1.0/general, with multi-source detail still partial.
8. **M-19:** The baseline explicitly excludes/defers heavyweight components; the prior finding is superseded.
9. **M-01:** The SQLite-only slice is explicitly an M1.0 seam, not Mark I; the prior concern is largely resolved by scope/roadmap separation, though proof obligations/thresholds remain.
10. **M-06:** KB invalidation/freshness is addressed by §8.4/§9.1/FR-KB-004/005; residual policy details remain.
11. **M-11/M-14/M-15/M-16/M-17/M-18/M-20:** These remain partially addressed; the baseline has relevant requirements but not the full operational/verification detail.

---

## 9. Revised architecture verdict

**Conditionally approvable for independent architecture review. Not approved. Not ready to begin Phase 02/M1.0 implementation.**

Rationale:

- The baseline is coherent, explicit, and technically plausible. It defines the product/scope, M1.0/Mark I separation, requirements, architecture, contracts, consistency, R0–R3, threats, ADRs, roadmap, evaluation, and acceptance criteria.
- It correctly rejects dangerous shortcuts: generic federation from scratch, cross-source ACID/global snapshots, LLM authority, autonomous R3 actions, M1.0 writes, and unsupported speedup/ACID claims.
- It preserves a credible Mark I path: M1.0 read-only SQLite, M1.1 second engine/server adapter, M1.2 schema/workload, M1.3 query optimization, M1.4 conditional federation, M1.5/M1.6 limited actions, M1.7 scale/operations.
- It is not fully approvable because the supporting records are absent, the acceptance criteria are self-checked, and the corrective gaps in N-01–N-07 remain. The baseline is a strong design document, not a verified implementation or a complete M1.0 build handoff.

A later review can justify **conditional approval** only after the prerequisites in §10 are met and owner decisions are recorded. This audit does not declare Phase 01 complete or approved.

---

## 10. Exact prerequisites for independent review by OpenCode

1. **Baseline acceptance:** Owner approval/acceptance of the restored baseline, or a formal decision record replacing the self-checked §15 checklist. This audit does not grant that approval.
2. **Document register and traceability:** Provide or explicitly mark out of scope the Phase 00 final decisions, M1.0 build specification, Kilo implementation task, and external research records; add versions/hashes/owners/review status. Correct baseline §17 if those records remain unavailable.
3. **Measurable acceptance criteria:** Replace/expand §15 with M1.0/Mark I exit criteria, thresholds, task taxonomy, gold data, rule fixtures, negative/abstention cases, evaluation protocol, and pre-registered statistics/thresholds.
4. **Adapter conformance requirements/suite:** Add capability ontology/mandatory-optional matrix, semantic-equivalence cases, version/edition matrix, failure/timeout/cancellation/read-only/schema/type-mapping tests, and acceptance evidence before a second engine.
5. **KB integrity/recovery criteria:** Add full KB ontology/ownership/curation, backup/restore/recovery drills, rule-pack format/compatibility matrix, and future signing/trust model.
6. **Action safety/governance:** Add full R0–R3 implementation/approval matrix, secret management/storage/rotation, incident response, formal risk register/abuse cases, proposal/execution tests, and undo/partial-failure drills.
7. **Build/CI/packaging/resource plan:** Add dependency/resource budget, build/CI, packaging/install/update, storage layout, performance/load/failure test plan, and HDD/drive-letter/performance verification.
8. **Engine matrix/federation decision:** Clarify Mark I engine placement (including DuckDB), exact PostgreSQL version/install/test gate, support/curation policy, and federation engine/alternatives decision.
9. **Re-audit and owner decisions:** Re-run this corrective audit against the updated baseline, record owner decisions for §16 open items and new gaps, and confirm no implementation/Phase 02 has started.
10. **Independent review package:** Provide the baseline, four prior audits, this corrective audit, the updated decision register/open questions/revised proposal (if revised), the document register, test/conformance plan, and owner acceptance/decision record.

Until then, Phase 01 remains **conditionally approvable for review only**, not approved, and not ready for implementation.

---

## 11. Remaining open decisions and risks

- Baseline §16 open decisions: engine list/count, federation engine, GUI/CLI/TUI, PostgreSQL version/install/test gate, secret storage, HDD, SLOs, rule engine, R1 operation timing/scope.
- New open items: acceptance thresholds/task taxonomy/gold data; adapter conformance suite/test IDs; KB ontology/ownership/recovery drills; rule maintenance/conflict resolution; full CDC/replay/checkpoints/poison/schema evolution; secret management/approval workflow/incident response/risk register; build/CI/packaging/dependency budget; engine matrix/DuckDB placement; PDF/HDD verification; document register for absent records.
- Risks: premature M1.0 implementation before thresholds/conformance; treating a self-checked checklist as independent approval; assuming baseline completeness because it is text; underestimating adapter semantic/failure complexity; over-promising federation/consistency; allowing LLM/tool expansion without non-authoritative controls; losing audit/provenance through informal KB/rule edits.

---

## 12. Preservation and audit conclusion

All previous audit records are preserved. The four prior documents remain available; this corrective audit adds dispositions and new findings without deleting them. The four prior documents should receive corrective addenda pointing to this document and the specific baseline sections.

**Conclusion:** The restored baseline substantially addresses the prior audit’s central concern that the architecture could not be evaluated. It is a credible candidate engineering contract and conditionally approvable for independent review. It is not approved, not complete, and not ready for Phase 02/M1.0 implementation. The next step is closure of N-01–N-07, owner acceptance/decisions, and a re-audit, not implementation.
