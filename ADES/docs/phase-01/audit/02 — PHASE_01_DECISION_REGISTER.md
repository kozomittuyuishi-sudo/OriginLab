# 02 — PHASE_01_DECISION_REGISTER

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System), Mark I  
**Phase:** 01 — Requirements & System Architecture Audit  
**Date:** 2026-12-25  
**Purpose:** Record significant decisions, the audit assessment, justification, dependencies, consequences, required evidence, and owner approval.

**Rules:**

- The original Phase 01 baseline is not modified. This register records assessments and recommended corrections; it does not silently replace approved or existing decisions.
- Assessment values are **accept**, **revise**, **reject**, or **defer**. Conditional wording is included only as a dependency on evidence/owner approval.
- Evidence classes: **E1** authoritative documentation/standards; **E2** credible research/practice; **E3** verified experimentally or by direct inspection; **E4** engineering hypothesis/recommendation; **E5** unresolved/insufficient evidence.
- “P01” refers to the Phase 01 assignment in the current request. “RECON” and “EXPERIMENT” refer to the two Task 001 reports. “REPO” means direct repository inspection on 2026-12-25.
- Every decision requiring project-owner approval is marked. The audit does not grant that approval.

---

## D-001 — Product identity: database expert system, not connector or SQL chatbot

**Current proposal:** ADES should be a database expert system rather than a database connector or SQL chatbot. **P01 §2.A**.

**Assessment:** Revise. The identity is directionally correct but not yet grounded in a product/scope charter, decision catalog, users, tasks, or measurable outcomes.

**Technical justification:** An expert system must justify itself through expert decisions, evidence quality, reasoning traceability, and measurable outcomes. A connector or SQL chatbot may be useful components, but they are not sufficient product claims. Without a scope, “expert system” is a label. **E4/E5**.

**Dependencies:** Product/scope charter; user/task analysis; decision catalog; non-goals; M1.0/Mark I boundaries; evaluation plan.

**Consequences:** If unresolved, the team may build a metadata/chat tool and later struggle to prove expert-system value or justify complexity.

**Evidence required:** Product/scope charter; use cases; decision catalog; measurable outcomes; non-goals; baseline comparison plan.

**Approval required:** Project owner.

---

## D-002 — M1.0 scope: SQLite-only vertical slice

**Current proposal:** A narrow SQLite-only initial prototype / vertical slice. **P01 §2.A, §2.C, §2.I; task table.**

**Assessment:** Defer. It can be acceptable only if explicitly defined as an architectural seam test and read-only safety spike, not as proof of the full heterogeneous/actionable system.

**Technical justification:** SQLite is embedded, reproducible, and useful for a first slice. However, it cannot validate heterogeneous adapters, cross-source federation, PostgreSQL/DuckDB semantics, CDC, or automated write safety. A SQLite-only demo may create false architectural confidence. **E3/E4/E5**.

**Dependencies:** Adapter contract; knowledge/evidence model; reasoning/trace design; action-safety model; evaluation plan; M1.0 exit criteria.

**Consequences:** If M1.0 is treated as the product, the architecture may be under-validated. If it is treated as a seam test, it is a reasonable first step.

**Evidence required:** M1.0 charter with proof obligations; explicit “what this slice does not prove” list; exit criteria; test plan.

**Approval required:** Project owner.

---

## D-003 — Separation of M1.0 and the full Mark I destination

**Current proposal:** M1.0 and the complete Mark I destination must be clearly separated. **P01 §2.A**.

**Assessment:** Revise. No verifiable M1.0 or Mark I definition currently exists.

**Technical justification:** Without a destination and exit criteria, scope can drift from a useful read-only prototype to an unsupported promise of heterogeneous federation and autonomous actions. Separation also controls risk and evaluation. **E4/E5**.

**Dependencies:** Product charter; roadmap; M1.0 spec; architecture baseline; resource plan.

**Consequences:** Unclear separation risks scope creep, underestimated work, and premature automation/writes.

**Evidence required:** M1.0 charter/spec; Mark I destination/roadmap; explicit non-goals; phased exit criteria.

**Approval required:** Project owner.

---

## D-004 — Rust modular monolith

