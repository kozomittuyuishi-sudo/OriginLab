# ADES Mark I Security Architecture

**Project:** OriginLab Creation 001 — ADES (Autonomous Database Expert System)  
**Document:** Security, safety, trust, policy, audit, and future-LLM eligibility architecture  
**Version:** 1.0 — proposed architecture  
**Date:** 2026-12-25  
**Status:** Proposed for architecture review and owner approval. Phase 01 is not approved; M1.0 implementation is not authorized; no implementation, source writes, or LLM runtime is introduced.

**Scope:** Trust boundaries, safety/autonomy, R0–R3, policy/execution separation, M1.0 security posture, credentials/secret handling (deferred), audit integrity, knowledge-pack integrity, threat considerations, and the future LLM eligibility gate across Phases 01–06.

**Owner direction incorporated:** Knowledge-, evidence-, and deterministic-rule-driven intelligence first. No LLM runtime until a stronger security system is established and the owner separately authorizes LLM integration. LLM output must never be authoritative evidence, policy authority, or an execution bypass.

**Restrictions observed:** No source database writes, speculative federation, LLM runtime, installations, system changes, broad implementation, deletion/overwrite of historical records, or declaration that Phase 01 is approved. Deferred security choices are not silently decided.

---

## 1. Security principles

1. **Default deny.** Unsupported, ambiguous, stale, or unsafe operations fail closed.
2. **Least privilege.** Source access, operations, capabilities, and approvals are explicitly scoped.
3. **Read-only first.** M1.0 inspects; it does not mutate sources.
4. **Reasoning cannot execute.** Findings/recommendations are separate from policy authorization and execution.
5. **Policy and execution are separate.** Policy evaluates typed requests; an executor later accepts only authorized typed requests.
6. **Proposals are not executions.** Action proposals require policy, approval where required, and later executor revalidation.
7. **Evidence before authority.** Knowledge/evidence must be valid, versioned, and appropriately fresh before it influences findings/recommendations.
8. **No secrets/row values in ordinary outputs.** Contracts/logs/reports/audit use references, hashes, and redaction.
9. **Tamper-evident, not magic.** Hash-linked audit detects casual modification; privileged replacement of the entire store is not prevented by hashing alone.
10. **No silent deferred security choices.** Secret storage, signing/key management, retention, identity, and risk/incident processes remain explicit owner/security decisions.
11. **No LLM runtime now.** LLM integration is deferred behind a separate security architecture and owner authorization.

---

## 2. Trust boundaries and assets

**Trust boundaries:**

- Local process/filesystem boundary.
- Source adapter/connection boundary.
- Connection/secret boundary (future secret store).
- Knowledge-pack/rule-pack integrity boundary.
- Policy decision boundary.
- Execution boundary (later; absent for writes in M1.0).
- Audit/report redaction boundary.

**Assets:** source data/metadata; ADES knowledge/evidence/rule packs; findings/recommendations; audit records; reports/manifests; credentials/connection references; application/metadata store; build/release artifacts; user/operator identity/authorizations.

**External trust assumptions:**

- Source databases are external systems and may be stale, malformed, unavailable, or hostile.
- Only adapters communicate with database engines.
- Adapter output is untrusted input until validated/normalized.
- Reasoning consumes facts/evidence and has no direct driver/execution capability.
- Policy evaluates requests independently of reasoning.
- The executor (later) accepts only policy-authorized typed requests.
- ADES-owned metadata is stored separately from inspected source data.
- No external LLM/cloud service is required by the initial architecture.

**Data classification (proposed categories, not final policy):**

- Public/internal metadata and observations.
- Sensitive source values/row data (not copied by default).
- Credentials/secret references (never values in contracts/logs/reports).
- Knowledge/rule packs (trusted/release-controlled).
- Audit/report records (integrity/provenance-sensitive).
- Evaluation corpora (permissioned/versioned).

Final classification, handling, retention, and access rules require security/owner approval.

---

## 3. M1.0 security posture

