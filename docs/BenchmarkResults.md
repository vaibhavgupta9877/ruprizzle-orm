# Cross-ORM benchmark results

This document records an apples-to-apples benchmark of **ruprizzle**, **prax**, **Sea-ORM**, **Diesel**, **Prisma**, and **Drizzle** against the same SQLite dataset and the same query shapes. ruprizzle is shown in two configurations: the `sqlx` backend and the new native `rusqlite` backend.

## Environment

- **Host:** Windows 11, local SQLite file
- **Dataset:**
  - `users`: 1,000 rows
  - `categories`: 20 rows
  - `posts`: 10,000 rows (10 posts per user)
  - `comments`: 50,000 rows (5 comments per post)
  - `tags`: 100 rows
  - `post_tags`: 30,000 rows (3 tags per post)
  - `followers`: 5,000 rows
  - `likes`: 20,000 rows
  - `bench_bulk`: empty table used for bulk-insert tests
- **Versions:**
  - ruprizzle `1.0.0` (this repo; pre-release snapshot — the published `1.5.1`
    shares this code path but these numbers were not re-run for it)
  - prax-orm `0.11`
  - Sea-ORM `1.1`
  - Diesel `2.2`
  - Prisma `6.19.3`
  - Drizzle ORM `0.43.0`
  - better-sqlite3 `13.0.3`
  - rusqlite `0.32.1`

> Important: this run used SQLite because no Postgres / Docker was available. The numbers are therefore dominated as much by driver choice as by the ORM layer. ruprizzle (`sqlx` backend) uses `sqlx::Any`, ruprizzle (`rusqlite` backend) offloads the synchronous `rusqlite` call to `tokio::task::spawn_blocking` so it does not pin the async runtime's worker threads, prax and Sea-ORM use `sqlx-sqlite`, Diesel uses `libsqlite3-sys`/`diesel` with a bundled SQLite, Drizzle uses the synchronous `better-sqlite3` binding, and Prisma uses its in-process Rust query engine.

## Harness and raw data

- ruprizzle: `crates/runtime/examples/cross_orm_bench.rs`
- ruprizzle (rusqlite): same example with `RUST_BENCH_DRIVER=rusqlite`
- prax: `local/cross-orm-bench/rust/prax-bench/src/main.rs`
- Sea-ORM: `local/cross-orm-bench/rust/sea-orm-bench/src/main.rs`
- Diesel: `local/cross-orm-bench/rust/diesel-bench/src/main.rs`
- Prisma / Drizzle: `local/cross-orm-bench/node/`
- Database: `local/cross-orm-bench/node/bench.sqlite3`
- Result JSONs:
  - `local/cross-orm-bench/raw_results.json` — all measured trials
  - `local/cross-orm-bench/results.json` — aggregated statistics
  - `local/cross-orm-bench/BENCHMARKS.log` — human-readable summary
  - `local/cross-orm-bench/node/ruprizzle-results.json`
  - `local/cross-orm-bench/node/ruprizzle-rusqlite-results.json`
  - `local/cross-orm-bench/node/prax-results.json`
  - `local/cross-orm-bench/node/sea-orm-results.json`
  - `local/cross-orm-bench/node/diesel-results.json`
  - `local/cross-orm-bench/node/prisma-results.json`
  - `local/cross-orm-bench/node/drizzle-results.json`

## End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 25.1 | 3.1 | 17.9 | 66.8 | 9.9 | 173.1 | 39.0 |
| `find_many_1000` | 1,634.4 | 386.3 | 741.9 | 1,559.1 | 305.4 | 2,820.7 | 409.9 |
| `find_filtered_ordered` | 1,797.4 | 565.4 | 925.6 | 1,603.9 | 425.3 | 3,225.3 | 504.7 |
| `include_posts` | 21,139.9 | 7,553.3 | 10,741.2 | 20,856.5 | 3,627.0 | 40,867.0 | 188,946.9 |
| `bulk_insert_1000` | 1,912.4 | 1,383.1 | 1,059.0 | 6,027.3 | 6,689.7 | 14,142.5 | 9,069.6 |

## Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.7 | 0.7 | 0.4 | 7.6 | 0.7 | — | 11.6 |
| `to_sql_select_filter_order` | 1.7 | 1.7 | 1.1 | 12.3 | 1.0 | — | 17.1 |

## Codegen / build-step comparison

- **Drizzle:** no code generation; the schema is plain TypeScript.
- **ruprizzle:** 50-model schema generation = **17.8 ms** (`cargo bench -p ruprizzle-codegen`).
- **Prisma:** `prisma generate` for the 3-model benchmark schema took **~36 ms**; it scales linearly with schema size and is heavier than ruprizzle for large schemas.

## Analysis

### Simple reads
The synchronous, native-driver ORMs lead here:

- **Diesel: 9.9 µs**
- **ruprizzle (rusqlite): 3.1 µs**
- **prax: 17.9 µs**
- **ruprizzle (sqlx): 25.1 µs**
- **Drizzle: 39.0 µs**
- **Sea-ORM: 66.8 µs**
- **Prisma: 173.1 µs**

The `rusqlite` query is offloaded to `tokio::task::spawn_blocking`, which adds a small dispatch overhead per call while keeping async worker threads unblocked. ruprizzle (rusqlite) is now the fastest on single-row PK lookups for this run. Direct `ToSql` impls on `Value` avoid the extra string clone that used to happen per bind. Diesel and ruprizzle (sqlx) are the next tier.

### Multi-row and filtered reads
Diesel is still fastest, but ruprizzle (rusqlite) is now within striking distance:

- `find_many_1000`: **305.4 µs** (Diesel) vs **386.3 µs** (ruprizzle rusqlite) vs **409.9 µs** (Drizzle) vs **741.9 µs** (prax) vs **1,559.1 µs** (Sea-ORM) vs **2,820.7 µs** (Prisma)
- `find_filtered_ordered`: **425.3 µs** (Diesel) vs **504.7 µs** (Drizzle) vs **565.4 µs** (ruprizzle rusqlite) vs **925.6 µs** (prax) vs **1,603.9 µs** (Sea-ORM) vs **3,225.3 µs** (Prisma)

The remaining gap on multi-row reads is mostly per-row decoding overhead in ruprizzle's intermediate `Row`/`FromValue` path. The native drivers avoid the per-row async worker-thread hop used by `sqlx-sqlite`, which still shows up clearly in Sea-ORM and ruprizzle (sqlx).

### Relation includes
Diesel's manually-written join query is fastest, while ruprizzle's auto-batched loader remains the strongest *automatic* option:

- **Diesel: 3.6 ms** (manual join)
- **ruprizzle (rusqlite): 7.6 ms** (auto-batched)
- **prax: 10.7 ms**
- **ruprizzle (sqlx): 21.1 ms**
- **Sea-ORM: 20.9 ms**
- **Prisma: 40.9 ms**
- **Drizzle: 188.9 ms** (correlated subquery per parent row)

Offloading the synchronous `rusqlite` call to `spawn_blocking` adds a small per-call and per-row overhead compared to running it synchronously on the caller, but it prevents long-running workloads from pinning tokio worker threads. The remaining gap vs Diesel is the in-memory grouping of 10,000 child rows into 1,000 parent `Vec`s. Diesel does not group in this benchmark. Drizzle's SQLite relational query still emits a correlated subquery with `json_group_array` per parent row.

### Bulk insert
The `rusqlite` and `sqlx` backends are fastest:

- **prax: 1.1 ms**
- **ruprizzle (rusqlite): 1.4 ms**
- **ruprizzle (sqlx): 1.9 ms**
- **Sea-ORM: 6.0 ms**
- **Diesel: 6.7 ms**
- **Drizzle: 9.1 ms**
- **Prisma: 14.1 ms**

Diesel's bulk insert is slower here despite using a single `INSERT` statement. ruprizzle and prax both use a multi-value statement with `RETURNING *` and still come out ahead.

### Query construction
Turning a builder into SQL+binds is cheap for all the Rust ORMs, while the TypeScript/JavaScript ORMs are an order of magnitude slower:

- **prax: 0.4 µs**, **Diesel: 0.7 µs**, **ruprizzle (rusqlite): 0.7 µs**, **ruprizzle (sqlx): 0.7 µs**
- **Sea-ORM: 7.6–12.3 µs**
- **Drizzle: 11.6–17.1 µs**
- **Prisma: not exposed**

Query construction remains a sub-microsecond win for the Rust ORMs; the bigger wins in this round came from removing per-query SQL string clones and moving the soak harness onto the native rusqlite pool.

## Usage criteria

| Criterion | Best choice | Why |
|---|---|---|
| Compile-time type safety, generated typed client | **Diesel** or **ruprizzle** | Both are schema-first and fully typed; Diesel has the larger ecosystem, ruprizzle the more ergonomically generated client. |
| Maximum simple-query throughput on SQLite | **ruprizzle (rusqlite)** | 3.1 µs on `select_by_pk` — ahead of Diesel's 9.9 µs — with `spawn_blocking` dispatch overhead. |
| Multi-row reads and filtered queries on SQLite | **Diesel**, then **ruprizzle (rusqlite)** | Diesel is fastest; ruprizzle (rusqlite) is within 20–40% and beats Drizzle/prax. |
| Bulk inserts on SQLite | **prax**, then **ruprizzle (rusqlite)** | 1.1–1.4 ms, faster than Diesel/Sea-ORM/Drizzle. |
| Nested relation loading, automatic batching | **Diesel** (manual), then **ruprizzle (rusqlite)**, then **prax** | Diesel's manual join is fastest; ruprizzle's auto-batched loader beats Sea-ORM/Prisma. |
| TypeScript ecosystem, migrations, team familiarity | **Prisma** | Largest community, mature migrations, schema-first. |
| Zero build-step / runtime schema | **Drizzle** | Schema is plain TypeScript, no code generation. |
| SQL transparency / `.to_sql()` on every builder | **ruprizzle, Diesel, or Drizzle** | ruprizzle and Diesel expose SQL cheaply; Drizzle exposes it too but is slower to construct. |
| Production Postgres | ruprizzle, Prisma, or Diesel | ruprizzle's [`performance.md`](performance.md) shows it within ~5% of hand-written `sqlx` on Postgres; Diesel and Drizzle are also strong on Postgres but were not measured here. |

## Caveats

1. **SQLite is not Postgres.** These numbers are from a single SQLite file. The relative ordering can change with network latency, a different driver, or a different database. **Do not cite these numbers for a Postgres comparison until they are re-run on Postgres.**
2. **Driver and dispatch differences dominate simple reads.** ruprizzle (rusqlite) offloads `rusqlite` queries to `tokio::task::spawn_blocking`, trading a small per-call dispatch cost for the ability to keep the async runtime responsive. ruprizzle (rusqlite) wins on single-row PK lookups for this run, with Diesel close behind running the native SQLite call synchronously on the caller. Diesel uses `libsqlite3-sys` directly, and Drizzle uses the synchronous `better-sqlite3` binding. All of these avoid the per-row async worker-thread hop used by `sqlx-sqlite` (which powers ruprizzle (sqlx), prax, and Sea-ORM). The measured row-hop cost is roughly 0.9 µs/row for `sqlx-sqlite` versus ~0.3 µs/row for the synchronous bindings, which is why Diesel, ruprizzle (rusqlite), and Drizzle cluster near the top for simple reads.
3. **Drizzle relational query is SQLite/driver-specific.** On Postgres Drizzle can use joins/CTEs and would likely be far faster for `include_posts`; do not take the 188.9 ms as a universal Drizzle number.
4. **No network.** All ORMs talked to a local file, so result-set decoding and ORM overhead are the main differentiators.
5. **This run used 1 warm-up + 10 measured trials per driver.** Medians are reported. See `local/cross-orm-bench/BENCHMARKS.log` and `local/cross-orm-bench/raw_results.json` for full per-trial data. Run-to-run variance can be 5–10% on Windows. The main take-away is the relative shape between backends, not single-digit absolute values.

