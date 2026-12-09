use ruprizzle::sqlx::Row as _;
use ruprizzle::{
    Column, Executor, Join2, JoinSide, LeftJoin2, Model, OffsetRow, Pool, SelectQuery, Value,
    connect,
};
use ruprizzle_dialect::PostgresDialect;

#[derive(Debug, Clone, PartialEq)]
struct Team {
    id: i64,
    name: String,
}

impl Team {
    const ID: Column<Self, i64> = Column::new("teams", "id");
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::any::AnyRow> for Team {
    fn from_row(row: &'r ruprizzle::sqlx::any::AnyRow) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            name: row.try_get(1)?,
        })
    }
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::postgres::PgRow> for Team {
    fn from_row(row: &'r ruprizzle::sqlx::postgres::PgRow) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            name: row.try_get(1)?,
        })
    }
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::sqlite::SqliteRow> for Team {
    fn from_row(
        row: &'r ruprizzle::sqlx::sqlite::SqliteRow,
    ) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            name: row.try_get(1)?,
        })
    }
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::mysql::MySqlRow> for Team {
    fn from_row(row: &'r ruprizzle::sqlx::mysql::MySqlRow) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            name: row.try_get(1)?,
        })
    }
}

#[cfg(feature = "sqlite-rusqlite")]
impl ruprizzle::rusqlite::FromRusqliteRow for Team {
    fn from_rusqlite_row(row: &ruprizzle::rusqlite::RusqliteRow) -> Result<Self, ruprizzle::Error> {
        Ok(Self {
            id: ruprizzle::rusqlite::get(row, 0)?,
            name: ruprizzle::rusqlite::get_text(row, 1)?,
        })
    }
}

#[cfg(feature = "sqlite-rusqlite")]
impl ruprizzle::rusqlite::FromOwnedRow for Team {
    fn from_owned_row(row: &ruprizzle::rusqlite::Row) -> Result<Self, ruprizzle::Error> {
        Ok(Self {
            id: ruprizzle::rusqlite::Row::get(row, 0)?,
            name: ruprizzle::rusqlite::Row::get(row, 1)?,
        })
    }
}

#[cfg(feature = "postgres-tokio-postgres")]
impl ruprizzle::tokio_postgres::FromTokioPostgresRow for Team {
    fn from_tokio_postgres_row(
        row: &ruprizzle::tokio_postgres::Row,
    ) -> Result<Self, ruprizzle::Error> {
        Ok(Self {
            id: row.try_get(0).map_err(ruprizzle::Error::TokioPostgres)?,
            name: row.try_get(1).map_err(ruprizzle::Error::TokioPostgres)?,
        })
    }
}

impl<R: ruprizzle::sqlx::Row> JoinSide<R> for Team
where
    usize: ruprizzle::sqlx::ColumnIndex<R>,
    i64: for<'r> ruprizzle::sqlx::Decode<'r, R::Database> + ruprizzle::sqlx::Type<R::Database>,
    String: for<'r> ruprizzle::sqlx::Decode<'r, R::Database> + ruprizzle::sqlx::Type<R::Database>,
{
    fn from_offset_row<'r>(row: &OffsetRow<'r, R>) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.as_raw().try_get(row.offset())?,
            name: row.as_raw().try_get(row.offset() + 1)?,
        })
    }
}

impl Model for Team {
    const TABLE: &'static str = "teams";
    const COLUMNS: &'static [&'static str] = &["id", "name"];
}

#[derive(Debug, Clone, PartialEq)]
struct Role {
    id: i64,
    label: String,
}

impl Role {
    const LABEL: Column<Self, String> = Column::new("roles", "label");
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::any::AnyRow> for Role {
    fn from_row(row: &'r ruprizzle::sqlx::any::AnyRow) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            label: row.try_get(1)?,
        })
    }
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::postgres::PgRow> for Role {
    fn from_row(row: &'r ruprizzle::sqlx::postgres::PgRow) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            label: row.try_get(1)?,
        })
    }
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::sqlite::SqliteRow> for Role {
    fn from_row(
        row: &'r ruprizzle::sqlx::sqlite::SqliteRow,
    ) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            label: row.try_get(1)?,
        })
    }
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::mysql::MySqlRow> for Role {
    fn from_row(row: &'r ruprizzle::sqlx::mysql::MySqlRow) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            label: row.try_get(1)?,
        })
    }
}

#[cfg(feature = "sqlite-rusqlite")]
impl ruprizzle::rusqlite::FromRusqliteRow for Role {
    fn from_rusqlite_row(row: &ruprizzle::rusqlite::RusqliteRow) -> Result<Self, ruprizzle::Error> {
        Ok(Self {
            id: ruprizzle::rusqlite::get(row, 0)?,
            label: ruprizzle::rusqlite::get_text(row, 1)?,
        })
    }
}

