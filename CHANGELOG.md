# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.8.0] - 2026-12-10

### Added

- Field-level `@omit` attribute in `schema.ruprizzle` with `#[serde(skip_serializing)]`,
  default `NULL AS <col>` projection omission, and `SelectQuery::include_omitted()`.
- `SelectQuery::cross_join`, `SelectQuery::cross_join_aliased`, and
  `SelectQuery::left_join_lateral` (PostgreSQL and MySQL 8+; explicit capability error
  on SQLite).
- TypedSQL code generation (`sql/*.sql` next to `schema.ruprizzle`) with `-- @param` /
  `-- @returns` annotations, `:name` placeholder rewriting, and generated `sql` module.
- `ruprizzle mcp` stdio Model Context Protocol (JSON-RPC 2.0) server exposing
  `schema_inspect`, `check_manifest`, and read-only `explain_sql` tools.
- `RoutedPool::replica()` explicit read-replica pool accessor alias.
- `ruprizzle.toml` project configuration (`schema`, `migrations`, `sql_dir`, `seed`) and
  `ruprizzle bootstrap` one-shot project setup command.
- Ruprizzle Studio CSV and JSON table export endpoint (`/studio/models/{model}/export`).
- `view` and `materialized_view` blocks in `schema.ruprizzle` generating read-only
  models (plus `refresh()` on materialized views) and skipped by table-diff/drift checks.

## [1.7.1] - 2026-12-09

### Security

- Updated `url` to 2.5.9 (fixes `Url::origin()` stack overflow on nested `blob:` URLs)
  and `serde_json` to 1.0.157 (`RUSTSEC-2026-0649`).
- Documented `RUSTSEC-2026-0543` (`chrono` marked unmaintained; no patched release
  available and `sqlx` 0.8 requires `chrono`) in `deny.toml`, deferred to `2.0.0`
  alongside `sqlx` 0.9.

### Fixed

- Strip Prisma/`sqlx`-style `?schema=<name>` query parameters in the native
  `tokio-postgres` URL parser (`strip_driver_param`) so `driver=tokio-postgres`
  connects cleanly with URLs carrying `?schema=...`.

## [1.7.0] - 2026-11-13

### Added

- `RawFragment::try_new`, which returns an error instead of panicking when the
  number of literal parts does not match the number of binds. `RawFragment::new`
  keeps its behaviour and now documents its panic.
- Synchronous reads for the native rusqlite backend (`sqlite-rusqlite`):
  `SelectQuery::fetch_all_blocking`, `fetch_optional_blocking`,
  `fetch_one_blocking`, `count_blocking` and `exists_blocking` run the statement
  on the calling thread with no `spawn_blocking` hop. They error on any other
  backend, do not support `.include(...)`, and block the calling thread.

### Security

- Updated `rustls` to 0.23.46 (RUSTSEC-2026-0346 and RUSTSEC-2026-0347),
  `rustls-webpki` to 0.103.16 (RUSTSEC-2026-0382) and `webpki-roots` to 1.0.12
  (RUSTSEC-2026-0381). These reach users through the Turso and D1 adapters.
- Accepted RUSTSEC-2026-0459 (bundled SQLite before 3.54.0) as a documented
  exception in `deny.toml`. The patched release needs the sqlx 0.9 upgrade, which
  is planned for 2.0.0. See `SECURITY.md`.
- Accepted RUSTSEC-2026-0385 (`ctutils` 0.4.2, non-constant-time mask generation,
  reached through `digest`) as a documented exception in `deny.toml`. The patched
  `ctutils` 0.4.4 and later declare Rust 1.87, above the workspace MSRV of 1.85. The
  exception is removed when the MSRV is raised.

### Changed

- The `criterion` dev-dependency is pinned to 0.7 so the workspace stays on the
  declared MSRV of Rust 1.85. Criterion 0.8 requires Rust 1.86. This affects only
  benchmarks.
- Removed stale `cargo deny` allowances for licences that no crate in the graph uses.
- `fetch_one`, `fetch_one_blocking`, `exec_one`, and `Tx::fetch_one` return the new
  `Error::NotFound` (kind `not_found`) when no row matches, instead of
  `Error::Message`. Match on the variant rather than the message text. The
  message is unchanged.

### Fixed

- Reads on the native rusqlite backend are observed again. Its direct-decode
  fast path skipped the executor's observer, so `SELECT`, `count` and `exists`
  on `driver=rusqlite` emitted no `db.query` span, no query metrics and no
  slow-query warning. The async path now also carries the caller's tracing
  span onto the blocking thread.
- Preserve referencing rows during SQLite table rebuilds. Migration and reset
  transactions disable foreign-key enforcement before `BEGIN`, check references
  before commit, and restore enforcement before returning connections to the pool.
- Roll back migration statements and their tracking update together on SQLite
  and PostgreSQL. SQLite down migrations retain one connection for their pragmas
  and rebuild statements. MySQL DDL still follows server implicit-commit rules.
- Preserve UTF-8, quoted text and comments when renumbering PostgreSQL bind
  parameters in CTEs, set operations and subqueries.
- Update cache entries and tag indexes atomically; replacement removes old tags,
  expiration pruning respects refreshed entries, and zero capacity stores nothing.
- Render valid offset-only pagination on SQLite and MySQL for SELECT, JOIN and
  aggregate queries.
- Preserve quoted identifiers, doubled quote escapes and nested block comments
  when splitting migration SQL into statements.
- Clarify manual query caching and deprecated no-op cache methods, and correct
  the shared Cargo target directory instructions.
- The `driver=` URL parameter is validated the same way whether or not the
  matching Cargo feature is enabled. An unknown value such as `driver=rusqlit`
  is now an error listing the accepted value, instead of falling through to
  sqlx. Requesting `driver=rusqlite` without the `sqlite-rusqlite` feature names
  the feature to enable.
- `rusqlite` pool metrics report the last known idle count while the pool lock
  is held, instead of reading as a fully busy pool.

## [1.6.0] - 2026-10-03

### Added

- `HierarchyQuery::with_deleted()` walks soft-deleted nodes and their subtrees.
  It removes the `deleted_at IS NULL` predicate from both halves of the recursive
  CTE, so a subtree reached only through a deleted node is returned; it has no
  effect on models without a soft-delete column.
- `RoutedPool::spawn_health_checks(interval)` runs `check_health` in the
  background; the returned `HealthCheckTask` stops it when dropped. Health is
  still not checked in the background unless you ask for it.
- **Studio authentication.** Every Studio request, reads included, now needs the
  per-run session token: the printed launch URL (`/studio?token=…`) sets it as an
  `HttpOnly`, `SameSite=Strict` cookie, and scripts may send `x-studio-token` or
  `Authorization: Bearer`. `--token` / `RUPRIZZLE_STUDIO_TOKEN` fixes the token.