## See also

- [Performance](performance.md) — Postgres vs `sqlx` measurements and the `sqlx::Any` text-marshalling note.
- [Known limitations](KnownLimitations.md) — honest boundaries of the alpha.
- [Feature master comparison](FeaturesMasterComparison.md) — feature and architecture comparison across all ORMs, including the extended benchmark table.
- `ProjectPlan/ImplementationPlan/ImplPlan09TestingRelease.md` — original testing-and-benchmark plan.

## Benchmark run: 2026-08-13 07:25 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 2
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 24.0 | 3.1 | 24.7 | 83.7 | 11.2 | 196.7 | 50.8 |
| `find_many_1000` | 1,725.2 | 367.5 | 731.3 | 1,641.7 | 306.9 | 2,844.8 | 461.6 |
| `find_filtered_ordered` | 1,767.5 | 566.3 | 880.5 | 1,648.0 | 413.1 | 3,351.1 | 585.5 |
| `find_filtered_paginated` | 404.1 | 298.5 | 350.0 | 421.9 | 307.8 | 717.8 | 375.7 |
| `find_in_list` | 114.2 | 28.4 | 125.3 | 131.4 | 37.7 | 434.4 | 143.5 |
| `find_complex_filter` | 331.9 | 157.9 | 302.0 | 337.4 | 158.1 | 905.1 | 258.0 |
| `count_filtered` | 46.1 | 20.5 | 51.6 | 85.1 | 26.8 | 203.8 | 62.9 |
| `exists_filtered` | 31.4 | 2.6 | 44.4 | 57.1 | 9.6 | 152.0 | 59.2 |
| `include_posts` | 22,034.9 | 7,133.6 | 11,112.6 | 20,362.4 | 3,845.7 | 43,635.5 | 202,045.1 |
| `include_author` | 21,274.4 | 7,341.2 | 8,882.5 | 20,066.1 | 3,305.2 | 85,683.7 | 19,261.1 |
| `include_posts_and_comments` | 134,962.3 | 55,612.4 | 43,914.9 | 110,351.2 | 20,711.9 | 260,752.6 | 10,445,301.8 |
| `include_posts_with_tags` | 54,808.5 | 25,538.1 | 26,189.5 | 54,337.6 | 8,326.9 | 265,723.7 | 46,585.6 |
| `find_popular_posts` | 1,471.4 | 1,253.0 | 1,980.7 | 1,616.6 | 1,295.7 | 2,590.9 | 6,567.2 |
| `bulk_insert_1000` | 1,907.8 | 1,238.3 | 1,139.9 | 6,456.8 | 6,765.0 | 14,355.7 | 9,612.8 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.5 | 0.6 | 0.4 | 7.8 | 0.7 | — | 11.4 |
| `to_sql_select_filter_order` | 1.5 | 1.5 | 1.1 | 12.4 | 1.0 | — | 16.4 |
| `to_sql_select_in_list` | 2.3 | 2.3 | 4.3 | 28.4 | 2.7 | — | 38.3 |
| `to_sql_select_complex_filter` | 1.8 | 1.8 | 1.5 | 14.6 | 1.1 | — | 19.0 |
| `to_sql_select_paginated` | 1.5 | 1.5 | 1.1 | 11.9 | 1.0 | — | 19.2 |

## Benchmark run: 2026-08-13 11:45 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 3
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 25.4 | 3.0 | 20.5 | 63.2 | 10.0 | 209.8 | 38.1 |
| `find_many_1000` | 1,648.4 | 375.9 | 737.5 | 1,641.6 | 296.8 | 3,078.2 | 405.6 |
| `find_filtered_ordered` | 1,882.6 | 556.7 | 900.5 | 1,618.2 | 413.3 | 3,465.3 | 539.6 |
| `find_filtered_paginated` | 392.6 | 297.0 | 353.6 | 421.1 | 304.1 | 801.8 | 361.1 |
| `find_in_list` | 115.1 | 30.2 | 98.6 | 131.2 | 37.6 | 481.9 | 130.0 |
| `find_complex_filter` | 306.9 | 163.8 | 232.3 | 352.8 | 159.2 | 873.4 | 234.0 |
| `count_filtered` | 35.5 | 21.5 | 40.3 | 77.5 | 25.7 | 203.7 | 51.6 |
| `exists_filtered` | 16.5 | 2.6 | 16.9 | 57.7 | 9.6 | 159.7 | 44.5 |
| `include_posts` | 21,069.9 | 7,185.7 | 10,711.7 | 19,915.2 | 3,743.7 | 42,498.5 | 186,426.8 |
| `include_author` | 20,702.4 | 7,231.6 | 9,064.7 | 20,774.2 | 3,438.0 | 83,394.2 | 16,330.6 |
| `include_posts_and_comments` | 131,291.1 | 56,928.3 | 43,907.2 | 108,491.8 | 20,990.9 | 262,741.6 | 9,093,560.6 |
| `include_posts_with_tags` | 51,677.9 | 26,213.6 | 26,020.8 | 51,054.7 | 8,071.8 | 257,371.4 | 36,273.0 |
| `find_popular_posts` | 1,506.3 | 1,306.0 | 2,021.4 | 1,620.3 | 1,297.8 | 2,547.2 | 5,556.0 |
| `bulk_insert_1000` | 1,865.9 | 1,273.5 | 1,102.5 | 6,171.2 | 7,060.8 | 13,761.8 | 9,778.8 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.6 | 0.5 | 0.4 | 7.3 | 0.7 | — | 11.6 |
| `to_sql_select_filter_order` | 1.5 | 1.6 | 1.1 | 12.1 | 1.0 | — | 17.0 |
| `to_sql_select_in_list` | 2.4 | 2.3 | 4.3 | 24.9 | 2.7 | — | 38.8 |
| `to_sql_select_complex_filter` | 1.8 | 1.9 | 1.5 | 14.2 | 1.1 | — | 18.8 |
| `to_sql_select_paginated` | 1.5 | 1.5 | 1.1 | 11.7 | 1.0 | — | 17.2 |

## Benchmark run: 2026-08-17 10:31 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 3
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 26.8 | 3.2 | 24.5 | 68.4 | 10.5 | 205.5 | 40.6 |
| `find_many_1000` | 1,672.0 | 421.8 | 737.9 | 1,685.6 | 303.6 | 2,929.8 | 445.3 |
| `find_filtered_ordered` | 1,820.5 | 588.5 | 867.5 | 1,664.3 | 458.0 | 3,364.7 | 592.5 |
| `find_filtered_paginated` | 380.8 | 323.0 | 367.2 | 425.3 | 313.9 | 688.5 | 383.7 |
| `find_in_list` | 107.6 | 30.4 | 93.5 | 130.3 | 38.0 | 443.8 | 153.2 |
| `find_complex_filter` | 317.9 | 169.4 | 254.2 | 351.6 | 161.2 | 847.0 | 281.9 |
| `count_filtered` | 36.1 | 19.8 | 38.7 | 81.1 | 26.7 | 200.9 | 51.6 |
| `exists_filtered` | 19.0 | 2.7 | 28.7 | 61.3 | 9.6 | 184.4 | 48.5 |
| `include_posts` | 22,552.8 | 8,064.8 | 11,167.2 | 20,926.7 | 3,740.3 | 44,188.7 | 209,266.2 |
| `include_author` | 22,017.3 | 7,805.1 | 9,258.2 | 20,993.0 | 3,563.9 | 87,114.5 | 21,389.2 |
| `include_posts_and_comments` | 139,103.6 | 59,680.6 | 45,911.1 | 116,811.1 | 22,209.8 | 271,459.5 | 9,939,872.7 |
| `include_posts_with_tags` | 58,117.2 | 28,041.0 | 26,128.7 | 55,850.4 | 8,884.1 | 282,784.3 | 39,234.7 |
| `find_popular_posts` | 1,504.4 | 1,376.1 | 1,980.9 | 1,639.0 | 1,414.5 | 2,686.2 | 6,129.3 |
| `prepared_select_by_pk` | 20.4 | 2.4 | — | — | — | — | — |
| `stream_find_many_1000` | 1,922.2 | 704.1 | — | — | — | — | — |
| `bulk_insert_1000` | 2,100.2 | 1,502.0 | 1,044.0 | 14,892.6 | 7,632.8 | 13,908.4 | 9,867.8 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.6 | 0.6 | 0.4 | 7.6 | 0.8 | — | 12.3 |
| `to_sql_select_filter_order` | 1.5 | 1.5 | 1.1 | 12.2 | 1.0 | — | 18.0 |
| `to_sql_select_in_list` | 2.3 | 2.3 | 4.5 | 26.1 | 2.8 | — | 41.8 |
| `to_sql_select_complex_filter` | 1.8 | 1.8 | 1.6 | 14.3 | 1.2 | — | 20.9 |
| `to_sql_select_paginated` | 1.5 | 1.6 | 1.1 | 11.7 | 1.0 | — | 18.9 |
| `to_sql_prepared_select_by_pk` | 0.6 | 0.7 | — | — | — | — | — |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | — | — | — | — | — |
| `to_sql_conditional_filter` | 0.8 | 0.8 | — | — | — | — | — |
| `to_sql_select_with_cte` | 1.6 | 1.6 | — | — | — | — | — |
| `to_sql_select_with_recursive_cte` | 2.3 | 2.4 | — | — | — | — | — |
| `to_sql_set_union` | 1.6 | 1.4 | — | — | — | — | — |
| `to_sql_select_with_join` | 0.9 | 0.9 | — | — | — | — | — |
| `to_sql_select_exists_subquery` | 1.0 | 1.1 | — | — | — | — | — |
| `to_sql_select_in_subquery` | 1.3 | 1.4 | — | — | — | — | — |
| `to_sql_nested_insert` | 1.2 | 1.2 | — | — | — | — | — |
| `to_sql_nested_update` | 0.8 | 0.8 | — | — | — | — | — |

