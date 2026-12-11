# Architecture Decision Records

An ADR records one significant design decision: the context, what was decided, what else was
considered, and the consequences. The idea comes from Michael Nygard's "Documenting Architecture Decisions".

## How to write one

1. Copy [`0000-template.md`](0000-template.md) to the next number: `0001-unit-of-work-design.md`.
2. Fill it in **while** making the decision — list real alternatives you tried or seriously considered.
3. Set the status to `Accepted` when the PR that implements it is merged.
4. Never rewrite an accepted ADR to change the decision. Write a new one and mark the old one `Superseded by 00NN`.

## Decisions the roadmap asks for

| Roadmap section | Decision |
|---|---|
| [1.1](../roadmap/01-domain-depth.md#11-organizations--unit-of-work) | Unit of work / transaction port design |
| [1.3](../roadmap/01-domain-depth.md#13-projects--tasks) | Aggregate boundaries |
| [1.3](../roadmap/01-domain-depth.md#13-projects--tasks) | Removing a member who has assigned tasks |
| [1.4](../roadmap/01-domain-depth.md#14-optimistic-locking) | Optimistic vs. pessimistic locking |
| [2.1](../roadmap/02-auth.md#21-refresh-tokens-with-rotation) | Refresh token storage |
| [3.1](../roadmap/03-background-jobs.md#31-postgres-job-queue) | Queue choice |
| [4.3](../roadmap/04-performance.md#43-caching-with-redis) | Cache placement (`Cache` port vs. decorator adapter) |
| [5.3](../roadmap/05-operations.md#53-api-contract) | Error format |

## Index

| # | Title | Status |
|---|-------|--------|
| — | — | — |