- Opt-in **live smoke tests** for the Turso and D1 adapters
  (`cargo test -p ruprizzle-turso --test live`, likewise `ruprizzle-d1`); they
  skip unless the provider credentials are set.

### Changed

- Studio's `askama` is upgraded from 0.12 to 0.14 (the newest release whose MSRV,
  1.83, fits the workspace's 1.85).

### Fixed

- `@renamedFrom` onto the name of an existing column (K11) now drops the old
  column (destructive, needs `--accept-data-loss`) before the rename, instead of
  planning a `RENAME COLUMN` that collides at apply time.

### Testing

- **Studio's MySQL read-only sandbox path is covered (K2).**
  `read_only_mode_holds_against_mysql_write_forms` runs `WITH … DELETE/UPDATE`, a
  multi-table `EXPLAIN ANALYZE DELETE` and a `SELECT` of a data-modifying function
  against MySQL, and fails when the read-only transaction is removed.
- **Background health checks and `with_deleted()` are pinned** by
  `background_health_checks_restore_a_replica_until_stopped` and
  `hierarchy_with_deleted_drops_the_live_predicate_from_both_halves`.
- The Studio suite runs on MariaDB as well as MySQL and Postgres.

### CI

- **A MariaDB 11.4 LTS integration leg** (`integration-mariadb`) runs the
  workspace and Studio suites on MariaDB in place of MySQL, backing
  `Provider::Mysql`'s MariaDB support claim.
- The `studio` job now runs with Postgres 17 and MySQL 8.4 services, so its
  read-only sandbox tests no longer skip.
- **`edge-live`** is a scheduled workflow that runs the Turso and D1 live smoke
  tests against the hosted services when their secrets are configured.
- The `public-api` job now denies only **changed** and **removed** items against
  the `1.5.1` baseline; additive API on the `1.6` line (such as
  `HierarchyQuery::with_deleted`) is still printed but no longer fails the job.

## [1.5.2] - 2026-09-30 — merged to main, NOT published

### Changed

- **Studio's interface is rebuilt on real htmx and the schema's canonical relations.**
  The vendored `htmx`, `alpine` and `cytoscape` scripts were ~3 KB stand-ins, so the
  session token was never sent (every insert, edit and delete was refused), inline
  editing crashed on load, and the schema graph drew every relation twice into a
  fixed 1000x600 grid. Studio now ships htmx 2.0.4 and two small scripts
  (`studio.js`, `erd.js`); Alpine and Cytoscape are gone.
  - **Schema graph:** tables list every column with PK / FK / UQ badges and the
    schema's own type names; one edge per relation, from the FK column to the column
    it references, with crow's-foot cardinality and ON DELETE / ON UPDATE on hover;
    layered automatic layout, pan, cursor-anchored zoom, draggable tables (positions
    remembered), minimap, search, details panel, enum and relation-field toggles,
    SVG export, and `/studio/erd#Model` deep links.
  - **Data grid:** delete honours the confirm dialog, "Next" only appears when a page
    can exist, paging keeps the search term, primary keys are not inline-editable,
    failed writes show the database's error in a toast, and the insert dialog closes
    only on success.
  - **Explain** returns a fragment instead of a second copy of the page.
  - The sidebar has a model filter; the read/write badge is amber and read-only green.

### Security

- **Studio refuses cross-origin and DNS-rebinding requests (K1).** Every request must
  carry a `Host` that names Studio (a loopback name, or the exact bind address).
  Every `POST`/`PATCH`/`DELETE` must also carry an `Origin` equal to Studio's own,
  and a per-process session token that the page shell hands to htmx. Previously a
  cross-origin `<form>` could drive every Studio route, and a rebound hostname could
  read every table. Off-loopback binds accept other hostnames only with
  `--yes-i-know`.
- **Studio's read-only mode is enforced by the database (K2).** It used to classify
  a statement by its first keyword, so `EXPLAIN ANALYZE DELETE …`, `WITH d AS
  (DELETE …) SELECT …` and `SELECT … INTO` ran without `--allow-writes` on Postgres,
  and `SELECT 1; DELETE …` ran on SQLite. Read-only statements now run in
  `BEGIN READ ONLY` (Postgres) or `START TRANSACTION READ ONLY` (MySQL) and are
  rolled back, or on a connection opened `SQLITE_OPEN_READONLY` (SQLite).
  `/studio/explain` always runs this way, even with `--allow-writes`, and refuses
  `ANALYZE`, `ANALYSE` and parenthesised option lists.
- **rustls 0.23.45 in the lockfile (K8).** Clears RUSTSEC-2026-0285 (TLS 1.3
  handshake messages accepted across encryption-level boundaries), which made
  `cargo deny check` and `cargo xtask harden` fail. It is reached only through
  `reqwest` in `ruprizzle-turso` / `ruprizzle-d1`; downstream builds resolving fresh
  already got the fixed version.

### Fixed

- **Studio no longer runs database text as script.** Cell values were placed inside
  `x-data="{ value: '…' }"` and evaluated; they are now escaped data attributes, and
  row ids and FK values are URL-encoded in links.
- **`UpdateQuery::soft_delete()` works on Postgres (K3).** It bound the current time
  as RFC 3339 *text*, which Postgres refuses to assign to the `TIMESTAMPTZ` column
  that `@deletedAt DateTime?` generates (`column "deleted_at" is of type timestamp
  with time zone but expression is of type text`). It now binds a timestamp, like
  any other `DateTime` field. The rustdoc no longer claims the database's `now()`:
  the stamp comes from the application clock.
- **Soft-deleted rows no longer leak through side paths (K4).** `SelectQuery` filtered
  `deleted_at IS NULL`, but five paths that build their own SQL did not: includes
  with `.take(n)`, generated relation filters (`_some` / `_none` / `_every`), the
  right-hand side of a join, `ancestors` / `descendants`, and the rows an m2m write
  reloads. All five now apply the predicate. On a join it goes in the `ON` clause, so
  a `LEFT JOIN` keeps the left row. Tree queries also stop at a deleted node. Relation
  filters are generated code, so **re-run `ruprizzle generate`** to pick up that part.

- **`RoutedPool` settings do what they say (K6).** `fallback_to_primary(false)` was
  stored and never read: reads now fail with an error when no replica is healthy,
  instead of reaching the primary. `LeastConnections` always picked the first replica
  because nothing counted in-flight reads; the router now holds a count on
  `ReplicaPool::active_conns` for each read, and for a stream until it is dropped.
  `Random` was a fixed stride (plain alternation for two replicas) and now draws per
  call. Raw statements through the router were routed by method, so `INSERT …
  RETURNING` or `SELECT … FOR UPDATE` passed to `fetch_all_raw` went to a replica;
  only plain reads (see `RoutedPool` docs) go to a replica now. `check_health()` is
  documented as the caller's job: nothing pings in the background.