**Current proposal:** A Rust modular monolith for ADES Mark I. **P01 §2.B**.

**Assessment:** Accept — conditional on enforced boundaries, data ownership, dependency rules, and an ADR. The decision itself is reasonable; the boundary discipline is not yet evidenced.

**Technical justification:** Rust suits a local-first, performance-sensitive, single-machine system with strong type/safety guarantees. A modular monolith fits a small team and avoids distributed-system complexity early. But “modular” must be enforced by interfaces, ownership, dependency rules, and tests; otherwise it can become a big ball of mud. **E2/E4**.

**Dependencies:** Component/interface map; data ownership; build/CI; ADR; deployment model; evaluation harness.

**Consequences:** Strong boundaries improve testability and evolution; weak boundaries create coupling and make future engine/federation changes costly.

**Evidence required:** Architecture decision record; module/component map; dependency rules; build/CI checks; data ownership matrix; failure model.

**Approval required:** Project owner (with architecture review).

---

## D-005 — Control plane / data plane separation

**Current proposal:** The assignment requires evaluation of separation between control plane and data plane. **P01 §2.B**. No explicit design is present.

**Assessment:** Revise. Treat separation as a required architectural property, not an optional style.

**Technical justification:** The control plane should own intent, policy, knowledge, reasoning, planning/recommendation, action proposal, and audit. The data plane should own source connections, execution, metadata, transactions, and streaming. Policy must not be delegated to raw source execution, and source failures should not silently become safety decisions. **E2/E4**.

**Dependencies:** Adapter/executor design; policy engine; action proposal/execution protocol; failure model; audit.

**Consequences:** Clear separation improves safety, testability, and replacement of adapters/planners. Blurring them creates bypass risk and operational complexity.

**Evidence required:** Component diagram; interface contracts; policy enforcement points; failure modes; threat model; tests.

**Approval required:** Project owner (architecture).

---

## D-006 — Source-adapter architecture and minimum adapter contract

**Current proposal:** A source-adapter architecture for multiple database engines; evaluate the minimum adapter contract; represent engine/version capabilities and semantic differences. **P01 §2.C**.

**Assessment:** Revise. The adapter direction is sound, but the contract must be capability-based, versioned, and backed by conformance tests before a second adapter is added.

**Technical justification:** Heterogeneous engines differ in consistency, transactions, types, functions, pushdown, error semantics, and deployment. A thin “query” interface hides those differences. Capability profiles and semantic mappings make limits explicit; conformance tests prevent false assumptions. **E2/E4**.

**Dependencies:** Engine matrix; capability ontology; adapter interface; semantic mapping; conformance suite; connection/security model.

**Consequences:** A strong contract reduces adapter duplication and integration risk. A weak contract causes subtle incorrectness and limited federation.

**Evidence required:** Adapter contract; capability model; engine/version matrix; conformance tests; semantic-equivalence cases; failure/retry tests.

**Approval required:** Project owner (architecture).

---

## D-007 — Do not build a generic federation engine from scratch without strong justification

**Current proposal:** Evaluate where a federation/planning engine could integrate without making ADES dependent on one implementation; do not recommend building a generic federation engine from scratch without strong justification. **P01 §2.C**.

**Assessment:** Accept. Defer generic federation; use existing planner/federation components only when a use case and evaluation justify them.

**Technical justification:** Trino/Calcite-style systems already address distributed query planning/federation. Reimplementing them is high-cost and high-risk. ADES’s differentiated value is more likely in expert evidence, provenance, knowledge, policy, recommendations, and action safety. **E2/E4**.

**Dependencies:** Use cases; federation requirements; alternatives analysis; internal query/plan interface; evaluation.

**Consequences:** Avoiding a generic engine reduces scope and duplication. If federation is essential, ADES must define a thin integration/planning boundary and accept the operating/licensing/performance implications.

**Evidence required:** Use cases; alternatives analysis; integration options (Calcite/Trino/DuckDB/foreign data wrappers/materialization); performance/cost evaluation; security model.

**Approval required:** Project owner.

---

## D-008 — Treat the knowledge base as a safety-critical subsystem