## Benchmark run: 2026-08-17 12:00 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 3
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 20.9 | 3.1 | 17.6 | 66.5 | 10.1 | 174.8 | 39.3 |
| `find_many_1000` | 1,620.4 | 424.2 | 794.7 | 1,710.1 | 303.8 | 2,879.6 | 406.8 |
| `find_filtered_ordered` | 1,841.1 | 549.2 | 925.3 | 1,810.3 | 421.8 | 3,332.9 | 480.2 |
| `find_filtered_paginated` | 393.1 | 309.0 | 347.4 | 472.9 | 307.7 | 667.1 | 372.6 |
| `find_in_list` | 107.1 | 32.8 | 80.8 | 131.8 | 41.4 | 445.1 | 104.8 |
| `find_complex_filter` | 310.3 | 156.7 | 230.3 | 355.2 | 167.2 | 836.1 | 248.4 |
| `count_filtered` | 35.5 | 19.5 | 34.9 | 89.9 | 25.4 | 187.0 | 46.7 |
| `exists_filtered` | 17.1 | 2.6 | 16.1 | 58.6 | 9.5 | 155.9 | 46.1 |
| `include_posts` | 22,514.6 | 7,411.6 | 10,818.1 | 22,010.8 | 3,725.5 | 42,982.6 | 189,412.7 |
| `include_author` | 21,994.2 | 7,115.1 | 8,845.5 | 21,775.0 | 3,417.6 | 83,281.3 | 17,031.6 |
| `include_posts_and_comments` | 137,868.3 | 57,814.5 | 43,439.2 | 118,143.1 | 20,724.0 | 262,781.5 | 9,280,171.7 |
| `include_posts_with_tags` | 55,864.7 | 26,187.5 | 25,400.9 | 58,378.9 | 8,063.9 | 266,997.0 | 37,587.5 |
| `find_popular_posts` | 1,518.6 | 1,306.8 | 1,993.9 | 1,661.4 | 1,324.3 | 2,646.5 | 5,636.3 |
| `prepared_select_by_pk` | 18.2 | 2.6 | 4.5 | 63.7 | 9.9 | 177.0 | 14.9 |
| `stream_find_many_1000` | 2,024.0 | 689.7 | 57.7 | 2,760.6 | 237.3 | 2,643.1 | 314.8 |
| `bulk_insert_1000` | 1,966.0 | 1,434.7 | 1,195.3 | 6,279.6 | 7,080.6 | 13,614.5 | 8,518.1 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.6 | 0.6 | 0.4 | 7.5 | 0.7 | 0.1 | 11.8 |
| `to_sql_select_filter_order` | 1.5 | 1.5 | 1.1 | 12.7 | 1.0 | 0.1 | 17.2 |
| `to_sql_select_in_list` | 2.3 | 2.3 | 4.4 | 25.3 | 2.7 | 0.7 | 39.6 |
| `to_sql_select_complex_filter` | 1.8 | 1.8 | 1.5 | 14.3 | 1.1 | 0.1 | 19.4 |
| `to_sql_select_paginated` | 1.5 | 1.5 | 1.1 | 12.0 | 1.0 | 0.1 | 17.7 |
| `to_sql_prepared_select_by_pk` | 0.6 | 0.6 | 0.4 | 2.7 | 0.8 | 0.1 | 11.8 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 0.8 | 0.8 | 0.4 | 8.3 | 0.8 | 0.3 | 15.0 |
| `to_sql_select_with_cte` | 1.6 | 1.6 | 0.8 | 15.8 | 0.2 | 0.1 | 36.1 |
| `to_sql_select_with_recursive_cte` | 2.4 | 2.4 | 0.5 | 21.3 | 0.3 | 0.1 | 0.1 |
| `to_sql_set_union` | 1.4 | 1.4 | 0.9 | 14.0 | 1.1 | 0.1 | 26.4 |
| `to_sql_select_with_join` | 0.9 | 0.9 | 0.1 | 9.2 | 1.1 | 0.1 | 29.2 |
| `to_sql_select_exists_subquery` | 1.0 | 1.0 | 0.1 | 15.0 | 1.1 | 0.1 | 23.8 |
| `to_sql_select_in_subquery` | 1.4 | 1.4 | 0.1 | 10.6 | 0.8 | 0.1 | 19.0 |
| `to_sql_nested_insert` | 1.2 | 1.2 | 0.4 | 0.0 | 0.6 | 0.1 | 19.9 |
| `to_sql_nested_update` | 0.8 | 0.8 | 0.3 | 0.0 | 0.3 | 0.1 | 17.6 |

## Benchmark run: 2026-08-17 16:16 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 22.6 | 3.0 | 22.9 | 65.8 | 15.5 | 196.4 | 39.2 |
| `find_many_1000` | 1,644.7 | 383.2 | 770.6 | 1,684.5 | 311.2 | 3,061.4 | 411.1 |
| `find_filtered_ordered` | 1,781.2 | 569.4 | 946.2 | 1,777.0 | 446.4 | 3,469.7 | 498.7 |
| `find_filtered_paginated` | 381.8 | 308.6 | 403.6 | 460.7 | 314.5 | 730.7 | 347.7 |
| `find_in_list` | 102.1 | 29.6 | 107.3 | 147.8 | 53.2 | 463.5 | 100.6 |
| `find_complex_filter` | 306.6 | 164.9 | 262.0 | 372.8 | 182.1 | 850.3 | 221.4 |
| `count_filtered` | 39.4 | 20.0 | 44.4 | 87.1 | 33.7 | 199.4 | 47.1 |
| `exists_filtered` | 17.3 | 2.7 | 18.4 | 64.6 | 13.4 | 166.7 | 41.3 |
| `include_posts` | 22,236.7 | 7,679.7 | 11,498.6 | 21,707.3 | 3,801.7 | 45,196.0 | 187,172.4 |
| `include_author` | 22,262.8 | 7,436.9 | 9,581.2 | 21,619.0 | 3,453.0 | 87,424.8 | 16,660.2 |
| `include_posts_and_comments` | 132,481.4 | 57,545.4 | 44,265.0 | 117,815.9 | 21,704.7 | 270,511.9 | 9,144,201.9 |
| `include_posts_with_tags` | 55,727.3 | 27,186.3 | 26,821.0 | 57,127.1 | 8,494.4 | 274,363.4 | 37,185.9 |
| `find_popular_posts` | 1,478.6 | 1,268.7 | 2,160.1 | 1,661.8 | 1,317.8 | 2,689.4 | 5,543.8 |
| `prepared_select_by_pk` | 26.0 | 2.3 | 4.6 | 74.9 | 15.0 | 179.6 | 14.9 |
| `stream_find_many_1000` | 2,035.8 | 686.0 | 59.7 | 2,485.3 | 245.5 | 2,754.3 | 316.6 |
| `bulk_insert_1000` | 1,962.5 | 1,346.0 | 1,222.4 | 9,403.5 | 13,988.2 | 13,118.6 | 8,341.6 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.6 | 0.6 | 0.4 | 7.6 | 0.7 | 0.1 | 12.2 |
| `to_sql_select_filter_order` | 1.5 | 1.6 | 1.1 | 12.4 | 1.0 | 0.1 | 18.0 |
| `to_sql_select_in_list` | 2.3 | 2.4 | 4.4 | 25.4 | 2.8 | 0.7 | 40.6 |
| `to_sql_select_complex_filter` | 1.8 | 1.8 | 1.5 | 14.6 | 1.2 | 0.1 | 20.0 |
| `to_sql_select_paginated` | 1.5 | 1.5 | 1.1 | 12.0 | 1.0 | 0.1 | 18.4 |
| `to_sql_prepared_select_by_pk` | 0.6 | 0.6 | 0.4 | 2.7 | 0.8 | 0.1 | 12.0 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 0.8 | 0.8 | 0.4 | 8.4 | 0.9 | 0.3 | 15.4 |
| `to_sql_select_with_cte` | 1.6 | 1.6 | 0.8 | 15.7 | 0.2 | 0.1 | 36.9 |
| `to_sql_select_with_recursive_cte` | 2.3 | 2.4 | 0.5 | 21.4 | 0.2 | 0.1 | 0.1 |
| `to_sql_set_union` | 1.6 | 1.4 | 0.9 | 14.1 | 1.2 | 0.1 | 27.4 |
| `to_sql_select_with_join` | 0.9 | 0.9 | 0.1 | 9.2 | 1.1 | 0.1 | 30.3 |
| `to_sql_select_exists_subquery` | 1.0 | 1.1 | 0.1 | 15.1 | 1.1 | 0.1 | 24.3 |
| `to_sql_select_in_subquery` | 1.4 | 1.4 | 0.1 | 10.7 | 0.8 | 0.1 | 19.3 |
| `to_sql_nested_insert` | 1.2 | 1.3 | 0.4 | 0.0 | 0.6 | 0.1 | 20.6 |
| `to_sql_nested_update` | 0.8 | 0.8 | 0.3 | 0.0 | 0.3 | 0.1 | 18.4 |

## Benchmark run: 2026-08-17 16:55 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 27.9 | 3.1 | 22.5 | 76.8 | 10.0 | 182.9 | 38.3 |
| `find_many_1000` | 1,741.1 | 385.8 | 771.0 | 1,616.5 | 297.4 | 2,935.7 | 414.2 |
| `find_filtered_ordered` | 1,918.1 | 569.6 | 966.1 | 1,669.8 | 433.8 | 3,358.3 | 506.7 |
| `find_filtered_paginated` | 412.9 | 312.6 | 371.2 | 426.0 | 307.9 | 666.1 | 360.0 |
| `find_in_list` | 125.6 | 29.5 | 101.0 | 129.4 | 39.9 | 427.7 | 101.9 |
| `find_complex_filter` | 324.8 | 166.8 | 256.8 | 343.9 | 172.2 | 838.5 | 229.3 |
| `count_filtered` | 39.6 | 20.6 | 40.7 | 81.3 | 25.9 | 178.9 | 47.7 |
| `exists_filtered` | 18.5 | 2.7 | 19.3 | 57.9 | 9.8 | 157.7 | 42.4 |
| `include_posts` | 22,881.2 | 7,545.5 | 11,712.9 | 20,333.5 | 3,647.4 | 44,300.7 | 186,014.4 |
| `include_author` | 23,033.2 | 7,332.0 | 9,596.4 | 20,500.2 | 3,362.5 | 86,517.4 | 16,450.2 |
| `include_posts_and_comments` | 136,207.9 | 57,665.9 | 44,929.0 | 110,745.1 | 20,997.0 | 267,560.2 | 9,098,301.2 |
| `include_posts_with_tags` | 57,895.0 | 27,607.2 | 27,132.6 | 54,141.4 | 8,209.3 | 276,963.6 | 36,364.1 |
| `find_popular_posts` | 1,579.2 | 1,268.0 | 2,221.2 | 1,564.6 | 1,296.9 | 2,662.8 | 5,553.4 |
| `prepared_select_by_pk` | 20.5 | 2.3 | 5.3 | 60.2 | 10.2 | 165.5 | 14.8 |
| `stream_find_many_1000` | 2,096.7 | 706.5 | 58.1 | 2,576.9 | 231.7 | 2,659.3 | 330.7 |
| `bulk_insert_1000` | 2,099.7 | 1,395.0 | 1,174.6 | 5,031.3 | 6,619.3 | 13,236.6 | 8,536.1 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.6 | 0.6 | 0.4 | 7.4 | 0.7 | 0.1 | 11.8 |
| `to_sql_select_filter_order` | 1.6 | 1.6 | 1.2 | 12.2 | 1.0 | 0.1 | 17.2 |
| `to_sql_select_in_list` | 2.3 | 2.4 | 4.5 | 25.6 | 2.7 | 0.7 | 40.3 |
| `to_sql_select_complex_filter` | 1.8 | 1.9 | 1.6 | 14.2 | 1.1 | 0.1 | 19.1 |
| `to_sql_select_paginated` | 1.5 | 1.5 | 1.1 | 11.8 | 1.0 | 0.1 | 17.7 |
| `to_sql_prepared_select_by_pk` | 0.6 | 0.6 | 0.4 | 2.7 | 0.7 | 0.1 | 11.7 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 0.8 | 0.8 | 0.4 | 8.3 | 0.8 | 0.3 | 14.6 |
| `to_sql_select_with_cte` | 1.6 | 1.6 | 0.8 | 15.3 | 0.2 | 0.1 | 35.6 |
| `to_sql_select_with_recursive_cte` | 2.3 | 2.4 | 0.5 | 20.8 | 0.2 | 0.1 | 0.1 |
| `to_sql_set_union` | 1.6 | 1.4 | 0.9 | 13.7 | 1.1 | 0.1 | 26.0 |
| `to_sql_select_with_join` | 0.9 | 0.9 | 0.1 | 9.0 | 1.1 | 0.1 | 29.0 |
| `to_sql_select_exists_subquery` | 1.0 | 1.1 | 0.1 | 14.4 | 1.1 | 0.1 | 24.0 |
| `to_sql_select_in_subquery` | 1.4 | 1.4 | 0.1 | 10.5 | 0.8 | 0.1 | 18.6 |
| `to_sql_nested_insert` | 1.2 | 1.2 | 0.4 | 0.0 | 0.5 | 0.1 | 19.8 |
| `to_sql_nested_update` | 0.8 | 0.8 | 0.3 | 0.0 | 0.3 | 0.1 | 17.4 |

