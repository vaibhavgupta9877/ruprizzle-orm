use ruprizzle_codegen::generate_all;
use ruprizzle_core::ir::ModelKind;
use ruprizzle_parser::parse;

#[test]
fn parses_and_generates_read_only_views_and_materialized_views() {
    let src = r#"
datasource db {
  provider = "postgres"
  url      = env("DATABASE_URL")
}

model User {
  id    Int    @id @default(autoincrement())
  email String
}

view ActiveUser {
  id    Int
  email String
}

materialized_view DailyStats {
  day   String
  total Int
}
"#;

    let schema = parse("schema.ruprizzle", src).expect("schema parsed");

    let active = schema.model("ActiveUser").expect("ActiveUser view");
    assert_eq!(active.kind, ModelKind::View);
    assert!(active.is_view());

    let stats = schema.model("DailyStats").expect("DailyStats matview");
    assert_eq!(stats.kind, ModelKind::MaterializedView);
    assert!(stats.is_view());

    let files = generate_all(&schema);
    let active_rs = files.get("active_user.rs").expect("active_user.rs");
    assert!(active_rs.contains("pub struct ActiveUser"));
    assert!(active_rs.contains("pub fn find_many"));
    assert!(!active_rs.contains("pub struct ActiveUserInsert"));
    assert!(!active_rs.contains("pub fn create"));

    let stats_rs = files.get("daily_stats.rs").expect("daily_stats.rs");
    assert!(stats_rs.contains("pub async fn refresh"));
    assert!(stats_rs.contains("REFRESH MATERIALIZED VIEW"));

    let mod_rs = files.get("mod.rs").expect("mod.rs");
    assert!(!mod_rs.contains("ActiveUserInsert"));
    assert!(mod_rs.contains("ActiveUserRepo"));
}