**Current proposal:** Evaluate the knowledge base, capability profiles, observations, facts, evidence, provenance, and freshness; treat the KB as safety-critical; address versioning, validation, invalidation, atomic updates, integrity, rollback, recovery, rule-pack testing, compatibility, and future signing. **P01 §2.D**.

**Assessment:** Accept. The safety-critical framing is correct; the concrete schema, update protocol, and recovery model still require design.

**Technical justification:** A KB can directly influence recommendations and actions. Corruption, stale facts, unauthorized edits, or silent conflicts can cause unsafe or unjustified output. Versioning, provenance, atomicity, backup/restore, and audit are appropriate controls. **E2/E4**.

**Dependencies:** KB schema/ontology; storage; evidence/provenance model; update/commit protocol; backup/recovery; access control; rule-pack format; audit.

**Consequences:** Treating the KB as safety-critical increases engineering rigor and operational cost but reduces the risk of authoritative incorrect knowledge.

**Evidence required:** KB schema/ontology; provenance/evidence model; versioning/epochs; atomic update/rollback design; backup/restore drills; access control; recovery tests; rule-pack format/tests.

**Approval required:** Project owner (with security/architecture review).

---

## D-009 — KB versioning, invalidation, evidence, provenance, and atomicity

**Current proposal:** Knowledge should be versioned, validated, invalidated, atomically updated, integrated, rolled back, and recovered; rule packs need testing/compatibility/future signing. **P01 §2.D**.

**Assessment:** Revise. These are necessary requirements, but the specific models (epochs, hashes, evidence grades, freshness, supersession, signing) are not yet specified.

**Technical justification:** Without immutable versions and explicit invalidation, stale or conflicting knowledge can be treated as current. Without provenance, audit and repair are difficult. Atomicity/recovery are essential for a safety-critical store. Signing may be useful for rule/knowledge integrity, but the trust model and format must be defined first. **E2/E4**.

**Dependencies:** KB schema; storage/transaction model; provenance/evidence model; curation workflow; rule-pack format; security/trust model; backup/recovery.

**Consequences:** Strong versioning/integrity improves auditability and rollback but adds complexity and operational burden.

**Evidence required:** Data model; version/hash scheme; update/rollback/recovery tests; invalidation/freshness rules; evidence-grading rubric; rule-pack compatibility/signing plan.

**Approval required:** Project owner (architecture/security).

---

## D-10 — Deterministic rules first; defer reasoning-engine selection

**Current proposal:** Evaluate deterministic rules, decision tables, constraints, and possible future reasoning engines; assess Rete, CLIPS, Drools, Datalog, Bayesian reasoning, or hybrid; do not select a framework merely because it is sophisticated. **P01 §2.E**.

**Assessment:** Accept — deterministic rules/decision tables/constraints should be the normative first path; engine selection should be deferred until a rule workload and evaluation justify it.

**Technical justification:** Deterministic rules are transparent, testable, and auditable. General engines add complexity and may not fit the domain. Rete/CLIPS/Drools may be justified for large/complex/dynamic rule sets; Datalog for recursive/relational rules; Bayesian reasoning for uncertainty; a hybrid may be appropriate. Sophistication is not a selection criterion. **E2/E4**.

**Dependencies:** Rule taxonomy; rule-pack format; engine abstraction; traces/uncertainty/abstention; evaluation; performance/maintenance analysis.

**Consequences:** Starting deterministic reduces early risk and preserves explainability. Deferring engine selection avoids premature lock-in but may delay advanced reasoning if needed.

**Evidence required:** Rule workload/complexity analysis; candidate evaluation criteria; maintainability/explainability assessment; benchmark if justified; engine-abstraction design.

**Approval required:** Project owner (architecture).

---

## D-11 — LLM output cannot be authoritative evidence or bypass validation/policy

**Current proposal:** Ensure LLM output cannot become authoritative evidence or bypass deterministic validation and policy. **P01 §2.E**.

**Assessment:** Accept as a hard architectural constraint. The implementation details (tools, permissions, provenance, review) still require design.

**Technical justification:** LLMs can hallucinate, follow injected instructions, or produce plausible but unsupported content. Treat LLM output as untrusted input/proposal/explanation; require schema validation, provenance, deterministic final validation, policy enforcement, and human review where appropriate. Direct LLM-driven writes or policy bypasses are unacceptable. **E2/E4**.

