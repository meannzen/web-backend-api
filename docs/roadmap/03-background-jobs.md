# Phase 3 — Async & background work

**Goal:** replace the example `schedule_job` in `main.rs` with reliable background processing.

**You will learn:** job queues, retries with backoff, consistency between the database and
side effects, idempotency.

---

## 3.1 Postgres job queue

**Why it matters:** sending email or calling webhooks inside a request makes the request slow and
fragile. A queue moves that work out of the request — and must never lose or double-run it.

**Read first:**
- *Zero to Production in Rust* — Chapter 11, "Fault-tolerant Workflows" (background workers, `SKIP LOCKED`)
- PostgreSQL docs — `SELECT` reference, "The Locking Clause" (`FOR UPDATE SKIP LOCKED`)
- Tokio docs — "Graceful Shutdown"; `tokio_util::sync::CancellationToken`

**Tasks:**
- [ ] Migration: `jobs` (`id`, `kind`, `payload JSONB`, `status`, `attempts`, `max_attempts`,
      `run_at`, `locked_at`, `last_error`, `created_at`)
- [ ] Port in `domain`: `JobQueue` (enqueue). It must be able to join the **same transaction** as a domain
      change via the transaction port from [1.1](01-domain-depth.md#11-organizations--unit-of-work)
- [ ] Worker logic lives in `infra` / a worker module; claims jobs with `SELECT ... FOR UPDATE SKIP LOCKED LIMIT n`
- [ ] Run N workers concurrently; stop cleanly using the existing `CancellationToken`
- [ ] **Write an ADR:** queue choice (Postgres table vs. Redis vs. a broker) for this project's scale

**Hints:** decide whether a claimed job's row lock is held while the job runs, or whether you mark it `running` and commit. Each has a failure mode.

**Done when:**
- A test with two workers and many jobs shows no job processed twice and none skipped.
- Enqueue inside a transaction that rolls back → no job row.
- On shutdown, in-flight jobs finish (or are safely released) before the process exits.

**Self-check:**
- Why `SKIP LOCKED` instead of plain `FOR UPDATE`?
- What happens to a job if the worker process is killed mid-run?

**Stretch (optional):** use `LISTEN/NOTIFY` to wake workers instead of polling.

## 3.2 Retries & failures

**Why it matters:** external services fail. Retrying immediately and forever turns a short outage into
a self-inflicted one.

**Read first:**
- AWS Architecture Blog — "Exponential Backoff And Jitter"
- Google SRE book — "Addressing Cascading Failures"

**Tasks:**
- [ ] On failure: increment `attempts`, set `run_at = now() + backoff` (exponential + jitter)
- [ ] After `max_attempts`: mark as `dead` and keep `last_error`
- [ ] Recover jobs stuck in `running` (e.g. worker crashed) after a timeout
- [ ] Separate retryable from non-retryable errors (a 400 from a webhook receiver shouldn't be retried 10 times)

**Hints:** make the clock injectable so tests don't sleep.

**Done when:**
- A job that fails twice then succeeds ends in `done` with `attempts = 3`.
- A job that always fails ends in `dead` after `max_attempts`, with `last_error` set.
- A job left `running` past the timeout is picked up again.

**Self-check:**
- Why add jitter to backoff?
- Your system is "at-least-once". What does every job handler need to be, and why?

**Stretch (optional):** an admin endpoint to list and replay dead jobs.

## 3.3 Outbox pattern

Problem: "save task, then send notification" — if the app crashes between the two, the
notification is lost (or sent for data that was rolled back).

**Why it matters:** this "dual write" problem shows up everywhere a database change must trigger
something outside the database.

**Read first:**
- Chris Richardson, microservices.io — "Pattern: Transactional outbox"
- *Designing Data-Intensive Applications* (1st ed.) — Chapter 11, "Stream Processing" (change data capture, event logs)

**Tasks:**
- [ ] Migration: `outbox_events` (`id`, `aggregate_type`, `aggregate_id`, `event_type`, `payload`, `created_at`, `published_at`)
- [ ] An outbox port that takes part in the **same transaction** as the domain change, using the transaction port
      from [1.1](01-domain-depth.md#11-organizations--unit-of-work) unchanged (if you have to change it, update its ADR)
- [ ] A relay reads unpublished events and turns them into jobs (3.1)
- [ ] Emit events: `TaskCreated`, `TaskStatusChanged`, `MemberInvited`

**Hints:** where are events created — in the domain service, or does the aggregate record them and the service saves them?

**Done when:**
- Rollback of the domain change → no outbox event.
- Every committed change has exactly one outbox event; the relay publishes each one at least once.

**Self-check:**
- Why not just publish to the queue after committing?
- How does the outbox relate to change data capture?

**Stretch (optional):** add ordering guarantees per aggregate and test them.

## 3.4 Notifications

**Why it matters:** this is where the outbox, the queue, and the `EmailSender` port finally connect end to end.

**Read first:** *Zero to Production in Rust* — Chapter 9, "Naive Newsletter Delivery" (and why it's naive)

**Tasks:**
- [ ] Job handler: send email (via the `EmailSender` port from [2.3](02-auth.md#23-email-verification)) when a task is assigned
- [ ] Use the job queue for the 2.3 verification and 2.4 reset emails instead of sending inline

**Hints:** what's in the payload — the email content, or just the ids needed to build it at send time?

**Done when:** assigning a task results in exactly one email in the fake `EmailSender`, even if the job is retried after a crash between "sent" and "marked done" (decide how — this is the idempotency question).

**Self-check:** how do you make "send an email" idempotent when the email provider isn't?

**Stretch (optional):** batch notifications (one digest email per user per N minutes).

## 3.5 Outgoing webhooks

**Why it matters:** webhooks are how other systems integrate with yours; receivers need to trust and de-duplicate them.

**Read first:**
- RFC 2104 — HMAC
- The "Standard Webhooks" specification (signature and header conventions)

**Tasks:**
- [ ] Orgs can register a webhook URL + secret for selected event types
- [ ] Sign each delivery with HMAC-SHA256 in a header; include a timestamp
- [ ] Include an idempotency key (event id) so receivers can de-duplicate
- [ ] Retry failed deliveries via the job queue; log each attempt in `webhook_deliveries`
- [ ] Block requests to private/internal addresses (SSRF)

**Hints:** test against a local fake HTTP server (e.g. `wiremock`).

**Done when:** a receiver can verify the signature with the secret; a failing receiver gets retried with backoff; every attempt is recorded; a webhook URL pointing at `localhost` is rejected.

**Self-check:**
- Why include a timestamp in the signed content?
- What is SSRF and why are webhooks a classic way in?

**Stretch (optional):** secret rotation with two valid secrets during the overlap.

---

### Questions to answer for yourself

- Why `SKIP LOCKED` instead of plain `FOR UPDATE`?
- Your system is "at-least-once". What does every job handler need to be, and why?
- When would you switch from a Postgres queue to Redis / RabbitMQ / Kafka?