- **Tree cycle protection detects cycles (K7).** `HierarchyQuery`'s
  `cycle_protection` was only a depth cap of 100, so parent links forming `A -> B ->
  A` returned A and B about fifty times each. The recursive CTE now carries the keys
  on each path and does not step onto one again, so every node is returned once. The
  100-level cap still applies when `max_depth` is not set. Tested on Postgres, SQLite
  and MySQL.

- **D1 and Turso refuse non-finite floats (K10).** `ruprizzle-d1` sent `NaN` and
  `±inf` as JSON `null`, so D1 stored `NULL` where the caller wrote a number, while
  bytes and arrays in the same function were refused. `ruprizzle-turso` had the same
  gap: serde_json writes a non-finite float as `null`, so Hrana received a float
  with no value. Both now return `Unsupported`. The D1 docs also state that integers
  beyond ±2^53 are rounded by D1's JavaScript runtime, in both directions.

### Testing

- **Studio has regression tests** for the one-edge-per-relation graph, the scripts its
  pages load, the Explain fragment, script-safe cells and the pager.
- **Schema-diff classification is tested, and the mutation job has a floor (K9).**
  New `migrate` tests cover `Change::is_destructive` for every variant, enum
  create/drop/variant diffs, column-aspect detection, index/unique/foreign-key diffs
  and `@renamedFrom` edge cases. Mutation kill rate for `ruprizzle-migrate` rose from
  30% to 37.5%, and `mutants.yml` now fails only below a 35% floor instead of on
  every run. The runtime shards get Postgres and MySQL services so DB-backed tests
  no longer skip, and report their rate without a floor for now.

### Deprecated

- **`SelectQuery::cache`, `cache_key`, `cache_tag`, `use_primary` and `use_replica`
  (K5).** They have always been no-ops: the argument was discarded, the query was not
  cached and was not routed. They are now `#[deprecated]` and their rustdoc says so.
  The query cache is manual (`InMemoryCache` / `QueryCache`, called by you), and the
  pool is chosen by building the query on `RoutedPool::primary()`, the `RoutedPool`,
  or `select_replica()`. The rustdoc of `metrics::CACHE_HITS_TOTAL` /
  `CACHE_MISSES_TOTAL` (never emitted) and `PlanCache` (unused by execution) now says
  so too. They will be implemented or removed in `2.0`.

## [1.5.1] - 2026-09-13

**Published to crates.io on 2026-09-13** — all twelve crates, verified by
`scripts/check-release-state.sh --expect 1.5.1`. This is the first stable release and
the version used in place of the failed `1.5.0` (whose tag is left untouched). It
carries every `1.5.0` feature plus the changes below.

### Known gaps

- **Ruprizzle Studio has no authentication.** Anyone who can reach its port can read
  and edit the database, so do not expose it on an untrusted network.
- **The `turso` and `d1` adapters have not been run against the providers' live
  hosted services**; verification is against local HTTP fakes.
- **`askama` is still on 0.12** (Studio templates in `ruprizzle-cli`, `studio` feature).

### Upgrading from 1.0.0-rc.1

Most applications need no code changes. The items below are breaking under
`cargo-semver-checks` and are accepted once, as RC → stable changes. Each has a
before/after fix in [docs/UpgradingFromRc1.md](docs/UpgradingFromRc1.md).

- `#[non_exhaustive]`: `SchemaError`, `DialectError`, `QueryCheckError`.
- New variants: `ScalarType` and `RustType` (`Point`, `Polygon`, `MultiPolygon`,
  `LineString`); `FilterNode` (`FullTextMatch`, `Spatial`); `ArrayFilterOp` (`Has`,
  `IsEmpty`, `IsNotEmpty`, which also shifts its implicit discriminants).
- New fields: `FieldAttrs` (`is_created_at`, `is_deleted_at`), `IndexDef` (`index_type`),
  `QueryManifest` (`version`), `QueryEntry` (`id`, `params`, `result_columns`,
  `location`), `QueryCheckError::UnknownTable` (`suggestion`, `location`).
- `#[doc(hidden)]`: `ruprizzle::{compile, decode, counting, nested}`. Paths still
  compile.

Verified compatible: clients generated by rc.1, rc.1 migration snapshots, and rc.1
query-manifest JSON.

### Changed

- `QueryCheckError`, `SchemaError`, and `DialectError` are now `#[non_exhaustive]`.
  All three are diagnostic types that gain variants as validation rules, dialects,
  and schema checks are added; marking them now means those additions stay
  non-breaking. Exhaustive `match`es on them need a trailing `_ =>` arm.
- The `compile`, `counting`, `nested`, and `decode` modules of `ruprizzle` are
  `#[doc(hidden)]`. They exist for generated code, not for application code; the
  types worth naming (`CompiledSql`, `CountingExecutor`, the `Nested*` writers)
  stay re-exported from the crate root and are unaffected.

### Fixed

- Migration snapshots written by `1.0.0-rc.1` failed to load with
  ``missing field `is_created_at` ``, so `ruprizzle migrate dev` refused an existing
  project right after upgrading. `FieldAttrs::is_created_at` and `is_deleted_at` now
  default to `false` when absent, matching every other field added since the RC.
- `Schema::fingerprint` (the `SCHEMA_HASH` in generated code and the schema hash in
  query manifests) hashed source byte offsets, so the same schema produced a
  different hash on a CRLF checkout (Windows) than on LF (Linux, macOS), and after
  any blank line was added. It now ignores spans and line endings. Every schema's
  hash changes once with this release: run `ruprizzle generate` after upgrading.
- The `ruprizzle` crate docs claimed to re-export migration helpers from
  `ruprizzle_migrate`. It never did — migrations live in the separate
  `ruprizzle-migrate` crate, which the CLI depends on directly.
- MySQL (found by running the suite against MySQL 8.4; CI's `integration` job had
  been red):
  - `@default(uuid())` generated `DEFAULT UUID()`, a syntax error; it is now
    `DEFAULT (UUID())`.
  - Savepoints failed with error 1295 because `SAVEPOINT`, `RELEASE SAVEPOINT` and
    `ROLLBACK TO SAVEPOINT` were sent as prepared statements. They now use the text
    protocol, so nested transactions work.
  - `InsertManyQuery::exec` returned no rows (MySQL has no `RETURNING`). It now reads
    the inserted rows back in the same transaction.
  - JSON path equality against a string (`META.get("k").eq("v")`) never matched,
    because the value was bound as the JSON text `'"v"'`. It is now bound as `'v'`.
  - `ruprizzle_migrate::detect` (drift detection) failed on MySQL 8.4 with
    "Rust type `String` is not compatible with SQL type `VARBINARY`": the server
    reports `information_schema` names as binary. Those columns are now cast to
    `CHAR`, as is the table listing used by `migrate reset`.
  - `Migrator::rollback` of a foreign-key cycle failed with error 3730:
    `SET FOREIGN_KEY_CHECKS = 0` and the `DROP TABLE`s ran on different pooled
    connections. A MySQL rollback now runs on one connection.