**Dependencies:** LLM tool/permission model; input/output schema; provenance; validation/policy layer; audit; human-review workflow; prompt-injection/threat model.

**Consequences:** Strong constraints improve safety and trust but may reduce automation/conciseness. Clear boundaries are necessary.

**Evidence required:** Architecture/security design; LLM tool permissions; validation/policy tests; prompt-injection tests; provenance/audit requirements; human-review procedure.

**Approval required:** Project owner (with security review).

---

## D-12 — R0–R3 action classification

**Current proposal:** Validate the R0–R3 action classification. **P01 §2.H**. The available material names R0–R3 but does not define them.

**Assessment:** Defer. The classification cannot be validated without explicit definitions, examples, effects, reversibility, approval levels, and enforcement points.

**Technical justification:** Action risk depends on target, operation, scope, reversibility, data sensitivity, and autonomy. Labels alone are insufficient. A usable taxonomy should distinguish inspection/read-only queries, proposed changes, approved changes, and any automated/high-impact actions, with default-deny and explicit human approval. **E2/E4/E5**.

**Dependencies:** Action taxonomy; policy engine; capability model; approval matrix; audit; undo/recovery; threat model.

**Consequences:** Undefined classifications create ambiguity about autonomy and oversight, increasing safety and compliance risk.

**Evidence required:** R0–R3 definitions and examples; effect/reversibility matrix; policy/enforcement points; approval levels; audit requirements; safety tests.

**Approval required:** Project owner (with security review).

---

## D-13 — Separate action proposals from execution; no automated writes without tested undo/recovery

**Current proposal:** Examine how action proposals are separated from execution; require tested undo/recovery before any future automated write action. **P01 §2.H**.

**Assessment:** Accept as a requirement; revise the operational model so M1.0 is read-only and any future write is gated by proposal/execution separation, re-validation, audit, dry-run, and tested recovery.

**Technical justification:** A proposal should be a typed, scoped, expiring object with target/operation/parameters/rationale/evidence/policy/risk. The executor should re-check policy and current source state, not trust the proposal blindly. Automated writes require tested undo/recovery and compensating actions; otherwise they should remain human-approved. **E2/E4**.

**Dependencies:** Action taxonomy; policy engine; proposal/execution protocol; capability/permissions; audit; dry-run; undo/recovery; idempotency; approval workflow.

**Consequences:** Clear separation reduces accidental/untrusted execution. Requiring recovery before automation increases safety but may delay write features.

**Evidence required:** Design/protocol; policy tests; proposal/execution tests; failure/partial-failure tests; undo/recovery drills; audit tests; safety acceptance criteria.

**Approval required:** Project owner (with security review).

---

## D-14 — Human approval for high-impact actions and configuration/source changes

**Current proposal:** Identify what must remain human-approved. **P01 §2.H**.

**Assessment:** Accept. Define an explicit approval matrix; do not infer it from autonomy labels.

**Technical justification:** Writes, deletes, DDL, schema changes, credential/secret access, source onboarding, production actions, and safety/KB changes are high-impact. Human approval is appropriate until undo/recovery and policy are proven. Some read-only operations may be automated. **E2/E4**.

**Dependencies:** R0–R3 definitions; action taxonomy; approval workflow; audit; role/permission model; emergency procedures.

**Consequences:** Clear approval boundaries improve safety and accountability; too much approval can reduce usability, so the matrix must be risk-based.

**Evidence required:** Approval matrix; role/permission model; workflow design; audit events; training/operations procedure; exception/emergency process.

**Approval required:** Project owner (with security/operations review).

---

## D-15 — Per-source consistency contracts and explicit query/report-class guarantees

**Current proposal:** Review per-source consistency contracts; assess snapshot, freshness, CDC, and replay for future multi-source operation; identify unsupported cross-source ACID/isolation/global-snapshot assumptions; recommend explicit guarantees for each future query/report class. **P01 §2.G**.

**Assessment:** Revise. Make explicit consistency contracts and query/report-class guarantees mandatory; do not assume cross-source ACID, identical isolation, or global snapshots.

