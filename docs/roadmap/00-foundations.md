# Phase 0 — Foundations

**Goal:** before adding features, make sure every change is checked automatically, the architecture
rules are written down, and you have a repeatable way of working.

**You will learn:** CI pipelines, keeping a hexagonal codebase honest, and a working routine you'll
use for the rest of the year.

---

## 0.1 CI pipeline

`.github/workflows/ci.yml` on this branch is empty, so nothing is checked on a PR today.
(The unmerged branch `ci/github-actions` has an earlier attempt — compare against it, but make sure
you understand every line you keep.)

**Why it matters:** without CI, "it works on my machine" is the only test, and a broken `main` is
found by the next person (future you) instead of by the PR that broke it.

**Read first:**
- *Zero to Production in Rust* — Chapter 1, "Getting Started" (the CI pipeline section)
- GitHub Actions docs — "Creating PostgreSQL service containers"
- sqlx docs — the `query!` macro's offline mode and `cargo sqlx prepare`

**Tasks:**
- [ ] `fmt` job: `cargo fmt --all -- --check`
- [ ] `clippy` job: `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `test` job: `cargo test --workspace` against a Postgres **service container**, with migrations applied
- [ ] `cargo sqlx prepare --workspace --check` so the committed `.sqlx/` metadata can't drift from the queries
- [ ] Dependency + build caching so a no-change run is fast
- [ ] Runs on pull requests and on pushes to `main`
- [ ] Turn on branch protection so `main` requires the CI checks to pass

**Hints:**
- `SQLX_OFFLINE=true` lets the build compile without a database; the test job still needs a real one.
- Decide whether each job is separate (parallel, clearer failures) or one job (less setup). Both are fine — know why you picked yours.

**Done when:**
- A PR with a formatting error, a clippy warning, a failing test, or a stale `.sqlx/` entry each fails CI (try all four on a throwaway branch).
- A second run with no code changes is noticeably faster than the first (check the cache hit in the logs).

**Self-check:**
- Why does `query!` need either a database or `.sqlx/` at compile time?
- What exactly is cached, and what invalidates the cache?
- Why run clippy with `-D warnings` in CI but not necessarily locally?

**Stretch (optional):** add a job that runs the tests against the oldest Postgres version you claim to support.

## 0.2 Hexagonal clean-up checklist

**Why it matters:** every later phase adds a port and an adapter. If the boundaries leak now, each new
feature makes it worse.

**Read first:**
- Alistair Cockburn — "Hexagonal Architecture" (the original "Ports and Adapters" article)
- *Zero to Production in Rust* — Chapter 7, "Reject Invalid Subscribers #2" (domain types vs. persistence)

**Checklist** (ticked items were already true in the code when this roadmap was written):
- [x] `domain` contains no SQL strings and does not depend on `sqlx`
- [x] `TokenService` is a port in `domain::ports::token`; JWT lives in `infra::security::jwt` (`JwtTokenService`)
- [x] No test mocks inside the production database adapter (`infra::database::Postgres`)
- [x] No `serde` in `domain` (DTOs in `api::dtos` handle (de)serialization)
- [x] Each repository port has its own adapter (`PgUserRepository`), separate from the connection type
- [ ] Rename `AppState.db` to something that says what it is (it's a `HealthIndicator`)
- [ ] Move `AppState::new_test` behind `#[cfg(test)]` or a test-support feature
- [ ] Decide whether `api` should see `sqlx::PgPool` at all (`Postgres::pool()` is public) — write it down either way
- [ ] Add a short "architecture rules" section to the project `README.md` listing the rules above

**Hints:** `cargo tree -p domain` shows exactly what the domain depends on. Make that part of your review habit.

**Done when:** every box is ticked, and `cargo tree -p domain -e normal` lists no web, database, or serialization crates.

**Self-check:**
- What's the difference between a port and an adapter? Give one of each from this repo.
- Why is a mock inside the production adapter a problem even if it's never called in production?
- Where is the "composition root" in this project?

**Stretch (optional):** enforce the dependency rule automatically (e.g. a CI step that fails if `cargo tree -p domain` contains `sqlx`, `axum`, or `serde`).

## 0.3 How I work

One page, read it again at the start of every phase.

**Why it matters:** a year is long. A fixed routine (test first, small PRs, written decisions) is what
turns 400 hours of coding into skills you can explain in an interview.

**Read first:**
- Michael Nygard — "Documenting Architecture Decisions" (the original ADR post)
- Ham Vocke, on martinfowler.com — "The Practical Test Pyramid"

**Hints:** keep PRs small enough to review in 15 minutes. If a task is bigger, split the branch.

**Per task**
1. Create a branch per task: `feat/1.1-organizations`, `fix/...`, `docs/...`.
2. Write the integration test that describes the behaviour **first**, see it fail for the right reason.
3. Implement until it passes. Keep the commit history readable.
4. Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` locally.
5. Open a PR, even though you're the only reviewer. Wait at least a few hours, then review your own diff.

**PR description template**
```
## What
## Why
## What I learned
## What I'd do differently / open questions
```

**ADRs (Architecture Decision Records)**
- Any time a roadmap task says **"Write an ADR"**, copy `docs/adr/0000-template.md` to the next number.
- Write it *before* or *while* implementing, not after — the point is to compare alternatives honestly.
- An ADR can be superseded later; never edit an accepted one to change the decision. See [`docs/adr/README.md`](../adr/README.md).

**Journal**
- At the end of each quarter, write a short retrospective in `docs/journal/` (see the schedule in [README.md](README.md)).

**Done when:** the first Phase 1 PR uses the template and links any ADR it creates.

**Self-check:**
- Why write the test before the code — what does it catch that writing it after doesn't?
- What makes a decision "ADR-worthy" vs. just a code comment?

**Stretch (optional):** add a PR template file under `.github/` so the description sections appear automatically.
