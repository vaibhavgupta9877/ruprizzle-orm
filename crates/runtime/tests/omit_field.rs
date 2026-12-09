use ruprizzle::sqlx::Row as _;
use ruprizzle::{Executor, Model, Pool, SelectQuery, connect};

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
struct Account {
    id: i64,
    email: String,
    #[serde(skip_serializing, default)]
    password_hash: String,
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::any::AnyRow> for Account {
    fn from_row(row: &'r ruprizzle::sqlx::any::AnyRow) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            email: row.try_get(1)?,
            password_hash: row.try_get::<Option<String>, _>(2)?.unwrap_or_default(),
        })
    }
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::postgres::PgRow> for Account {
    fn from_row(row: &'r ruprizzle::sqlx::postgres::PgRow) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            email: row.try_get(1)?,
            password_hash: row.try_get::<Option<String>, _>(2)?.unwrap_or_default(),
        })
    }
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::sqlite::SqliteRow> for Account {
    fn from_row(
        row: &'r ruprizzle::sqlx::sqlite::SqliteRow,
    ) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            email: row.try_get(1)?,
            password_hash: row.try_get::<Option<String>, _>(2)?.unwrap_or_default(),
        })
    }
}

impl<'r> ruprizzle::sqlx::FromRow<'r, ruprizzle::sqlx::mysql::MySqlRow> for Account {
    fn from_row(row: &'r ruprizzle::sqlx::mysql::MySqlRow) -> Result<Self, ruprizzle::sqlx::Error> {
        Ok(Self {
            id: row.try_get(0)?,
            email: row.try_get(1)?,
            password_hash: row.try_get::<Option<String>, _>(2)?.unwrap_or_default(),
        })
    }
}

#[cfg(feature = "sqlite-rusqlite")]
impl ruprizzle::rusqlite::FromRusqliteRow for Account {
    fn from_rusqlite_row(row: &ruprizzle::rusqlite::RusqliteRow) -> Result<Self, ruprizzle::Error> {
        Ok(Self {
            id: ruprizzle::rusqlite::get(row, 0)?,
            email: ruprizzle::rusqlite::get_text(row, 1)?,
            password_hash: ruprizzle::rusqlite::get_text_opt(row, 2)?.unwrap_or_default(),
        })
    }
}

#[cfg(feature = "sqlite-rusqlite")]
impl ruprizzle::rusqlite::FromOwnedRow for Account {
    fn from_owned_row(row: &ruprizzle::rusqlite::Row) -> Result<Self, ruprizzle::Error> {
        Ok(Self {
            id: ruprizzle::rusqlite::Row::get(row, 0)?,
            email: ruprizzle::rusqlite::Row::get(row, 1)?,
            password_hash: ruprizzle::rusqlite::Row::get::<Option<String>>(row, 2)?
                .unwrap_or_default(),
        })
    }
}

#[cfg(feature = "postgres-tokio-postgres")]
impl ruprizzle::tokio_postgres::FromTokioPostgresRow for Account {
    fn from_tokio_postgres_row(
        row: &ruprizzle::tokio_postgres::Row,
    ) -> Result<Self, ruprizzle::Error> {
        Ok(Self {
            id: row.try_get(0).map_err(ruprizzle::Error::TokioPostgres)?,
            email: row.try_get(1).map_err(ruprizzle::Error::TokioPostgres)?,
            password_hash: row
                .try_get::<_, Option<String>>(2)
                .map_err(ruprizzle::Error::TokioPostgres)?
                .unwrap_or_default(),
        })
    }
}

impl Model for Account {
    const TABLE: &'static str = "accounts";
    const COLUMNS: &'static [&'static str] = &["id", "email", "password_hash"];
    const OMITTED_COLUMNS: &'static [&'static str] = &["password_hash"];
}

#[tokio::test]
async fn omit_excludes_column_by_default_and_include_omitted_fetches_it() {
    let pool: Pool = connect("sqlite::memory:").await.expect("connect");
    pool.execute_raw(
        "CREATE TABLE accounts (id INTEGER PRIMARY KEY, email TEXT NOT NULL, password_hash TEXT NOT NULL)".into(),
        Vec::new(),
    )
    .await
    .expect("create table");
    pool.execute_raw(
        "INSERT INTO accounts (id, email, password_hash) VALUES (1, 'a@b.com', 'super_secret')"
            .into(),
        Vec::new(),
    )
    .await
    .expect("insert");

    let default_sql = SelectQuery::<Account>::new(&pool).to_sql().expect("sql");
    assert!(
        default_sql.sql.contains("NULL AS `password_hash`")
            || default_sql.sql.contains(r#"NULL AS "password_hash""#),
        "expected NULL AS password_hash, got {}",
        default_sql.sql
    );

    let row = SelectQuery::<Account>::new(&pool)
        .fetch_one()
        .await
        .expect("fetch_one");
    assert_eq!(row.email, "a@b.com");
    assert_eq!(row.password_hash, "");

    let json = serde_json::to_string(&row).expect("json");
    assert!(
        !json.contains("password_hash"),
        "expected password_hash omitted from JSON, got {json}"
    );

    let full_row = SelectQuery::<Account>::new(&pool)
        .include_omitted()
        .fetch_one()
        .await
        .expect("fetch_one include_omitted");
    assert_eq!(full_row.password_hash, "super_secret");
}
