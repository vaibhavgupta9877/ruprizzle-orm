# What's new in 1.8

`1.8.0` is additive over `1.7.1`. It has no breaking changes. The full list is in the
[changelog](https://github.com/vaibhavgupta9877/ruprizzle-orm/blob/main/CHANGELOG.md).

```toml
[dependencies]
ruprizzle = "1.8"
```

## Field-level `@omit` (PII redaction)

Mark sensitive fields (such as `passwordHash`, tokens, or secrets) with `@omit` in
`schema.ruprizzle`:

- Generates `#[serde(skip_serializing)]` on the struct field so it is never serialized
  into JSON API responses.
- Default `SELECT` projections emit `NULL AS <col>` instead of fetching the column.
- Opt in when explicitly needed (for example during login verification) via
  `SelectQuery::include_omitted()`.

## Views and materialized views

Define read-only database views and materialized views directly in `schema.ruprizzle`
using `view` and `materialized_view` blocks:

- Generates read-only model structs and query support.
- Generates `.refresh()` on materialized views.
- Skipped automatically by table-diff and migration drift checks.

## Cross & lateral joins

`SelectQuery` adds three new join methods:

- `SelectQuery::cross_join`
- `SelectQuery::cross_join_aliased`
- `SelectQuery::left_join_lateral` (PostgreSQL and MySQL 8+; returns an explicit
  capability error on SQLite)

## TypedSQL (`sql/*.sql`)

Place parameterized raw SQL files under `sql/*.sql` next to `schema.ruprizzle` with
`-- @param` and `-- @returns` annotations:

- Rewrites `:name` placeholders to dialect-appropriate bind parameters.
- Generates a typed `sql` module in your client so custom analytical or reporting queries
  stay type-checked at compile time.

## Project config (`ruprizzle.toml`) & `ruprizzle bootstrap`

- Configure `schema`, `migrations`, `sql_dir`, and `seed` paths centrally in
  `ruprizzle.toml`.
- Run `ruprizzle bootstrap` for one-shot project initialization (config, schema,
  migrations directory, and initial setup).

## AI-native MCP server (`ruprizzle mcp`)

`ruprizzle mcp` starts a stdio Model Context Protocol (JSON-RPC 2.0) server exposing:

- `schema_inspect` — inspect models, fields, relations, and views from `schema.ruprizzle`
- `check_manifest` — run query-manifest checks
- `explain_sql` — read-only query plan inspection

## Replica accessor & Studio export

- `RoutedPool::replica()` provides an explicit read-replica pool accessor alias.
- Ruprizzle Studio adds CSV and JSON table export via `/studio/models/{model}/export`.

## Cross-ORM benchmark refresh

See [BenchmarkResults.md](BenchmarkResults.md#benchmark-run-2026-12-09-1830-utc) for the
latest 8-way comparison (`ruprizzle (sqlx)`, `ruprizzle (rusqlite)`, `prax`, `sea-orm`,
`diesel`, `turso`, `prisma`, `drizzle`).

## Upgrading from 1.7.x

No breaking changes. Bump `ruprizzle` (and any companion `ruprizzle-*` crates) to `1.8.0`.
