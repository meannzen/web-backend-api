# Phase 4 — Performance & scale

**Goal:** measure first, then make it fast — and support real-time clients.

**You will learn:** profiling queries, indexing, caching and invalidation, load testing,
long-lived connections.

---

## 4.1 Seed data & baseline

- [ ] Script in `scripts/` to seed realistic volume (e.g. 100 orgs, 10k users, 1M tasks)
- [ ] Load test the main endpoints with `k6` or `oha`; record p50 / p95 / p99 and RPS
- [ ] Save the baseline numbers in this file (table below)

| Endpoint | p50 | p95 | p99 | RPS | Notes |
|----------|-----|-----|-----|-----|-------|
| `GET /tasks` (list) | | | | | |
| `GET /tasks/{id}` | | | | | |
| `POST /auth/login` | | | | | |

## 4.2 Query tuning

- [ ] Run `EXPLAIN (ANALYZE, BUFFERS)` on every list query
- [ ] Add composite indexes that match your filter + sort + cursor (e.g. `(project_id, status, created_at, id)`)
- [ ] Find and fix any N+1 queries (e.g. loading assignees per task)
- [ ] Re-run the load test and compare with the baseline

## 4.3 Caching with Redis

- [ ] Add Redis to `docker-compose.yml`
- [ ] Port in `domain`: `Cache`; adapter `RedisCache` in `infra`
- [ ] Cache "get membership/role for user in org" (it runs on every request)
- [ ] Invalidate on role change / member removal
- [ ] Move the Phase 2 rate limiter to Redis so it works with multiple instances
- [ ] Test: role change takes effect immediately (no stale permissions)

## 4.4 Full-text search

- [ ] Add a `tsvector` generated column on tasks (title + description) with a GIN index
- [ ] `GET /tasks?q=...` with ranking
- [ ] Compare speed with the current `ILIKE` filter

## 4.5 Real-time updates

- [ ] SSE or WebSocket endpoint: subscribe to a project's task changes
- [ ] Feed it from the outbox events (Phase 3)
- [ ] Use Postgres `LISTEN/NOTIFY` or Redis pub/sub so it works with multiple app instances
- [ ] Authorize the subscription (must be a member) and handle disconnects / shutdown

---

### Questions to answer for yourself

- What was the actual bottleneck — database, CPU (argon2?), or network?
- What is the cost of a stale cache entry for each thing you cache?
- Why does real-time need pub/sub once you run more than one instance?
