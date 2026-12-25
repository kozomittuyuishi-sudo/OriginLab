# ADR-015 — Rust Modular Monolith and Corrected Crate/Dependency Boundaries

**Status:** Proposed — pending owner approval  
**Date:** 2026-12-25  
**Decision owners:** Architecture owner; project owner approval required  
**Related:** Blueprint 1.0 §5; Phase 01 baseline §7/§12; component architecture; dependency map

## Context

The project is a local-first, Windows x64, CLI-first system. A modular monolith is appropriate for a small team and measured operational needs. The Blueprint’s §5.1 Mermaid dependency arrows were ambiguous/reversed for compile-time dependencies.

## Decision

Use a Rust modular monolith with one deployable application until measured needs justify process separation. Target crates: domain, ports, reasoning, policy, reporting, application, fabric, adapter-sqlite, knowledge, audit, CLI. No `ades-evidence` crate; evidence model/lifecycle is domain/knowledge. Enforce acyclic dependencies: domain has no ADES/infrastructure dependencies; ports depend on domain; pure cores depend on domain; application depends on domain/ports/pure cores; infrastructure implements ports; CLI composes.

## Consequences

- Clear boundaries and testability; no premature distributed services.
- Crate create order/gating prevents empty crates.
- CLI is the composition root; application must not depend on concrete infrastructure.

## Alternatives considered

Microservices; a single giant crate; separate evidence crate; reverse dependency direction. Rejected for complexity, clarity, or cycle risk.

## Dependencies

Architecture review; contract freeze; build/CI; create-order approval; owner approval.

## Approval

Project owner required. This ADR is proposed, not an approval.
