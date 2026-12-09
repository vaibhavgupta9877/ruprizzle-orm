use ruprizzle_codegen::{TypedSqlFile, generate_typed_sql_mod, parse_typed_sql};

#[test]
fn parses_and_generates_typed_sql_with_named_params_and_returns() {
    let file = TypedSqlFile {
        name: "active_users_by_role".to_owned(),
        sql: r#"
-- @param role: String
-- @param min_id: BigInt
-- @returns id: BigInt, email: String
SELECT id, email FROM users WHERE role = :role AND id >= :min_id AND status != ':ignored'
"#
        .to_owned(),
    };

    let parsed = parse_typed_sql(&file).expect("parse typed sql");
    assert_eq!(parsed.name, "active_users_by_role");
    assert_eq!(parsed.params.len(), 2);
    assert_eq!(parsed.params[0].name, "role");
    assert_eq!(parsed.params[0].ty, "String");
    assert_eq!(parsed.params[1].name, "min_id");
    assert_eq!(parsed.params[1].ty, "i64");
    assert_eq!(parsed.returns.len(), 2);

    let generated = generate_typed_sql_mod(&[file]).expect("generate sql mod");
    assert!(generated.contains("pub struct ActiveUsersByRoleRow"));
    assert!(generated.contains("pub async fn active_users_by_role"));
    assert!(generated.contains("pub fn active_users_by_role_sql"));
    assert!(generated.contains("':ignored'"));
}

#[test]
fn generates_execute_only_function_when_returns_omitted() {
    let file = TypedSqlFile {
        name: "purge_stale_sessions".to_owned(),
        sql: "-- @param cutoff: DateTime\nDELETE FROM sessions WHERE expires_at < :cutoff"
            .to_owned(),
    };

    let generated = generate_typed_sql_mod(&[file]).expect("generate execute sql");
    assert!(generated.contains("pub async fn purge_stale_sessions"));
    assert!(generated.contains("Result<u64, Error>"));
}
