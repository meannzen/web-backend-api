# Phase 4 — Performance & scale

**Goal:** measure first, then make it fast — and support real-time clients.

**You will learn:** profiling queries, indexing, caching and invalidation, load testing,
long-lived connections.

---

## 4.1 Seed data & baseline

**Why it matters:** without numbers you're guessing. Most "optimizations" made without a baseline
make the code worse and the system no faster.

**Read first:**
- *Designing Data-Intensive Applications* (1st ed.) — Chapter 1, the "Describing Performance" section (percentiles)
- k6 docs — getting started and thresholds (or `oha`'s README)

**Tasks:**
- [ ] Script in `scripts/` to seed realistic volume (e.g. 100 orgs, 10k users, 1M tasks)
- [ ] Load test the main endpoints with `k6` or `oha`; record p50 / p95 / p99 and RPS
- [ ] Save the baseline numbers in this file (table below)

| Endpoint | p50 | p95 | p99 | RPS | Notes |
|----------|-----|-----|-----|-----|-------|
| `GET /api/v1/tasks` (list) | | | | | |
| `GET /api/v1/tasks/{id}` | | | | | |
| `POST /api/v1/auth/login` | | | | | |

**Hints:** the existing `tower_governor` limits will cap your load test — use a config/env switch for load tests, don't delete the limiter.

**Done when:** the table is filled in, with the machine and settings noted, and you can rerun the same test with one command.

**Self-check:**
- Why are p99 numbers more important than averages?
- Is your load generator or your server the bottleneck? How do you know?

**Stretch (optional):** run the load test in CI on a schedule and keep the history.

## 4.2 Query tuning

**Why it matters:** most backend performance problems are database problems.

**Read first:**
- PostgreSQL docs — "Using EXPLAIN" and the "Indexes" chapter ("Multicolumn Indexes")
- *Use The Index, Luke!* (Markus Winand) — the pagination / "seek method" sections

**Tasks:**
- [ ] Run `EXPLAIN (ANALYZE, BUFFERS)` on every list query
- [ ] Add composite indexes that match your filter + sort + cursor (e.g. `(project_id, status, created_at, id)`)
- [ ] Find and fix any N+1 queries (e.g. loading assignees per task)
- [ ] Re-run the load test and compare with the baseline

**Hints:** an index that matches the `WHERE` but not the `ORDER BY` still sorts. Look for `Sort` nodes in the plan.

**Done when:** no list query in the hot path does a sequential scan on `tasks` at seeded volume, and the re-run numbers are recorded next to the baseline.

**Self-check:**
- Why does cursor pagination stay fast where `OFFSET` gets slower?
- What does `BUFFERS` tell you that timing alone doesn't?

**Stretch (optional):** find one query where adding an index made writes measurably slower.

## 4.3 Caching with Redis

**Why it matters:** the membership/role lookup runs on every org request. Caching it is easy;
keeping it correct when roles change is the real skill.

**Read first:**
- Redis docs — the `INCR` command page ("Pattern: Rate limiter") and key expiration
- *Designing Data-Intensive Applications* (1st ed.) — Chapter 5, "Replication" (read-your-writes; the same staleness problems apply to caches)

**Tasks:**
- [ ] Add Redis to `docker-compose.yml`
- [ ] Cache "get membership/role for user in org"
- [ ] Invalidate on role change / member removal
- [ ] Move the [2.5](02-auth.md#25-rate-limiting) rate limiter port to a Redis adapter so it works with multiple instances
- [ ] **Write an ADR:** cache placement (see the last question below) — prototype both before deciding

**Hints:** invalidation should happen in the same place the change happens — and what if the invalidation fails after the DB commit?

**Done when:** a role change takes effect on the very next request (test it); the rate limit holds across two app instances; turning Redis off degrades gracefully instead of failing every request (decide and test what "gracefully" means).

**Self-check:**
- What is the cost of a stale cache entry for each thing you cache?
- Cache-aside vs. write-through — which did you build?

**Stretch (optional):** add cache hit/miss metrics (ties into [5.1](05-operations.md#51-observability)).

## 4.4 Full-text search

**Why it matters:** `ILIKE '%term%'` can't use a normal index and has no ranking.

**Read first:** PostgreSQL docs — "Full Text Search" chapter, and "Generated Columns"

**Tasks:**
- [ ] Add a `tsvector` generated column on tasks (title + description) with a GIN index
- [ ] `GET /api/v1/tasks?q=...` with ranking
- [ ] Compare speed with the current `ILIKE` filter (`infra/pagination.rs`)

**Hints:** ranking and keyset pagination don't combine trivially — decide what the cursor is for search results.

**Done when:** search results are ranked, still tenant-scoped (reuse the 1.3 isolation tests), and the timing comparison with `ILIKE` is written down.

**Self-check:** how does a GIN index differ from a B-tree, and when would you use a trigram index instead?

**Stretch (optional):** typo tolerance with `pg_trgm`.

## 4.5 Real-time updates

**Why it matters:** users expect boards to update live; long-lived connections change how you think about state, auth, and shutdown.

**Read first:**
- axum docs — `axum::response::sse` and `axum::extract::ws`
- PostgreSQL docs — `LISTEN` / `NOTIFY`

**Tasks:**
- [ ] SSE or WebSocket endpoint: subscribe to a project's task changes
- [ ] Feed it from the outbox events ([3.3](03-background-jobs.md#33-outbox-pattern))
- [ ] Use Postgres `LISTEN/NOTIFY` or Redis pub/sub so it works with multiple app instances
- [ ] Authorize the subscription (must be a member) and handle disconnects / shutdown

**Hints:** what happens to an open stream when the user is removed from the org?

**Done when:** a change made through instance A reaches a client connected to instance B; a non-member can't subscribe (404); graceful shutdown closes streams cleanly.

**Self-check:**
- SSE vs. WebSocket — which did you pick and why?
- Why does real-time need pub/sub once you run more than one instance?

**Stretch (optional):** let a reconnecting client resume from the last event it saw.

---

### Questions to answer for yourself

- What was the actual bottleneck — database, CPU (argon2?), or network?
- What is the cost of a stale cache entry for each thing you cache?
- Why does real-time need pub/sub once you run more than one instance?
- **Cache placement:** a `Cache` port called directly by services, or a decorator adapter such as
  `CachedMembershipRepository<R>` that wraps the real repository and implements the same port?
  Which keeps the domain cleaner, which makes invalidation easier, which is easier to test?
  Prototype both, then pick one in an ADR.
