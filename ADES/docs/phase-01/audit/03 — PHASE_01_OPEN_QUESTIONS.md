# 03 — PHASE_01_OPEN_QUESTIONS

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System), Mark I  
**Phase:** 01 — Requirements & System Architecture Audit  
**Date:** 2026-12-25  
**Purpose:** Record unresolved architectural questions, conflicting requirements, decisions that cannot responsibly be made yet, and the experiments/prototypes needed to resolve them.

**Status:** These are open questions, not approvals or implementation instructions. Phase 01 has a strict no-implementation, no-install, no-service-change, no-write-to-source-databases boundary. Any experiment described below requires explicit approval before execution. The Task 001 SQLite experiments are prior evidence (E3), not Phase 01 experiments.

**Evidence classes:** **E1** authoritative documentation/standards; **E2** credible research/practice; **E3** verified experimentally/inspected; **E4** engineering hypothesis/recommendation; **E5** unresolved/insufficient evidence. “P01” is the Phase 01 assignment; “RECON” and “EXPERIMENT” are the Task 001 reports; “REPO” is direct repository inspection.

---

## 1. Baseline and documentation questions

1. **Where is the authoritative Phase 01 requirements/architecture document?** It is referenced by the assignment but absent from the repository. REPO/E1/E5.
2. **What exactly did the Phase 00 final decisions decide?** No Phase 00 decisions register exists; the Task 001 reports are not a decisions register. REPO/E5.
3. **What is the M1.0 build specification, and what are its exit criteria?** It is absent. REPO/E5.
4. **What is the Kilo implementation task, scope, and acceptance criteria?** It is absent. REPO/E5.
5. **What does “Mark I phases.pdf” contain?** It is a 3-page, image-based PDF with no text layer. This model cannot view images, and no OCR tool is installed. Its content is unverified. PDF inspection/E5.
6. **Should the PDF be converted to text/OCR, replaced with Markdown, or formally declared out of scope?** This is an owner/documentation decision. E4/E5.
7. **Which documents are authoritative when they conflict?** A document register, ownership, review status, and versioning rule are needed. E4/E5.
8. **Is the ADES workspace intentionally untracked inside the OriginLab git repository?** The git root is `D:\Projects\OriginLab`; only `README.md` is tracked. Committing policy is an owner decision. REPO/E1/E5.
9. **Are there omitted documents outside this workspace (network, shared drive, prior branch)?** They were not found locally. REPO/E5.

---

## 2. Product, scope, and success questions

10. **What problem does ADES solve that existing database inspection, runbooks, and advisors do not?** No product statement exists. P01 §2.A; E5.
11. **Who are the primary users, and what decisions do they make?** DBA, developer, analyst, operations, or a mix? The answer affects UI, safety, and evaluation. E5.
12. **What is the decision catalog?** Which expert decisions are in scope: diagnosis, optimization, schema design, query selection, migration, capacity, security, action recommendation? P01 §2.A; E5.
13. **What are measurable outcomes for Mark I?** Latency-to-insight, decision quality, reduced manual effort, prevented incidents, correct recommendations, safety incidents, cost? No metrics are defined. P01 §2.I; E5.
14. **What is explicitly out of scope for M1.0 and Mark I?** No non-goals exist. E5.
15. **Is ADES primarily a read-only advisor, a reasoning/explanation system, an action recommender, or an action executor?** This determines architecture and safety. P01 §2.A/H; E5.
16. **What does “expert system” mean operationally?** Evidence-based reasoning, explainable traces, uncertainty/abstention, knowledge maintenance, and evaluation—or simply sophisticated metadata queries? P01 §2.E/I; E5.
17. **What are the M1.0 exit criteria and the Mark I destination criteria?** They are absent. P01 §2.A; E5.
18. **What is the expected scale: number of sources, databases, rows, queries, users, concurrent sessions, and action volume?** No requirements exist. E5.
19. **What data sensitivity, privacy, residency, and retention constraints apply?** No data-handling policy exists. E5.
20. **What does “narrow initial prototype” preserve?** The assignment says it must preserve a credible path to Mark I, but the path is not defined. P01 §2.A; E5.

---

## 3. Architecture and implementation questions