**Technical justification:** Sources differ in isolation, snapshot support, latency, and transaction semantics. Cross-source ACID/global snapshots generally require a specific architecture or materialized data plane. Declaring per-source and per-query guarantees, plus fail-closed behavior, is more honest and safer than implicit assumptions. **E2/E4**.

**Dependencies:** Source/capability contracts; query/report classification; freshness/watermark; snapshot/isolation support; CDC/replay design; monitoring; fail-closed behavior.

**Consequences:** Explicit contracts improve correctness and set user expectations; they may limit some use cases or require reconciliation/materialization.

**Evidence required:** Contract catalogue; query/report-class matrix; isolation/snapshot support per engine; freshness/CDC design; failure tests; documentation/UI behavior.

**Approval required:** Project owner (architecture/data).

---

## D-16 — CDC/replay as a future capability, not an M1.0 assumption

**Current proposal:** Assess snapshot, freshness, CDC, and replay considerations for future multi-source operation. **P01 §2.G**.

**Assessment:** Defer. Design/requirements only for now; do not make CDC/replay a hidden M1.0 dependency.

**Technical justification:** CDC/replay adds capture, ordering, schema evolution, idempotency, checkpoint/poison-message, and replay complexity. It is valuable for freshness/coordination but not necessary for a read-only M1.0 slice. **E2/E4**.

**Dependencies:** Source capabilities; consistency contracts; storage; schema evolution; monitoring; security; operational runbooks.

**Consequences:** Deferral reduces M1.0 scope/risk. If freshness requirements emerge, a separate CDC/replay design and tests are needed.

**Evidence required:** Requirements/use cases; source capability assessment; design; failure/ordering/schema-evolution tests; operational plan.

**Approval required:** Project owner.

---

## D-17 — Evaluation framework with baselines and expert-system discrimination

**Current proposal:** Evaluate whether proposed metrics are sufficient; design a practical evaluation framework with baselines (native inspection, deterministic runbooks, existing advisors, ADES); define false positives/negatives, abstention, evidence quality, semantic correctness, reproducibility, and value evidence. **P01 §2.I**.

**Assessment:** Revise. The listed concepts are appropriate, but a task-based framework with gold data, baselines (including a metadata-only control), scoring, statistics, safety metrics, and acceptance thresholds is required.

**Technical justification:** Accuracy alone cannot distinguish an expert system from a metadata tool. Baselines and task outcomes reveal incremental value; abstention/evidence quality/semantic correctness/reproducibility prevent false confidence; safety metrics are essential for actions. **E2/E4**.

**Dependencies:** Task taxonomy; gold datasets; baseline implementations; metric definitions; scoring/statistics; human review; safety/action tests; reproducibility; acceptance thresholds.

**Consequences:** A rigorous framework slows early evaluation but prevents unsupported claims and exposes real weaknesses.

**Evidence required:** Evaluation plan; task/gold data; baseline implementations; metric definitions; results; acceptance review; regression plan.

**Approval required:** Project owner (with evaluation/architecture review).

---

## D-18 — Local-first Rust/Windows x64 with minimal dependencies and no heavyweight services

**Current proposal:** Validate the Rust/Windows x64/local-first approach; consider the documented environment; identify unnecessary dependencies/heavyweight services; do not invent benchmarks or resource guarantees. **P01 §2.J**.

**Assessment:** Accept — conditional on a dependency/resource budget, build/CI, packaging, and measured validation on the target machine.

**Technical justification:** Rust/Windows x64/local-first fits a single-machine, privacy-sensitive, deterministic expert system. A modular monolith with local libraries/embedded storage is more realistic than distributed services. The target has Rust/MSVC, 24 GB RAM, 6 GB VRAM, NVMe, and measured SQLite performance; it lacks Docker/WSL, CUDA toolkit, and a .NET SDK. GPU/ML is constrained. No performance guarantees should be inferred. **E2/E3/E4**.

**Dependencies:** Dependency policy; build/CI; packaging; resource budget; storage layout; backup/update; GPU/ML scope; performance test plan; hardware verification.

**Consequences:** Minimal dependencies reduce maintenance/security surface and deployment friction. Heavy services or unnecessary components increase complexity and may not fit the machine.

**Evidence required:** Dependency/resource budget; build/CI; packaging; hardware facts; measured tests; performance/failure plan; HDD verification.

