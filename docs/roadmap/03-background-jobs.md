# Phase 3 — Async & background work

**Goal:** replace the example `schedule_job` in `main.rs` with reliable background processing.

**You will learn:** job queues, retries with backoff, consistency between the database and
side effects, idempotency.

---

## 3.1 Postgres job queue

- [ ] Migration: `jobs` (`id`, `kind`, `payload JSONB`, `status`, `attempts`, `max_attempts`,
      `run_at`, `locked_at`, `last_error`, `created_at`)
- [ ] Port in `domain`: `JobQueue` (enqueue). Worker logic lives in `infra` / a worker module
- [ ] Worker claims jobs with `SELECT ... FOR UPDATE SKIP LOCKED LIMIT n`
- [ ] Run N workers concurrently; stop cleanly using the existing `CancellationToken`
- [ ] Test: two workers never process the same job

## 3.2 Retries & failures

- [ ] On failure: increment `attempts`, set `run_at = now() + backoff` (exponential + jitter)
- [ ] After `max_attempts`: mark as `dead` and keep `last_error`
- [ ] Recover jobs stuck in `running` (e.g. worker crashed) after a timeout
- [ ] Test: a job that fails twice then succeeds ends in `done` with `attempts = 3`

## 3.3 Outbox pattern

Problem: "save task, then send notification" — if the app crashes between the two, the
notification is lost (or sent for data that was rolled back).

- [ ] Migration: `outbox_events` (`id`, `aggregate_type`, `aggregate_id`, `event_type`, `payload`, `created_at`, `published_at`)
- [ ] Write the domain change and the outbox event **in the same transaction** (reuse Phase 1.4)
- [ ] A relay reads unpublished events and turns them into jobs
- [ ] Emit events: `TaskCreated`, `TaskStatusChanged`, `MemberInvited`
- [ ] Test: rollback of the domain change → no outbox event

## 3.4 Notifications

- [ ] Job handler: send email (via the `EmailSender` port from Phase 2) when a task is assigned
- [ ] Use the job queue for the Phase 2 verification / reset emails instead of sending inline

## 3.5 Outgoing webhooks

- [ ] Orgs can register a webhook URL + secret for selected event types
- [ ] Sign each delivery with HMAC-SHA256 in a header; include a timestamp
- [ ] Include an idempotency key (event id) so receivers can de-duplicate
- [ ] Retry failed deliveries via the job queue; log each attempt in `webhook_deliveries`
- [ ] Test against a local fake HTTP server (e.g. `wiremock`)

---

### Questions to answer for yourself

- Why `SKIP LOCKED` instead of plain `FOR UPDATE`?
- Your system is "at-least-once". What does every job handler need to be, and why?
- When would you switch from a Postgres queue to Redis / RabbitMQ / Kafka?