21. **What exactly are the Rust module boundaries, ownership, and prohibited dependencies?** No component map or ADR exists. P01 §2.B; E5.
22. **What is the control plane / data plane interface, and where are policy enforcement points?** No design exists. P01 §2.B; E5.
23. **What is the persistence architecture for knowledge, rules, audit, cache, and ephemeral data?** No storage design exists. P01 §2.B/D; E5.
24. **What is the concurrency model: single process, async tasks, thread pools, connection pools, locking, and backpressure?** No design exists. P01 §2.B; E5.
25. **What are the failure modes and degradation behavior when a source, KB, rule engine, or LLM is unavailable?** No design exists. P01 §2.B/H; E5.
26. **What is the build/CI/packaging/distribution plan?** None exists. P01 §2.J; E5.
27. **What is the dependency budget, and which dependencies are considered unnecessary?** No budget exists. P01 §2.J; E5.
28. **Is a modular monolith sufficient for the full Mark I roadmap, or is a modular architecture with a future service boundary needed?** This depends on scale/team/operational requirements. P01 §2.B; E4/E5.
29. **How will the system be tested: unit, integration, contract, fault-injection, performance, security, safety, and end-to-end?** No test plan exists. P01 §2.I; E5.
30. **How will architecture boundaries be enforced in CI?** No CI or dependency-rules mechanism exists. P01 §2.B; E4/E5.
31. **How will configuration, secrets, and environment-specific settings be managed?** No design exists. P01 §2.H/J; E5.
32. **How will updates, migrations, backups, and rollback work for the application and its stores?** No design exists. P01 §2.D/H/J; E5.

---

## 4. Heterogeneous database fabric and federation questions

33. **Which engines are in scope for M1.0, and which are Mark I?** SQLite only? SQLite + PostgreSQL? DuckDB? Curated engines? No engine matrix exists. P01 §2.C; E5.
34. **What is the minimum adapter contract, and which capabilities are mandatory versus optional?** No contract exists. P01 §2.C; E5.
35. **How should engine/version/edition capabilities be represented and discovered?** No capability model exists. P01 §2.C; E5.
36. **How should semantic differences (types, null ordering, collation, dates/timezones, JSON/arrays, functions, identifiers, errors) be mapped and tested?** No semantic mapping exists. P01 §2.C/F; E5.
37. **How should read-only enforcement work at the account, connection, query, and adapter layers?** No design exists. P01 §2.H; E5.
38. **What transaction/isolation/snapshot capabilities must each adapter expose, and what happens when a capability is missing?** No design exists. P01 §2.C/G; E5.
39. **What is the federation/planning boundary, and which existing components (Calcite, Trino, DuckDB, foreign-data wrappers, materialization) should be considered?** No integration/alternatives analysis exists. P01 §2.C; E5.
40. **What use cases justify federation versus copying/materializing data?** No use cases exist. P01 §2.C/G; E5.
41. **How will pushdown, residual execution, and semantic equivalence be validated?** No design exists. P01 §2.F; E5.
42. **How will ADES avoid duplicating a query planner/optimizer?** No boundary or alternatives analysis exists. P01 §2.C/F; E2/E5.
43. **What is the curation/support policy for engines, versions, and drivers?** None exists. P01 §2.C; E5.
44. **How will adapter failures, retries, timeouts, cancellations, and partial results be handled?** No design exists. P01 §2.B/C; E5.

---

## 5. Knowledge, evidence, and reasoning questions

45. **What is the KB ontology/schema, and what are the entity/relationship/fact/observation/rule types?** No schema exists. P01 §2.D; E5.
46. **How should evidence be graded, and what is the difference between observation, fact, inference, documentation, user input, and LLM output?** No evidence model exists. P01 §2.D/E; E5.
47. **How should provenance be recorded and displayed?** No provenance model exists. P01 §2.D; E5.
48. **How should freshness, validity times, TTL, source changes, re-verification, supersession, and revocation work?** No invalidation model exists. P01 §2.D/G; E5.
49. **How should conflicting evidence be resolved, and who decides?** No conflict-resolution policy exists. P01 §2.D/E; E5.
50. **How should the KB be versioned, atomic-updated, backed up, restored, and recovered?** No design exists. P01 §2.D; E5.
51. **Who owns/curates the KB, and what is the review/approval workflow?** None exists. P01 §2.D; E5.
52. **How should rule packs be formatted, versioned, tested, composed, and compatibility-checked?** No rule-pack format exists. P01 §2.D/E; E5.
53. **Is future signing/integrity required, and what is the trust model?** No signing plan exists. P01 §2.D; E4/E5.
54. **What rule language/decision-table/constraint semantics should be used?** No language exists. P01 §2.E; E5.
55. **Which reasoning engine, if any, is justified: Rete, CLIPS, Drools, Datalog, Bayesian, or hybrid?** No workload/complexity analysis exists. P01 §2.E; E4/E5.
56. **How should uncertainty be represented, calibrated, and communicated?** No model exists. P01 §2.E; E5.
57. **How should conflicting evidence and abstention work, including when to decline rather than answer?** No policy exists. P01 §2.E; E5.
58. **What must a reasoning trace contain, and how is it made reproducible?** No trace format exists. P01 §2.E; E5.
59. **What LLM tasks are allowed, with what tools/permissions, and how is output validated/provenanced?** No LLM policy exists. P01 §2.E/H; E5.
60. **How can prompt injection, tool misuse, and LLM-driven policy bypass be prevented/tested?** No threat model/tests exist. P01 §2.E/H; E5.

