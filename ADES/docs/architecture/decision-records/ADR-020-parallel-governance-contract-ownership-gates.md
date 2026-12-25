# ADR-020 — Parallel Design/Implementation Governance, Contract Ownership, and Phase Gates

**Status:** Proposed — pending owner approval  
**Date:** 2026-12-25  
**Decision owners:** Architecture owner; project owner approval required  
**Related:** Blueprint 1.0 §19/§20; corrective audit 05/prerequisites; workstream plan; dependency map

## Context

Phases 01–06 and M1.1–M1.7 create parallel design/implementation opportunities. Shared contracts/crates/files need ownership and gate control to avoid concurrent edits, scope creep, and unverified claims.

## Decision

Adopt workstreams WS-A–WS-H; one owner per shared file/contract at a time; other workstreams submit proposals/review patches. Design may proceed in parallel against stable contracts; implementation waits for contract approval and integration checkpoints. Use IC-01–IC-08 and PG-01–PG-06/M1.0/Mark I release gates. Verification states: Draft → Specified → Contract-approved → Designed → Implemented → Verified → Owner-accepted; Deferred/Rejected are explicit. No empty crates/no broad implementation before gates.

## Consequences

- Controlled parallel development; clear ownership/change control.
- Evidence-based gates; deferred decisions remain explicit.
- CLI/composition is WS-H; infrastructure is not depended on by application.

## Alternatives considered

Uncontrolled parallel implementation; one huge sequential workstream; no shared-file ownership. Rejected for conflict/risk/throughput tradeoffs.

## Dependencies

Architecture/contract freeze; owner approvals; workstream assignment; integration/phase-gate criteria.

## Approval

Project owner required for governance/workstream assignment. This ADR is proposed, not an approval.
