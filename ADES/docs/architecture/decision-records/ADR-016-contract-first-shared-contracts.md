# ADR-016 — Contract-First C-01–C-10 and Domain Contract Core

**Status:** Proposed — pending owner approval  
**Date:** 2026-12-25  
**Decision owners:** Architecture owner; domain/knowledge/reasoning/policy owners; project owner approval required  
**Related:** Blueprint 1.0 §7; Phase 01 baseline §8; corrective audit 05/N-01–N-03; data and knowledge architecture

## Context

Stable shared contracts are required before adapters, knowledge, reasoning, policy, and reporting can be implemented. The Blueprint describes semantic contracts but no IDs/priority/compatibility rules. Domain ownership vs serialization/DTO boundaries was ambiguous.

## Decision

Adopt C-01 SourceDescriptor, C-02 EngineIdentity/AdapterIdentity, C-03 ObservationSnapshot, C-04 CapabilityProfile, C-05 EvidenceRecord/Fact, C-06 RuleDefinition/RuleEvaluation, C-07 Finding/Recommendation, C-08 ActionProposal/PolicyDecision, C-09 ConsistencyStatement, and C-10 AuditEvent/ReportManifest. `ades-domain` owns the semantic contract core. Priority is stabilization order, not dependency order. Domain must not depend on serialization frameworks; versioned DTO/anti-corruption boundaries live in knowledge/reporting/CLI/composition as needed. No separate `ades-evidence` or `ades-contracts` crate initially; introduce only if divergence requires it.

## Consequences

- Stable contract freeze/integration checkpoint (IC-01) before implementation.
- Explicit compatibility/versioning/migration rules; consumer impact reviews.
- Serialization remains an anti-corruption concern, not a domain dependency.

## Alternatives considered

A single all-purpose contracts crate; domain depending on serde/JSON; separate evidence/contracts crates. Rejected for coupling or unnecessary boundaries unless needed later.

## Dependencies

C-01–C-10 design review; domain/ports contracts; compatibility policy; owner approval.

## Approval

Project owner required. This ADR is proposed, not an approval.