**Approval required:** Project owner.

---

## D-19 — Baseline/document remediation and unreadable PDF

**Current proposal:** Inspect and read the Phase 01 requirements/architecture document, Phase 00 final decisions, M1.0 build specification, Kilo implementation task, and reports; do not assume referenced documents exist; identify discrepancies. **P01 §1**.

**Assessment:** Revise. The baseline documents are absent; the PDF is image-based and unreadable with the available model/toolchain. The current evidence state is not sufficient for architecture approval.

**Technical justification:** Architecture decisions cannot be audited without their source text. An unreadable PDF cannot be cited or reliably summarized. Missing referenced artifacts create a false impression of progress. Accessible text, versions, hashes, and a document register are required. **E1/E3/E5**.

**Dependencies:** Owner provision of documents; OCR/text conversion if needed; document register; version/hash control; review.

**Consequences:** Remediation is a gate. Without it, architecture review, decision recording, and implementation contracting remain unreliable.

**Evidence required:** Complete baseline packet; accessible text/OCR or explicit scope exclusion; document register; hashes/versions; owner confirmation; re-audit.

**Approval required:** Project owner.

---

## D-20 — Phase 01 readiness for independent review by OpenCode

**Current proposal:** The audit must report whether Phase 01 is ready for independent review by OpenCode. **P01 §7**.

**Assessment:** Reject the current submission for review. Phase 01 is not ready because the proposed architecture and supporting baseline are absent, the PDF is unreadable, and the safety/evaluation/consistency artifacts are missing. This is not a rejection of the ADES concept.

**Technical justification:** Independent review requires a stable, cited baseline. Without it, reviewers cannot verify claims, decisions, or gaps; they would be auditing an absence. A conditional path exists after baseline completion and re-audit. **E1/E5**.

**Dependencies:** D-019 baseline remediation; completed decision register/open questions/revised proposal; owner decisions; re-audit.

**Consequences:** Delaying review prevents premature implementation and rework. After remediation, a conditional approval or rejection can be justified.

**Evidence required:** Complete baseline packet; this audit re-run against it; owner decisions; open-questions closure plan; review checklist.

**Approval required:** Project owner.

---

## Register summary

| ID | Decision | Assessment |
|---|---|---|
| D-001 | Product identity: expert system, not connector/SQL chatbot | Revise |
| D-002 | M1.0 SQLite-only vertical slice | Defer |
| D-003 | M1.0 vs full Mark I separation | Revise |
| D-004 | Rust modular monolith | Accept (conditional on boundaries) |
| D-005 | Control plane / data plane separation | Revise (require as property) |
| D-006 | Source-adapter architecture/contract | Revise |
| D-007 | No generic federation engine without justification | Accept |
| D-008 | KB as safety-critical subsystem | Accept |
| D-009 | KB versioning/invalidation/evidence/atomicity | Revise |
| D-010 | Deterministic rules first; defer engine selection | Accept (conditional) |
| D-011 | LLM non-authoritative / no policy bypass | Accept |
| D-12 | R0–R3 action classification | Defer |
| D-13 | Proposal/execution separation; undo/recovery before writes | Accept (requirement) |
| D-14 | Human approval matrix for high-impact actions | Accept |
| D-15 | Per-source consistency/query-class guarantees | Revise |
| D-16 | CDC/replay future, not M1.0 assumption | Defer |
| D-17 | Evaluation framework with baselines | Revise |
| D-18 | Local-first Rust/Windows x64, minimal dependencies | Accept (conditional) |
| D-19 | Baseline/document remediation / unreadable PDF | Revise |
| D-20 | Phase 01 ready for OpenCode review | Reject current submission |

**Register status:** No decision in this register is approved by the audit. Decisions marked “accept” are accepted only as directions/requirements conditional on the stated evidence and owner approval. Decisions marked “revise,” “defer,” or “reject” require resolution before Phase 01 can be treated as a dependable engineering contract.

---

## Corrective addendum — baseline restored 2026-12-25

