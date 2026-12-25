# ADR-014 — Knowledge/Evidence-First Intelligence and No LLM Runtime Until Security Gate

**Status:** Owner-directed direction recorded 2026-12-25; formal future LLM eligibility review/authorization required  
**Date:** 2026-12-25  
**Decision owners:** Project owner; security owner for future LLM gate  
**Related:** Blueprint 1.0 header/§1.1/§9/§14.4; corrective audit 05; security architecture

## Context

ADES is a database expert system. The owner directs that knowledge/evidence-driven, deterministic-rule intelligence come first. No LLM runtime should be introduced until a stronger security system is established and the owner separately authorizes LLM integration.

## Decision

Adopt knowledge/evidence/deterministic reasoning as the initial intelligence foundation. No LLM runtime in M1.0 or the initial Mark I foundation. If LLM integration is later considered, it must pass a separate security architecture review and explicit owner authorization. Even then, LLM output must not be authoritative evidence, policy authority, autonomous knowledge mutation, or an execution bypass.

## Consequences

- Early work focuses on source semantics, evidence/fact models, deterministic rules, traces, abstention, and policy/execution boundaries.
- LLM-related tooling, prompts, model integrations, and runtime dependencies are out of scope now.
- Future LLM work requires a security gate, threat model, tool/permission design, audit/monitoring, and owner decision.

## Alternatives considered

LLM-first or LLM-in-M1.0; hybrid from the start. Rejected because they would introduce untrusted output/authority and security complexity before the deterministic foundation and security system are established.

## Dependencies

Knowledge/evidence contracts, rule semantics, policy/execution separation, security architecture, future LLM eligibility review.

## Approval

Owner direction recorded; any future LLM integration requires separate owner authorization.
