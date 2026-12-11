# Phase 2 — Real-world auth

**Goal:** go beyond a single JWT to the auth flows real products have.

**You will learn:** token lifecycles, session storage, one-time tokens, abuse protection.

---

## 2.1 Refresh tokens with rotation

- [ ] Short-lived access token (e.g. 15 min) + long-lived refresh token (e.g. 30 days)
- [ ] Migration: `refresh_tokens` (`id`, `user_id`, `token_hash`, `family_id`, `expires_at`, `revoked_at`)
- [ ] Store only a **hash** of the refresh token, never the raw value
- [ ] `POST /auth/refresh` — issues a new pair and revokes the old refresh token (rotation)
- [ ] Reuse detection: if a revoked token is used again, revoke the whole token family
- [ ] Tests: refresh works once; reusing an old refresh token → 401 and family revoked

## 2.2 Logout & session management

- [ ] `POST /auth/logout` — revoke current refresh token
- [ ] `POST /auth/logout-all` — revoke all of the user's tokens
- [ ] `GET /auth/sessions` — list active sessions (device / IP / created_at)
- [ ] `DELETE /auth/sessions/{id}`

## 2.3 Email verification

- [ ] Port in `domain`: `EmailSender`
- [ ] Adapters: a fake one for tests (stores sent emails in memory) and a log-only one for dev
- [ ] One-time verification token (random, hashed in DB, expires in 24h, single use)
- [ ] `POST /auth/verify-email`, `POST /auth/resend-verification`
- [ ] Domain rule: unverified users cannot create organizations

## 2.4 Password reset

- [ ] `POST /auth/forgot-password` — always returns 202 (don't reveal whether an email exists)
- [ ] `POST /auth/reset-password` — token + new password; revokes all sessions
- [ ] Tests: expired token, reused token, unknown email

## 2.5 Rate limiting

- [ ] Middleware limiting login / forgot-password per IP and per email
- [ ] Start in-memory; design it behind a port so Redis can replace it in Phase 4
- [ ] Return `429` with a `Retry-After` header
- [ ] Test: 6th login attempt within a minute → 429

---

### Questions to answer for yourself

- Why hash refresh tokens but not access tokens?
- What happens to an access token after logout? How long is it still valid, and is that okay?
- What timing attacks exist on login and forgot-password, and how do you avoid them?
