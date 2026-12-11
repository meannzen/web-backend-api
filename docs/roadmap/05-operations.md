# Phase 5 — Operations

**Goal:** run the service like a production system: observable, well-checked, documented, deployed.

**You will learn:** tracing and metrics, supply-chain checks, API contracts, deployment and safe migrations.

(The core CI pipeline moved to [Phase 0](00-foundations.md#01-ci-pipeline).)

---

## 5.1 Observability

**Already exists:** `/health` (liveness) and `/health/ready` (readiness, pings the DB through the
`HealthIndicator` port); JSON vs. pretty logs are switched by the `LOG_JSON` env var
(`crates/shared/src/observability.rs`); requests get a request id via `tower-http`.

**Remaining work:** request context in every log line, distributed tracing, metrics, and readiness that covers every dependency.

**Why it matters:** when something is slow or broken in production, logs, traces and metrics are all you have.

**Read first:**
- *Zero to Production in Rust* — Chapter 4, "Telemetry"
- Google SRE book — "Monitoring Distributed Systems" (the four golden signals)
- OpenTelemetry docs — "Traces" concepts; `tracing-opentelemetry` crate docs

**Tasks:**
- [ ] Include `request_id`, `user_id`, `org_id` in log lines for a request (span fields)
- [ ] OpenTelemetry tracing: one trace across handler → service → repository → SQL
- [ ] Run Jaeger (or Grafana Tempo) in `docker-compose.yml` and look at a real trace
- [ ] Prometheus metrics: request count/latency by route + status, DB pool usage, job queue depth, failed jobs
- [ ] `/health/ready` also checks Redis (Phase 4) through the same port

**Hints:** label metrics by route *template* (`/tasks/{id}`), never by raw path — think about why.

**Done when:** you can open one slow request's trace and point at the slow span; a Prometheus scrape shows latency histograms per route; stopping Redis makes `/health/ready` return 503.

**Self-check:**
- From a single trace, can you tell why one request was slow?
- What's "high cardinality" and why does it hurt metrics?

**Stretch (optional):** define one SLO (e.g. p99 latency of task list) and an alert on its burn rate.

## 5.2 Supply chain & coverage

**Why it matters:** most of your binary is other people's code.

**Read first:** the `cargo-deny` book; RustSec advisory database (`cargo audit`)

**Tasks:**
- [ ] `cargo audit` in CI for known vulnerabilities
- [ ] `cargo deny` for licenses, duplicate versions, banned crates
- [ ] Code coverage report (`cargo llvm-cov`)

**Hints:** decide up front what fails the build vs. what only warns.

**Done when:** CI fails on a known-vulnerable dependency (try pinning an old version on a branch); a coverage report is published per PR.

**Self-check:** what does coverage *not* tell you about test quality?

**Stretch (optional):** a scheduled weekly `cargo audit` run, so advisories are found even without PRs.

## 5.3 API contract

**Already exists:** OpenAPI via `utoipa` with Swagger UI at `/swagger-ui` (non-production only),
the `/api/v1` prefix, and a consistent `AppError` JSON shape (`{"error": {"type", "message", "fields"?}}`).

**Remaining work:** keep the spec honest, decide whether to move to a standard error format, and document versioning.

**Why it matters:** clients build against your contract, not your code. A silent change breaks them.

**Read first:**
- RFC 9457 — "Problem Details for HTTP APIs"
- utoipa docs

**Tasks:**
- [ ] Every Phase 1–4 endpoint is in the spec with request, response and error schemas
- [ ] **Write an ADR:** error format — keep the current `AppError` shape or move to RFC 9457 Problem Details
- [ ] Document the versioning rules: what counts as a breaking change, when `/api/v2` would appear
- [ ] CI check that fails when the generated spec changes without the committed copy being updated

**Hints:** export the spec to a file in a test, then diff it in CI.

**Done when:** the CI check fails on an undocumented response change; the ADR is accepted and the code matches it.

**Self-check:** which changes are breaking for a client — adding a field, adding an enum variant, making a field required?

**Stretch (optional):** generate a client from the spec and use it in one integration test.

## 5.4 Containerize & deploy

**Already exists:** `main.rs` runs `db.migrate()` on every startup.

**Remaining work:** run migrations as a separate step, build a small image, and deploy.

**Why it matters:** migrating on startup is fine for one instance; with several instances starting
at once, or a migration that takes minutes, it causes failed deploys.

**Read first:**
- *Zero to Production in Rust* — Chapter 5, "Going Live" (Docker, `cargo-chef`, deployment)
- the `cargo-chef` README

**Tasks:**
- [ ] Multi-stage `Dockerfile` (build with cargo-chef, run on distroless/slim); keep the image small
- [ ] Config only via environment variables; secrets never in the image
- [ ] Move migrations out of `main.rs` into a separate step (a subcommand or `sqlx migrate run` in the deploy)
- [ ] Deploy somewhere cheap (Fly.io, a VPS, or a local k8s like kind/k3d)

**Hints:** keep `db.migrate()` available for local dev and tests — just not on the production startup path.

**Done when:** the image builds in CI, it starts without running migrations, and a deploy runs migrations exactly once before the new version receives traffic.

**Self-check:** what happens if two instances run the same migration at the same time?

**Stretch (optional):** image size and cold-start time recorded and reduced.

## 5.5 Zero-downtime changes

**Why it matters:** during a deploy, the old and new versions run at the same time against the same database.

**Read first:**
- Martin Fowler bliki — "ParallelChange" (expand / contract)
- the `strong_migrations` README (a list of unsafe migration operations — the ideas apply to any stack)

**Tasks:**
- [ ] Practice an expand → migrate → contract migration (e.g. rename a column without downtime)
- [ ] Verify graceful shutdown drains in-flight requests and workers during a deploy
- [ ] Write a short runbook: how to roll back, how to replay dead jobs

**Hints:** run a load test during a deploy and count errors.

**Done when:** a column rename ships across three deploys with zero failed requests under load; the runbook exists in `docs/`.

**Self-check:**
- Which migrations are unsafe to run while the old version of the app is still serving traffic?
- Why can't you roll back a migration that dropped a column?

**Stretch (optional):** add a lock timeout to migrations so one can't block production writes.

---

### Questions to answer for yourself

- From a single trace, can you tell why one request was slow?
- What alert would wake you up at night, and which ones are just noise?
- Which migrations are unsafe to run while the old version of the app is still serving traffic?