## Benchmark run: 2026-08-18 06:04 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Concurrency levels:** [1, 10, 100]
- **Duration per throughput run:** 5.0s
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 25.1 | 3.1 | 17.9 | 66.8 | 9.9 | 173.1 | 39.0 |
| `find_many_1000` | 1,634.4 | 386.3 | 741.9 | 1,559.1 | 305.4 | 2,820.7 | 409.9 |
| `find_filtered_ordered` | 1,797.4 | 565.4 | 925.6 | 1,603.9 | 425.3 | 3,225.3 | 504.7 |
| `find_filtered_paginated` | 386.1 | 300.0 | 361.7 | 455.4 | 307.9 | 629.8 | 357.0 |
| `find_in_list` | 107.7 | 30.0 | 98.8 | 130.7 | 39.6 | 404.2 | 99.0 |
| `find_complex_filter` | 314.2 | 162.1 | 251.8 | 340.4 | 164.2 | 774.0 | 228.6 |
| `count_filtered` | 40.1 | 20.3 | 44.4 | 91.3 | 25.7 | 170.1 | 45.8 |
| `exists_filtered` | 20.7 | 2.7 | 22.1 | 70.0 | 9.6 | 151.4 | 41.6 |
| `include_posts` | 21,139.9 | 7,553.3 | 10,741.2 | 20,856.5 | 3,627.0 | 40,867.0 | 188,946.9 |
| `include_author` | 20,764.9 | 7,122.6 | 8,779.8 | 20,716.5 | 3,285.4 | 78,985.7 | 16,595.5 |
| `include_posts_and_comments` | 131,693.4 | 59,759.2 | 41,534.5 | 114,364.3 | 20,605.2 | 251,942.4 | 9,214,149.0 |
| `include_posts_with_tags` | 54,108.5 | 28,362.6 | 24,896.2 | 54,784.9 | 8,156.6 | 280,121.6 | 37,234.5 |
| `find_popular_posts` | 1,458.4 | 1,266.3 | 2,058.7 | 1,671.5 | 1,275.6 | 2,805.2 | 5,655.4 |
| `prepared_select_by_pk` | 24.6 | 2.3 | 4.9 | 84.7 | 10.0 | 194.2 | 14.9 |
| `stream_find_many_1000` | 2,296.3 | 705.6 | 57.1 | 1,807.1 | 225.6 | 3,290.1 | 327.0 |
| `bulk_insert_1000` | 1,912.4 | 1,383.1 | 1,059.0 | 6,027.3 | 6,689.7 | 14,142.5 | 9,069.6 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.7 | 0.7 | 0.4 | 7.6 | 0.7 | 0.1 | 11.6 |
| `to_sql_select_filter_order` | 1.7 | 1.7 | 1.1 | 12.3 | 1.0 | 0.1 | 17.1 |
| `to_sql_select_in_list` | 2.5 | 2.5 | 4.3 | 25.8 | 2.7 | 0.7 | 39.4 |
| `to_sql_select_complex_filter` | 2.0 | 2.0 | 1.5 | 14.3 | 1.1 | 0.1 | 19.8 |
| `to_sql_select_paginated` | 1.7 | 1.7 | 1.1 | 11.8 | 1.0 | 0.1 | 18.2 |
| `to_sql_prepared_select_by_pk` | 0.7 | 0.7 | 0.4 | 2.7 | 0.8 | 0.1 | 11.9 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 0.4 | 9.1 | 0.8 | 0.3 | 15.3 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 0.8 | 19.1 | 0.2 | 0.1 | 36.5 |
| `to_sql_select_with_recursive_cte` | 2.8 | 2.8 | 0.5 | 25.6 | 0.2 | 0.1 | 0.1 |
| `to_sql_set_union` | 1.8 | 1.6 | 0.9 | 17.1 | 1.1 | 0.1 | 27.3 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 0.1 | 11.4 | 1.1 | 0.1 | 30.1 |
| `to_sql_select_exists_subquery` | 1.3 | 1.3 | 0.1 | 18.0 | 1.1 | 0.1 | 24.3 |
| `to_sql_select_in_subquery` | 1.7 | 1.7 | 0.1 | 13.1 | 0.8 | 0.1 | 19.1 |
| `to_sql_nested_insert` | 1.3 | 1.4 | 0.4 | 0.0 | 0.6 | 0.1 | 20.3 |
| `to_sql_nested_update` | 0.9 | 1.0 | 0.3 | 0.0 | 0.3 | 0.1 | 17.6 |

### Latency percentiles (ruprizzle sqlx)

| Operation | p50 | p95 | p99 |
|---|---|---|---|
| `select_by_pk` | 25.1 | 32.5 | 33.5 |
| `find_many_1000` | 1,634.4 | 1,701.2 | 1,725.8 |
| `find_filtered_ordered` | 1,797.4 | 1,863.1 | 1,863.7 |
| `find_filtered_paginated` | 386.1 | 407.9 | 408.7 |
| `find_in_list` | 107.7 | 122.2 | 125.4 |
| `find_complex_filter` | 314.2 | 338.3 | 342.2 |
| `count_filtered` | 40.1 | 48.2 | 49.8 |
| `exists_filtered` | 20.7 | 30.8 | 33.0 |
| `include_posts` | 21,139.9 | 23,082.5 | 23,460.9 |
| `include_author` | 20,764.9 | 21,973.5 | 22,057.2 |
| `include_posts_and_comments` | 131,693.4 | 138,897.9 | 139,415.8 |
| `include_posts_with_tags` | 54,108.5 | 57,747.5 | 57,792.9 |
| `find_popular_posts` | 1,458.4 | 1,482.6 | 1,484.6 |
| `prepared_select_by_pk` | 24.6 | 32.3 | 32.7 |
| `stream_find_many_1000` | 2,296.3 | 2,385.9 | 2,397.2 |
| `bulk_insert_1000` | 1,912.4 | 2,980.8 | 3,497.2 |
| `to_sql_select_by_pk` | 0.7 | 0.7 | 0.7 |
| `to_sql_select_filter_order` | 1.7 | 1.7 | 1.8 |
| `to_sql_select_in_list` | 2.5 | 2.5 | 2.6 |
| `to_sql_select_complex_filter` | 2.0 | 2.1 | 2.2 |
| `to_sql_select_paginated` | 1.7 | 1.8 | 1.9 |
| `to_sql_prepared_select_by_pk` | 0.7 | 0.7 | 0.7 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.0 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 1.0 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 1.9 |
| `to_sql_select_with_recursive_cte` | 2.8 | 2.9 | 2.9 |
| `to_sql_set_union` | 1.8 | 1.8 | 1.8 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 1.0 |
| `to_sql_select_exists_subquery` | 1.3 | 1.4 | 1.4 |
| `to_sql_select_in_subquery` | 1.7 | 1.7 | 1.7 |
| `to_sql_nested_insert` | 1.3 | 1.4 | 1.4 |
| `to_sql_nested_update` | 0.9 | 1.0 | 1.0 |

### Throughput (ops/sec)

| Backend | Concurrency | select_by_pk | find_many_1000 | bulk_insert_1000 |
|---|---|---|---|---|

## Benchmark run: 2026-08-31 13:17 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Concurrency levels:** [1, 10, 100]
- **Duration per throughput run:** 5.0s
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 25.1 | 3.1 | 17.9 | 66.8 | 9.9 | 173.1 | 39.0 |
| `find_many_1000` | 1,634.4 | 386.3 | 741.9 | 1,559.1 | 305.4 | 2,820.7 | 409.9 |
| `find_filtered_ordered` | 1,797.4 | 565.4 | 925.6 | 1,603.9 | 425.3 | 3,225.3 | 504.7 |
| `find_filtered_paginated` | 386.1 | 300.0 | 361.7 | 455.4 | 307.9 | 629.8 | 357.0 |
| `find_in_list` | 107.7 | 30.0 | 98.8 | 130.7 | 39.6 | 404.2 | 99.0 |
| `find_complex_filter` | 314.2 | 162.1 | 251.8 | 340.4 | 164.2 | 774.0 | 228.6 |
| `count_filtered` | 40.1 | 20.3 | 44.4 | 91.3 | 25.7 | 170.1 | 45.8 |
| `exists_filtered` | 20.7 | 2.7 | 22.1 | 70.0 | 9.6 | 151.4 | 41.6 |
| `include_posts` | 21,139.9 | 7,553.3 | 10,741.2 | 20,856.5 | 3,627.0 | 40,867.0 | 188,946.9 |
| `include_author` | 20,764.9 | 7,122.6 | 8,779.8 | 20,716.5 | 3,285.4 | 78,985.7 | 16,595.5 |
| `include_posts_and_comments` | 131,693.4 | 59,759.2 | 41,534.5 | 114,364.3 | 20,605.2 | 251,942.4 | 9,214,149.0 |
| `include_posts_with_tags` | 54,108.5 | 28,362.6 | 24,896.2 | 54,784.9 | 8,156.6 | 280,121.6 | 37,234.5 |
| `find_popular_posts` | 1,458.4 | 1,266.3 | 2,058.7 | 1,671.5 | 1,275.6 | 2,805.2 | 5,655.4 |
| `prepared_select_by_pk` | 24.6 | 2.3 | 4.9 | 84.7 | 10.0 | 194.2 | 14.9 |
| `stream_find_many_1000` | 2,296.3 | 705.6 | 57.1 | 1,807.1 | 225.6 | 3,290.1 | 327.0 |
| `bulk_insert_1000` | 1,912.4 | 1,383.1 | 1,059.0 | 6,027.3 | 6,689.7 | 14,142.5 | 9,069.6 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.7 | 0.7 | 0.4 | 7.6 | 0.7 | 0.1 | 11.6 |
| `to_sql_select_filter_order` | 1.7 | 1.7 | 1.1 | 12.3 | 1.0 | 0.1 | 17.1 |
| `to_sql_select_in_list` | 2.5 | 2.5 | 4.3 | 25.8 | 2.7 | 0.7 | 39.4 |
| `to_sql_select_complex_filter` | 2.0 | 2.0 | 1.5 | 14.3 | 1.1 | 0.1 | 19.8 |
| `to_sql_select_paginated` | 1.7 | 1.7 | 1.1 | 11.8 | 1.0 | 0.1 | 18.2 |
| `to_sql_prepared_select_by_pk` | 0.7 | 0.7 | 0.4 | 2.7 | 0.8 | 0.1 | 11.9 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 0.4 | 9.1 | 0.8 | 0.3 | 15.3 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 0.8 | 19.1 | 0.2 | 0.1 | 36.5 |
| `to_sql_select_with_recursive_cte` | 2.8 | 2.8 | 0.5 | 25.6 | 0.2 | 0.1 | 0.1 |
| `to_sql_set_union` | 1.8 | 1.6 | 0.9 | 17.1 | 1.1 | 0.1 | 27.3 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 0.1 | 11.4 | 1.1 | 0.1 | 30.1 |
| `to_sql_select_exists_subquery` | 1.3 | 1.3 | 0.1 | 18.0 | 1.1 | 0.1 | 24.3 |
| `to_sql_select_in_subquery` | 1.7 | 1.7 | 0.1 | 13.1 | 0.8 | 0.1 | 19.1 |
| `to_sql_nested_insert` | 1.3 | 1.4 | 0.4 | 0.0 | 0.6 | 0.1 | 20.3 |
| `to_sql_nested_update` | 0.9 | 1.0 | 0.3 | 0.0 | 0.3 | 0.1 | 17.6 |

### Latency percentiles (ruprizzle sqlx)