**Supersession notice:** The prior assessments were made without the restored baseline. The baseline now exists at `docs/phase-01/ADES_MARK_I_PHASE_01_REQUIREMENTS_AND_ARCHITECTURE.md` (35,325 B). This addendum preserves D-001–D-20 and records corrected dispositions. It does not delete prior entries.

### D-001–D-20 corrected dispositions

| ID | Prior assessment | Baseline evidence | Corrected disposition |
|---|---|---|---|
| D-001 | Revise | §2.1–2.4, §3, §4.1/§4.2 define expert-system identity, what it is/is not, Mark I objective, users/trust, and scope/exclusions. | **Already addressed by baseline (design-level).** Residual: decision catalog completeness, measurable outcomes, and acceptance thresholds. **N-02**. |
| D-002 | Defer | §4.1/§4.2/§13 define M1.0 as a read-only SQLite vertical slice, not complete Mark I; M1.1–M1.7 increments are specified. | **Already addressed by baseline (scope).** Residual: explicit M1.0 proof obligations/exit criteria and measurable thresholds. **N-02**. |
| D-003 | Revise | §4.1/§4.2/§13 explicitly separate M1.0 from whole Mark I and later increments. | **Already addressed by baseline.** Residual: milestone acceptance criteria/owner sign-off. |
| D-004 | Accept (conditional) | §7.1/§7.2, §8, ADR-001, NFR-MOD-001 define layers/contracts/modular-monolith decision/boundary requirements. | **Already addressed by baseline (design-level).** Residual: component ownership/dependency rules/CI enforcement/data-ownership matrix. |
| D-005 | Revise | §7.3 defines control plane/data plane; §7.2 layers; §8 contracts. | **Already addressed by baseline.** Residual: explicit policy enforcement points and failure modes/tests. |
| D-006 | Revise | §8.1–8.4, §5.1 FR-SRC-006, ADR-004, Layer 4 define adapter/contract/capability/semantic requirements. | **Partially addressed.** Residual: conformance suite/test IDs, mandatory/optional capability matrix, semantic-equivalence/version/edition cases, failure/read-only tests. **N-03**. |
| D-007 | Accept | §2.3/§4.1/§5.5/ADR-006/§13 defer/justify non-generic federation and conditional integration. | **Already addressed by baseline (direction-level).** Residual: alternatives analysis/engine selection (open §16.2). |
| D-008 | Accept | §5.2, §8.4, §9.3, ADR-003 treat KB as safety-critical with versioning/evidence/integrity/rule packs. | **Already addressed by baseline (design-level).** Residual: full ontology/ownership/curation, recovery drills, rule-pack format/signing. |
| D-009 | Revise | §8.4/§9.1/§9.3 define versioning/invalidation/evidence/atomic updates/audit/rule packs. | **Partially addressed.** Residual: KB schema/ownership, backup/restore/recovery drill design, rule-pack compatibility/signing. **N-04**. |
| D-010 | Accept (conditional) | §5.3/§8.5/ADR-005/§10.2/§13 mandate deterministic rules first and defer engine selection. | **Already addressed by baseline (design-level).** Residual: exact rule format/engine abstraction/implementation. |
| D-011 | Accept | §2.3/§3.3/ADR-009/§10.3 prohibit LLM authority/policy bypass and define non-authoritative future assist. | **Already addressed by baseline.** Residual: later LLM tool/permission/provenance policy if used. |
| D-12 | Defer | §10.2 defines R0–R3, effects/reversibility/policy; §8.6/§10.1/FR-POL/ADR-008 define enforcement/approval/undo. | **Already addressed by baseline (design-level).** Residual: implementation/tests and full approval matrix. |
| D-13 | Accept (requirement) | §8.6/§5.6/§10.1–10.2/§13/ADR-008 require proposal/execution separation, undo before R1 automation, approval/drill for R2, and prohibition of autonomous R3. | **Already addressed by baseline (design/plan).** Residual: drills/implementation/tests. |
| D-14 | Accept | §10.2/FR-POL-005/006/§8.6/§13 define R2 approval/drill and R3 prohibition. | **Partially addressed.** Residual: full action/approval matrix and irreversible-action list. **N-05**. |
| D-15 | Revise | §9.1/§9.2/FR-QRY-007/ADR-007 define M1.0/single-source, future query/report classes, no cross-source ACID/global snapshot, CDC metadata/idempotency. | **Already addressed by baseline (design-level).** Residual: full CDC/replay design and multi-source stale policy. **M-12**. |
| D-16 | Defer | §9.2 defines CDC metadata/idempotency and future CDC; §13 defers CDC/replay. | **Partially addressed.** Residual: full CDC/replay design, checkpoints, poison messages, schema evolution, replay/recovery. **N-04/N-05**. |
| D-17 | Revise | §14/§15 define baselines/metrics/acceptance criteria and no-unsupported-superiority rule. | **Partially addressed.** Residual: task taxonomy/gold data/acceptance thresholds/statistics/metadata-only control. **N-02**. |
| D-18 | Accept (conditional) | §6/§11.1/§11.2/§12/§13 define local-first Rust/Windows, resource strategy, minimal dependencies, ADRs, and roadmap. | **Already addressed by baseline (design-level).** Residual: dependency/build/CI/packaging/resource budget and performance test plan. **N-06**. |
| D-19 | Revise | Baseline §17 cites Phase 00/M1.0/Kilo/external records/PDF; only RECON/EXPERIMENT are present and the PDF is unreadable. | **Partially addressed / traceability gap.** Baseline restored; supporting records/document register/PDF accessibility remain. **N-01/N-08**. |
| D-20 | Reject current submission | Baseline now exists and is substantially more complete; §15 is largely self-checked with only user review unchecked. | **Revise — conditionally approvable for independent review; not approved; not ready for implementation.** Prerequisites: N-01–N-07 closure, owner acceptance, re-audit. |

