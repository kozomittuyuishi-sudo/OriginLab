# ADR-017 — M1.0 Read-Only SQLite Vertical Slice; No Source Writes or Execution Endpoint

**Status:** Proposed — pending owner approval  
**Date:** 2026-12-25  
**Decision owners:** Architecture owner; project owner approval required  
**Related:** Blueprint 1.0 §2.1/§14.3/§17; Phase 01 baseline §4.2/§5.6/§10.2; corrective audit 05; component/security architectures

## Context

M1.0 must prove the core vertical path without mutating sources or automating actions. It crosses minimum Phases 02–04. Source writes, R1/R2/R3 execution, federation, CDC, GUI, LLM, Docker/WSL, and microservices are out of scope for M1.0.

## Decision

Adopt a read-only SQLite vertical slice: explicit read-only SQLite connection, schema/metadata and bounded validated `EXPLAIN QUERY PLAN` inspection, normalized observations/facts, evidence-backed deterministic rules, explainable findings, versioned text/JSON reports, hash-linked audit, and negative/stale/unsupported/failure tests. No write executor or source-write path. R1/R2/R3 execution is not implemented; action proposals/execution are later/gated.

## Consequences

- Strong safety/scope control; early proof of contracts and vertical flow.
- No source writes; no automatic fallback; no speculative federation/LLM.
- Later action/recovery work requires separate safety/security/owner gates.

## Alternatives considered

M1.0 with source writes/autonomous actions; PostgreSQL/federation in M1.0; LLM runtime. Rejected for safety/scope/risk.

## Dependencies

Contract freeze; SQLite adapter/conformance plan; knowledge/evidence design; policy/audit/report design; owner acceptance.

## Approval

Project owner required. This ADR is proposed, not an approval.