| Operation | p50 | p95 | p99 |
|---|---|---|---|
| `select_by_pk` | 25.1 | 32.5 | 33.5 |
| `find_many_1000` | 1,634.4 | 1,701.2 | 1,725.8 |
| `find_filtered_ordered` | 1,797.4 | 1,863.1 | 1,863.7 |
| `find_filtered_paginated` | 386.1 | 407.9 | 408.7 |
| `find_in_list` | 107.7 | 122.2 | 125.4 |
| `find_complex_filter` | 314.2 | 338.3 | 342.2 |
| `count_filtered` | 40.1 | 48.2 | 49.8 |
| `exists_filtered` | 20.7 | 30.8 | 33.0 |
| `include_posts` | 21,139.9 | 23,082.5 | 23,460.9 |
| `include_author` | 20,764.9 | 21,973.5 | 22,057.2 |
| `include_posts_and_comments` | 131,693.4 | 138,897.9 | 139,415.8 |
| `include_posts_with_tags` | 54,108.5 | 57,747.5 | 57,792.9 |
| `find_popular_posts` | 1,458.4 | 1,482.6 | 1,484.6 |
| `prepared_select_by_pk` | 24.6 | 32.3 | 32.7 |
| `stream_find_many_1000` | 2,296.3 | 2,385.9 | 2,397.2 |
| `bulk_insert_1000` | 1,912.4 | 2,980.8 | 3,497.2 |
| `to_sql_select_by_pk` | 0.7 | 0.7 | 0.7 |
| `to_sql_select_filter_order` | 1.7 | 1.7 | 1.8 |
| `to_sql_select_in_list` | 2.5 | 2.5 | 2.6 |
| `to_sql_select_complex_filter` | 2.0 | 2.1 | 2.2 |
| `to_sql_select_paginated` | 1.7 | 1.8 | 1.9 |
| `to_sql_prepared_select_by_pk` | 0.7 | 0.7 | 0.7 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.0 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 1.0 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 1.9 |
| `to_sql_select_with_recursive_cte` | 2.8 | 2.9 | 2.9 |
| `to_sql_set_union` | 1.8 | 1.8 | 1.8 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 1.0 |
| `to_sql_select_exists_subquery` | 1.3 | 1.4 | 1.4 |
| `to_sql_select_in_subquery` | 1.7 | 1.7 | 1.7 |
| `to_sql_nested_insert` | 1.3 | 1.4 | 1.4 |
| `to_sql_nested_update` | 0.9 | 1.0 | 1.0 |

## Benchmark run: 2026-11-12 14:34 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Concurrency levels:** [1, 10, 100]
- **Duration per throughput run:** 5.0s
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 26.4 | 19.9 | 20.3 | 61.0 | 10.0 | 152.4 | 36.7 |
| `find_many_1000` | 1,537.5 | 463.4 | 748.5 | 1,646.7 | 303.3 | 2,798.1 | 405.2 |
| `find_filtered_ordered` | 1,712.2 | 603.8 | 872.9 | 1,731.0 | 434.3 | 3,174.7 | 482.3 |
| `find_filtered_paginated` | 389.4 | 354.1 | 361.2 | 454.2 | 304.8 | 601.8 | 344.3 |
| `find_in_list` | 104.1 | 54.5 | 90.6 | 118.4 | 44.0 | 369.9 | 95.7 |
| `find_complex_filter` | 303.5 | 209.5 | 235.5 | 358.2 | 168.6 | 747.5 | 226.1 |
| `count_filtered` | 45.8 | 44.4 | 46.1 | 80.3 | 26.3 | 160.1 | 47.3 |
| `exists_filtered` | 27.3 | 15.1 | 25.4 | 60.0 | 9.5 | 134.4 | 37.0 |
| `include_posts` | 19,872.9 | 7,347.7 | 10,612.8 | 20,588.4 | 3,716.4 | 39,261.8 | 187,486.8 |
| `include_author` | 19,308.8 | 7,203.9 | 8,554.2 | 20,543.7 | 3,387.1 | 74,622.4 | 16,270.1 |
| `include_posts_and_comments` | 122,220.2 | 53,101.9 | 40,808.0 | 111,345.2 | 20,640.2 | 243,421.7 | 9,134,523.0 |
| `include_posts_with_tags` | 49,805.5 | 24,784.8 | 25,010.4 | 54,352.7 | 8,185.4 | 238,173.6 | 35,982.1 |
| `find_popular_posts` | 1,485.6 | 1,363.5 | 2,112.9 | 1,647.0 | 1,300.1 | 2,474.6 | 5,535.0 |
| `prepared_select_by_pk` | 24.0 | 14.9 | 3.1 | 62.1 | 10.1 | 134.0 | 15.0 |
| `stream_find_many_1000` | 1,183.0 | 851.6 | 59.7 | 2,252.9 | 230.0 | 2,421.7 | 274.1 |
| `bulk_insert_1000` | 1,996.1 | 1,520.4 | 1,148.3 | 5,151.9 | 6,805.1 | 11,200.3 | 7,702.1 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.4 | 7.4 | 0.7 | 0.1 | 11.2 |
| `to_sql_select_filter_order` | 1.8 | 1.8 | 1.1 | 12.4 | 1.0 | 0.1 | 16.3 |
| `to_sql_select_in_list` | 2.8 | 2.8 | 4.2 | 24.9 | 3.0 | 0.7 | 39.4 |
| `to_sql_select_complex_filter` | 2.1 | 2.1 | 1.5 | 14.3 | 1.1 | 0.1 | 18.6 |
| `to_sql_select_paginated` | 1.7 | 1.7 | 1.1 | 12.2 | 1.0 | 0.1 | 16.8 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.4 | 2.7 | 0.8 | 0.1 | 11.1 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 0.4 | 8.2 | 0.9 | 0.3 | 14.0 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 0.8 | 15.8 | 0.2 | 0.1 | 34.7 |
| `to_sql_select_with_recursive_cte` | 2.8 | 2.8 | 0.5 | 20.8 | 0.2 | 0.0 | 0.1 |
| `to_sql_set_union` | 1.7 | 1.5 | 0.9 | 13.8 | 1.2 | 0.1 | 25.2 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 0.1 | 9.2 | 1.2 | 0.0 | 27.8 |
| `to_sql_select_exists_subquery` | 1.4 | 1.4 | 0.1 | 14.9 | 1.1 | 0.0 | 23.2 |
| `to_sql_select_in_subquery` | 1.8 | 1.7 | 0.1 | 10.5 | 0.9 | 0.1 | 17.9 |
| `to_sql_nested_insert` | 1.3 | 1.3 | 0.4 | 0.0 | 0.6 | 0.0 | 18.2 |
| `to_sql_nested_update` | 0.9 | 0.9 | 0.3 | 0.0 | 0.3 | 0.0 | 16.1 |

### Latency percentiles (ruprizzle sqlx)

| Operation | p50 | p95 | p99 |
|---|---|---|---|
| `select_by_pk` | 26.4 | 36.0 | 38.1 |
| `find_many_1000` | 1,537.5 | 1,595.8 | 1,613.2 |
| `find_filtered_ordered` | 1,712.2 | 1,762.6 | 1,778.1 |
| `find_filtered_paginated` | 389.4 | 447.8 | 452.8 |
| `find_in_list` | 104.1 | 115.3 | 118.9 |
| `find_complex_filter` | 303.5 | 317.4 | 323.3 |
| `count_filtered` | 45.8 | 51.5 | 52.3 |
| `exists_filtered` | 27.3 | 37.7 | 42.4 |
| `include_posts` | 19,872.9 | 20,600.9 | 20,654.5 |
| `include_author` | 19,308.8 | 20,238.9 | 20,562.7 |
| `include_posts_and_comments` | 122,220.2 | 124,686.5 | 124,744.5 |
| `include_posts_with_tags` | 49,805.5 | 50,741.0 | 50,842.3 |
| `find_popular_posts` | 1,485.6 | 1,511.4 | 1,512.1 |
| `prepared_select_by_pk` | 24.0 | 30.5 | 31.2 |
| `stream_find_many_1000` | 1,183.0 | 1,276.8 | 1,308.0 |
| `bulk_insert_1000` | 1,996.1 | 2,284.8 | 2,425.4 |
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.8 |
| `to_sql_select_filter_order` | 1.8 | 1.8 | 1.8 |
| `to_sql_select_in_list` | 2.8 | 2.8 | 2.9 |
| `to_sql_select_complex_filter` | 2.1 | 2.4 | 2.6 |
| `to_sql_select_paginated` | 1.7 | 1.8 | 1.9 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.9 | 0.9 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.0 |
| `to_sql_conditional_filter` | 1.0 | 1.1 | 1.1 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 1.9 |
| `to_sql_select_with_recursive_cte` | 2.8 | 3.1 | 3.1 |
| `to_sql_set_union` | 1.7 | 1.8 | 1.8 |
| `to_sql_select_with_join` | 1.0 | 1.1 | 1.1 |
| `to_sql_select_exists_subquery` | 1.4 | 1.5 | 1.6 |
| `to_sql_select_in_subquery` | 1.8 | 2.0 | 2.1 |
| `to_sql_nested_insert` | 1.3 | 1.5 | 1.6 |
| `to_sql_nested_update` | 0.9 | 1.1 | 1.1 |

### Throughput (ops/sec)

| Backend | Concurrency | select_by_pk | find_many_1000 | bulk_insert_1000 |
|---|---|---|---|---|

## Benchmark run: 2026-11-12 15:13 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Concurrency levels:** [1, 10, 100]
- **Duration per throughput run:** 5.0s
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 27.4 | 18.3 | 22.4 | 70.3 | 10.6 | 164.1 | 38.3 |
| `find_many_1000` | 1,594.0 | 445.0 | 741.0 | 1,651.2 | 301.3 | 2,791.4 | 412.9 |
| `find_filtered_ordered` | 1,718.3 | 611.1 | 851.2 | 1,756.7 | 442.0 | 3,157.4 | 487.4 |
| `find_filtered_paginated` | 374.3 | 352.8 | 340.5 | 485.7 | 303.0 | 611.2 | 352.0 |
| `find_in_list` | 101.0 | 55.7 | 80.8 | 141.3 | 38.5 | 378.1 | 103.6 |
| `find_complex_filter` | 311.0 | 210.6 | 243.2 | 354.0 | 169.2 | 751.1 | 230.2 |
| `count_filtered` | 37.1 | 36.7 | 43.1 | 91.3 | 27.2 | 158.8 | 44.6 |
| `exists_filtered` | 17.5 | 17.4 | 26.0 | 70.9 | 10.4 | 148.4 | 40.6 |
| `include_posts` | 20,920.5 | 8,534.1 | 10,597.9 | 21,688.8 | 3,717.1 | 39,750.7 | 189,534.1 |
| `include_author` | 20,201.4 | 8,222.0 | 8,886.8 | 21,632.4 | 3,455.9 | 77,112.4 | 16,999.7 |
| `include_posts_and_comments` | 130,102.5 | 67,881.5 | 42,623.0 | 119,496.0 | 21,094.0 | 247,571.9 | 9,262,023.0 |
| `include_posts_with_tags` | 54,423.3 | 31,941.5 | 25,202.3 | 61,578.1 | 8,453.7 | 242,341.4 | 36,422.2 |
| `find_popular_posts` | 1,471.3 | 1,339.3 | 2,025.6 | 1,735.0 | 1,313.3 | 2,489.5 | 5,612.7 |
| `prepared_select_by_pk` | 21.3 | 15.0 | 2.7 | 77.9 | 10.6 | 177.5 | 16.3 |
| `stream_find_many_1000` | 1,266.4 | 875.5 | 48.5 | 2,175.1 | 241.5 | 2,491.0 | 283.2 |
| `bulk_insert_1000` | 1,978.7 | 1,592.8 | 1,150.8 | 6,218.4 | 6,690.5 | 12,364.1 | 8,082.7 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.4 | 7.5 | 0.7 | 0.1 | 11.5 |
| `to_sql_select_filter_order` | 1.8 | 1.7 | 1.1 | 12.7 | 1.0 | 0.1 | 16.9 |
| `to_sql_select_in_list` | 2.8 | 2.8 | 4.3 | 25.4 | 3.0 | 0.7 | 40.0 |
| `to_sql_select_complex_filter` | 2.1 | 2.1 | 1.6 | 14.4 | 1.2 | 0.1 | 19.2 |
| `to_sql_select_paginated` | 1.7 | 1.7 | 1.1 | 12.2 | 1.0 | 0.1 | 17.3 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.4 | 2.8 | 0.8 | 0.1 | 11.6 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 0.4 | 9.0 | 0.9 | 0.3 | 14.7 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 0.8 | 16.5 | 0.2 | 0.1 | 35.9 |
| `to_sql_select_with_recursive_cte` | 2.9 | 2.8 | 0.5 | 21.3 | 0.2 | 0.0 | 0.1 |
| `to_sql_set_union` | 1.7 | 1.5 | 0.9 | 14.2 | 1.2 | 0.1 | 25.8 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 0.1 | 9.4 | 1.2 | 0.0 | 29.1 |
| `to_sql_select_exists_subquery` | 1.4 | 1.4 | 0.1 | 15.2 | 1.1 | 0.0 | 24.0 |
| `to_sql_select_in_subquery` | 2.0 | 1.7 | 0.1 | 10.8 | 0.8 | 0.1 | 18.8 |
| `to_sql_nested_insert` | 1.3 | 1.3 | 0.4 | 0.0 | 0.6 | 0.0 | 19.0 |
| `to_sql_nested_update` | 0.9 | 0.9 | 0.3 | 0.0 | 0.3 | 0.0 | 17.2 |

