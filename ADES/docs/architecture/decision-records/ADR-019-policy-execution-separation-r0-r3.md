# ADR-019 — Policy/Execution Separation, R0–R3, and No Autonomous Writes

**Status:** Proposed — pending owner approval  
**Date:** 2026-12-25  
**Decision owners:** Architecture/security owner; project owner approval required  
**Related:** Blueprint 1.0 §10.2/§14.2–14.4; Phase 01 baseline §5.6/§8.6/§9.3/§10; corrective audit 05/H-18–H-21; security architecture

## Context

Reasoning must not execute; policy must not execute; an executor later must accept only authorized typed requests. R0–R3 define risk/autonomy. M1.0 is read-only. Reversibility requires a successful undo/recovery drill; backup restore is not automatically rollback.

## Decision

Adopt separate reasoning, policy, and execution boundaries. Policy evaluates typed requests and returns allow/deny/require approval. An executor (later, not M1.0) receives only policy-authorized typed requests and revalidates authorization/capability/state/expiry. M1.0 has no write executor/source writes. R1 is candidate for later limited automation only after action-specific tests/recovery evidence/approval; R2 requires explicit approval and a successful recovery drill; R3 has no autonomous execution in Mark I. LLM output cannot authorize/execute/change policy/mutate trusted knowledge.

## Consequences

- Strong safety/separation; clear approval/recovery requirements.
- Action work is gated; no broad automation.
- Audit must record intent/policy/proposal/execution/outcome where applicable.

## Alternatives considered

Reasoning/execution combined; policy inside reasoning; direct LLM/tool execution; autonomous R3. Rejected for safety/control risk.

## Dependencies

C-08 action/policy contracts; R0–R3 definitions; approval/recovery workflow; executor design (later); security review; owner decisions.

## Approval

Project owner required for architecture/autonomy; action-specific owner authorization later.