### Register summary (corrected)

| ID | Decision | Prior assessment | Corrected disposition |
|---|---|---|---|
| D-001 | Product identity | Revise | Already addressed by baseline (design); residual acceptance/thresholds |
| D-002 | M1.0 SQLite-only slice | Defer | Already addressed by baseline (scope); residual proof obligations/thresholds |
| D-003 | M1.0 vs Mark I separation | Revise | Already addressed by baseline |
| D-004 | Rust modular monolith | Accept (conditional) | Already addressed by baseline (design); residual enforcement |
| D-005 | Control/data plane separation | Revise | Already addressed by baseline |
| D-006 | Source-adapter contract | Revise | Partially addressed; conformance suite required (**N-03**) |
| D-007 | No generic federation engine | Accept | Already addressed by baseline (direction); alternatives open |
| D-008 | KB safety-critical | Accept | Already addressed by baseline (design); residual ontology/recovery |
| D-009 | KB versioning/invalidation/atomicity | Revise | Partially addressed; recovery/rule-pack/signing gaps (**N-04**) |
| D-010 | Deterministic rules first | Accept (conditional) | Already addressed by baseline (design); residual format/abstraction |
| D-011 | LLM non-authoritative | Accept | Already addressed by baseline |
| D-12 | R0–R3 classification | Defer | Already addressed by baseline (design); residual implementation/tests |
| D-13 | Proposal/execution/undo | Accept (requirement) | Already addressed by baseline (design/plan); residual drills |
| D-14 | Human approval matrix | Accept | Partially addressed; full matrix/list required (**N-05**) |
| D-15 | Consistency/query-class guarantees | Revise | Already addressed by baseline (design); full CDC/replay partial |
| D-16 | CDC/replay future | Defer | Partially addressed; full design/checkpoints/poison/schema evolution |
| D-17 | Evaluation framework/baselines | Revise | Partially addressed; thresholds/corpora/statistics required (**N-02**) |
| D-18 | Local-first Rust/minimal deps | Accept (conditional) | Already addressed by baseline (design); build/CI/packaging budget (**N-06**) |
| D-19 | Baseline/document remediation/PDF | Revise | Partially addressed; traceability gap (**N-01/N-08**) |
| D-20 | Phase 01 ready for OpenCode | Reject current submission | Revise: conditionally approvable for review; not approved; prerequisites |

**Register status after corrective audit:** No decision is approved by this audit. The restored baseline resolves several prior “missing” findings at design level, but N-01–N-07 remain. Phase 01 is conditionally approvable for independent review only after owner acceptance and closure of those gaps. Phase 02/M1.0 implementation remains blocked.