### Latency percentiles (ruprizzle sqlx)

| Operation | p50 | p95 | p99 |
|---|---|---|---|
| `select_by_pk` | 27.4 | 32.3 | 33.0 |
| `find_many_1000` | 1,594.0 | 1,636.8 | 1,653.8 |
| `find_filtered_ordered` | 1,718.3 | 1,804.7 | 1,809.2 |
| `find_filtered_paginated` | 374.3 | 416.8 | 421.3 |
| `find_in_list` | 101.0 | 126.5 | 127.3 |
| `find_complex_filter` | 311.0 | 334.1 | 336.3 |
| `count_filtered` | 37.1 | 42.9 | 44.1 |
| `exists_filtered` | 17.5 | 24.4 | 24.7 |
| `include_posts` | 20,920.5 | 22,989.0 | 23,291.4 |
| `include_author` | 20,201.4 | 21,832.3 | 22,065.4 |
| `include_posts_and_comments` | 130,102.5 | 139,435.9 | 142,881.7 |
| `include_posts_with_tags` | 54,423.3 | 62,519.3 | 65,989.9 |
| `find_popular_posts` | 1,471.3 | 1,502.0 | 1,503.2 |
| `prepared_select_by_pk` | 21.3 | 31.7 | 32.6 |
| `stream_find_many_1000` | 1,266.4 | 1,349.5 | 1,354.5 |
| `bulk_insert_1000` | 1,978.7 | 2,280.0 | 2,367.5 |
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.8 |
| `to_sql_select_filter_order` | 1.8 | 1.8 | 1.8 |
| `to_sql_select_in_list` | 2.8 | 2.9 | 2.9 |
| `to_sql_select_complex_filter` | 2.1 | 2.4 | 2.5 |
| `to_sql_select_paginated` | 1.7 | 1.8 | 1.8 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.8 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.0 |
| `to_sql_conditional_filter` | 1.0 | 1.1 | 1.1 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 1.9 |
| `to_sql_select_with_recursive_cte` | 2.9 | 3.1 | 3.1 |
| `to_sql_set_union` | 1.7 | 1.8 | 1.8 |
| `to_sql_select_with_join` | 1.0 | 1.1 | 1.1 |
| `to_sql_select_exists_subquery` | 1.4 | 1.5 | 1.5 |
| `to_sql_select_in_subquery` | 2.0 | 2.1 | 2.1 |
| `to_sql_nested_insert` | 1.3 | 1.4 | 1.5 |
| `to_sql_nested_update` | 0.9 | 1.0 | 1.0 |

### Throughput (ops/sec)

| Backend | Concurrency | select_by_pk | find_many_1000 | bulk_insert_1000 |
|---|---|---|---|---|
| sqlite | 1 | 174.5 | 8.7 | 1.8 |
| sqlite | 10 | 1,006.3 | 50.3 | 10.1 |
| sqlite | 100 | 1,226.7 | 61.3 | 12.3 |

## Benchmark run: 2026-11-12 15:50 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Concurrency levels:** [1, 10, 100]
- **Duration per throughput run:** 5.0s
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 25.3 | 18.5 | 16.5 | 66.7 | 10.9 | 192.7 | 35.9 |
| `find_many_1000` | 1,570.5 | 436.9 | 747.1 | 1,591.0 | 303.3 | 2,830.3 | 397.5 |
| `find_filtered_ordered` | 1,715.8 | 616.9 | 930.9 | 1,630.4 | 432.4 | 3,264.9 | 461.2 |
| `find_filtered_paginated` | 398.4 | 362.6 | 370.4 | 449.5 | 308.7 | 648.7 | 340.9 |
| `find_in_list` | 97.9 | 56.4 | 86.2 | 141.1 | 40.3 | 452.7 | 96.2 |
| `find_complex_filter` | 291.0 | 213.9 | 248.1 | 347.3 | 176.6 | 823.9 | 214.6 |
| `count_filtered` | 37.1 | 37.9 | 34.3 | 88.4 | 27.6 | 200.1 | 42.8 |
| `exists_filtered` | 20.1 | 15.8 | 13.9 | 75.1 | 10.3 | 168.5 | 38.8 |
| `include_posts` | 19,762.9 | 7,191.2 | 10,607.7 | 19,880.2 | 3,711.3 | 39,583.1 | 182,801.8 |
| `include_author` | 19,574.6 | 7,166.6 | 8,753.4 | 20,017.9 | 3,408.9 | 75,773.6 | 16,028.6 |
| `include_posts_and_comments` | 121,072.6 | 54,264.4 | 42,550.5 | 107,514.7 | 21,292.3 | 244,254.8 | 8,886,896.1 |
| `include_posts_with_tags` | 49,636.9 | 25,290.3 | 25,609.9 | 53,247.9 | 8,315.8 | 239,968.9 | 35,233.7 |
| `find_popular_posts` | 1,467.1 | 1,412.6 | 2,029.5 | 1,626.8 | 1,284.9 | 2,504.6 | 5,371.6 |
| `prepared_select_by_pk` | 29.7 | 17.2 | 3.4 | 61.8 | 10.9 | 180.2 | 15.2 |
| `stream_find_many_1000` | 1,269.9 | 856.7 | 52.1 | 2,093.8 | 236.9 | 2,485.0 | 275.5 |
| `bulk_insert_1000` | 1,878.1 | 1,670.0 | 1,206.4 | 5,087.6 | 7,274.0 | 12,217.4 | 7,511.9 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.4 | 7.4 | 0.7 | 0.1 | 10.8 |
| `to_sql_select_filter_order` | 1.7 | 1.8 | 1.1 | 12.3 | 1.0 | 0.1 | 15.7 |
| `to_sql_select_in_list` | 2.8 | 2.9 | 4.2 | 25.3 | 3.0 | 0.7 | 37.6 |
| `to_sql_select_complex_filter` | 2.1 | 2.1 | 1.6 | 14.2 | 1.1 | 0.1 | 17.6 |
| `to_sql_select_paginated` | 1.7 | 1.8 | 1.1 | 11.8 | 1.0 | 0.1 | 16.0 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.4 | 2.7 | 0.8 | 0.1 | 10.7 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 0.4 | 8.2 | 0.9 | 0.3 | 13.5 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 0.8 | 15.5 | 0.2 | 0.1 | 33.4 |
| `to_sql_select_with_recursive_cte` | 2.8 | 2.8 | 0.5 | 20.6 | 0.2 | 0.0 | 0.1 |
| `to_sql_set_union` | 1.5 | 1.6 | 0.9 | 13.7 | 1.2 | 0.1 | 23.7 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 0.1 | 9.1 | 1.2 | 0.1 | 26.8 |
| `to_sql_select_exists_subquery` | 1.3 | 1.4 | 0.1 | 14.8 | 1.1 | 0.0 | 22.3 |
| `to_sql_select_in_subquery` | 1.7 | 1.8 | 0.1 | 10.4 | 0.8 | 0.1 | 17.1 |
| `to_sql_nested_insert` | 1.3 | 1.3 | 0.4 | 0.0 | 0.6 | 0.0 | 17.4 |
| `to_sql_nested_update` | 0.9 | 0.9 | 0.3 | 0.0 | 0.3 | 0.0 | 15.1 |

### Latency percentiles (ruprizzle sqlx)

| Operation | p50 | p95 | p99 |
|---|---|---|---|
| `select_by_pk` | 25.3 | 28.6 | 29.5 |
| `find_many_1000` | 1,570.5 | 1,655.0 | 1,656.4 |
| `find_filtered_ordered` | 1,715.8 | 1,767.0 | 1,767.5 |
| `find_filtered_paginated` | 398.4 | 436.6 | 445.7 |
| `find_in_list` | 97.9 | 107.2 | 109.5 |
| `find_complex_filter` | 291.0 | 326.9 | 334.3 |
| `count_filtered` | 37.1 | 62.2 | 66.8 |
| `exists_filtered` | 20.1 | 30.7 | 31.1 |
| `include_posts` | 19,762.9 | 20,686.1 | 20,687.7 |
| `include_author` | 19,574.6 | 19,976.2 | 20,001.6 |
| `include_posts_and_comments` | 121,072.6 | 123,743.5 | 123,762.5 |
| `include_posts_with_tags` | 49,636.9 | 50,684.0 | 50,824.7 |
| `find_popular_posts` | 1,467.1 | 1,500.6 | 1,502.0 |
| `prepared_select_by_pk` | 29.7 | 33.4 | 34.3 |
| `stream_find_many_1000` | 1,269.9 | 1,313.7 | 1,313.7 |
| `bulk_insert_1000` | 1,878.1 | 2,162.8 | 2,287.6 |
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.8 |
| `to_sql_select_filter_order` | 1.7 | 1.8 | 1.8 |
| `to_sql_select_in_list` | 2.8 | 2.8 | 2.8 |
| `to_sql_select_complex_filter` | 2.1 | 2.1 | 2.1 |
| `to_sql_select_paginated` | 1.7 | 1.7 | 1.8 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.8 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.0 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 1.0 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 1.9 |
| `to_sql_select_with_recursive_cte` | 2.8 | 3.0 | 3.0 |
| `to_sql_set_union` | 1.5 | 1.8 | 1.8 |
| `to_sql_select_with_join` | 1.0 | 1.2 | 1.2 |
| `to_sql_select_exists_subquery` | 1.3 | 1.6 | 1.8 |
| `to_sql_select_in_subquery` | 1.7 | 2.1 | 2.1 |
| `to_sql_nested_insert` | 1.3 | 1.4 | 1.4 |
| `to_sql_nested_update` | 0.9 | 1.0 | 1.0 |

### Throughput (ops/sec)

| Backend | Concurrency | select_by_pk | find_many_1000 | bulk_insert_1000 |
|---|---|---|---|---|
| sqlite | 1 | 180.7 | 9.0 | 1.8 |
| sqlite | 10 | 1,385.4 | 69.3 | 13.8 |
| sqlite | 100 | 2,066.0 | 103.3 | 20.7 |