---

## 6. Query intelligence, consistency, and data coordination

61. **What schema-analysis, workload-observation, and query-plan-analysis capabilities are in scope for M1.0?** No roadmap exists. P01 §2.F; E5.
62. **What data can be collected from sources, with what consent/redaction/retention?** No observability policy exists. P01 §2.F; E5.
63. **How should engine-specific query semantics and plan formats be modeled?** No dialect/plan model exists. P01 §2.F; E5.
64. **When is predicate pushdown safe, and how is residual execution/result verification performed?** No design exists. P01 §2.F; E5.
65. **What is the boundary between ADES intelligence and an external query planner/execution engine?** No boundary exists. P01 §2.C/F; E5.
66. **What consistency guarantee applies to each future query/report class?** No matrix exists. P01 §2.G; E5.
67. **What are the per-source isolation/snapshot/freshness contracts?** None exists. P01 §2.G; E5.
68. **When can ADES claim “consistent,” “current,” or “as-of” for multi-source data?** No terminology/contract exists. P01 §2.G; E5.
69. **What CDC/replay design is needed for future multi-source operation, and what are the ordering/schema-evolution/poison-message rules?** No design exists. P01 §2.G; E5.
70. **How should stale/unavailable sources be represented, and when should ADES fail closed versus warn/decline?** No policy exists. P01 §2.G/H; E5.
71. **How will idempotency, retries, duplicates, and reconciliation work for coordinated operations?** No design exists. P01 §2/G/H; E5.
72. **What are the unsupported assumptions that must be documented as non-guarantees?** No assumptions register exists. P01 §2.G; E5.

---

## 7. Security, safety, autonomy, and actions

73. **What exactly are R0–R3, with examples, effects, reversibility, and approval levels?** The labels are referenced but not defined. P01 §2.H; E5.
74. **What is the autonomy level for M1.0: advisory only, read-only, proposed actions, or automated writes?** This is a key product/safety decision. P01 §2.H; E5.
75. **What must remain human-approved?** Writes, deletes, DDL, credential access, source onboarding, production actions, KB/safety changes? No matrix exists. P01 §2.H; E5.
76. **How is default-deny implemented across source access, operations, capabilities, and users?** No design exists. P01 §2.H; E5.
77. **How is read-only enforced defense-in-depth rather than a single code check?** No design exists. P01 §2.H; E5.
78. **How are credentials stored, referenced, rotated, audited, and prevented from appearing in KB/logs/proposals?** No secret-management design exists. P01 §2.H; E5.
79. **What are the trust boundaries and threat model, including prompt injection, insider risk, source compromise, and audit tampering?** No threat model exists. P01 §2.H; E5.
80. **What audit schema and integrity mechanism are required (append-only, hash chain, signing, retention)?** No audit design exists. P01 §2.H; E5.
81. **How are action proposals typed, scoped, expired, and re-validated at execution?** No protocol exists. P01 §2.H; E5.
82. **What undo/recovery/compensating-action and partial-failure behavior is required before automated writes?** No plan exists. P01 §2.H; E5.
83. **What safety tests are required: unauthorized access, policy bypass, partial writes, lock/rollback, audit integrity, LLM misuse?** No test plan exists. P01 §2.H/I; E5.
84. **What incident response and human-escalation process applies?** None exists. P01 §2.H; E5.

---

## 8. Evaluation, deployment, and resource questions

