# Phase 5 — Operations

**Goal:** run the service like a production system: observable, tested in CI, documented, deployed.

**You will learn:** tracing and metrics, CI pipelines, API contracts, deployment and safe migrations.

---

## 5.1 Observability

- [ ] Structured JSON logs in non-dev environments; include `request_id`, `user_id`, `org_id`
- [ ] OpenTelemetry tracing: one trace across handler → service → repository → SQL
- [ ] Run Jaeger (or Grafana Tempo) in `docker-compose.yml` and look at a real trace
- [ ] Prometheus metrics: request count/latency by route + status, DB pool usage, job queue depth, failed jobs
- [ ] `/health/live` vs `/health/ready` (ready checks DB + Redis via `HealthIndicator`)

## 5.2 CI pipeline

- [ ] GitHub Actions: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` against a Postgres service container
- [ ] `cargo sqlx prepare --check` so offline query metadata stays in sync
- [ ] Cache dependencies to keep CI fast
- [ ] `cargo audit` / `cargo deny` for vulnerable or unwanted dependencies
- [ ] Code coverage report (`cargo llvm-cov`)

## 5.3 API contract

- [ ] Generate an OpenAPI spec (e.g. `utoipa`) and serve Swagger UI in dev
- [ ] Consistent error format across all endpoints (consider RFC 9457 Problem Details)
- [ ] Decide on a versioning strategy (`/v1` prefix or header) and document it
- [ ] CI check that fails when the spec changes without being committed

## 5.4 Containerize & deploy

- [ ] Multi-stage `Dockerfile` (build with cargo-chef, run on distroless/slim); keep the image small
- [ ] Config only via environment variables; secrets never in the image
- [ ] Deploy somewhere cheap (Fly.io, a VPS, or a local k8s like kind/k3d)
- [ ] Run migrations as a separate step, not on every app start

## 5.5 Zero-downtime changes

- [ ] Practice an expand → migrate → contract migration (e.g. rename a column without downtime)
- [ ] Verify graceful shutdown drains in-flight requests and workers during a deploy
- [ ] Write a short runbook: how to roll back, how to replay dead jobs

---

### Questions to answer for yourself

- From a single trace, can you tell why one request was slow?
- What alert would wake you up at night, and which ones are just noise?
- Which migrations are unsafe to run while the old version of the app is still serving traffic?