### CI

- `cargo public-api diff 1.0.0-rc.1` ran for every published, semver-covered
  crate and printed the full public API diff in the job log, report-only, because
  the previous baseline `1.5.0` was never served by crates.io and failed on the
  fetch. With `1.5.1` published the baseline has moved to it and `--deny=all` is
  restored.
- `cargo hack --feature-powerset --depth 2 check` runs for `ruprizzle` and
  `ruprizzle-cli`, covering every single feature and every pair rather than only
  the hand-picked combinations in the feature matrix.


## [1.5.0] - 2026-09-02 — tagged, NOT published

**This version is not on crates.io.** The `v1.5.0` tag exists and the workspace
carries the version, but no publish run has ever uploaded a `1.5.0` package.

Two release runs were attempted against this line:

1. The first failed in `cargo test --workspace`: SQLite integration tests dropped
   their `TempDir` before the pool, so later connections hit
   `unable to open database file`. Fixed in `0e4d96b`.
2. The re-triggered run failed in `cargo fmt --all --check`, before any publish
   step. Every `cargo publish` step was skipped, and the run also rendered
   `CARGO_REGISTRY_TOKEN` as empty, so it could not have uploaded anything even
   had the gate passed.

The tag is deliberately **not** moved: it is the immutable record of a source tree
whose release failed. The next publication attempt will use a new version.

At the time this entry was written the latest version actually served by crates.io
was `1.0.0-rc.1`; the feature line below has since shipped as `1.5.1`. Verify the
current registry state with `scripts/check-release-state.sh`.

The v1.1–v1.5 feature line, developed on `dev-v2-x`, was collected into a single
minor version. The workspace never moved off `1.0.0` while five milestones landed,
so the intermediate numbers were never cut and this version carries all of them.

`1.5.0` was assessed and **blocked** at
[`ProjectPlan/v2/ProductionReadinessV1_5.md`](ProjectPlan/v2/ProductionReadinessV1_5.md);
that document's §8 records the remediation this release contains. The v1.5 surface it
found fabricated — Studio's data plane, the migration safety diff, the edge adapters —
is now wired to a real database, or, where the crate had no reason to exist, deleted.

### Fixed — release pipeline

- **SQLite tests no longer drop their `TempDir` before the pool.** Runtime integration
  tests now keep the temporary directory alive through a `PoolWithDir` helper.
- **MySQL integration tests get an isolated database per test.** `ruprizzle-testkit`
  creates a `rz_<uuid>` database and drops it when the test finishes, preventing table
  collisions in concurrent CI runs.
- **`both_dbs!` skips network backends whose URL is empty.** CI matrices that test
  one backend at a time no longer fail the other backends when `RUPRIZZLE_REQUIRE_DB=1`.
- **MySQL aggregate SQL snapshots added.** Missing `insta` snapshots for the
  `aggregate.rs` tests are now in place.
- **Flaky `cache_ttl_expiration` unit test hardened.** The assertion now waits for the
  cache's own recorded deadline plus a small grace period.

### Added — v1.1 (query expressiveness, rich types, search)

- **Postgres array filters.** `has`, `has_every`, `has_some`, `is_empty` and
  `is_not_empty` on array columns, compiled to native Postgres array operators.
- **Full-text search.** `Column::matches()` compiles to
  `to_tsvector('english', …) @@ plainto_tsquery('english', …)` on Postgres,
  `MATCH … AGAINST` on MySQL, and `MATCH` (with a `LIKE` fallback) on SQLite.
- **Soft deletes.** A `@deletedAt` field marks a model soft-deletable; generated
  queries filter deleted rows by default, with an explicit opt-out to include them.

### Added — v1.2 (developer tooling, zero-database CI)

- **`ruprizzle check`** (`ruprizzle-check`) validates SQL against the schema with no
  live database: unknown tables, unknown columns and bind-type mismatches, each with a
  did-you-mean suggestion and a source location.
- **LSP 2.0** (`ruprizzle-lsp`) — richer completion and hover across schema attributes.
- **Declarative seeding.** `ruprizzle seed` applies an idempotent JSON document in one
  transaction, upserting on the primary key so re-running is safe.

### Added — v1.3 (relations, trees, nested writes)

- **Implicit many-to-many join tables**, inferred from the schema rather than declared.
- **Nested relational writes** — `create`, `connect`, `connect_or_create`, `set`,
  `disconnect` on related records within a single mutation.
- **Tree hierarchy helpers** built on recursive CTEs (ancestors, descendants, subtree).

### Added — v1.4 (observability, caching, routing)

- **OpenTelemetry semantic spans and Metrics 2.0** following the database client
  semantic conventions.
- **Primary / read-replica routing pool.** `SELECT` traffic is distributed across
  healthy replicas with round-robin, least-connections or random strategies, and falls
  back to the primary when no replica is healthy.
- **Query result cache.** A `QueryCache` trait plus an `InMemoryCache` implementation
  with TTL expiry, a capacity ceiling and tag-based invalidation.
- **PostGIS geospatial types** (`crates/runtime/src/spatial.rs`).

### Added — v1.5 (Ruprizzle Studio)

- **Ruprizzle Studio** (`ruprizzle-cli`, behind the non-default `studio` feature) — an
  embedded Axum + HTMX workbench, no Node toolchain. Schema dashboard, interactive ERD,
  table browser with paging and search, inline cell editing, row insert and delete,
  foreign-key drawer, SQL sandbox, `EXPLAIN` plan viewer and a migration safety diff.
  Every data screen queries the connected database; where it cannot, it says so instead
  of rendering something that looks like data.
- **`ruprizzle-turso`** — a Turso / libSQL adapter over the Hrana 2 HTTP protocol
  (`POST {url}/v2/pipeline`), working against Turso's hosted databases and any `sqld`.
- **`ruprizzle-d1`** — a Cloudflare D1 adapter over the Cloudflare REST API, for code
  that talks to D1 from outside a Worker.
- **`cargo xtask harden` gained a `publish coverage` audit**, which fails when a
  publishable workspace crate is missing from the release pipeline or when
  `release.yml` disagrees with it.

### Changed

- **The runtime executor is decoupled from `sqlx`** (`73831ed`), so third-party
  backends can implement `Executor` directly.
- **Studio's production check is named for what it is.** `is_production_url` is now
  `looks_like_production_url`; it is a substring match on the URL, it misses any
  production database not named for the fact, and it is no longer described as a
  guardrail.
- **Versioning policy.** The workspace crates and the VS Code extension move in
  lockstep on one version number; see [`docs/Versioning.md`](docs/Versioning.md).
  `editor/vscode` had drifted to `1.2.0` while every crate was on `1.0.0`.
