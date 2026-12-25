# ADR-022 — Security Architecture, Future LLM Eligibility Gate, and Deferred Security Choices

**Status:** Proposed — pending owner approval; secret/signing/identity/retention/risk/incident choices remain deferred  
**Date:** 2026-12-25  
**Decision owners:** Security owner; project owner approval required  
**Related:** Blueprint 1.0 §14; Phase 01 baseline §10/§14; corrective audit 05/C-03/H-18–H-21/M-14/M-15/N-04/N-05; security architecture

## Context

M1.0 is read-only, local, no network listener, no LLM, no source writes. Future authenticated server sources, action execution, knowledge/rule-pack signing, and LLM integration require explicit security design. Secret storage/signing/key management/identity/retention/risk/incident choices are not silently selected.

## Decision

Adopt default-deny, least privilege, read-only-first, policy/execution separation, audit integrity, and a future LLM eligibility gate. M1.0 has no LLM runtime and no write executor. Future LLM integration requires a separate security architecture and owner authorization; even then, LLM is non-authoritative (extraction/summarization/explanation/proposal drafting only), cannot be source of truth/policy authority/autonomous knowledge mutator/execution bypass. Secret storage/rotation, signing/key management, identity/MFA/encryption, retention/privacy, risk register/abuse cases, incident response, approval workflow, and backup/restore drills remain deferred/owner-gated. R1/R2/R3 policies and future execution are gated.

## Consequences

- Strong M1.0 safety/scope; deferred security work is explicit.
- Future LLM/server-source/action work requires security review/owner authorization.
- Audit is tamper-evident, not tamper-proof against privileged store replacement.

## Alternatives considered

Immediate LLM runtime; broad autonomous writes; silent secret/signing implementation; unmanaged risk. Rejected for security/scope risk.

## Dependencies

Security/risk/approval/recovery design; secret/signing/key-management decisions; engine/action/LLM eligibility reviews; owner approvals.

## Approval

Project owner/security owner required. This ADR is proposed, not an approval; any future LLM/action integration requires separate authorization.