85. **What tasks/domains constitute the evaluation, and what is the ground truth?** No task taxonomy/gold data exists. P01 §2.I; E5.
86. **Which baselines will be used: native inspection, deterministic runbooks, existing advisors, ADES, and a metadata-only control?** The assignment names some; implementations/selection are undecided. P01 §2.I; E5.
87. **How should false positives/negatives, abstention, evidence quality, semantic correctness, calibration, and reproducibility be measured?** Metrics are conceptually named but not operationalized. P01 §2.I; E5.
88. **What acceptance thresholds justify “measurable value” and “expert-system capability”?** None exists. P01 §2.I; E5.
89. **How will safety/action evaluation be separated from recommendation quality?** No plan exists. P01 §2.H/I; E5.
90. **How will the evaluation avoid contamination, LLM self-grading, and cherry-picking?** No protocol exists. P01 §2.I; E4/E5.
91. **What is the resource budget, and which dependencies/services are unnecessary?** No budget/policy exists. P01 §2.J; E5.
92. **Is GPU/ML in scope for Mark I, and what are the VRAM/power constraints?** The machine has 6 GB VRAM and a 50 W cap; no scope exists. P01 §2.J; RECON §2.3/§5; E3/E5.
93. **Does the “additional internal HDD” in the assignment exist?** RECON found only one 512 GB NVMe disk with C:/D: partitions. This must be verified/corrected. P01 §2.J; RECON §2.4; E3/E5.
94. **What are the build/CI/packaging/update/backup requirements for the local-first application?** None exists. P01 §2.J; E5.
95. **What performance/resource claims are permitted, and how will they be measured without inventing benchmarks?** No test plan exists. P01 §2.J; E5.

---

## 9. Conflicting or tensioning requirements

| Tension | Why it conflicts | Resolution needed |
|---|---|---|
| Narrow M1.0 vs credible Mark I path | A too-niche slice may not validate heterogeneous/action architecture; too broad a slice raises risk/scope. | Define architectural proof obligations and explicit non-proven claims. P01 §2.A/C. |
| Local-first/minimal dependencies vs heterogeneous engine support | Multiple engines, federation, CDC, and services increase dependencies/complexity. | Capability-based adapters, curated engine policy, external components only when justified. P01 §2.B/C/J. |
| Automation vs human approval | Autonomy improves speed; safety/accountability may require approval. | Define R0–R3, risk-based approval matrix, and tested undo/recovery before writes. P01 §2.H. |
| Real-time/freshness vs consistency | Strong consistency/snapshots may limit freshness/scale; CDC/replay adds complexity. | Define per-source/query-class guarantees and staleness/fail-closed behavior. P01 §2.G. |
| LLM convenience vs non-authoritative evidence | LLMs can improve extraction/explanation but may hallucinate or follow injected instructions. | Constrain tools, validate output, require provenance, deterministic final policy. P01 §2.E/H. |
| Sophisticated reasoning engine vs maintainability | Rete/Drools/etc. may add power but complexity/lock-in. | Start deterministic; evaluate engines against rule workload, explainability, maintenance, and cost. P01 §2.E. |
| Flexibility/heterogeneity vs security/simplicity | Many engines/versions expand attack surface and support burden. | Curated engines, capability gates, conformance tests, explicit unsupported cases. P01 §2.C/H. |
| Measurable value vs evaluation cost | Rigorous gold data/baselines are expensive; weak metrics risk false claims. | Phase evaluation; start with high-value tasks and baselines, pre-register thresholds. P01 §2.I. |

---

## 10. Decisions that cannot responsibly be made yet

1. M1.0 scope and exit criteria (without product/scope charter and architecture baseline). E5.
2. Whether the first slice is SQLite-only or includes a second engine/federation prototype. E5.
3. The adapter contract depth and capability ontology. E5.
4. KB schema, ownership, curation, evidence grading, and update/recovery protocol. E5.
5. Reasoning engine choice and rule language. E5.
6. R0–R3 definitions and autonomy level. E5.
7. Consistency levels/CDC/replay scope. E5.
8. Evaluation tasks, gold data, baselines, and acceptance thresholds. E5.
9. Dependency/resource budget and packaging/distribution. E5.
10. Whether to use an external planner/federation component or keep planning inside ADES. E5.
11. Whether the PDF is authoritative, needs OCR/text conversion, or is out of scope. E5.
12. Whether to commit the ADES workspace / change repository policy. Owner decision; not an architecture question. E1/E5.

---