- **Unknown attributes are now an error (V19), which is a breaking change for
  schemas that carry one.** The grammar accepts any name after `@` or `@@` and
  lowering only looked up the handful it knew, so `@@tenant` and `@uniqe` both
  validated cleanly and did nothing at all — no column, no index, no diagnostic.
  Every attribute is now checked against the set the toolchain reads, with a
  did-you-mean suggestion and the full list when there is no near match. A schema
  that fails to validate after upgrading was already not doing what it said.

### Fixed

- **The migration safety diff reported `SAFE` for every model without opening a
  connection.** It now reads the live catalog through
  `ruprizzle_migrate::introspect::pull` and classifies each difference from the
  database: a dropped column counts its non-`NULL` rows and is `DESTRUCTIVE` when data
  would be lost, a `NOT NULL` addition to a populated table is `CAUTION` with the row
  count that will fail the migration, and a tightened column counts the `NULL`s first.
  With no connection it renders an explicit failure banner and no verdicts.
- **Studio never read the pool it connected to.** The table browser returned five rows
  of `"Sample <field>"`, the cell editor echoed the typed value, `DELETE` returned
  `200` without deleting, the sandbox never ran the SQL and always reported success,
  `EXPLAIN` returned a hardcoded plan without reading the query, and the relation
  drawer said `"Linked <field>"`. All of them now issue real parameterised SQL.
- **A failed database connection was swallowed by `.ok()`**, leaving Studio running
  with no pool. It is now a startup error.
- **Studio would bind its unauthenticated mutation routes to any interface.**
  `--allow-writes` on a non-loopback host is now refused without `--yes-i-know`, and a
  non-loopback bind warns at startup.
- **The edge adapter crates declared no driver and stored rows in a process-local
  `HashMap`.** `ruprizzle-turso` and `ruprizzle-d1` are now real drivers over their
  providers' HTTP APIs, with end-to-end tests against a local server so neither the
  test suite nor a contributor needs an account. `ruprizzle-neon` was deleted instead:
  see **Removed**.
- **The LSP offered `@@tenant` and `@@policy`**, neither of which the parser, codegen
  or migration engine act on. Both are removed from completion and hover. Row-level
  security and multi-tenancy remain unimplemented.

### Removed

- **`ruprizzle-neon` is gone.** Neon speaks ordinary Postgres over TLS, so its
  connection string goes straight to `ruprizzle::connect` and an adapter crate is a
  wrapper around nothing. The crate was an in-memory stub with no route to becoming
  anything else. It was never published, so nothing on crates.io breaks.

### Known gaps

- Row-level security and multi-tenancy are not implemented.
- Studio has no authentication.
- The `turso` and `d1` adapters send one HTTP request per statement, so neither
  supports interactive transactions, and `stream_raw` on both is a streaming
  interface over a fully buffered response. Turso has no embedded-replica support,
  which needs the native libSQL library.
- The `turso` and `d1` adapters have not been run against the providers' live
  hosted services; verification is against local HTTP fakes.


## [1.0.1] - 2026-08-31 — tagged, NOT published

### Docs

- Refreshed `README.md`, `docs/README.md`, per-crate READMEs, `docs/QueryGuide.md`,
  `docs/RelationsGuide.md`, `docs/MigrationsGuide.md`, `docs/Operations.md`,
  `docs/Examples.md`, `docs/quickstart.md`, `docs/faq.md`, `RELEASES.md`, and
  `AGENTS.md` to reflect the 1.0.0 feature set: MySQL/MariaDB, native `rusqlite`
  and `tokio-postgres` drivers, `metrics`, `ruprizzle-lsp`, `ruprizzle check`,
  aggregates, CTEs, explicit joins, set operations, prepared statements,
  streaming, and nested writes.
- Updated `docs/BenchmarkResults.md` with the latest 2026-08-18 cross-ORM run and
  refreshed the summary tables and analysis from `local/cross-orm-bench/results.json`.
- Fixed `examples/blog` to compile against the generated client by adding `sqlx`
  and `serde` dependencies and updating the `main.rs` snippet.

### Changed

- `workspace.package.version` and internal workspace dependency versions bumped
  to `1.0.1`. No public API changes.


## [1.0.0] - 2026-08-21 — tagged, NOT published

The first stable release. From this version onward the public API is covered by semantic
versioning as defined in [`docs/Stability.md`](docs/Stability.md).

There are **no API changes** between `1.0.0-rc.1` and `1.0.0` — the surface frozen for the RC
is the surface that ships. Everything below is documentation, packaging, and dependency work.

### Fixed

- **`ruprizzle-cli` produced no documentation on docs.rs.** Its only target was a `[[bin]]`
  carrying `doc = false` and the crate had no library, so rustdoc was asked to document
  nothing and docs.rs recorded `doc_status: false` for `1.0.0-rc.1` while the other nine
  crates succeeded. The crate now carries a documentation-only `src/lib.rs` that embeds its
  README; the binary target keeps `doc = false`, because its target name (`ruprizzle`) would
  otherwise collide with the runtime crate's docs in a shared `target/doc`.
- **Two broken intra-doc links in `ruprizzle`.** `executor.rs` linked to
  `rusqlite::RusqlitePool` (the type is ours, at `crate::rusqlite::RusqlitePool`) and
  `decode.rs` linked to an ambiguous `bytes`, which resolves to both our function and the
  `bytes` crate. Both live behind optional features, so `cargo doc --all-features` failed
  while the default-feature build stayed green.

### Changed

- Workspace version bumped to `1.0.0`.
- **docs.rs now builds every crate with `all-features = true`** via a new
  `[package.metadata.docs.rs]` table in all ten publishable manifests. Previously the
  published API reference silently omitted everything behind `sqlite-rusqlite`,
  `postgres-tokio-postgres`, and `metrics`.
- `criterion` `0.5` → `0.8`, `notify` `7` → `8`, `metrics` `0.23` → `0.24`. All three are
  implementation details rather than public dependencies; see the new "Public dependencies"
  section of `docs/Stability.md` for what that distinction commits us to.
- `Cargo.lock` refreshed to the latest semver-compatible versions across the tree
  (`pest` 2.9, `futures` 0.3.34, `uuid` 1.24.1, and 26 others).
- `crates/runtime/benches/query_construction.rs` uses `std::hint::black_box`;
  `criterion::black_box` is deprecated as of criterion 0.6.
- `SECURITY.md`'s supported-versions table now names `1.x` as the supported line.
- The 15 `ruprizzle-codegen` snapshots pin `RUPRIZZLE_VERSION`, so they move with the
  version bump. The generated code is otherwise byte-identical to `1.0.0-rc.1`'s.

### Docs

