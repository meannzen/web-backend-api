# Phase 2 — Real-world auth

**Goal:** go beyond a single JWT to the auth flows real products have.

**You will learn:** token lifecycles, session storage, one-time tokens, abuse protection.

---

## 2.1 Refresh tokens with rotation

**Why it matters:** short-lived access tokens limit damage when one leaks, but users shouldn't log
in every 15 minutes. Refresh tokens solve that — and become the most valuable thing to steal.

**Read first:**
- RFC 9700 — "Best Current Practice for OAuth 2.0 Security" (refresh token rotation and reuse detection)
- OWASP — Session Management Cheat Sheet
- OWASP — JSON Web Token Cheat Sheet

**Tasks:**
- [ ] Short-lived access token (e.g. 15 min) + long-lived refresh token (e.g. 30 days)
- [ ] New port **`RefreshTokenRepository`** in `domain` + `PgRefreshTokenRepository` in `infra`.
      `TokenService` stays as it is: it only issues/verifies **stateless access tokens**
- [ ] Migration: `refresh_tokens` (`id`, `user_id`, `token_hash`, `family_id`, `expires_at`, `revoked_at`)
- [ ] Store only a **hash** of the refresh token, never the raw value
- [ ] `POST /api/v1/auth/refresh` — issues a new pair and revokes the old refresh token (rotation)
- [ ] Reuse detection: if a revoked token is used again, revoke the whole token family
- [ ] **Write an ADR:** refresh token storage (opaque + DB vs. JWT refresh tokens; where the client keeps it)

**Hints:**
- A refresh token doesn't need to be a JWT. Ask what a JWT gives you here that a random string + DB row doesn't.
- Rotation needs to be atomic — the unit of work from [1.1](01-domain-depth.md#11-organizations--unit-of-work) applies.

**Done when:**
- Refresh works once; reusing an old refresh token → 401 **and** every token in that family is revoked.
- An expired refresh token → 401.
- The raw token never appears in the database or logs (assert on the stored value in a test).

**Self-check:**
- Why hash refresh tokens but not access tokens?
- What attack does reuse detection catch, and what's its false-positive case?
- Why is a separate `RefreshTokenRepository` better than adding methods to `TokenService`?

**Stretch (optional):** handle the "two tabs refresh at the same time" race without logging the user out.

## 2.2 Logout & session management

**Why it matters:** users need to kick out a lost laptop; support needs to end a compromised session.

**Read first:** OWASP — Session Management Cheat Sheet (session expiration and termination)

**Tasks:**
- [ ] `POST /api/v1/auth/logout` — revoke current refresh token
- [ ] `POST /api/v1/auth/logout-all` — revoke all of the user's tokens
- [ ] `GET /api/v1/auth/sessions` — list active sessions (device / IP / created_at)
- [ ] `DELETE /api/v1/auth/sessions/{id}` — only your own sessions (test another user's id → 404)

**Hints:** a "session" here is a refresh token family — you may not need a new table.

**Done when:** after logout, the refresh token is rejected; after logout-all, every family is rejected; deleting another user's session returns 404.

**Self-check:**
- What happens to an access token after logout? How long is it still valid, and is that okay?
- How would you make logout immediate for access tokens too, and what would it cost?

**Stretch (optional):** add "last used at" to sessions without writing to the DB on every request.

## 2.3 Email verification

**Why it matters:** without it, anyone can sign up with someone else's address and act on their behalf.

**Read first:**
- *Zero to Production in Rust* — Chapter 7, "Reject Invalid Subscribers #2" (email client, confirmation tokens)
- OWASP — Authentication Cheat Sheet

**Tasks:**
- [ ] **First:** add a `verified_user()` test helper (and switch existing Phase 1 tests to it) — the
      rule below would otherwise break every Phase 1 test that creates an organization
- [ ] Port in `domain`: `EmailSender`
- [ ] Adapters: a fake one for tests (stores sent emails in memory) and a log-only one for dev
- [ ] One-time verification token (random, hashed in DB, expires in 24h, single use)
- [ ] `POST /api/v1/auth/verify-email`, `POST /api/v1/auth/resend-verification`
- [ ] Domain rule: unverified users cannot create organizations ([1.1](01-domain-depth.md#11-organizations--unit-of-work))

**Hints:** the `Actor` from 1.1 is a natural place to carry "is verified" — or is it? Decide whether it should come from the token or the database.

**Done when:** an unverified user creating an org gets a clear error; a used or expired token is rejected; the fake `EmailSender` lets a test read the token out of the "sent" email.

**Self-check:**
- Why store the verification token hashed?
- What should happen if the user changes their email address after verifying?

**Stretch (optional):** rate limit `resend-verification` per account, not just per IP.

## 2.4 Password reset

**Why it matters:** the reset flow is a second login form — often weaker than the first one.

**Read first:**
- OWASP — Forgot Password Cheat Sheet
- OWASP — Password Storage Cheat Sheet

**Tasks:**
- [ ] `POST /api/v1/auth/forgot-password` — always returns 202 (don't reveal whether an email exists)
- [ ] `POST /api/v1/auth/reset-password` — token + new password; revokes all sessions
- [ ] Tests: expired token, reused token, unknown email

**Hints:** "always 202" isn't enough if the known-email path is measurably slower. Think about where the time goes.

**Done when:** all three tests pass, unknown and known emails produce identical responses, and a reset revokes every refresh token for that user.

**Self-check:**
- What is user enumeration and how many endpoints in this project could leak it?
- Why revoke all sessions on reset?

**Stretch (optional):** measure response times for known vs. unknown emails and close the gap.

## 2.5 Rate limiting

**Already exists:** `tower_governor` is applied in `crates/api/src/routes/mod.rs` — a global per-IP
limit and a stricter one on the auth routes (`register`, `login`).

**Remaining work:** put rate limiting behind a **port** so the backend can change (Redis in
[4.3](04-performance.md#43-caching-with-redis)), and add limits that are not just per IP.

**Why it matters:** per-IP limits don't stop credential stuffing from many IPs against one account,
and an in-process limiter stops working correctly once you run more than one instance.

**Read first:**
- OWASP — Authentication Cheat Sheet (the brute-force / account lockout parts)
- RFC 6585 — status 429; RFC 9110 — `Retry-After`

**Tasks:**
- [ ] Define a `RateLimiter` port in `domain` (or `api`, if you decide it isn't a domain concern — note why)
- [ ] In-memory adapter first, behaving like today's governor setup
- [ ] Add a per-**email** limit on login and forgot-password in addition to per IP
- [ ] Return `429` with a `Retry-After` header
- [ ] Decide whether to keep `tower_governor` for the global limit and use the port only for auth-specific limits

**Hints:** "per email" limits can be used to lock a victim out. Read what OWASP says about lockout vs. throttling.

**Done when:** the 6th login attempt for the same email within the window → 429 with `Retry-After`, even when each attempt comes from a different IP (simulate via `ConnectInfo`).

**Self-check:**
- Token bucket vs. fixed window vs. sliding window — trade-offs?
- Why does an in-memory limiter break with two instances behind a load balancer?

**Stretch (optional):** different limits for authenticated vs. anonymous traffic.

---

### Questions to answer for yourself

- Why hash refresh tokens but not access tokens?
- What happens to an access token after logout? How long is it still valid, and is that okay?
- What timing attacks exist on login and forgot-password, and how do you avoid them?
