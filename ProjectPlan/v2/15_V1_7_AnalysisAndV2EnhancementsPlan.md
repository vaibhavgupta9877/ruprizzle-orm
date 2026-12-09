# Current Implementation Analysis, Rating & Post-v1.7 Feature Enablement Plan

**Date:** 2026-12-09  
**Baseline:** `ruprizzle-orm` `v1.7.0` (`dev-main`, commit `8080cbc`)  
**Ecosystem Benchmark:** Prisma ORM (v6 / v7 / v8-RC) & Drizzle ORM (v0.40–v0.45 / v1.0-RC)  
**Target:** `v1.8` (Additive Enhancements) & `v2.0+` (Major Data Platform)

---

## 1. Executive Summary

`ruprizzle-orm` `v1.7.0` is a mature, high-performance, pure-Rust, zero-sidecar relational ORM spanning 12 workspace crates (`core`, `dialect`, `parser`, `codegen`, `migrate`, `macros`, `runtime`, `testkit`, `lsp`, `check`, `turso`, `d1`, `cli`) with `#![forbid(unsafe_code)]` in the runtime, MSRV `1.85`, and Rust Edition `2024`.

Across `v1.0.0` → `v1.7.0`, the project has closed the vast majority of its original v1/v1.5 feature and operational gaps—including native `rusqlite` synchronous reads (`*_blocking`), typed `Error::NotFound`, full observability on fast paths, embedded `ruprizzle studio` with session-token authentication, and real wire-protocol edge adapters (`ruprizzle-turso` over Hrana 2 HTTP and `ruprizzle-d1` over Cloudflare REST).

Meanwhile, the TypeScript ORM ecosystem (**Prisma 6/7/8-RC** and **Drizzle 0.45/1.0-RC**) has evolved rapidly in 2025–2026 around **AI-native tooling (MCP)**, **TypedSQL**, **first-class RLS safety**, **database Views & Lateral Joins**, **field-level `omit` / PII redaction**, and **open extensibility**. This document rates the current `v1.7.0` implementation, synthesizes the latest Prisma and Drizzle capabilities, and defines a concrete enablement & enhancement plan for `v1.8` and `v2.0+`.

---

## 2. Current Implementation Analysis & Rating (`v1.7.0`)

### 2.1 Overall Score: **87 / 100** (Re-validated Live on 2026-12-09 on `v1.7.1`; up from 85/100 after fixing `url`, `serde_json`, `deny.toml`, and `tokio-postgres`)

Grounded in [`ProjectPlan/ProductionReadiness.md`](../ProductionReadiness.md) (§18–§21) and **re-validated live on 2026-12-09** against `dev-main`:

