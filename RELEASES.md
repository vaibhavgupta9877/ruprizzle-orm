# Release notes

For a sectioned, versioned changelog, see [CHANGELOG.md](CHANGELOG.md).

> **Current registry state: `1.8.0`.** All twelve crates — including
> `ruprizzle-turso` and `ruprizzle-d1` — serve `1.8.0` on crates.io. `1.5.2`, `1.7.0`, and `1.7.1` were
> prepared on `main` but never tagged or published; its fixes ship in `1.6.0`. The `v1.0.0`, `v1.0.1` and `v1.5.0` tags all exist
> without a corresponding package, because their publish runs failed before
> uploading. Run `scripts/check-release-state.sh` before writing anything in this
> file that describes a version as released; a tag is not a release.


## Publishing

Releases are cut from `main`. `dev-main` is the integration branch; it merges into
`main` once per release, carrying the version bump, the `CHANGELOG.md` entry and the
tag. See [CONTRIBUTING.md](CONTRIBUTING.md#branches).

1. On `dev-main`: bump `workspace.package.version` and every internal pin in
   `Cargo.toml`, write the `CHANGELOG.md` entry, and add the section here.
2. `cargo xtask release-check --tag vX.Y.Z` — asserts that the tag, the workspace
   version, the internal pins, the changelog and the VS Code extension all agree.
3. `cargo xtask ci` and `cargo xtask harden` — the full gate, including the publish
   coverage audit that checks the crate list below against `PUBLISH_ORDER` in `xtask`
   and against `.github/workflows/release.yml`.
4. `cargo xtask release` — dry-runs `cargo package` for every crate, in order.
5. Confirm `CARGO_REGISTRY_TOKEN` is set under Settings → Secrets and variables →
   Actions, and that it is visible to the workflow. A `workflow_dispatch` run with
   `publish` left false exercises the whole gate without uploading; the workflow's
   credential preflight fails fast rather than discovering an empty token after the
   gate has run. This step exists because the `v1.5.0` run rendered the token empty.
6. Merge `dev-main` into `main`, then tag `vX.Y.Z` on `main`. Pushing the tag runs
   `.github/workflows/release.yml`, which publishes and then verifies the registry
   actually serves the new version before the job goes green.
7. Run `scripts/check-release-state.sh --expect X.Y.Z` yourself, and only then
   describe the version as released in `README.md`, `docs/README.md`,
   `CHANGELOG.md`, `SECURITY.md`, `llms.txt` or this file.

To publish from a workstation instead: `cargo xtask release --live --wait 60`, from an
interactive shell. The crates go out in dependency order:

1. `ruprizzle-core`
2. `ruprizzle-parser`
3. `ruprizzle-dialect`
4. `ruprizzle-macros`
5. `ruprizzle-check`
6. `ruprizzle-lsp`
7. `ruprizzle`
8. `ruprizzle-migrate`
9. `ruprizzle-codegen`
10. `ruprizzle-cli`
11. `ruprizzle-turso`
12. `ruprizzle-d1`

`ruprizzle-parser` is a dev-dependency of `ruprizzle-dialect`, so it must be indexed
first. `cargo xtask release` passes `--no-verify` internally because `cargo publish`
verification resolves `workspace = true` dependencies against the version on
crates.io, which is stale until the previous crate has been indexed; `--wait 60`
pauses between uploads to let that indexing propagate. Live publishes are refused
when `CI` or `GITHUB_ACTIONS` is set, so the workflow is the only automated path.


## 1.5.2 — merged, not published

Prepared on 2026-09-30 and merged into `main`, but never tagged and never uploaded:
there is no `v1.5.2` tag and no `ruprizzle` 1.5.2 package on crates.io. Its contents
ship in `1.6.0` below. Recorded in [CHANGELOG.md](CHANGELOG.md#152---2026-09-30--merged-to-main-not-published).


## 1.8.0

Published 2026-12-10 from tag `v1.8.0`. Additive over `1.7.1`; no breaking changes.

- Field-level `@omit` attribute with `#[serde(skip_serializing)]`, default `NULL AS <col>`
  projection omission, and `SelectQuery::include_omitted()`.
- `view` and `materialized_view` blocks in `schema.ruprizzle` (read-only models,
  `.refresh()` on materialized views, skipped by table-diff/drift checks).
- `SelectQuery::cross_join`, `cross_join_aliased`, and `left_join_lateral` (PostgreSQL
  and MySQL 8+; explicit capability error on SQLite).
- TypedSQL code generation (`sql/*.sql` with `-- @param` / `-- @returns` annotations).
- `ruprizzle mcp` stdio Model Context Protocol (JSON-RPC 2.0) server (`schema_inspect`,
  `check_manifest`, `explain_sql`).
- `RoutedPool::replica()` explicit read-replica pool accessor alias.
- `ruprizzle.toml` project configuration and `ruprizzle bootstrap` command.
- Ruprizzle Studio CSV and JSON table export endpoint (`/studio/models/{model}/export`).

## 1.7.1

Prepared 2026-12-09 for tag `v1.7.1`. Patch release over `1.7.0`; no breaking changes.

- **Security:** `url` updated to `2.5.9` and `serde_json` to `1.0.157` (`RUSTSEC-2026-0649`).
  Documented `RUSTSEC-2026-0543` (`chrono` marked unmaintained; no patched release available
  and `sqlx` 0.8 requires `chrono`) in `deny.toml` until `2.0.0` (`sqlx` 0.9).
- **Native `tokio-postgres`:** `strip_driver_param` now strips Prisma/`sqlx`-style
  `?schema=<name>` parameters so `driver=tokio-postgres` connects cleanly.

## 1.7.0

Prepared 2026-11-13 for tag `v1.7.0`. Not described as published until
`scripts/check-release-state.sh --expect 1.7.0` confirms the registry serves it. Additive
over `1.6.0`; no breaking changes.

- **Synchronous SQLite reads** on the native rusqlite backend: `fetch_all_blocking`,
  `fetch_optional_blocking`, `fetch_one_blocking`, `count_blocking` and `exists_blocking`.
  They block the calling thread, so use them from synchronous code or from work already on
  a blocking thread. Do not call them from an async task.
- **Typed not-found:** `fetch_one`, `fetch_one_blocking`, `exec_one` and `Tx::fetch_one`
  return `Error::NotFound` (kind `not_found`) instead of `Error::Message`. Match on the
  variant, not the message text.
- **Observability fix:** the native rusqlite read path emits spans, query metrics and
  slow-query warnings again.
- **Security:** `rustls`, `rustls-webpki` and `webpki-roots` updated. Two documented
  `cargo deny` exceptions: RUSTSEC-2026-0459 (bundled SQLite, waiting on sqlx 0.9) and
  RUSTSEC-2026-0385 (`ctutils`, whose patched versions need Rust 1.87 against the MSRV of 1.85).

**Upgrading from `1.6.0`.** No code changes unless you match on `Error::Message` for missing
rows. Switch those matches to `Error::NotFound`.

**Known gaps.** The `ctutils` exception stays until the MSRV is raised. The Turso and D1
adapters are still tested only against local fakes; the live smoke tests have not run
against the hosted services.

Full detail in [CHANGELOG.md](CHANGELOG.md#170---2026-11-13).


## 1.6.0

Published 2026-10-03 from tag `v1.6.0`. Additive over `1.5.1`, with one behaviour
change in Studio. It also carries every fix from the unpublished `1.5.2` (Studio
CSRF/DNS-rebinding protection, database-enforced read-only mode, soft-delete leaks,
replica-routing fixes, rustls 0.23.45).

- **Studio authentication.** Every request needs the per-run session token. Open the
  printed `/studio?token=…` URL (it sets an `HttpOnly`, `SameSite=Strict` cookie), or
  send `x-studio-token` / `Authorization: Bearer`. `--token` or
  `RUPRIZZLE_STUDIO_TOKEN` fixes the token. A bare `/studio` now returns `401`.
- `HierarchyQuery::with_deleted()` walks soft-deleted nodes and their subtrees.
- `RoutedPool::spawn_health_checks(interval)` checks replica health in the
  background until the returned `HealthCheckTask` is dropped.
- `@renamedFrom` onto the name of an existing column drops the old column first
  (destructive, needs `--accept-data-loss`) instead of failing at apply time (K11).
- Studio's `askama` is 0.14; CI gains a MariaDB 11.4 leg and opt-in Turso/D1 live
  smoke tests.

**Upgrading from `1.5.1`.** No code changes. Update any Studio bookmarks or scripts to
send the token.

**Known gaps.** Studio's token is sent over plain HTTP and there are no user accounts;
keep it on loopback. The Turso/D1 live smoke tests exist but have not yet run against
the hosted services.

Full detail in [CHANGELOG.md](CHANGELOG.md#160---2026-10-03).


## 1.5.1

Published 2026-09-13 from tag `v1.5.1`; all twelve crates are live on crates.io,
verified by `scripts/check-release-state.sh --expect 1.5.1`. This is the first
stable release: the v1.1–v1.5 feature line, under a new version because the
`v1.5.0` tag records a failed release and is not moved. Feature content is identical to
`1.5.0` below, plus:

- `QueryCheckError`, `SchemaError` and `DialectError` are `#[non_exhaustive]`.
- The `compile`, `counting`, `nested` and `decode` modules of `ruprizzle` are
  `#[doc(hidden)]`; their useful types stay re-exported from the crate root.
- `cargo fmt` fixes that failed the previous release gate.

**Upgrading from `1.0.0-rc.1`.** Most applications need no code changes: generated
clients from rc.1, migration snapshots and query manifests were verified to keep working.
Code that matches exhaustively on diagnostic or IR enums, or builds IR/manifest structs by
hand, needs small mechanical fixes. See
[docs/UpgradingFromRc1.md](docs/UpgradingFromRc1.md).

**Known gaps (at 1.5.1; addressed in 1.6.0 except where noted).** Ruprizzle Studio had
no authentication. The `turso` and `d1` adapters had not been run against the live
hosted services (still open). `askama` was on 0.12.

Full detail in [CHANGELOG.md](CHANGELOG.md#151---2026-09-13).


## 1.5.0 (2026-09-02)

The v1.1–v1.5 feature line, developed on `dev-v2-x` and cut as one minor version:
the workspace never moved off `1.0.0` while five milestones landed, so the intermediate
numbers were never cut.

v1.1–v1.4 brought Postgres array filters, full-text search, soft deletes
(`@deletedAt`), offline query checking (`ruprizzle check`), LSP 2.0, declarative
seeding, implicit many-to-many, nested relational writes, recursive-CTE tree
hierarchies, OpenTelemetry spans and Metrics 2.0, primary/read-replica routing, a TTL
and tag-invalidated query cache, and PostGIS geospatial types. See
[docs/WhatsNewV1_1ToV1_5.md](docs/WhatsNewV1_1ToV1_5.md).

v1.5 brings **Ruprizzle Studio** (`ruprizzle-cli`, behind the non-default `studio`
feature): an embedded Axum + HTMX workbench with a schema dashboard, interactive ERD,
table browser, inline cell editor, foreign-key drawer, SQL sandbox, `EXPLAIN` viewer
and a migration safety diff.

**No `1.5.0` package exists on crates.io.** Two publish runs were attempted and both
failed before uploading anything: the first in `cargo test --workspace` (SQLite temporary
directories dropped before their pools, fixed in `0e4d96b`), the second in
`cargo fmt --all --check`. The second run also rendered `CARGO_REGISTRY_TOKEN` as empty,
so it could not have published even with a green gate. The `v1.5.0` tag is left where it
is, as the record of a source tree whose release failed; the next attempt takes a new
version number. `scripts/check-release-state.sh` reports what the registry actually
serves.

The pre-release assessment and block is the reason the release looks the way it does.
Studio's data plane returned fabricated values without querying the database, its
migration safety diff reported `SAFE` for every model without opening a connection, and
the three edge adapters were in-memory `HashMap`s with a database's name on them. §8
and §10 of
[ProjectPlan/v2/ProductionReadinessV1_5.md](ProjectPlan/v2/ProductionReadinessV1_5.md)
record what each of those became. In short: Studio queries the database on every
screen and says so plainly when it cannot.

The adapters were rewritten rather than renamed. `ruprizzle-turso` speaks Hrana 2 over
HTTP to Turso or any `sqld`; `ruprizzle-d1` speaks the Cloudflare REST API. Both are
tested end to end against a local HTTP server, so neither the test suite nor a
contributor needs a provider account. Neither has ever been published to crates.io.
`ruprizzle-neon` was deleted:
Neon is ordinary Postgres over TLS, so its connection string goes straight to
`ruprizzle::connect` and an adapter crate would wrap nothing.

A live round-trip against a real Turso database and a real D1 database is still
unperformed; the wire format is pinned by the providers' published specifications and
by the local HTTP tests.

Full detail in [CHANGELOG.md](CHANGELOG.md#150---2026-09-02).


## 1.0.1 — tagged, not published

Documentation-only patch (2026-08-31, tag `v1.0.1`). No public API changes; tagged
from `main` in parallel with the v1.1-v1.5 line on `dev-v2-x`. **No `1.0.1`
package exists on crates.io** — the tag never had a completed publish run.

- Refreshed `README.md`, `docs/README.md`, per-crate READMEs, query/relations/
  migrations/operations/examples/quickstart/FAQ, `RELEASES.md`, and `AGENTS.md`
  for the 1.0.0 feature set.
- Updated `docs/BenchmarkResults.md` with the 2026-08-18 cross-ORM run.
- Fixed `examples/blog` dependencies and `main.rs` so it compiles against the
  generated client.


## 1.0.0 — tagged, not published

Tagged 2026-08-21 as `v1.0.0`, but the publish run never uploaded, so **no `1.0.0`
package exists on crates.io**. The first stable release actually published is
`1.5.1` above. No API changes from `1.0.0-rc.1`, which was published the same day —
the surface frozen for the RC is the surface that line carried. From the first
published stable onward the public API is covered by semantic versioning, as defined in
[docs/Stability.md](docs/Stability.md).

Two gates were waived in writing rather than by omission: the 48-hour `rusqlite` soak,
accepted on 15.56 h / 1.46 B ops / 0 errors, and the two-week RC feedback window, for
want of an external consumer to collect feedback from. The 1.0 line is pinned to
`sqlx 0.8`, which ruprizzle re-exports as part of its own public API.

Full detail in [CHANGELOG.md](CHANGELOG.md#100---2026-08-21).


## 0.1.0-alpha.2

A quick follow-up to `0.1.0-alpha.1` that adds README files and SEO metadata to
every workspace crate, improves the docs site with structured data, sitemap, and
`robots.txt`, and refreshes the `book.toml` homepage URL.

- Added `README.md` to each crate for crates.io.
- Added `homepage`, `documentation`, and `readme` metadata to every
  `Cargo.toml`.
- Added `theme/head.hbs` with schema.org JSON-LD, Open Graph, and Twitter Card
  metadata.
- Added `docs/Faq.md` with an FAQPage schema.
- Added `sitemap.xml` and `robots.txt` and wired them into the Pages workflow.

## 0.1.0-alpha.1

**ruprizzle-orm 0.1.0-alpha** — a schema-first ORM for Rust. Write a Prisma-style
schema, get typed entities, a Drizzle-style query builder that shows you its SQL,
and automatic migrations generated by diffing your schema. Postgres and SQLite.
No query engine binary. Alpha: the API will change, and the limitations are
documented.

### What we claim

- **Automatic migration diffing from a declarative schema** — no other Rust ORM
  has it.
- **`include` with per-relation filters**, in a bounded query count.
- **Column-token typing** that rejects cross-model and wrong-type filters at
  compile time.
- **Identical Rust API across Postgres and SQLite**.
- **`.to_sql()` on every query**.

### What we do not claim

- Production readiness.
- Performance superiority over sqlx.
- Feature parity with Prisma.

These are honest bounds. Overclaiming would be checked within a day and would
 cost more than the attention gained.

### Supported in this release

- Grammar-driven `.ruprizzle` parser with span-preserving diagnostics.
- IR lowering, fingerprinting, and round-trip serialisation.
- Postgres and SQLite dialects with conformance suites.
- Rust entity and query-builder code generation.
- Runtime CRUD, transactions, pagination, and `include` loading.
- 12 migration change classes with `up.sql` / `down.sql` generation.
- CLI: `init`, `generate`, `generate --watch`, `validate`, `format`,
  `migrate dev`, `migrate deploy`, `migrate status`, `migrate resolve`,
  `migrate reset`, `db push`, and `db seed`.
- `trybuild` compile-fail tests that enforce the type-safe query API.
- `cargo xtask` helpers for CI, examples, hardening, and release dry-runs.

### Known limitations

See `docs/KnownLimitations.md` for the full list.

### Performance notes

Measured on the local machine used for development:

| Benchmark | Result |
|---|---|
| Query construction (select by PK, no I/O) | ~600 ns |
| Query construction (filter + order, no I/O) | ~1.8 µs |
| Codegen, 50-model schema | ~16 ms |

I/O benchmarks against Postgres and generated-crate compile-time benchmarks are
not yet part of the automated suite because they require a running database and
a dedicated compile-time machine.
