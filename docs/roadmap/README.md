# Learning Roadmap

Goal: grow this API into a small **multi-tenant task tracker** (organizations → projects → tasks),
using each feature to practice a real backend skill.

## Ground rules

- One task (or a small group of tasks) per branch + PR. Write what you learned in the PR description.
- Write the integration test that describes the behaviour **before** the implementation.
- Keep the hexagonal rule: `domain` never depends on `sqlx`, `axum`, or any infra crate.
  Every new external thing (cache, email, queue) gets a **port** in `domain` and an **adapter** in `infra`.
- `cargo fmt`, `cargo clippy --all-targets`, and `cargo test --workspace` pass before merging.

## Phases

| # | Phase | Main skills | File |
|---|-------|-------------|------|
| 1 | Domain depth | Multi-aggregate modelling, RBAC, transactions, optimistic locking | [01-domain-depth.md](01-domain-depth.md) |
| 2 | Real-world auth | Refresh tokens, sessions, one-time tokens, rate limiting | [02-auth.md](02-auth.md) |
| 3 | Async & background work | Job queue, retries, outbox pattern, webhooks | [03-background-jobs.md](03-background-jobs.md) |
| 4 | Performance & scale | Caching, search, indexes, load testing, real-time | [04-performance.md](04-performance.md) |
| 5 | Operations | Observability, CI, OpenAPI, deployment | [05-operations.md](05-operations.md) |

If you only do three things: **1.2 Organizations & RBAC**, **1.4 Unit of work**, **3.1–3.3 Job queue + outbox**.

## Progress

- [ ] Phase 1 — Domain depth
- [ ] Phase 2 — Real-world auth
- [ ] Phase 3 — Async & background work
- [ ] Phase 4 — Performance & scale
- [ ] Phase 5 — Operations