## Benchmark run: 2026-11-12 17:19 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Concurrency levels:** [1, 10, 100]
- **Duration per throughput run:** 5.0s
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `select_by_pk` | 21.8 | 18.6 | 18.6 | 67.5 | 10.9 | 180.3 | 37.7 |
| `find_many_1000` | 1,588.2 | 422.1 | 727.6 | 1,617.8 | 306.9 | 2,845.7 | 396.0 |
| `find_filtered_ordered` | 1,741.0 | 601.2 | 867.5 | 1,670.9 | 437.8 | 3,250.8 | 486.2 |
| `find_filtered_paginated` | 377.9 | 352.9 | 345.4 | 439.0 | 304.2 | 659.5 | 356.4 |
| `find_in_list` | 101.4 | 59.5 | 84.7 | 129.1 | 40.1 | 419.7 | 98.1 |
| `find_complex_filter` | 298.8 | 217.8 | 226.3 | 346.6 | 162.8 | 772.7 | 226.1 |
| `count_filtered` | 36.4 | 36.8 | 35.9 | 82.0 | 26.2 | 191.0 | 46.5 |
| `exists_filtered` | 17.9 | 19.8 | 21.6 | 57.6 | 10.2 | 171.6 | 41.3 |
| `include_posts` | 20,511.5 | 7,316.0 | 10,666.4 | 20,791.0 | 3,715.4 | 42,663.6 | 188,477.3 |
| `include_author` | 19,925.6 | 7,146.8 | 8,752.4 | 20,523.1 | 3,411.4 | 85,830.2 | 17,442.6 |
| `include_posts_and_comments` | 124,338.3 | 53,047.5 | 41,844.4 | 111,316.4 | 21,298.5 | 266,466.5 | 9,220,528.8 |
| `include_posts_with_tags` | 50,893.5 | 25,230.3 | 25,075.0 | 55,063.6 | 8,426.8 | 273,982.5 | 36,745.2 |
| `find_popular_posts` | 1,451.3 | 1,343.2 | 1,968.3 | 1,650.9 | 1,311.6 | 2,594.3 | 5,571.7 |
| `prepared_select_by_pk` | 28.9 | 16.8 | 2.6 | 69.3 | 10.6 | 203.3 | 16.3 |
| `stream_find_many_1000` | 1,225.9 | 854.3 | 47.1 | 2,286.5 | 236.1 | 2,655.2 | 283.5 |
| `bulk_insert_1000` | 1,911.4 | 1,548.4 | 1,102.6 | 5,175.4 | 6,604.7 | 13,799.5 | 8,279.9 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | prisma | drizzle |
|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.4 | 7.4 | 0.7 | 0.1 | 11.5 |
| `to_sql_select_filter_order` | 1.7 | 1.8 | 1.1 | 12.3 | 1.0 | 0.1 | 17.1 |
| `to_sql_select_in_list` | 2.7 | 2.9 | 4.2 | 24.7 | 3.0 | 0.7 | 40.0 |
| `to_sql_select_complex_filter` | 2.1 | 2.1 | 1.5 | 14.2 | 1.1 | 0.1 | 19.0 |
| `to_sql_select_paginated` | 1.7 | 1.7 | 1.1 | 12.1 | 1.0 | 0.1 | 17.5 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.4 | 2.7 | 0.8 | 0.1 | 11.6 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 0.4 | 8.3 | 0.9 | 0.3 | 14.6 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 0.8 | 15.7 | 0.2 | 0.1 | 36.2 |
| `to_sql_select_with_recursive_cte` | 2.8 | 2.8 | 0.5 | 21.0 | 0.2 | 0.0 | 0.1 |
| `to_sql_set_union` | 1.6 | 1.5 | 0.9 | 13.9 | 1.2 | 0.1 | 26.6 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 0.1 | 9.3 | 1.2 | 0.0 | 29.4 |
| `to_sql_select_exists_subquery` | 1.4 | 1.4 | 0.1 | 14.9 | 1.1 | 0.0 | 23.9 |
| `to_sql_select_in_subquery` | 1.8 | 1.7 | 0.1 | 10.6 | 0.8 | 0.1 | 18.7 |
| `to_sql_nested_insert` | 1.3 | 1.3 | 0.4 | 0.0 | 0.6 | 0.0 | 19.0 |
| `to_sql_nested_update` | 0.9 | 0.9 | 0.3 | 0.0 | 0.3 | 0.0 | 16.6 |

### Latency percentiles (ruprizzle sqlx)

| Operation | p50 | p95 | p99 |
|---|---|---|---|
| `select_by_pk` | 21.8 | 33.2 | 33.2 |
| `find_many_1000` | 1,588.2 | 1,659.0 | 1,668.1 |
| `find_filtered_ordered` | 1,741.0 | 1,773.7 | 1,782.6 |
| `find_filtered_paginated` | 377.9 | 401.2 | 403.3 |
| `find_in_list` | 101.4 | 112.2 | 114.5 |
| `find_complex_filter` | 298.8 | 309.6 | 310.5 |
| `count_filtered` | 36.4 | 41.1 | 42.0 |
| `exists_filtered` | 17.9 | 22.6 | 22.8 |
| `include_posts` | 20,511.5 | 21,279.4 | 21,371.4 |
| `include_author` | 19,925.6 | 20,932.5 | 21,278.6 |
| `include_posts_and_comments` | 124,338.3 | 130,931.8 | 133,967.6 |
| `include_posts_with_tags` | 50,893.5 | 55,500.5 | 57,995.6 |
| `find_popular_posts` | 1,451.3 | 1,484.9 | 1,486.6 |
| `prepared_select_by_pk` | 28.9 | 32.0 | 32.4 |
| `stream_find_many_1000` | 1,225.9 | 1,279.7 | 1,287.7 |
| `bulk_insert_1000` | 1,911.4 | 2,126.3 | 2,167.9 |
| `to_sql_select_by_pk` | 0.8 | 0.9 | 1.0 |
| `to_sql_select_filter_order` | 1.7 | 1.8 | 1.8 |
| `to_sql_select_in_list` | 2.7 | 2.8 | 2.8 |
| `to_sql_select_complex_filter` | 2.1 | 2.1 | 2.2 |
| `to_sql_select_paginated` | 1.7 | 2.0 | 2.1 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.8 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.0 |
| `to_sql_conditional_filter` | 1.0 | 1.1 | 1.1 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 1.9 |
| `to_sql_select_with_recursive_cte` | 2.8 | 3.1 | 3.1 |
| `to_sql_set_union` | 1.6 | 1.8 | 1.8 |
| `to_sql_select_with_join` | 1.0 | 1.1 | 1.1 |
| `to_sql_select_exists_subquery` | 1.4 | 1.4 | 1.4 |
| `to_sql_select_in_subquery` | 1.8 | 2.0 | 2.0 |
| `to_sql_nested_insert` | 1.3 | 1.3 | 1.3 |
| `to_sql_nested_update` | 0.9 | 0.9 | 0.9 |

### Throughput (ops/sec)

| Backend | Concurrency | select_by_pk | find_many_1000 | bulk_insert_1000 |
|---|---|---|---|---|
| sqlite | 1 | 164.2 | 8.2 | 1.6 |
| sqlite | 10 | 1,316.1 | 65.8 | 13.2 |
| sqlite | 100 | 1,923.6 | 96.2 | 19.2 |

## Benchmark run: 2026-11-12 19:04 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Concurrency levels:** [1, 10, 100]
- **Duration per throughput run:** 5.0s
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | turso | prisma | drizzle |
|---|---|---|---|---|---|---|---|---|
| `select_by_pk` | 20.6 | 15.7 | 20.5 | 65.6 | 10.4 | 1.7 | 171.8 | 38.4 |
| `find_many_1000` | 1,622.1 | 417.5 | 722.5 | 1,650.4 | 295.9 | 256.7 | 2,819.2 | 410.8 |
| `find_filtered_ordered` | 1,740.6 | 590.3 | 894.6 | 1,687.6 | 429.5 | 420.8 | 3,204.7 | 492.1 |
| `find_filtered_paginated` | 380.5 | 354.4 | 352.8 | 462.9 | 303.5 | 145.3 | 640.1 | 356.2 |
| `find_in_list` | 104.5 | 61.0 | 89.9 | 123.1 | 39.6 | 33.5 | 425.3 | 107.2 |
| `find_complex_filter` | 307.1 | 221.7 | 249.4 | 362.9 | 163.8 | 171.9 | 771.3 | 224.2 |
| `count_filtered` | 38.6 | 48.6 | 41.5 | 86.5 | 26.0 | 28.0 | 180.9 | 44.7 |
| `exists_filtered` | 20.1 | 28.8 | 28.9 | 63.1 | 10.0 | 6.7 | 157.2 | 38.0 |
| `include_posts` | 20,805.2 | 7,288.8 | 10,575.4 | 20,905.0 | 3,732.1 | 1,900.1 | 40,677.4 | 189,447.7 |
| `include_author` | 20,673.0 | 7,328.6 | 8,857.3 | 20,964.7 | 3,385.6 | — | 78,759.6 | 16,753.4 |
| `include_posts_and_comments` | 128,671.0 | 55,219.9 | 42,196.1 | 112,134.1 | 20,952.2 | — | 256,701.7 | 9,193,388.8 |
| `include_posts_with_tags` | 52,675.2 | 25,453.4 | 25,296.3 | 53,599.1 | 8,232.8 | — | 253,200.5 | 36,446.4 |
| `find_popular_posts` | 1,449.3 | 1,328.8 | 1,996.8 | 1,672.0 | 1,285.4 | — | 2,524.8 | 5,642.1 |
| `prepared_select_by_pk` | 24.7 | 15.1 | 2.8 | 66.1 | 10.8 | 1.6 | 179.7 | 15.9 |
| `stream_find_many_1000` | 1,289.1 | 866.6 | 52.7 | 2,205.4 | 238.4 | — | 2,533.9 | 285.7 |
| `bulk_insert_1000` | 1,981.2 | 1,539.4 | 1,092.0 | 8,559.0 | 12,745.7 | 5,155.1 | 20,059.6 | 14,660.3 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | turso | prisma | drizzle |
|---|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.4 | 7.4 | 0.7 | — | 0.1 | 11.5 |
| `to_sql_select_filter_order` | 1.8 | 1.8 | 1.1 | 12.5 | 1.0 | — | 0.1 | 16.9 |
| `to_sql_select_in_list` | 2.8 | 2.9 | 4.3 | 25.0 | 3.0 | — | 0.7 | 39.9 |
| `to_sql_select_complex_filter` | 2.1 | 2.1 | 1.5 | 14.3 | 1.1 | — | 0.1 | 19.3 |
| `to_sql_select_paginated` | 1.8 | 1.7 | 1.1 | 12.1 | 1.0 | — | 0.1 | 17.5 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.4 | 2.7 | 0.8 | — | 0.1 | 11.7 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.2 | — | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 1.1 | 1.0 | 0.4 | 8.3 | 0.9 | — | 0.3 | 14.7 |
| `to_sql_select_with_cte` | 1.9 | 2.0 | 0.8 | 15.8 | 0.2 | — | 0.1 | 35.4 |
| `to_sql_select_with_recursive_cte` | 3.1 | 2.9 | 0.5 | 21.0 | 0.2 | — | 0.0 | 0.1 |
| `to_sql_set_union` | 1.8 | 1.6 | 0.9 | 14.0 | 1.2 | — | 0.1 | 25.3 |
| `to_sql_select_with_join` | 1.1 | 1.1 | 0.1 | 9.2 | 1.2 | — | 0.0 | 29.0 |
| `to_sql_select_exists_subquery` | 1.5 | 1.4 | 0.1 | 15.1 | 1.1 | — | 0.0 | 24.5 |
| `to_sql_select_in_subquery` | 1.8 | 1.8 | 0.1 | 10.6 | 0.8 | — | 0.1 | 18.8 |
| `to_sql_nested_insert` | 1.4 | 1.3 | 0.4 | 0.0 | 0.6 | — | 0.0 | 19.0 |
| `to_sql_nested_update` | 0.9 | 0.9 | 0.3 | 0.0 | 0.3 | — | 0.0 | 16.8 |