- `docs/Stability.md` gains a **"Public dependencies"** section naming `sqlx`, `serde`,
  `serde_json`, and `rusqlite` as part of ruprizzle's own public API, and stating the
  consequence: a major bump of any of them requires a major bump of `ruprizzle`. The 1.0 line
  is therefore pinned to `sqlx 0.8`; the `sqlx 0.9` migration is deferred to `2.0.0`.
- `docs/Stability.md` records a written **waiver of the two-week RC feedback window**, with
  its rationale and the gate matrix that stands in its place, following the same pattern as
  the W4-02 soak waiver in `docs/SoakReport.md`.
- New `ProjectPlan/v1/V1StableRelease.md`: the analysis, the two decisions, and the executable
  plan behind this release.
- New per-crate READMEs for `ruprizzle-check` and `ruprizzle-lsp`, which were the only
  published crates without one, and `readme = "README.md"` added to both manifests.
- Version references swept from `1.0.0-rc.1` to `1.0.0` across `README.md`, `docs/README.md`,
  `docs/quickstart.md`, `docs/Examples.md`, `docs/Operations.md`, `docs/faq.md`,
  `docs/announcement.md`, `docs/SUMMARY.md`, `docs/FeaturesMasterComparison.md`, and
  `docs/MigrationGuideToV1.md`.

### CI

- The `docs` job runs `cargo doc --workspace --no-deps --all-features`. Without
  `--all-features` it never compiled the feature-gated code that held the two broken links
  above, which is how they reached a published release.
- `semver-checks` covers `ruprizzle-check` and `ruprizzle-lsp`, which are published and
  semver-covered but were omitted from the package list.


## [1.0.0-rc.1] - 2026-08-21

### Added

- MySQL / MariaDB dialect and driver path through `sqlx`.
- `ruprizzle-lsp` language server and VS Code extension in `editor/`.
- `ruprizzle check` for offline / compile-time query checking.
- Aggregates, `GROUP BY` / `HAVING`, explicit `JOIN`s, CTEs, set operations,
  `EXISTS`/`IN` subqueries, JSON path operators, array operators, prepared
  statements, and nested writes in the query builder.
- Many-to-many relation support through explicit join models.
- `db pull`, `db seed`, `migrate squash`, `migrate resolve`, and `migrate reset`
  CLI commands.
- Native `tokio-postgres` and `rusqlite` driver feature flags.
- Metrics export behind the `metrics` feature.
- `cargo xtask release-check --tag <name>` — fails unless the git tag, the
  workspace version, and the `CHANGELOG.md` heading all agree. Wired into
  `release.yml` ahead of the release gate.

### Changed

- Workspace version bumped to `1.0.0-rc.1`.
- Public API reviewed and frozen for the 1.0 line.
- `.github/workflows/release.yml` now triggers on both `v1.2.3*` and `1.2.3*` tag
  shapes (previously `v*` only, so a tag cut without the prefix was a silent
  no-op), and gained a `workflow_dispatch` trigger whose `publish` input defaults
  to false so the full pipeline can be rehearsed without touching crates.io.
- `cargo xtask release` publishes `ruprizzle-check` and `ruprizzle-lsp`, which it
  previously skipped; its package list now matches `release.yml` exactly.
- `SECURITY.md` supported-versions table now reflects the real published line and
  documents the accepted `RUSTSEC-2023-0071` exception and its mitigation.
- `examples/blog` is an explicit standalone crate (`[workspace]` table of its own)
  rather than an orphan that no `cargo` invocation could reach.

### Docs

- Refreshed README, docs README, announcement, FAQ, SUMMARY, and Operations for
  `1.0.0-rc.1`.
- Added `ProjectPlan/v1/V1DocsFirstShipPlan.md` for the v1 docs + release
  roadmap.
- Reconciled the RC status claims across `README.md`, `docs/README.md`,
  `docs/Stability.md`, and `docs/announcement.md`, which had previously
  contradicted each other about whether the RC was tagged or published.
- Documented the `RUSTSEC-2023-0071` MySQL/MariaDB caveat in
  `docs/KnownLimitations.md` and the README dialect list.
- `docs/FeaturesMasterComparison.md` measured version corrected to `1.0.0-rc.1`,
  matching `docs/BenchmarkResults.md`.
- `ProjectPlan/v1/V1DocsFirstShipPlan.md` Phase 5 corrected: the blog example's
  package name is `ruprizzle-example-blog`, it is not a workspace member, and the
  release covers ten publishable crates, not eight.
- Refreshed `README.md`, `docs/README.md`, `docs/announcement.md`, `docs/faq.md`, `docs/SUMMARY.md`, and `docs/Operations.md` to the `1.0.0-rc.1` release.
- Extended `docs/FeaturesMasterComparison.md` with all 16 end-to-end and 16 query-construction benchmark operations, a new "Advanced query builder & SQL features" table, and an updated best-fit summary.
- Added prax, Prisma, and Drizzle columns and new feature rows to the high-level comparison in `docs/README.md`.
- Fixed and cross-linked internal markdown links across `README.md`, `docs/README.md`, `docs/SUMMARY.md`, `docs/announcement.md`, `docs/BenchmarkResults.md`, `docs/FeaturesMasterComparison.md`, `docs/KnownLimitations.md`, and `ProjectPlan/Enhancements/Performance/Enhancements1.md`.
- `docs/SoakReport.md`, `ProjectPlan/ProductionReadiness.md`, and related plans
  updated to record that the 48-hour W4-02 `rusqlite` soak has been waived after
  15.56 h / 1.46 B ops / 0 errors.

## [0.4.0-beta.2] - 2026-08-17


### Fixed

- `crates/runtime/tests/soak.rs` now logs per-operation errors, making it
  possible to diagnose SQLite `database is locked` failures in long soak runs.

### Changed

- `ruprizzle-testkit` is now a path-only dev-dependency in `crates/runtime`, so
  `cargo publish` for the runtime crate does not require the unpublished
  `ruprizzle-testkit` to exist on crates.io.
- Bumped the workspace version to `0.4.0-beta.2` and published all crates
  (`ruprizzle-core`, `ruprizzle-parser`, `ruprizzle-dialect`, `ruprizzle-macros`,
  `ruprizzle`, `ruprizzle-migrate`, `ruprizzle-codegen`, `ruprizzle-cli`) to
  crates.io.

### Documentation

- `docs/SoakReport.md` now records the 48-hour `rusqlite` soak as stopped early
  due to sustained `database is locked` / busy-timeout errors under concurrent
  writers.
- `docs/MutationTesting.md` now records the `ruprizzle-migrate` mutation
  baseline (28.6 % score) and documents the in-progress runtime baseline.
- `ProjectPlan/v1/V1Blockers.md` updated with the current status of the 48-hour
  soak and mutation testing gates.

## [0.4.0-beta.1] - 2026-08-17


