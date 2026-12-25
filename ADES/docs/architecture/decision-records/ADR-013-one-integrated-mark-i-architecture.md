# ADR-013 — One Integrated Mark I Architecture Across Phases 01–06

**Status:** Proposed — pending owner approval  
**Date:** 2026-12-25  
**Decision owners:** Architecture owner; project owner approval required  
**Related:** Blueprint 1.0 §2/§17/§22; Phase 01 baseline §13; corrective audit 05; reconciliation report

## Context

ADES Mark I is one integrated expert system, not six independent applications or an M1.0-only product. Phases 01–06 describe engineering ownership/maturity across heterogeneous fabric, knowledge/evidence, reasoning, workload/schema, and query/orchestration. M1.0 is a bounded vertical slice crossing minimum Parts of Phases 02–04.

## Decision

Adopt one integrated Mark I architecture with six phase capability domains, M1.0 as a deliberate vertical slice, and M1.1–M1.7 planned increments. Preserve the heterogeneous destination; do not reduce Mark I to SQLite-only.

## Consequences

- Shared contracts and cross-phase interfaces must be stabilized before broad implementation.
- Parallel design is allowed; implementation is gated by contracts/checkpoints.
- M1.0 must prove the core vertical path without claiming full Mark I.

## Alternatives considered

Six separate phase applications; M1.0-only scope; SQLite-only product. Rejected because they fragment ownership, hide cross-phase dependencies, or under-deliver the intended Mark I vision.

## Dependencies

Phase 01 contracts/governance; crate/module boundaries; evaluation/security plans; owner decisions on scope/gates.

## Approval

Project owner required. This ADR is proposed, not an approval.