M1.0 is read-only inspection and bounded query-plan inspection:

- No network listener.
- No LLM runtime.
- No source writes or schema/index mutation.
- Explicit read-only SQLite connection mode.
- Narrow, validated query-plan inspection operation; no generic SQL execution.
- No automatic read/write fallback.
- No secrets or row values in ordinary logs.
- Typed errors with safe diagnostics.
- Local audit chain with accurately stated tamper-evidence limits.
- No speculative federation/planner integration.
- No autonomous R1/R2/R3 actions.
- No source installation or service changes by ADES.

M1.0 does not need a write executor. Read-only operations pass through policy/read-only scope and the SQLite adapter; any later write requires a separate gated design and implementation.

---

## 4. R0–R3 and autonomy

| Class | Meaning | Mark I policy |
|---|---|---|
| R0 | Read-only observation/query | Allowed only within configured permissions and policy |
| R1 | Low-impact, genuinely reversible action | Candidate for later limited automation only after action-specific tests, recovery evidence, and approval; not M1.0 |
| R2 | Material impact or recovery requiring backup/restore | Explicit human approval and successful recovery drill before use; not M1.0 |
| R3 | Irreversible or external side effect without reliable compensation | No autonomous execution in Mark I; owner/engine decision required even for proposed use |

**Reversibility:** must be demonstrated by a successful undo/recovery drill. Backup restore is not automatically equivalent to transaction rollback. R1 is not “reversible” by assertion; it is reversible after evidence.

**Autonomy levels:** M1.0 is advisory/read-only. Later action work is gated by action-specific safety/recovery tests, approval workflows, owner authorization, and explicit scope. No autonomous R3. No broad feature implementation.

---

## 5. Policy and execution boundary

- **Policy** evaluates a typed operation request against operation class, source permission mode, user authorization, scope/target, preconditions, R0–R3, approval requirement, expiry/idempotency, and recovery/undo evidence where applicable. It returns allow/deny/require approval and reasons.
- **Policy does not execute** and does not accept free-form instructions from reasoning/LLM.
- **Executor (later, not M1.0)** receives only a policy-authorized, typed request and must revalidate authorization/capability/current source state/expiry at the execution boundary.
- **Action proposal** is not execution; it includes scope, R0–R3, preconditions/expected postconditions, policy reference, required approval, recovery/undo reference, expiry/idempotency.
- **M1.0:** no write executor; read-only inspection/query-plan inspection remains the only source operations, within policy/read-only scope.
- **Future LLM:** may propose/extract/summarize/explain only; it cannot authorize, execute, change policy, alter trusted knowledge, or bypass deterministic validation.

---

## 6. Credentials and secret handling

- Source connection references in `SourceDescriptor` are non-secret/opaque. Secrets are not stored in contracts, logs, reports, proposals, or audit events.
- Credential storage/rotation for authenticated server sources is a deferred security decision. A future design should address identity/ownership, least privilege, secret references, rotation, revocation, audit, and separation from ADES metadata.
- M1.0 SQLite source use does not require server credentials; if local source credentials/keys are needed, their handling must be explicitly designed.
- No automatic credential fallback, no secret leakage through errors, and no secret values in reports/manifests.
- Future PostgreSQL/server sources require a gated installation/test and secret-management design; the exact mechanism is not selected here.

---

## 7. Audit integrity and provenance

- Audit events are append-only/hash-linked with previous-hash references, schema versions, actor/requestor, action/command, source/adapter/knowledge/rule versions, policy/proposal/execution references, outcome, and before/after references where applicable.
- Verification detects missing/reordered/modified records within the chain. Hash chaining is tamper-evident against casual modification, not tamper-proof against a privileged actor replacing the entire store.
- Audit records must not contain secrets/row values/sensitive bind values; use references/hashes/redaction.
- `audit verify` is a read-only verification operation; it reports integrity status and limitations.
- Future external anchoring/signing/key management/retention are owner-gated and not silently implemented.
- Report manifests preserve exact versions/reproducibility inputs and reference audit events.