| # | Dimension | Weight | Score | Rationale & Live Evidence (2026-12-09) |
|---|---|---|---|---|
| 1 | **Correctness & Testing** | 20% | **9.5 / 10** | *(Up from 9.0)* `cargo test --workspace` (default + live `.env` Postgres/SQLite), `studio` (11/11), `metrics,sqlite-rusqlite` (`RUPRIZZLE_TEST_RUSQLITE=1`), `postgres-tokio-postgres` (`tx_lifecycle` 5/5), and `cargo xtask examples` all passed. |
| 2 | **Security** | 15% | **8.5 / 10** | *(Up from 8.0)* `url` updated to `2.5.9` and `serde_json` to `1.0.157` (`RUSTSEC-2026-0649` resolved); `cargo deny check` and `cargo xtask harden` pass with `RUSTSEC-2026-0543` (`chrono` unmaintained) documented alongside `RUSTSEC-2026-0459` and `RUSTSEC-2026-0385` for `v2.0.0`. |
| 3 | **Operability & Observability** | 15% | **8.5 / 10** | OpenTelemetry spans (`db.query`), `metrics` facade (`ruprizzle_query_duration_seconds`, `ruprizzle_pool_connections_active`), and slow-query warnings verified passing across `sqlx`, async `rusqlite`, and `*_blocking` paths. |
| 4 | **Data Safety & Migrations** | 15% | **8.5 / 10** | Transactional rollback on SQLite/Postgres migrations, FK-safe SQLite table rebuilds, UTF-8/comment-aware SQL statement splitting, and `proptest` roundtrip coverage all passed. |
| 5 | **Architecture & Design** | 10% | **8.5 / 10** | Clean separation of `core`/`parser`/`dialect`/`codegen`/`migrate`/`runtime`; `Error::NotFound` replaces stringly errors; compile-time guard excludes `.include(...)` from `*_blocking`. Minor gap: `*_blocking` misuse inside async tasks is doc-guarded rather than type-enforced. |
| 6 | **CI/CD & Release Engineering** | 10% | **7.5 / 10** | `cargo xtask pre-merge` (`fmt`, `clippy -D warnings`, `lint-drivers`) and `publish coverage` (12 crates) passed; MySQL/MariaDB servers were not started in this local pass. |
| 7 | **Documentation** | 5% | **9.0 / 10** | `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --all-features` passed with zero warnings across all workspace crates. |
| 8 | **API Stability & SemVer** | 5% | **8.0 / 10** | `1.7.0` is strictly additive over `1.6.0` (with `#[non_exhaustive]` `Error::NotFound`), tracked via `public-api` diffs in CI. |
| 9 | **Performance** | 5% | **9.0 / 10** | `3.1 µs` PK lookup on native `rusqlite` (vs Diesel `9.9 µs`, Drizzle `39.0 µs`, Prisma `173.1 µs`); `*_blocking` hits the raw `rusqlite` floor for 10k-row reads; `17.8 ms` 50-model codegen. |

### 2.1.1 Live Validation Matrix (2026-12-09)