#[cfg(feature = "sqlite-rusqlite")]
impl ruprizzle::rusqlite::FromOwnedRow for Role {
    fn from_owned_row(row: &ruprizzle::rusqlite::Row) -> Result<Self, ruprizzle::Error> {
        Ok(Self {
            id: ruprizzle::rusqlite::Row::get(row, 0)?,
            label: ruprizzle::rusqlite::Row::get(row, 1)?,
        })
    }
}

#[cfg(feature = "postgres-tokio-postgres")]
impl ruprizzle::tokio_postgres::FromTokioPostgresRow for Role {
    fn from_tokio_postgres_row(
        row: &ruprizzle::tokio_postgres::Row,
    ) -> Result<Self, ruprizzle::Error> {
        Ok(Self {
            id: row.try_get(0).map_err(ruprizzle::Error::TokioPostgres)?,
            label: row.try_get(1).map_err(ruprizzle::Error::TokioPostgres)?,
        })
    }
}

impl<R: ruprizzle::sqlx::Row> JoinSide<R> for Role
where
    usize: ruprizzle::sqlx::ColumnIndex<R>,
    i64: for<'r> ruprizzle::sqlx::Decode<'r, R::Database> + ruprizzle::sqlx::Type<R::Database>,
    String: for<'r> ruprizzle::sqlx::Decode<'r, R::Database> + ruprizzle::sqlx::Type<R::Database>,
{
    fn from_offset_row<'r>(row: &OffsetRow<'r, R>) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.as_raw().try_get(row.offset())?,
            label: row.as_raw().try_get(row.offset() + 1)?,
        })
    }
}

impl Model for Role {
    const TABLE: &'static str = "roles";
    const COLUMNS: &'static [&'static str] = &["id", "label"];
}

#[tokio::test]
async fn cross_join_round_trip_sqlite() {
    let pool: Pool = connect("sqlite::memory:").await.expect("connect");
    pool.execute_raw(
        "CREATE TABLE teams (id INTEGER PRIMARY KEY, name TEXT NOT NULL)".into(),
        Vec::new(),
    )
    .await
    .expect("create teams");
    pool.execute_raw(
        "CREATE TABLE roles (id INTEGER PRIMARY KEY, label TEXT NOT NULL)".into(),
        Vec::new(),
    )
    .await
    .expect("create roles");
    pool.execute_raw(
        "INSERT INTO teams (id, name) VALUES (1, 'Alpha'), (2, 'Beta')".into(),
        Vec::new(),
    )
    .await
    .expect("insert teams");
    pool.execute_raw(
        "INSERT INTO roles (id, label) VALUES (1, 'Admin'), (2, 'Viewer')".into(),
        Vec::new(),
    )
    .await
    .expect("insert roles");

    let pairs: Vec<Join2<Team, Role>> = SelectQuery::<Team>::new(&pool)
        .cross_join::<Role>()
        .order_by(Team::ID.asc())
        .fetch_all()
        .await
        .expect("cross join fetch");

    assert_eq!(pairs.len(), 4);
}

#[tokio::test]
async fn left_join_lateral_rejects_sqlite_and_compiles_for_postgres() {
    let pool: Pool = connect("sqlite::memory:").await.expect("connect");
    let sub = SelectQuery::<Role>::new(&pool).filter(Role::LABEL.eq("Admin".to_owned()));
    let q: SelectQuery<'_, Team, LeftJoin2<Team, Role>> = SelectQuery::<Team>::new(&pool)
        .left_join_lateral(sub, "r")
        .expect("build lateral");
    let err = q.to_sql().expect_err("sqlite rejects lateral join");
    assert!(
        err.to_string().contains("LEFT JOIN LATERAL"),
        "unexpected error: {err}"
    );

    let sub_compiled = ruprizzle::compile::select::<Role>(
        &PostgresDialect,
        Role::TABLE,
        Role::COLUMNS,
        &Role::LABEL.eq("Admin".to_owned()).node,
        &[],
        Some(1),
        None,
        false,
    );
    let lateral_sql = ruprizzle::compile::join_select_with_columns_and_lateral::<Team>(
        &PostgresDialect,
        Team::TABLE,
        Team::COLUMNS,
        Role::TABLE,
        Role::COLUMNS,
        Some("r"),
        ruprizzle::JoinKind::LeftLateral,
        &ruprizzle::Filter::<Team>::new(ruprizzle::filter::FilterNode::And(Vec::new())).node,
        Some(&sub_compiled),
        &Team::ID.eq(1_i64).node,
        &[],
        None,
        None,
        false,
    );
    assert!(
        lateral_sql
            .sql
            .contains(r#"LEFT JOIN LATERAL (SELECT "roles"."id", "roles"."label" FROM "roles" WHERE "roles"."label" = $1 LIMIT 1) AS "r" ON TRUE WHERE "teams"."id" = $2"#),
        "unexpected lateral SQL: {}",
        lateral_sql.sql
    );
    assert_eq!(
        lateral_sql.binds,
        vec![Value::Str("Admin".into()), Value::I64(1)]
    );
}