## 11. Experiments or prototypes needed (require approval before execution)

| Experiment/prototype | Question it resolves | Why it is needed | Approval/notes |
|---|---|---|---|
| Adapter conformance spike: SQLite reference adapter + PostgreSQL/DuckDB capability probes | Is a capability-based contract sufficient for heterogeneous engines? | No contract/implementation exists; heterogeneity is a high-risk assumption. | Requires approval; may install/use engines or use existing facilities. No source writes. |
| KB atomic-update/rollback/recovery drill | Can the KB support atomic commits, rollback, backup/restore, and recovery? | KB is safety-critical; no design exists. | Isolated test store; no production data. Approval required. |
| Rule/LLM boundary prototype: deterministic validation vs LLM-proposed explanations | Can LLM output remain non-authoritative and still useful? | Tests the hard constraint and prompt-injection/tool-use risks. | Isolated sandbox; no real credentials/sources. Approval required. |
| Query pushdown/equivalence prototype: local vs attached/foreign engine | Are pushdown transformations semantically safe, and when is residual execution needed? | Query intelligence/federation claims cannot be assumed. | Approval required; use isolated databases. |
| Evaluation baseline prototype: metadata-only control vs deterministic runbook vs ADES-like advisor | Can evaluation distinguish expert-system value from metadata reporting? | No gold data/baselines exist; value claims would otherwise be unsupported. | Requires dataset/task design; approval and data-handling review. |
| Action-safety sandbox: proposal/execution separation, undo/recovery, partial failure | Are action-safety requirements enforceable and recoverable? | No code/tests exist; automated writes are high risk. | Isolated test environment; no source writes/production data. Approval required. |
| Resource/performance harness on the actual machine | What are realistic resource/latency limits for SQLite/DuckDB/adapters? | RECON/EXPERIMENT provide limited data; no ADES benchmarks exist. | Use isolated datasets; no invented guarantees; approval if installs/loads are needed. |

No experiment in this table has been executed under Phase 01. The Task 001 SQLite experiments are separate prior work.

---

## 12. Closing note

The most consequential open question is not a technical detail: **what is the actual proposed architecture, and what evidence supports it?** Until the baseline documents exist, most questions above cannot be answered responsibly. The second most consequential is **what autonomy level ADES is intended to reach**, because it determines whether read-only advisory work is sufficient for M1.0 or whether action safety, undo/recovery, and human-approval machinery become critical path items.

Phase 01 remains blocked on baseline completion and owner decisions. No implementation, installation, service start/stop, source write, or configuration change was performed.

---

## 13. Corrective addendum — baseline restored 2026-12-25

**Supersession notice:** The prior open-question list was created without the restored baseline. The baseline now exists at `docs/phase-01/ADES_MARK_I_PHASE_01_REQUIREMENTS_AND_ARCHITECTURE.md` (35,325 B). This addendum preserves all 95 prior questions and records which baseline sections answer them. It does not delete prior questions.

### Baseline impact by question group