Pre-1.0 milestone covering W2 (query surface), W3 (migrations/CLI), and W5
(operability). The runtime, CLI, migration, and codegen crates are now
competitive with Prisma/Drizzle on the measured feature set.

### Fixed

- **Transaction lifecycle on the native drivers (pre-v1 Phase 1).** Neither hand-written
  native transaction type implemented `Drop`, so a transaction abandoned rather than
  explicitly committed or rolled back — which `?` does on every early return — was
  mishandled on both. The `sqlx`-backed variants were never affected.
  - `rusqlite`: an abandoned transaction lost its connection from the pool permanently.
    After `max_connections` such drops every `begin()` failed with an exhaustion error and
    the process had to be restarted. `RusqliteTransaction` now rolls back and returns the
    connection on drop, and does so without ever panicking. (BUG-01)
  - `rusqlite`: `RusqlitePool::acquire` computed `next % conns.len()` unguarded, so holding
    `max_connections` transactions open and running any ordinary query panicked with a
    divide-by-zero. It now returns the new `Error::PoolExhausted` variant. (BUG-02)
  - `tokio-postgres`: an abandoned transaction did *not* leak a connection — it recycled one
    with `BEGIN` still open, so the next request to receive it ran inside the previous
    request's transaction, silently. Reproduced against PostgreSQL 17.10 before fixing.
    `Drop` now spawns a `ROLLBACK` with the pooled object moved into the task, so the
    connection is released only after the rollback resolves. (BUG-03)
  - `rusqlite`: a failed `COMMIT` and a failure between checkout and `BEGIN` both leaked
    their connection; both now return it.
  - `RusqliteTransaction` no longer derives `Clone`, which would have let one connection be
    returned to the pool twice. (BUG-06)

### Added

- `Error::PoolExhausted { backend }` — a typed, matchable replacement for the previous
  stringly-typed pool-exhaustion message, with a stable `kind()` of `"pool_exhausted"`.
- `PoolConfig::reset_on_recycle` (default `false`) selects `deadpool`'s `Clean` recycling
  for the native `tokio-postgres` backend, discarding session state on every checkout. It
  is off by default because it measured roughly 2× the per-query latency against a local
  database (144–178 µs versus 72–78 µs per checkout+query) and is not needed for
  correctness — abandoned transactions are rolled back before their connection is released.
- **CI**
  - Added a `native-drivers` job that builds and tests `sqlite-rusqlite` and
    `postgres-tokio-postgres`, separately and together, against a Postgres service with
    `RUPRIZZLE_REQUIRE_DB=1`. No CI job compiled either native driver before this, which is
    why the defects above reached a published release.
- **CI / supply chain**
  - Added a `deny` job that runs `cargo-deny` (advisories, licences, bans, sources) on every pull request.
  - Added `dependabot.yml` for weekly `cargo` dependency updates and monthly GitHub Actions updates.
  - Added a `harden` CI job that runs `cargo xtask harden` on pushes to `main` and on manual dispatch.
  - Added a multi-platform `test` matrix for Ubuntu, Windows, and macOS.
  - MSRV job now runs the full `cargo test --workspace` instead of only `cargo build --workspace`.
- **Generated-code gate**
  - Wired the real generated-code tests into CI through `cargo xtask examples`; the two ignored `compile` tests now run sequentially to avoid a `target/generated-check` race.
- **Panic budget**
  - `cargo xtask harden` now counts every `unwrap()`, `expect()`, `panic!`, `todo!`, and `unimplemented!` in library `src/` and fails if a crate exceeds its checked-in ceiling (`PANIC_BUDGET`).
- **Release hardening**
  - Added a CI-environment guard to `cargo xtask release` so live `cargo publish` cannot run from `CI` or `GITHUB_ACTIONS` even if `--live` is passed.
  - Publish dry-runs use `--no-verify` so they do not resolve workspace path dependencies against stale versions already on crates.io.
- **Repository metadata**
  - Added `CHANGELOG.md` and `repository.workspace` / `homepage.workspace` metadata to all workspace crates.
- **Governance**
  - Added `SECURITY.md` with supported versions, private vulnerability reporting, and an explicit scope.
  - Added `CONTRIBUTING.md` covering the CI gate, database testing requirements, `clippy::pedantic`-clean generated code, `trybuild` cases for compile-time guarantees, and `ProjectPlan/ImplementationPlan/` as the design record.
  - Linked `Contributing`, `Security policy`, and `Changelog` from the `README.md` Development section.
  - Corrected the stale status sentence in `docs/Readme.md` that treated docs-site deployment and public announcement as the only remaining work.
- **End-to-end benchmark**
  - Added `crates/runtime/benches/end_to_end` comparing ruprizzle against hand-written `sqlx` for select, include, and bulk-insert workloads, with a `cargo xtask bench-client` generator for the benchmark schema.
- **Diff-engine property tests**
  - Added `crates/migrate/tests/roundtrip_prop.rs` with `proptest` coverage of self-diff emptiness, SQL generation for schema changes, and DB-backed Postgres migration round-trips.
- **`raw!` macro / `RawFragment` escape hatch**
  - Added the `raw!` proc macro and `RawFragment` predicate for injection-safe raw SQL fragments with bound parameters.
- **ADR-009 sqlx::Any decision record**
  - Documented the runtime dialect-selection trade-off and the costs of routing all queries through `sqlx::Any`.

### Changed

- **Workspace links**
  - Updated every GitHub repository link from `https://github.com/ruprizzle/ruprizzle-orm` to `https://github.com/vaibhavgupta9877/ruprizzle-orm`.
  - Updated every GitHub Pages link from `https://ruprizzle.github.io/ruprizzle-orm` to `https://vaibhavgupta9877.github.io/ruprizzle-orm`.
- **cargo-deny configuration**
  - `unsound` now set to `"none"` and `unmaintained` scoped to workspace direct dependencies because `cargo-deny` 0.20 no longer supports `unsound = "warn"`.
  - Added `Unicode-3.0` and `Zlib` to the licence allowlist.
  - Added `allow-wildcard-paths = true` to keep `wildcards = "deny"` from flagging the internal, `publish = false` `ruprizzle-testkit` path dependency.

### Fixed

- `SelectQuery::fetch_one()` and `fetch_optional()` are now only available on
  queries without `.include(...)`. Queries with includes must use the new
  `exec_one()` / `exec_optional()` methods, which load the requested relations
  and return the single matching row. This prevents a silent `Related::Absent`
  result when a user added an include but called the non-include terminal.
  (BUG-04)
- The panic message in `Related::get()` now points at `.exec()` / `.exec_one()`
  rather than only mentioning `.include()`, which was itself the source of the
  confusion.
- `IncludeList` now correctly distributes children to every parent that shares
  a join key, rather than only the first matching parent. This requires `C:
  Clone` on the `IncludeSet` impl, matching `IncludeOne`. (BUG-08)
