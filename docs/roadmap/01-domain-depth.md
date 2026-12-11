# Phase 1 — Domain depth

**Goal:** move from a single `users` CRUD to several aggregates with real business rules.

**You will learn:** modelling aggregates, per-resource authorization, transactions across
repositories, concurrency control.

---

## 1.1 Organizations

- [ ] Migration: `organizations` table (`id`, `name`, `slug` unique, `created_at`, `updated_at`)
- [ ] `domain/organizations/` — `model.rs`, `errors.rs`, `port.rs` (`OrganizationRepository`), `service.rs`
- [ ] `infra/repositories/organization_repository.rs` — `PgOrganizationRepository`
- [ ] Endpoints: `POST /organizations`, `GET /organizations/{id}`, `GET /organizations` (cursor paginated)
- [ ] Integration tests for create / get / list / duplicate slug → 409

**Done when:** a logged-in user can create and list organizations.

## 1.2 Memberships & RBAC

- [ ] Migration: `memberships` (`user_id`, `organization_id`, `role` = owner/admin/member, PK on both ids)
- [ ] Domain rule: only `owner`/`admin` can invite or remove members; an org must always keep ≥ 1 owner
- [ ] Put the permission check in the **domain service**, not in the handler
- [ ] Endpoints: invite member, change role, remove member, list members
- [ ] `GET /organizations` returns only orgs the caller belongs to
- [ ] Tests: member tries admin action → 403; removing the last owner → 409

**Done when:** every org endpoint checks membership and role.

## 1.3 Projects & tasks

- [ ] Migrations: `projects` (belongs to org), `tasks` (belongs to project; `title`, `description`,
      `status`, `assignee_id` nullable, `due_date` nullable)
- [ ] Task status as a domain enum: `Todo → InProgress → Done`, plus `Cancelled`
- [ ] Domain rule: invalid transitions return an error (e.g. `Cancelled → Done`)
- [ ] Domain rule: assignee must be a member of the task's organization
- [ ] Endpoints: CRUD for projects and tasks, `PATCH /tasks/{id}/status`
- [ ] List tasks with filters (status, assignee) + cursor pagination (reuse `infra/pagination.rs`)
- [ ] Unit tests for the state machine in `domain` (no database needed)

**Done when:** state machine rules are enforced and covered by unit tests.

## 1.4 Unit of work (transactions across repositories)

Problem: "create organization" must also create the owner membership — atomically.

- [ ] Design a port in `domain` for running work in one transaction
      (research: unit-of-work pattern, or a repository method taking a transaction handle)
- [ ] Implement the adapter in `infra` with `sqlx::Transaction`
- [ ] Use it for "create org + owner membership"
- [ ] Test: force the second insert to fail → no organization row exists afterwards

**Done when:** no partial writes are possible for multi-aggregate operations.

## 1.5 Optimistic locking

- [ ] Add `version INT NOT NULL DEFAULT 0` to `tasks`
- [ ] Update query: `... WHERE id = $1 AND version = $2`, increment version
- [ ] Return `409 Conflict` when no row was updated
- [ ] Expose version via `ETag` header; require `If-Match` on `PATCH`
- [ ] Test: two updates with the same version → second one gets 409

**Done when:** concurrent edits can't silently overwrite each other.

---

### Questions to answer for yourself

- Where does an authorization rule belong: handler, middleware, or domain service? Why?
- What is the boundary of an aggregate? Is `Task` its own aggregate or part of `Project`?
- Why not just `SELECT ... FOR UPDATE` instead of optimistic locking?
