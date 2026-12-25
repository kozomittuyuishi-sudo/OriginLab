# ADR-018 — Adapter-First Fabric, Capability Profiles, Deferred PostgreSQL/DuckDB, No Generic Federation Engine

**Status:** Proposed — pending owner approval; PostgreSQL/DuckDB/federation choices remain deferred  
**Date:** 2026-12-25  
**Decision owners:** Architecture/engine owner; project owner approval required  
**Related:** Blueprint 1.0 §10/§12/§21; Phase 01 baseline §5.1/§8.3/§9.2/§13; corrective audit 05/N-03/N-07; component/dependency architectures

## Context

Mark I must support a curated set of heterogeneous databases without generic federation from scratch. SQLite is M1.0; PostgreSQL is the first planned server adapter with a version/install/test gate; DuckDB remains a candidate with open role/milestone. Federation/planning is conditional and deferred.

## Decision

Adopt an adapter-first fabric with capability profiles, semantic caveats, conformance tests, and explicit unsupported features. SQLite is the first implementation; PostgreSQL/DuckDB are not selected. Do not build a generic federation engine from scratch. Evaluate existing planner/federation technology only after representative workloads and semantic-equivalence/consistency tests. No speculative federation implementation.

## Consequences

- Engine additions require contracts/conformance/use cases; no logo-list support.
- Federation remains an evaluation/gated design, not an M1.0 dependency.
- Adapter work is isolated behind ports; application/knowledge/reasoning remain engine-agnostic.

## Alternatives considered

Direct engine coupling; all engines in M1.0; home-grown generic federation; immediate PostgreSQL/DuckDB. Rejected for complexity/risk/scope.

## Dependencies

C-01–C-04/conformance plan; engine/version decisions; PostgreSQL install/test gate; workload corpus for federation; owner approvals.

## Approval

Project owner required for architecture; engine/federation selections require separate owner/engine approval.
