//! Codegen benchmark.
//!
//! Parses a 50-model schema and runs `generate_all` for Postgres. The target is
//! under one second for this step; the benchmark prints the time so the number
//! can be recorded in release notes even if it is not yet a CI gate.

use criterion::{Criterion, criterion_group, criterion_main};
use ruprizzle_codegen::{TypedSqlFile, generate_all, generate_typed_sql_mod};
use ruprizzle_parser::parse;

fn fifty_model_schema() -> String {
    let mut s = String::from(
        r#"datasource db {
  provider = "postgres"
  url      = env("DATABASE_URL")
}

generator client {
  output      = "src/db"
  module_name = "db"
}

"#,
    );
    for i in 1..=50 {
        s.push_str(&format!(
            "model M{i} {{\n  id Uuid @id @default(uuid7())\n  name String?\n}}\n\n"
        ));
    }
    s
}

fn fifty_models_and_views_schema() -> String {
    let mut s = String::from(
        r#"datasource db {
  provider = "postgres"
  url      = env("DATABASE_URL")
}

generator client {
  output      = "src/db"
  module_name = "db"
}

"#,
    );
    for i in 1..=40 {
        s.push_str(&format!(
            "model M{i} {{\n  id Uuid @id @default(uuid7())\n  secret String @omit\n}}\n\n"
        ));
    }
    for i in 1..=5 {
        s.push_str(&format!("view V{i} {{\n  id Uuid\n  name String?\n}}\n\n"));
    }
    for i in 1..=5 {
        s.push_str(&format!(
            "materialized_view Mv{i} {{\n  day String\n  total Int\n}}\n\n"
        ));
    }
    s
}

fn ten_typed_sql_files() -> Vec<TypedSqlFile> {
    (1..=10)
        .map(|i| TypedSqlFile {
            name: format!("query_{i}"),
            sql: "-- @param id: BigInt\n-- @param active: Boolean\n-- @returns id: BigInt, email: String\nSELECT id, email FROM users WHERE id >= :id AND active = :active".to_owned(),
        })
        .collect()
}

fn codegen(c: &mut Criterion) {
    let src = fifty_model_schema();

    c.bench_function("generate_50_models_postgres", |b| {
        b.iter(|| {
            let schema = parse("schema.ruprizzle", &src).unwrap();
            let files = generate_all(&schema);
            assert!(files.len() >= 50, "expected at least one file per model");
        })
    });

    let mixed_src = fifty_models_and_views_schema();
    c.bench_function("generate_40_models_10_views_omit_postgres", |b| {
        b.iter(|| {
            let schema = parse("schema.ruprizzle", &mixed_src).unwrap();
            let files = generate_all(&schema);
            assert!(
                files.len() >= 50,
                "expected at least one file per model/view"
            );
        })
    });

    let sql_files = ten_typed_sql_files();
    c.bench_function("generate_typed_sql_10_queries", |b| {
        b.iter(|| {
            let src = generate_typed_sql_mod(&sql_files).unwrap();
            assert!(!src.is_empty());
        })
    });
}

criterion_group! {
    name = benches;
    config = Criterion::default().sample_size(10);
    targets = codegen
}
criterion_main!(benches);