| Prior group | Questions | Baseline impact | Remaining open items |
|---|---:|---|---|
| Baseline/documentation | 1–9 | Q1/Q2/Q3/Q4 are partly resolved: the Phase 01 baseline is present; Phase 00/M1.0/Kilo documents are still absent. Q5 remains unresolved: PDF is image-based/unreadable. Q7/Q8/Q9 remain open: document register, commit policy, outside-workspace records. | N-01/N-08. |
| Product/scope/success | 10–20 | Q10–Q17 are largely answered by §2.1–2.4/§3/§4.1/§4.2: expert-system identity, users/trust, decision scope, M1.0/Mark I separation, and exclusions. Q18/Q19 remain open: exact scale/data sensitivity. Q20 is partly answered by the M1.0/Mark I scope distinction. | N-02; exact decision catalog/scale/privacy. |
| Architecture/implementation | 21–32 | Q21–Q25/Q28–Q32 are largely answered by §7/§8/§11/§12: layers, control/data plane, contracts, ADRs, deployment, resource strategy, concurrency/failure direction. Q26/Q27/Q30/Q31/Q32 retain build/CI/packaging/config/secret/migration details. | N-06; explicit dependency/CI/packaging/config/secret/migration design. |
| Heterogeneous fabric/federation | 33–44 | Q33–Q38/Q41–Q44 are partly answered by §5.1/§8.1–8.4/§9.2/ADR-004/§13: capabilities, semantics, consistency, adapter lifecycle, failures, and PostgreSQL first. Q39/Q40 retain federation alternatives/use cases; Q34–Q36 retain conformance/semantic mapping details. | N-03/N-07; engine matrix/DuckDB placement, conformance suite, semantic/plan-format catalog, alternatives analysis. |
| Knowledge/evidence/reasoning | 45–60 | Q45–Q53/Q54–Q58 are partly answered by §5.3/§8.4/§8.5/§9.3/ADR-003/005/009: KB/evidence/provenance/versioning/invalidation, rule packs, deterministic rules, traces/abstention, LLM boundary. Q51/Q53/Q56/Q59/Q60 retain ownership/curation, signing/calibration, trace schema, LLM tools, and prompt-injection testing details. | N-04; full ontology/ownership/recovery drills, rule-pack format/compatibility/signing, calibration/trace/LLM policy/tests. |
| Query intelligence/consistency | 61–72 | Q61–Q68 are partly answered by §5.4/§5.5/§9.1/§9.2/ADR-007: staged work, no inferred workload, semantics, pushdown/residual/equivalence, query/report classes, no cross-source ACID. Q62/Q63/Q66–Q72 retain observability/consent/retention, dialect/plan model, CDC full design, stale policy, idempotency/reconciliation, assumptions register. | N-04/N-05; full CDC/replay/checkpoints/poison/schema evolution, retention/consent, multi-source stale policy. |
| Security/safety/actions | 73–84 | Q73–Q82 are largely answered by §8.6/§9.3/§10.1–10.3/FR-POL/FR-AUD/ADR-008/009: R0–R3, default-deny, read-only, secrets/audit, proposal/execution, undo/recovery, safety tests. Q83/Q84 retain formal safety/incident test and response details. | N-05; full approval matrix, secret storage/rotation, risk register/incident response, drills/tests. |
| Evaluation/deployment/resources | 85–95 | Q85–Q90 are partly answered by §14/§15: baselines/metrics/anti-claim rules. Q91–Q95 are partly answered by §6/§11/§12/§13: resource strategy, GPU optional, HDD uncertainty, build/update, performance limits. Q88/Q90/Q92–Q95 retain thresholds/statistics/contamination/GPU scope/build/HDV/performance details. | N-02/N-06; task taxonomy/gold data/thresholds/statistics, dependency/build/CI/packaging, GPU/ML scope, HDD verification, performance test plan. |

### Decisions that remain genuinely open

1. Engine list/count and DuckDB/PostgreSQL placement (baseline §16.1).
2. Federation engine/approach: Calcite, Trino, internal, or defer (§16.2).
3. GUI/CLI/TUI form (§16.3).
4. PostgreSQL version/install/test gate (§16.4).
5. Secret storage/references/rotation mechanism (§16.5).
6. HDD drive letter/performance verification (§16.6).
7. Production latency/throughput SLOs after baseline measurement (§16.7).
8. Final reasoning engine approach: none/bounded/custom/external (§16.8).
9. R1 automation timing/scope after M1.0 (§16.9).
10. Acceptance thresholds, task taxonomy, gold data, and evaluation corpora (**N-02**).
11. Adapter conformance suite/test IDs and semantic/version matrix (**N-03**).
12. KB ontology/ownership/recovery drills and rule-pack format/compatibility/signing (**N-04**).
13. Secret management, approval workflow, incident response, risk register, and recovery drills (**N-05**).
14. Build/CI/packaging/dependency/resource budget and performance/load/failure test plan (**N-06**).
15. Document register/PDF/HDD verification and absent-record disposition (**N-01/N-08**).

### Experiments/prototypes

The prior experiment table remains valid. The baseline reduces some questions (it now specifies requirements), but the following still require approval-gated execution/verification: adapter conformance spike, KB recovery drill, LLM/rule boundary prototype, query equivalence/pushdown prototype, evaluation baseline prototype, action-safety sandbox, and resource/performance harness. None has been executed under Phase 01. The Task 001 SQLite experiments remain separate prior evidence.

**Corrective conclusion:** The baseline answers a large portion of the prior open questions at design level. The remaining questions are concentrated in measurable acceptance/thresholds, conformance/corpora, KB recovery/ownership, governance/secret/incident detail, build/CI/packaging, engine/federation specifics, and provenance. Phase 01 is conditionally approvable for independent review only after those are closed and owner decisions are recorded; it is not approved and not ready for implementation.