- `InsertManyQuery::exec` and nested `with_related` child inserts now validate
  that every row has the same columns in the same order as row 0, returning an
  error that names the offending row and column instead of silently producing
  the wrong SQL or an opaque driver error. (BUG-09)

### Changed

- CI: stale `generated-code-lint` job (which asserted the code generator was still unimplemented) replaced with the working `generated-code` gate.
- CI: `cargo-deny-action` pinned to `v2.1.1` to avoid the positional-argument regression in `v2.1.0`.
- Docs: security advisory reporting link in `ProductionReadinessPlan.md` now points at the real repository.
- Published `ruprizzle-core`, `ruprizzle-parser`, `ruprizzle-dialect`, `ruprizzle-macros`, `ruprizzle`, `ruprizzle-migrate`, `ruprizzle-codegen`, and `ruprizzle-cli` version `0.4.0-beta.1` to crates.io.

## [0.1.1-beta.1] - 2026-08-13


A beta milestone that closes the remaining alpha.3 beta blockers: clippy warnings, broken doc links, panic-audit failures in `crates/runtime`, and stale performance documentation. It also refreshes the production-readiness assessment for `0.1.0-alpha.3` and the `rusqlite` backend.

### Added

- `Pool` gained typed `as_any`, `as_sqlite`, `as_postgres`, and feature-gated `as_rusqlite` / `as_tokio_postgres` accessors.
- `crates/runtime/benches/end_to_end` now creates an `sqlx::Any` pool explicitly so the PostgreSQL benchmark path is like-for-like with hand-written `sqlx`.

### Changed

- `Pool::options`, `Pool::postgres_options`, and `Pool::sqlite_options` now return `Option<&_>` instead of panicking for the wrong variant.
- `Pool::acquire` now returns `Error::NotImplemented` for native driver-specific pools.
- The `sqlx::Executor` implementation on `&Pool` now returns a clear `sqlx::Error` for native variants instead of `unimplemented!()`.
- `Performance.md` now reports fresh PostgreSQL `sqlx::Any` numbers and the previously unmeasured bulk-insert case.

### Fixed

- Clippy warnings in `pg_any_types.rs`, `bottlenecks.rs`, `layer_attribution.rs`, `cross_orm_bench.rs`, `crates/runtime/tests/crud.rs`, `local/deep-tests`, and `crates/runtime/src/rusqlite.rs`.
- Broken intra-doc links in `crates/runtime/src/executor.rs` and `crates/testkit/src/lib.rs`.
- `rusqlite` mutex `unwrap()` calls replaced with error paths, satisfying the `crates/runtime` panic budget.
- Examples and benchmarks that passed `&Pool` to `sqlx::query` now use an explicit `Pool::Any` wrapper where appropriate.
- Updated crate-level rustdocs and user-facing docs (`README.md`, `docs/QueryGuide.md`, `docs/RelationsGuide.md`, `docs/Quickstart.md`, `docs/MigratingFrom.md`, `docs/KnownLimitations.md`) to the `0.1.1-beta.1` API and backend features.
- Moved `crates/dialect/tests/conformance.rs` into `tests/integration/tests/dialect_conformance.rs` and removed the `ruprizzle-testkit` dev-dependency from `ruprizzle-dialect` so the crate can be packaged and published.
- Published `ruprizzle-core`, `ruprizzle-parser`, `ruprizzle-dialect`, `ruprizzle-macros`, `ruprizzle`, `ruprizzle-migrate`, `ruprizzle-codegen`, and `ruprizzle-cli` version `0.1.1-beta.1` to crates.io.

## [0.1.0-alpha.2] - 2026-08-10


A quick follow-up to `0.1.0-alpha.1` that adds README files and SEO metadata to every workspace crate, improves the docs site with structured data, sitemap, and `robots.txt`, and refreshes the `book.toml` homepage URL.

### Added

- `README.md` files for every published workspace crate (`ruprizzle-core`, `ruprizzle-parser`, `ruprizzle-dialect`, `ruprizzle-macros`, `ruprizzle`, `ruprizzle-migrate`, `ruprizzle-codegen`, `ruprizzle-cli`, `ruprizzle-testkit`).
- `homepage`, `documentation`, and `readme` metadata to every `Cargo.toml`.
- `theme/head.hbs` with schema.org JSON-LD, Open Graph, and Twitter Card metadata.
- `docs/Faq.md` with an FAQPage schema.
- `sitemap.xml` and `robots.txt` wired into the GitHub Pages workflow.

## [0.1.0-alpha.1] - 2026-08-10


Initial alpha release of **ruprizzle-orm**: a schema-first ORM for Rust. Write a Prisma-style schema, get typed entities, a Drizzle-style query builder that shows you its SQL, and automatic migrations generated by diffing your schema. Postgres and SQLite. No query engine binary.

### Added

- Grammar-driven `.ruprizzle` parser with span-preserving diagnostics.
- IR lowering, fingerprinting, and round-trip serialisation.
- Postgres and SQLite dialects with conformance suites.
- Rust entity and query-builder code generation.
- Runtime CRUD, transactions, pagination, and `include` loading.
- 12 migration change classes with `up.sql` / `down.sql` generation.
- CLI: `init`, `generate`, `generate --watch`, `validate`, `format`, `migrate dev`, `migrate deploy`, `migrate status`, `migrate resolve`, `migrate reset`, `db push`, and `db seed`.
- `trybuild` compile-fail tests that enforce the type-safe query API.
- `cargo xtask` helpers for CI, examples, hardening, and release dry-runs.

### What we explicitly do not claim

- Production readiness.
- Performance superiority over raw `sqlx`.
- Feature parity with Prisma.

See `docs/KnownLimitations.md` for the full list.

[Unreleased]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v1.7.0...HEAD
[1.7.0]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v1.6.0...v1.7.0
[1.6.0]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v1.5.2...v1.6.0
[1.5.2]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v1.5.1...v1.5.2
[1.5.1]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v1.5.0...v1.5.1
[1.5.0]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v1.0.1...v1.5.0
[1.0.1]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v1.0.0-rc.1...v1.0.0
[1.0.0-rc.1]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v0.4.0-beta.2...v1.0.0-rc.1
[0.4.0-beta.2]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v0.4.0-beta.1...v0.4.0-beta.2
[0.4.0-beta.1]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v0.1.1-beta.1...v0.4.0-beta.1
[0.1.1-beta.1]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v0.1.0-alpha.2...v0.1.1-beta.1
[0.1.0-alpha.2]: https://github.com/vaibhavgupta9877/ruprizzle-orm/compare/v0.1.0-alpha.1...v0.1.0-alpha.2
[0.1.0-alpha.1]: https://github.com/vaibhavgupta9877/ruprizzle-orm/releases/tag/v0.1.0-alpha.1