---

## 8. Knowledge-pack and rule-pack integrity

- Packs are versioned/immutable once released; staged validation, compatibility checks, atomic activation, and rollback.
- Invalid/incompatible packs cannot activate; findings retain exact versions.
- Signing/key management is future/owner-gated; no silent implementation.
- No LLM-generated knowledge enters the trusted base without independent validation/approval.
- Compromised/stale packs must be detectable/revocable; operational procedures are future/owner-gated.

---

## 9. Threat considerations (not a complete risk register)

The baseline/§10.3 and audit identify threat categories. This architecture treats the following as considerations for a future formal risk register/abuse-case/incident-response work:

- Prompt injection/untrusted database content or tool output (only relevant if/when LLM is authorized).
- Credential leakage/secret access/rotation failures.
- Source compromise/malformed/hostile metadata/queries.
- Policy bypass via free-form instructions, adapter overreach, or executor gaps.
- Audit tampering/privileged store replacement/retention gaps.
- Knowledge/rule pack tampering/invalid activation/rollback failures.
- Overbroad permissions/default-allow mistakes.
- Supply-chain/dependency/license risks.
- Data exfiltration via reports/logs/evidence (row values/secrets).
- Availability/DoS via unbounded queries/snapshots/reports.
- Insider risk and authorization/approval workflow failures.

A formal risk register, abuse cases, security test plan, incident response, and owner acceptance are still required. This document does not claim a completed threat model.

---

## 10. Future LLM eligibility gate

No LLM runtime exists. Future integration requires a separate security architecture and owner authorization. At minimum, that review must address:

- Identity/ownership and least privilege.
- Credential isolation/secret management.
- Sandboxing/execution limits and tool allowlists.
- Untrusted database content/prompt-injection defenses.
- Input/output validation, schema constraints, and provenance.
- Deterministic policy enforcement and no bypass.
- Audit provenance, monitoring, alerting, incident response, and recovery.
- Clear non-authoritative role: extraction/summarization/explanation/proposal drafting only; not source of truth, policy authority, autonomous knowledge mutation, or execution.
- Owner approval and separate authorization; no silent enablement.

Even after the gate, an LLM must not become source of truth, modify trusted knowledge autonomously, authorize operations, or bypass policy.

---

## 11. Future server-source security requirements (deferred decisions)

PostgreSQL/server sources would require a gated install/version/test, secret storage/rotation, least-privilege/read-only accounts where possible, network/trust boundaries, audit, and recovery design. The exact mechanism, identity model, and installation environment are not selected. DuckDB/other engines follow a similar curated/gated approach if adopted.

---

## 12. Deferred security decisions and owner approvals

- Secret storage/rotation/revocation for authenticated server sources.
- Signing/key management for knowledge/rule packs; external audit anchoring.
- Formal risk register, abuse cases, security test plan, incident response, escalation.
- Approval workflow/R2 recovery drills; backup/restore drills; retention/privacy/access policy.
- Identity/MFA/authorization model; encryption at rest/in transit; audit query/verification UX.
- Future LLM eligibility review and separate owner authorization.
- Any R1 action selection and safe recovery; R2 approval/recovery workflow.

Owner approval is required for security/secret/signing/retention strategy, KB ownership/curation, action/autonomy levels, engine/federation choices, evaluation thresholds, and implementation authorization.

---

## 13. Status and conclusion

The security architecture provides a default-deny, read-only-first, policy/execution-separated, audit-provenance-conscious target for Mark I. It preserves the heterogeneous destination, M1.0’s read-only scope, and the no-LLM-first direction. It explicitly defers secret/signing/identity/retention/risk/incident choices rather than silently selecting them.

It is proposed, not approved or implemented. Phase 01 remains not approved; M1.0 implementation is not authorized. The next gate is architecture review, owner security decisions, a formal risk/approval/recovery plan, and integration checkpoints before stable-foundation work.