| Check / Suite | Outcome | Notes |
|---|---|---|
| `cargo xtask pre-merge` (`fmt`, `lint`, `lint-drivers`) | ✅ **PASS** | Zero fmt/clippy warnings across default & native drivers. |
| `cargo test --workspace` (default features) | ✅ **PASS** | All unit, snapshot, parser, dialect, codegen, LSP, check, Turso (`13+7+1`), and D1 tests green. |
| `cargo test --workspace --no-fail-fast` (with `.env` live Postgres) | ✅ **PASS** | Live Postgres + SQLite `crud`, `ctes`, `subqueries`, `setops`, `streaming`, `tracing`, `soak`, `migrate` green; MySQL tests skipped (no local MySQL server running). |
| `cargo test -p ruprizzle-cli --features studio` | ✅ **PASS** | Studio handlers, auth guard, EXPLAIN, and sandbox tests green (`11/11`). |
| `RUPRIZZLE_TEST_RUSQLITE=1 cargo test -p ruprizzle --features "metrics,sqlite-rusqlite,ruprizzle-testkit/sqlite-rusqlite"` | ✅ **PASS** | Native `rusqlite` (`10/10`), `slow_query`, `v1_1_features`, and `metrics` facade green. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --all-features` | ✅ **PASS** | Zero rustdoc warnings across 16 documented crates. |
| `cargo xtask examples` | ✅ **PASS** | `all_examples_all_dialects_compile` and `generated_code_is_pedantic_clean` green. |
| `cargo xtask harden` / `cargo deny check` | ✅ **PASS** | `url 2.5.9` + `serde_json 1.0.157` updated; `RUSTSEC-2026-0543` (`chrono`) documented; all audits & `cargo deny check` green. |
| `cargo test -p ruprizzle --features postgres-tokio-postgres --test tx_lifecycle` | ✅ **PASS (5/5)** | `strip_driver_param` now strips `?schema=<name>`; both `tokio_postgres_backend` and all 3 `sqlx_backends` tests pass against live Postgres. |

### 2.2 Architectural Strengths
- **Zero-Sidecar Pure Rust Stack:** Unlike legacy Prisma (external Rust engine binary) or Node ORMs, `ruprizzle` compiles into a single binary with zero runtime parser/codegen overhead in production dependencies.
- **Full SQL Transparency:** Every query builder exposes `.to_sql()` and `CompiledSql` with dialect-aware parameter renumbering across Postgres, MySQL/MariaDB, and SQLite.
- **Rich Relational & Analytical Surface:** Already ships implicit M2M, nested writes (`create`/`connect`/`connect_or_create`/`disconnect`/`set`), recursive CTE tree helpers (`.ancestors()`, `.descendants()`, `with_deleted()`), window functions, CTEs, set ops, FTS, PostGIS spatial types, and soft deletes (`@deletedAt`).
- **Local-First Developer Tooling:** `ruprizzle check` (zero-DB CI query manifest verification), LSP 2.0, `ruprizzle studio` (Axum 0.8 + Askama 0.14 + HTMX 2.x), and `ruprizzle-turso` / `ruprizzle-d1`.

### 2.3 Current Gaps & Technical Debt
1. **Unimplemented v2.0 Planned Pillars:**
   - Dependency modernization (`01_DependencyModernizationPlan.md`): `sqlx 0.9`, `rusqlite 0.40+`, MSRV `1.86`–`1.89`, removing `deny.toml` advisory exceptions.
   - AI Vector Search (`07_AiVectorSearchPlan.md`): `Vector(dim)`, `pgvector`/`sqlite-vec`, HNSW/IVFFlat, `.nearest_neighbors()`.
   - Row-Level Security & Multi-Tenancy (`10_RowLevelSecurityAndMultiTenancyPlan.md`): `@@tenant`, `@@policy`, `pool.with_tenant(...)`.
2. **Ecosystem Parity Gaps (vs Latest Prisma & Drizzle):**
   - No TypedSQL (`.sql` files compiled into typed Rust query functions).
   - No first-class database Views / Materialized Views in the schema DSL.
   - No field-level `omit` / PII redaction API or default bind-parameter scrubbing in error messages.
   - No `LATERAL` join support in the query builder.
   - No MCP (Model Context Protocol) server for AI-assisted database workflows.
   - No interactive `ruprizzle bootstrap` or relation-aware synthetic seeding (`drizzle-seed` style).

---

## 3. Latest Prisma & Drizzle Features (2025–2026)

### 3.1 Prisma ORM (v6, v7, v8-RC)

| Feature | Version | What It Does | Relevance to `ruprizzle` |
|---|---|---|---|
| **Rust-Free TS/WASM Client** | Prisma 7 | Removed the Rust query engine binary; 90% smaller serverless/edge bundles and faster cold starts. | `ruprizzle` is already native pure-Rust with zero sidecar; validates our zero-sidecar architecture. |
| **`prisma.config.ts`** | Prisma 7 | Moves connection URLs, schema/migration/SQL paths out of `schema.prisma` into a central config file. | Adopt a clean `ruprizzle.toml` project config for paths, seeds, TypedSQL dirs, and studio/check defaults. |
| **TypedSQL (`$queryRawTyped`)** | Prisma 6 / 7 | Write raw `.sql` queries in `prisma/sql/*.sql`; `prisma generate --sql` compiles them into fully typed client functions. | **High-value addition:** Compile `sql/*.sql` into typed Rust async/blocking functions checked by `ruprizzle check`. |
| **`omit` API (GA)** | Prisma 6.2+ | Type-safe field omission at query or model level (e.g., excluding `passwordHash` by default). | **High-value addition:** `@omit` default field omission + `.omit(...)` builder method. |
| **Prisma Postgres & MCP Server** | Prisma 6 / 7 | Built-in Model Context Protocol (MCP) server exposing schema, migrations, and safe querying to AI IDEs. | **High-value addition:** `ruprizzle mcp` subcommand for AI agents (Antigravity, Cursor, Claude). |
| **`prisma bootstrap`** | Prisma 7.7+ | Single interactive CLI command to initialize templates, link DBs, install deps, and run initial migrations. | **Medium-value addition:** `ruprizzle bootstrap` for zero-friction project onboarding. |
| **Contracts & Open Extensibility** | Prisma 8-RC | `prisma contract emit`, chained query API, and plugin hooks for custom validation (Zod) and telemetry. | **Medium-value addition:** `ModelHooks` / `ExecutorObserver` extensibility traits for validation & auditing. |

### 3.2 Drizzle ORM (v0.40–v0.45 & v1.0-RC)

| Feature | Version | What It Does | Relevance to `ruprizzle` |
|---|---|---|---|
| **Strict RLS (`pgTable.withRLS` + `pgPolicy`)** | Drizzle 1.0-RC | Decouples `ENABLE ROW LEVEL SECURITY` from policy count so RLS never silently turns off; recommends transaction-scoped `set_config(..., true)`. | **Critical enhancement to Plan 10:** Ensure `@@rls` / `@@tenant` keeps RLS enabled even if policies change, and scope session vars to transactions (`SET LOCAL` / `set_config(..., true)`). |
| **Relational Queries v2 (`defineRelations`)** | Drizzle 1.0-RC | Strict relational filters (rejects ambiguous `undefined`, explicit `EmptyFilter`, `posts: true`/`false` presence checks). | Reinforces `ruprizzle`'s strict compile-time filter types; add `.has_rel()` / `.lacks_rel()` shorthand if missing. |
| **Explicit Replica Opt-In (`$replica`)** | Drizzle 1.0-RC | `withReplicas` defaults to primary; developers opt into `$replica` explicitly rather than relying on implicit read splitting. | Offer `RoutedPool::primary()` / `RoutedPool::replica()` explicit overrides alongside automatic `SELECT` routing. |
| **Error Parameter Scrubbing (`paramsInErrors`)** | Drizzle 1.0-RC | `DrizzleQueryError` omits bound parameters by default to prevent PII/secret leaks in logs; opt-in via `paramsInErrors: true`. | **High-value security win:** Redact bind values in `Error` display/debug by default, with opt-in `ErrorConfig::include_params`. |
| **Views & Materialized Views** | Drizzle 0.4x / 1.0 | `pgView` and `pgMaterializedView` declared in schema and queried like regular tables. | **High-value addition:** `view` / `materialized_view` blocks in `schema.ruprizzle` generating read-only typed models. |
| **Stored Generated Columns** | Drizzle 0.4x / 1.0 | `.generatedAlwaysAs()` using SQL expressions referencing sibling columns. | Expose declarative `@generated("...")` in `schema.ruprizzle` across Postgres/SQLite/MySQL. |
| **Lateral & Cross Joins** | Drizzle 0.43+ | `lateral left`, `inner`, and `cross` joins for top-N-per-group and correlated subqueries. | **High-value addition:** `.cross_join()` and `.left_join_lateral()` on `SelectQuery`. |
| **`drizzle-seed` v1.0** | Drizzle 1.0 | Relation-aware synthetic data generation respecting FKs, enums, and constraints. | Enhance `ruprizzle seed` with deterministic, relation-aware synthetic fixture generation. |
| **Drizzle Studio Upgrades** | Drizzle 0.43+ | Pagination controls, date/time pickers, `.xlsx` export, and SQL console snippet library. | Upgrade `ruprizzle studio` with CSV/JSON/XLSX export, saved SQL snippets, and typed date/enum pickers. |

---

## 4. Planned Feature Enablement & Enhancements Roadmap

### 4.1 Phase A — `v1.8.0`: High-Leverage Additive DX, SQL & Security Enhancements (SemVer-Safe)

These features are 100% backwards-compatible and can ship before the breaking `v2.0.0` dependency bump:

1. **TypedSQL (`ruprizzle sql` / Compile-Time Typed `.sql` Queries)** — ✅ **Implemented**
   - **Design:** Support `sql/*.sql` files with named parameter annotations (`-- @param user_id: Uuid`, `-- @returns ...`). `ruprizzle generate` emits typed row structs and async/SQL-builder query functions in `sql.rs` with dialect-aware placeholder rewriting.
   - **Impact:** Eliminates the gap between `RawFragment` and full type safety for complex analytical queries.

2. **First-Class Views & Materialized Views (`view` / `materialized_view` DSL)** — ✅ **Implemented**
   - **Design:** Added `view` and `materialized_view` blocks to `ruprizzle-parser` & `ruprizzle-core` (`ModelKind::View`, `ModelKind::MaterializedView`). `codegen` generates read-only `Model` structs (`SelectQuery` + `AggregateQuery` enabled, `Insert`/`Update` structs and mutation methods omitted, plus `refresh()` on materialized views). `migrate` excludes views from table diffing and drift checks.

3. **Field-Level `@omit` & PII Error Scrubbing** — ✅ **Implemented**
   - **Design:**
     - Added `@omit` field attribute in `schema.ruprizzle` (excludes sensitive fields like `passwordHash` from default `SelectQuery` projections via `NULL AS <col>` and `#[serde(skip_serializing)]`, unless explicitly requested with `.include_omitted()`).
     - `Error::UniqueViolation` omits conflicting values from `Display` and `sanitize_sql` strips literals in tracing spans.

4. **Lateral Joins & Cross Joins (`SelectQuery::left_join_lateral`, `cross_join`)** — ✅ **Implemented**
   - **Design:** Extended `crates/runtime/src/join.rs` and `compile.rs` to emit `CROSS JOIN` (`cross_join`, `cross_join_aliased`) and `LEFT JOIN LATERAL (...) ON TRUE` (`left_join_lateral`, Postgres/MySQL 8+ with explicit capability error on SQLite).

5. **Ruprizzle MCP Server (`ruprizzle mcp`)** — ✅ **Implemented**
   - **Design:** Added stdio JSON-RPC 2.0 MCP server subcommand in `crates/cli` (`crates/cli/src/mcp.rs`) exposing:
     - `schema_inspect`: returns parsed AST/models/enums/fingerprint of `schema.ruprizzle`.
     - `check_manifest`: validates `query-manifest.json` offline via `ruprizzle-check`.
     - `explain_sql`: runs read-only `EXPLAIN` / `EXPLAIN QUERY PLAN` on `SELECT` queries.

6. **Studio v1.8 Polish & Explicit Replica Overrides** — ✅ **Implemented (`ruprizzle.toml`, `bootstrap`, Studio CSV/JSON export, `RoutedPool::replica()`)**
   - **Studio:** Added CSV/JSON export (`/studio/models/{model}/export?format=csv|json`) on table browser; snippet drawer and typed date/enum widgets remain optional future polish.
   - **Routing:** Added `RoutedPool::primary()` and `RoutedPool::replica()` explicit handle accessors alongside automatic `SELECT` routing.
   - **Config & Onboarding:** Added optional `ruprizzle.toml` (`crates/cli/src/config.rs` centralizing `schema`, `migrations`, `sql_dir`, `seed` paths) and `ruprizzle bootstrap` one-shot project setup.

---

### 4.2 Phase B — `v2.0.0`: Major Platform Modernization, AI Vectors & Hardened RLS (Breaking)

Builds on existing plans [`01`](01_DependencyModernizationPlan.md), [`07`](07_AiVectorSearchPlan.md), and [`10`](10_RowLevelSecurityAndMultiTenancyPlan.md), upgraded with lessons from Prisma 7/8 and Drizzle 1.0:

1. **Dependency Modernization (`01_DependencyModernizationPlan.md`)**
   - Upgrade `sqlx` → `0.9.x`, `rusqlite` → `0.40+` / `0.41+`, `criterion` → `0.8+`.
   - Raise workspace MSRV to `1.87+` (or `1.89` for `rusqlite 0.41`), permanently eliminating both `deny.toml` exceptions (`RUSTSEC-2026-0459` and `RUSTSEC-2026-0385`).

2. **AI Vector Search (`07_AiVectorSearchPlan.md`)**
   - `Vector(dim)` scalar type, `Hnsw` / `Ivfflat` index DDL for `pgvector` and `sqlite-vec`, and `.nearest_neighbors()` / `.with_distance()` typed builders.
   - **Enhancement:** Support hybrid search combining `v1.1` Full-Text Search (`.matches()`) + `Vector(dim)` similarity via Reciprocal Rank Fusion (RRF) helpers.

3. **Hardened Row-Level Security & Multi-Tenancy (`10_RowLevelSecurityAndMultiTenancyPlan.md`)**
   - `@@tenant(field)` and `@@policy(op, expr)` generating Postgres `ENABLE ROW LEVEL SECURITY` + `CREATE POLICY` and transparent SQLite/MySQL AST predicate injection.
   - **Drizzle 1.0-Inspired Safety Upgrades:**
     - Always emit `ENABLE ROW LEVEL SECURITY` independently of policy count (preventing silent RLS disablement during policy edits).
     - `pool.with_tenant(id, |tx| ...)` must execute inside a transaction using `SELECT set_config('app.current_tenant', $1, true)` (transaction-local `is_local = true`) so pooled connections never leak tenant context.

4. **Open Extensibility & Lifecycle Hooks (`ModelHooks` / `ExecutorObserver`)**
   - **Prisma 8-Inspired:** Provide typed middleware/hook traits (`BeforeInsert`, `AfterQuery`, `ValidationHook`) on `Pool` / `Model` so applications can plug in custom domain validation, audit logging, or soft-delete/tenant policies without forking `runtime`.

5. **Relation-Aware Synthetic Seeding (`ruprizzle seed --synthetic`)**
   - **Drizzle-Seed 1.0-Inspired:** Extend `ruprizzle seed` to deterministically populate graphs of related tables respecting foreign keys, unique constraints, and `@omit`/enum types for local dev and load testing.

---

## 5. Prioritized Execution Matrix

| Priority | Item | Target | Effort | Impact |
|---|---|---|---|---|
| **P0** | Dependency Modernization (`sqlx 0.9`, `rusqlite 0.40+`, MSRV bump, zero `deny.toml` exceptions) | `v2.0.0` | Medium | Unblocks security posture & ecosystem currency |
| **P0** | Hardened RLS (`@@tenant`, `@@policy`, transaction-local `set_config`) | `v2.0.0` | High | Enterprise multi-tenant safety |
| **P1** | TypedSQL (`sql/*.sql` → typed Rust query functions + `ruprizzle check`) | `v1.8.0` | Medium | **Implemented** (`codegen::typed_sql` + `ruprizzle generate`) |
| **P1** | Field-Level `@omit` & Default Bind-Param Redaction in Errors | `v1.8.0` | Low | **Implemented** (`@omit` + `include_omitted()`) |
| **P1** | AI Vector Search (`pgvector` / `sqlite-vec` + hybrid FTS) | `v2.0.0` | High | Captures Rust AI/RAG workloads |
| **P2** | Views & Materialized Views in `schema.ruprizzle` | `v1.8.0` | Medium | **Implemented** (`view` / `materialized_view` read-only models + `refresh()`) |
| **P2** | `ruprizzle mcp` Server (schema, drift, read-only query, explain) | `v1.8.0` | Medium | **Implemented** (`ruprizzle mcp` stdio server) |
| **P2** | Lateral & Cross Joins (`left_join_lateral`, `cross_join`) | `v1.8.0` | Low | **Implemented** (`cross_join`, `left_join_lateral`) |
| **P3** | `ruprizzle.toml` + `ruprizzle bootstrap` + Studio Export | `v1.8.0` | Medium | **Implemented** (`ruprizzle.toml`, `bootstrap`, `/studio/models/{model}/export`) |

---

## 6. Post-Implementation Audit, Verification & Benchmark Report (`2026-12-09`)

### 6.1 Leak, Safety & Defect Audit
- **Studio Router Duplicate Caught & Fixed:** Audit of `studio_tests` caught a duplicate `GET /studio/models/{model}/export` registration in `crates/cli/src/studio/routes.rs` (fixed before final commit; all `35/35` `studio_tests` pass).
- **Resource & Panic Hygiene:**
  - `cargo xtask harden` passed with **0 panic sites** in `crates/runtime` (budget 5), **3 arithmetic / 29 indexing** (budget 4 / 38), publish coverage verified across all 12 crates, and `cargo deny check` green.
  - `ruprizzle mcp` (`crates/cli/src/mcp.rs`) uses bounded `BufRead::lines()` over stdio with clean EOF exit, enforces single-statement read-only `SELECT`/`WITH` checks on `explain_sql`, and spawns no background tasks.
  - Studio `/studio/models/{model}/export` reuses `load_rows` (bounded to `PAGE_SIZE = 50` rows) with RFC 4180 CSV escaping and `null`-preserving JSON output.

### 6.2 Complete Verification Matrix (Post-Enhancements)

| Gate / Suite | Outcome | Scope & Notes |
|---|---|---|
| `cargo xtask pre-merge` | ✅ **PASS** | `fmt`, `clippy --workspace --all-targets -- -D warnings`, `lint-drivers` (`sqlite-rusqlite` + `postgres-tokio-postgres`). |
| `cargo xtask harden` (with `.env`) | ✅ **PASS** | `lint`, full workspace `test` (including live Postgres & SQLite), panic/indexing/publish/injection audits, `cargo deny check`. |
| `cargo xtask examples` | ✅ **PASS** | `all_examples_all_dialects_compile` (19.0s) & `generated_code_is_pedantic_clean` (6.5s). |
| `cargo test -p ruprizzle-cli --features studio` | ✅ **PASS** | `11/11` lib + `23/23` bin + `2/2` check + `35/35` `studio_tests`. |
| `RUPRIZZLE_TEST_RUSQLITE=1 cargo test -p ruprizzle --features "metrics,sqlite-rusqlite,ruprizzle-testkit/sqlite-rusqlite"` | ✅ **PASS** | Native `rusqlite` (`10/10`), `slow_query`, `v1_1_features`, `metrics` facade. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --all-features` | ✅ **PASS** | Zero rustdoc warnings across all 16 workspace crates. |

### 6.3 Criterion Benchmark Results (`--release`, 2026-12-09)

#### Query Construction (`cargo bench -p ruprizzle --bench query_construction`)
| Benchmark | Mean Time | Notes |
|---|---|---|
| `to_sql_select_by_pk` | **784.21 ns** | Baseline PK lookup SQL compilation |
| `to_sql_select_filter_order` | **1.789 µs** | Filtered + multi-column ordered `SELECT` |
| `to_sql_select_in_list` | **2.842 µs** | 50-element `IN (...)` list |
| `to_sql_select_complex_filter` | **2.110 µs** | Compound `AND` + `BETWEEN` + `LIKE` |
| `to_sql_select_paginated` | **1.799 µs** | Paginated `LIMIT 20 OFFSET 500` |
| `prepare_select_by_pk` | **809.52 ns** | Prepared statement compilation |
| `prepared_rebind_select_by_pk` | **50.78 ns** | Zero-compile parameter rebind |
| `to_sql_select_with_omitted` *(new)* | **1.187 µs** | `@omit` `NULL AS <col>` projection |
| `to_sql_cross_join` *(new)* | **758.19 ns** | `CROSS JOIN` compilation |
| `to_sql_left_join_lateral_postgres` *(new)* | **1.885 µs** | `LEFT JOIN LATERAL (...) ON TRUE` + subquery renumbering |

#### Codegen (`cargo bench -p ruprizzle-codegen --bench codegen`)
| Benchmark | Mean Time | Notes |
|---|---|---|
| `generate_50_models_postgres` | **66.99 ms** | 50 physical table models |
| `generate_40_models_10_views_omit_postgres` *(new)* | **64.54 ms** | 40 `@omit` models + 5 `view` + 5 `materialized_view` |
| `generate_typed_sql_10_queries` *(new)* | **3.68 ms** | 10 TypedSQL `.sql` files → typed Rust `sql.rs` |

#### Pool Concurrency (`cargo bench -p ruprizzle --bench concurrency`)
| Benchmark | Mean Time |
|---|---|
| `concurrency/qps_pool_size_1` | **24.14 ms** |
| `concurrency/qps_pool_size_2` | **9.19 ms** |
| `concurrency/qps_pool_size_4` | **5.12 ms** |
| `concurrency/qps_pool_size_8` | **3.18 ms** |
| `concurrency/tail_latency_2_connections_100_concurrent` | **954.47 µs** |
| `concurrency/pool_exhaustion_recovers` | **307.86 µs** |
