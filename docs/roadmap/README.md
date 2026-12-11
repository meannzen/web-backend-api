# Learning Roadmap — 2027

Goal: grow this API into a small **multi-tenant task tracker** (organizations → projects → tasks),
using each feature to practice a real backend skill.

> **Assumption:** about **8–10 hours a week**, starting the first week of January 2027.
> With more or less time, stretch or squeeze the phase estimates below — the order stays the same.

## Ground rules

- Read [Phase 0 — How I work](00-foundations.md#03-how-i-work) and follow it for every task.
- One task (or a small group of tasks) per branch + PR. Write what you learned in the PR description.
- Write the integration test that describes the behaviour **before** the implementation.
- Keep the hexagonal rule: `domain` never depends on `sqlx`, `axum`, or any infra crate.
  Every new external thing (cache, email, queue) gets a **port** in `domain` and an **adapter** in `infra`.
- Design decisions get an ADR in [`docs/adr/`](../adr/README.md).
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace` pass before merging (CI enforces it from Phase 0).

## Phases

| # | Phase | Main skills | Estimate | File |
|---|-------|-------------|----------|------|
| 0 | Foundations | CI, architecture rules, way of working | 2 weeks | [00-foundations.md](00-foundations.md) |
| 1 | Domain depth | Aggregates, RBAC, unit of work, tenant isolation, optimistic locking | 8 weeks | [01-domain-depth.md](01-domain-depth.md) |
| 2 | Real-world auth | Refresh tokens, sessions, one-time tokens, rate limiting | 6 weeks | [02-auth.md](02-auth.md) |
| 3 | Async & background work | Job queue, retries, outbox pattern, webhooks | 9 weeks | [03-background-jobs.md](03-background-jobs.md) |
| 4 | Performance & scale | Query plans, caching, search, load testing, real-time | 7 weeks | [04-performance.md](04-performance.md) |
| 5 | Operations | Observability, supply chain, API contract, deployment | 8 weeks | [05-operations.md](05-operations.md) |

Plus 2 buffer weeks after Phase 1, 2 after Phase 3, a review week at the end of each quarter,
and a few weeks of slack in December. Total: 52 weeks.

If you only do three things: **1.1 Organizations + unit of work**, **1.2 Memberships & RBAC**,
**3.1–3.3 Job queue + outbox**.

## 2027 schedule

| Month | Weeks | Plan |
|-------|-------|------|
| January | 1–4 | Phase 0 (weeks 1–2). Phase 1 starts: 1.1 Organizations + unit of work |
| February | 5–8 | 1.1 finished, 1.2 Memberships & RBAC, 1.3 Projects & tasks begins |
| March | 9–13 | 1.3 finished, 1.4 Optimistic locking (Phase 1 done by week 10). **Buffer** weeks 11–12. **Q1 review** week 13 |
| April | 14–17 | Phase 2: 2.1 Refresh tokens, 2.2 Sessions |
| May | 18–22 | 2.3 Email verification, 2.4 Password reset, 2.5 Rate limiting (Phase 2 done by week 19). Phase 3 starts: 3.1 Job queue |
| June | 23–26 | 3.2 Retries, 3.3 Outbox. **Q2 review** week 26 (pause Phase 3 for it) |
| July | 27–31 | 3.4 Notifications, 3.5 Webhooks (Phase 3 done by week 29). **Buffer** weeks 30–31 |
| August | 32–35 | Phase 4: 4.1 Baseline, 4.2 Query tuning, 4.3 Caching |
| September | 36–39 | 4.4 Search, 4.5 Real-time (Phase 4 done by week 38). **Q3 review** week 39 |
| October | 40–43 | Phase 5: 5.1 Observability, 5.2 Supply chain, 5.3 API contract |
| November | 44–47 | 5.4 Deploy, 5.5 Zero-downtime (Phase 5 done by week 47) |
| December | 48–52 | Slack / catch-up, polish the project README and architecture overview, demo deploy. **Q4 + year review** week 52 |

**Review weeks:** re-read your ADRs and PR "what I learned" notes, re-answer the self-check questions
out loud, and write a short retrospective in `docs/journal/` (e.g. `docs/journal/2027-q1.md`):
what went well, what was harder than expected, what to change next quarter.

## Progress

| Phase | Target month | Status | Retrospective |
|-------|--------------|--------|---------------|
| 0 — Foundations | January | Not started | — |
| 1 — Domain depth | March | Not started | `docs/journal/2027-q1.md` |
| 2 — Real-world auth | May | Not started | `docs/journal/2027-q2.md` |
| 3 — Async & background work | July | Not started | `docs/journal/2027-q3.md` |
| 4 — Performance & scale | September | Not started | `docs/journal/2027-q3.md` |
| 5 — Operations | November | Not started | `docs/journal/2027-q4.md` |

(Turn each retrospective name into a link once the file exists.)

## Skills checklist

Tick a skill when you can explain it out loud *and* point to code in this repo that uses it.

- [ ] **SQL and query plans** — [1.3](01-domain-depth.md#13-projects--tasks), [4.1](04-performance.md#41-seed-data--baseline), [4.2](04-performance.md#42-query-tuning), [4.4](04-performance.md#44-full-text-search)
- [ ] **Transactions and isolation** — [1.1](01-domain-depth.md#11-organizations--unit-of-work), [1.4](01-domain-depth.md#14-optimistic-locking), [3.1](03-background-jobs.md#31-postgres-job-queue), [3.3](03-background-jobs.md#33-outbox-pattern)
- [ ] **Auth security** — [1.2](01-domain-depth.md#12-memberships--rbac), [1.3](01-domain-depth.md#13-projects--tasks) (tenant isolation), [2.1](02-auth.md#21-refresh-tokens-with-rotation)–[2.5](02-auth.md#25-rate-limiting), [3.5](03-background-jobs.md#35-outgoing-webhooks)
- [ ] **Async Rust and cancellation** — [3.1](03-background-jobs.md#31-postgres-job-queue), [3.2](03-background-jobs.md#32-retries--failures), [4.5](04-performance.md#45-real-time-updates), [5.5](05-operations.md#55-zero-downtime-changes)
- [ ] **Testing strategy** — [0.3](00-foundations.md#03-how-i-work), [1.1](01-domain-depth.md#11-organizations--unit-of-work), [1.3](01-domain-depth.md#13-projects--tasks), [2.3](02-auth.md#23-email-verification), [3.5](03-background-jobs.md#35-outgoing-webhooks)
- [ ] **Observability** — [4.1](04-performance.md#41-seed-data--baseline), [5.1](05-operations.md#51-observability)
- [ ] **API design** — [1.4](01-domain-depth.md#14-optimistic-locking) (ETag / If-Match), [2.5](02-auth.md#25-rate-limiting) (429), [3.5](03-background-jobs.md#35-outgoing-webhooks), [5.3](05-operations.md#53-api-contract)
- [ ] **Deployment** — [0.1](00-foundations.md#01-ci-pipeline), [5.2](05-operations.md#52-supply-chain--coverage), [5.4](05-operations.md#54-containerize--deploy), [5.5](05-operations.md#55-zero-downtime-changes)