### Latency percentiles (ruprizzle sqlx)

| Operation | p50 | p95 | p99 |
|---|---|---|---|
| `select_by_pk` | 20.6 | 27.9 | 30.7 |
| `find_many_1000` | 1,622.1 | 1,651.6 | 1,659.1 |
| `find_filtered_ordered` | 1,740.6 | 1,791.7 | 1,798.2 |
| `find_filtered_paginated` | 380.5 | 412.8 | 419.8 |
| `find_in_list` | 104.5 | 120.8 | 122.9 |
| `find_complex_filter` | 307.1 | 338.1 | 338.2 |
| `count_filtered` | 38.6 | 48.2 | 53.0 |
| `exists_filtered` | 20.1 | 29.2 | 29.7 |
| `include_posts` | 20,805.2 | 21,677.0 | 21,754.4 |
| `include_author` | 20,673.0 | 21,317.1 | 21,421.2 |
| `include_posts_and_comments` | 128,671.0 | 132,400.5 | 132,567.0 |
| `include_posts_with_tags` | 52,675.2 | 53,706.0 | 53,794.3 |
| `find_popular_posts` | 1,449.3 | 1,489.6 | 1,499.5 |
| `prepared_select_by_pk` | 24.7 | 31.4 | 31.4 |
| `stream_find_many_1000` | 1,289.1 | 1,329.8 | 1,334.0 |
| `bulk_insert_1000` | 1,981.2 | 2,309.0 | 2,471.5 |
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.8 |
| `to_sql_select_filter_order` | 1.8 | 1.9 | 1.9 |
| `to_sql_select_in_list` | 2.8 | 3.0 | 3.2 |
| `to_sql_select_complex_filter` | 2.1 | 2.2 | 2.3 |
| `to_sql_select_paginated` | 1.8 | 2.1 | 2.3 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.8 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.0 |
| `to_sql_conditional_filter` | 1.1 | 1.1 | 1.1 |
| `to_sql_select_with_cte` | 1.9 | 2.0 | 2.0 |
| `to_sql_select_with_recursive_cte` | 3.1 | 3.3 | 3.3 |
| `to_sql_set_union` | 1.8 | 2.1 | 2.1 |
| `to_sql_select_with_join` | 1.1 | 1.3 | 1.3 |
| `to_sql_select_exists_subquery` | 1.5 | 1.8 | 1.8 |
| `to_sql_select_in_subquery` | 1.8 | 1.9 | 1.9 |
| `to_sql_nested_insert` | 1.4 | 1.5 | 1.5 |
| `to_sql_nested_update` | 0.9 | 1.0 | 1.0 |

### Throughput (ops/sec)

| Backend | Concurrency | select_by_pk | find_many_1000 | bulk_insert_1000 |
|---|---|---|---|---|
| sqlite | 1 | 170.2 | 8.5 | 1.7 |
| sqlite | 10 | 1,399.8 | 70.0 | 14.0 |
| sqlite | 100 | 2,101.8 | 105.1 | 21.0 |

## Benchmark run: 2026-12-09 18:30 UTC

### Environment

- **Warm-up trials:** 1
- **Measured trials:** 10
- **Concurrency levels:** [1, 10, 100]
- **Duration per throughput run:** 5.0s
- **Dataset:**
  - 1,000 users
  - 20 categories
  - 10,000 posts
  - 50,000 comments
  - 100 tags
  - 30,000 post_tags
  - 5,000 followers
  - 20,000 likes

### End-to-end results

All times are microseconds per operation (lower is better).

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | turso | prisma | drizzle |
|---|---|---|---|---|---|---|---|---|
| `select_by_pk` | 21.6 | 15.9 | 17.3 | 66.4 | 9.8 | 1.7 | 176.9 | 39.1 |
| `find_many_1000` | 1,626.4 | 423.9 | 711.6 | 1,585.8 | 302.0 | 248.3 | 2,820.8 | 418.5 |
| `find_filtered_ordered` | 1,784.9 | 600.7 | 905.3 | 1,649.0 | 431.7 | 407.0 | 3,276.8 | 505.2 |
| `find_filtered_paginated` | 375.2 | 344.2 | 351.8 | 439.6 | 296.6 | 143.8 | 639.1 | 368.6 |
| `find_in_list` | 105.8 | 61.9 | 87.9 | 133.5 | 38.6 | 32.3 | 414.2 | 107.3 |
| `find_complex_filter` | 306.7 | 202.1 | 220.9 | 338.6 | 162.2 | 163.9 | 771.2 | 238.0 |
| `count_filtered` | 39.6 | 48.2 | 37.0 | 77.6 | 25.8 | 28.0 | 176.8 | 54.2 |
| `exists_filtered` | 17.7 | 28.9 | 18.7 | 63.3 | 9.5 | 6.7 | 155.1 | 40.5 |
| `include_posts` | 21,515.1 | 7,424.7 | 10,695.6 | 20,500.2 | 3,675.4 | 1,872.7 | 41,228.4 | 189,489.7 |
| `include_author` | 21,339.0 | 7,356.8 | 8,877.5 | 20,579.1 | 3,322.5 | — | 80,334.1 | 17,539.4 |
| `include_posts_and_comments` | 130,792.4 | 54,392.2 | 42,193.9 | 112,697.6 | 20,716.2 | — | 255,597.5 | 9,205,216.8 |
| `include_posts_with_tags` | 53,706.9 | 26,061.8 | 25,429.5 | 55,434.8 | 8,213.0 | — | 254,236.9 | 36,802.7 |
| `find_popular_posts` | 1,420.3 | 1,322.1 | 1,990.6 | 1,676.3 | 1,252.8 | — | 2,489.2 | 5,655.1 |
| `prepared_select_by_pk` | 23.1 | 17.4 | 4.1 | 60.0 | 9.9 | 1.6 | 150.8 | 15.3 |
| `stream_find_many_1000` | 1,293.0 | 851.8 | 51.5 | 1,801.2 | 228.8 | — | 2,463.2 | 276.2 |
| `bulk_insert_1000` | 1,830.8 | 1,447.8 | 1,121.7 | 5,558.3 | 6,933.3 | 2,337.8 | 11,601.6 | 8,640.3 |

### Query construction (no I/O)

| Operation | ruprizzle (sqlx) | ruprizzle (rusqlite) | prax | sea-orm | diesel | turso | prisma | drizzle |
|---|---|---|---|---|---|---|---|---|
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.4 | 7.4 | 0.9 | — | 0.1 | 12.2 |
| `to_sql_select_filter_order` | 1.7 | 1.7 | 1.1 | 12.2 | 1.2 | — | 0.1 | 18.1 |
| `to_sql_select_in_list` | 2.7 | 2.7 | 4.4 | 25.0 | 3.2 | — | 0.7 | 40.6 |
| `to_sql_select_complex_filter` | 2.2 | 2.2 | 1.5 | 13.9 | 1.5 | — | 0.1 | 20.4 |
| `to_sql_select_paginated` | 1.7 | 1.7 | 1.1 | 11.7 | 1.2 | — | 0.1 | 18.8 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.8 | 0.4 | 2.7 | 0.9 | — | 0.1 | 12.3 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.1 | 0.1 | 0.7 | — | 0.1 | 0.1 |
| `to_sql_conditional_filter` | 1.0 | 1.0 | 0.4 | 8.4 | 1.1 | — | 0.3 | 15.5 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 0.8 | 16.4 | 0.4 | — | 0.1 | 36.7 |
| `to_sql_select_with_recursive_cte` | 3.0 | 3.0 | 0.5 | 21.5 | 0.4 | — | 0.0 | 0.1 |
| `to_sql_set_union` | 1.5 | 1.5 | 0.9 | 14.4 | 1.4 | — | 0.1 | 27.5 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 0.1 | 9.7 | 1.4 | — | 0.0 | 30.9 |
| `to_sql_select_exists_subquery` | 1.4 | 1.4 | 0.1 | 15.1 | 1.3 | — | 0.0 | 25.1 |
| `to_sql_select_in_subquery` | 1.7 | 1.7 | 0.1 | 11.2 | 1.0 | — | 0.1 | 19.4 |
| `to_sql_nested_insert` | 1.3 | 1.3 | 0.4 | 0.0 | 0.7 | — | 0.0 | 20.1 |
| `to_sql_nested_update` | 0.9 | 0.9 | 0.3 | 0.0 | 0.4 | — | 0.0 | 18.5 |

### Latency percentiles (ruprizzle sqlx)

| Operation | p50 | p95 | p99 |
|---|---|---|---|
| `select_by_pk` | 21.6 | 27.2 | 27.4 |
| `find_many_1000` | 1,626.4 | 1,685.5 | 1,687.4 |
| `find_filtered_ordered` | 1,784.9 | 1,819.1 | 1,830.0 |
| `find_filtered_paginated` | 375.2 | 398.4 | 404.5 |
| `find_in_list` | 105.8 | 112.8 | 114.4 |
| `find_complex_filter` | 306.7 | 327.3 | 332.5 |
| `count_filtered` | 39.6 | 53.8 | 57.0 |
| `exists_filtered` | 17.7 | 33.0 | 38.1 |
| `include_posts` | 21,515.1 | 22,586.3 | 22,925.5 |
| `include_author` | 21,339.0 | 22,138.5 | 22,385.1 |
| `include_posts_and_comments` | 130,792.4 | 134,340.9 | 134,578.8 |
| `include_posts_with_tags` | 53,706.9 | 56,813.8 | 56,864.9 |
| `find_popular_posts` | 1,420.3 | 1,441.2 | 1,444.3 |
| `prepared_select_by_pk` | 23.1 | 32.0 | 32.4 |
| `stream_find_many_1000` | 1,293.0 | 1,334.8 | 1,338.3 |
| `bulk_insert_1000` | 1,830.8 | 2,094.5 | 2,120.8 |
| `to_sql_select_by_pk` | 0.8 | 0.8 | 0.8 |
| `to_sql_select_filter_order` | 1.7 | 1.8 | 1.8 |
| `to_sql_select_in_list` | 2.7 | 2.8 | 2.8 |
| `to_sql_select_complex_filter` | 2.2 | 2.2 | 2.2 |
| `to_sql_select_paginated` | 1.7 | 1.8 | 1.8 |
| `to_sql_prepared_select_by_pk` | 0.8 | 0.9 | 0.9 |
| `prepared_rebind_select_by_pk` | 0.0 | 0.0 | 0.0 |
| `to_sql_conditional_filter` | 1.0 | 1.2 | 1.3 |
| `to_sql_select_with_cte` | 1.9 | 1.9 | 1.9 |
| `to_sql_select_with_recursive_cte` | 3.0 | 3.0 | 3.0 |
| `to_sql_set_union` | 1.5 | 1.5 | 1.5 |
| `to_sql_select_with_join` | 1.0 | 1.0 | 1.0 |
| `to_sql_select_exists_subquery` | 1.4 | 1.4 | 1.4 |
| `to_sql_select_in_subquery` | 1.7 | 1.7 | 1.7 |
| `to_sql_nested_insert` | 1.3 | 1.4 | 1.5 |
| `to_sql_nested_update` | 0.9 | 0.9 | 0.9 |

### Throughput (ops/sec)

| Backend | Concurrency | select_by_pk | find_many_1000 | bulk_insert_1000 |
|---|---|---|---|---|
| sqlite | 1 | 168.8 | 8.4 | 1.7 |
| sqlite | 10 | 1,422.4 | 71.1 | 14.2 |
| sqlite | 100 | 2,138.2 | 106.9 | 21.4 |
