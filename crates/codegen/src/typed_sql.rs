//! TypedSQL: compile-time Rust code generation from `.sql` query files.
//!
//! Each `.sql` file in `sql/` (next to `schema.ruprizzle`) produces a typed
//! async function (and `<name>_sql` builder) in the generated `sql` module.
//!
//! Supported comment annotations:
//! - `-- @param <name>: <Type>` (e.g. `-- @param active: bool`, `-- @param id: i64`)
//! - `-- @returns <col>: <Type>, ...` (e.g. `-- @returns id: i64, email: String`)
//!
//! Named placeholders (`:param_name`) outside string literals, identifiers, and
//! comments are rewritten to dialect placeholders (`$1`, `$2`, ... on Postgres;
//! `?` on SQLite and MySQL) at runtime.

use std::collections::BTreeMap;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::emit::format;

/// A parsed `.sql` query file ready for code generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedSqlFile {
    /// Function/file stem (e.g. `"active_users"` for `active_users.sql`).
    pub name: String,
    /// Raw SQL source text.
    pub sql: String,
}

/// A parameter declaration parsed from `-- @param name: Type`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlParam {
    /// Parameter name (without leading `:`).
    pub name: String,
    /// Rust/schema type string (e.g. `"i64"`, `"String"`, `"bool"`, `"Option<i64>"`).
    pub ty: String,
}

/// A result column declaration parsed from `-- @returns col: Type, ...`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SqlReturnCol {
    /// Column / struct field name.
    pub name: String,
    /// Rust/schema type string.
    pub ty: String,
}

/// Result of parsing a [`TypedSqlFile`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedSqlQuery {
    /// Snake-case function name.
    pub name: String,
    /// Ordered parameter list (including any unannotated `:name` placeholders).
    pub params: Vec<SqlParam>,
    /// Return columns if `-- @returns` was specified; empty for execute-only statements.
    pub returns: Vec<SqlReturnCol>,
    /// SQL with `:name` placeholders replaced by sequential `__RZ_PARAM_N__` markers
    /// or split into literal segments + parameter indices.
    pub segments: Vec<SqlSegment>,
}

/// A piece of a compiled TypedSQL template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlSegment {
    /// Literal SQL text.
    Literal(String),
    /// 0-based index into `ParsedSqlQuery::params`.
    Param(usize),
}

/// Parse a [`TypedSqlFile`] into its typed parameters, return columns, and segments.
///
/// # Errors
///
/// Returns an error if the file name is not a valid Rust identifier or an annotation
/// is malformed.
pub fn parse_typed_sql(file: &TypedSqlFile) -> Result<ParsedSqlQuery, String> {
    let fn_name = sanitize_ident(&file.name);
    if fn_name.is_empty() {
        return Err(format!("invalid TypedSQL file name `{}`", file.name));
    }

    let mut declared_params: BTreeMap<String, String> = BTreeMap::new();
    let mut returns: Vec<SqlReturnCol> = Vec::new();
    let mut sql_lines: Vec<&str> = Vec::new();

    for line in file.sql.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("--") {
            let comment = rest.trim();
            if let Some(param_spec) = comment.strip_prefix("@param") {
                let spec = param_spec.trim();
                let (pname, pty) = spec
                    .split_once(':')
                    .ok_or_else(|| format!("malformed @param annotation `{trimmed}`"))?;
                let pname = pname.trim();
                let pty = pty.trim();
                if pname.is_empty() || pty.is_empty() {
                    return Err(format!("malformed @param annotation `{trimmed}`"));
                }
                declared_params.insert(pname.to_owned(), normalize_type(pty));
                continue;
            }
            if let Some(ret_spec) = comment.strip_prefix("@returns") {
                for entry in ret_spec.split(',') {
                    let entry = entry.trim();
                    if entry.is_empty() {
                        continue;
                    }
                    let (cname, cty) = entry
                        .split_once(':')
                        .ok_or_else(|| format!("malformed @returns column `{entry}`"))?;
                    let cname = cname.trim();
                    let cty = cty.trim();
                    if cname.is_empty() || cty.is_empty() {
                        return Err(format!("malformed @returns column `{entry}`"));
                    }
                    returns.push(SqlReturnCol {
                        name: cname.to_owned(),
                        ty: normalize_type(cty),
                    });
                }
                continue;
            }
        }
        sql_lines.push(line);
    }

    let body = sql_lines.join("\n");
    let body = body.trim();
    if body.is_empty() {
        return Err(format!("TypedSQL file `{}` contains no SQL", file.name));
    }

    let mut params: Vec<SqlParam> = Vec::new();
    let mut param_index: BTreeMap<String, usize> = BTreeMap::new();
    let segments = split_named_params(body, &declared_params, &mut params, &mut param_index);

    Ok(ParsedSqlQuery {
        name: fn_name,
        params,
        returns,
        segments,
    })
}

fn split_named_params(
    sql: &str,
    declared: &BTreeMap<String, String>,
    params: &mut Vec<SqlParam>,
    param_index: &mut BTreeMap<String, usize>,
) -> Vec<SqlSegment> {
    let mut segments = Vec::new();
    let mut lit = String::new();
    let mut chars = sql.char_indices().peekable();
    let mut prev_char: Option<char> = None;

    while let Some((_, ch)) = chars.next() {
        match ch {
            '\'' | '"' => {
                lit.push(ch);
                while let Some((_, c)) = chars.next() {
                    lit.push(c);
                    if c == ch {
                        if chars.peek().is_some_and(|(_, next)| *next == ch) {
                            if let Some((_, escaped)) = chars.next() {
                                lit.push(escaped);
                            }
                        } else {
                            break;
                        }
                    }
                }
                prev_char = Some(ch);
            }
            '-' if chars.peek().is_some_and(|(_, c)| *c == '-') => {
                lit.push('-');
                for (_, c) in chars.by_ref() {
                    lit.push(c);
                    if c == '\n' {
                        break;
                    }
                }
                prev_char = Some('\n');
            }
            '/' if chars.peek().is_some_and(|(_, c)| *c == '*') => {
                lit.push('/');
                if let Some((_, star)) = chars.next() {
                    lit.push(star);
                }
                let mut depth = 1usize;
                while let Some((_, c)) = chars.next() {
                    lit.push(c);
                    if c == '/' && chars.peek().is_some_and(|(_, c)| *c == '*') {
                        if let Some((_, next)) = chars.next() {
                            lit.push(next);
                        }
                        depth = depth.saturating_add(1);
                    } else if c == '*' && chars.peek().is_some_and(|(_, c)| *c == '/') {
                        if let Some((_, next)) = chars.next() {
                            lit.push(next);
                        }
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            break;
                        }
                    }
                }
                prev_char = Some('/');
            }
            ':' if prev_char != Some(':')
                && chars.peek().is_none_or(|(_, c)| *c != ':')
                && chars
                    .peek()
                    .is_some_and(|(_, c)| c.is_ascii_alphabetic() || *c == '_') =>
            {
                let mut name = String::new();
                while chars
                    .peek()
                    .is_some_and(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
                {
                    if let Some((_, c)) = chars.next() {
                        name.push(c);
                    }
                }
                if !lit.is_empty() {
                    segments.push(SqlSegment::Literal(std::mem::take(&mut lit)));
                }
                let idx = if let Some(&existing) = param_index.get(&name) {
                    existing
                } else {
                    let next_idx = params.len();
                    let ty = declared
                        .get(&name)
                        .cloned()
                        .unwrap_or_else(|| "String".to_owned());
                    params.push(SqlParam {
                        name: name.clone(),
                        ty,
                    });
                    param_index.insert(name, next_idx);
                    next_idx
                };
                segments.push(SqlSegment::Param(idx));
                prev_char = Some('a');
            }
            other => {
                lit.push(other);
                prev_char = Some(other);
            }
        }
    }

    if !lit.is_empty() {
        segments.push(SqlSegment::Literal(lit));
    }

    segments
}

fn sanitize_ident(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push('_');
        }
    }
    out
}

fn normalize_type(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_suffix('?') {
        return format!("Option<{}>", normalize_scalar(inner.trim()));
    }
    if let Some(inner) = trimmed
        .strip_prefix("Option<")
        .and_then(|s| s.strip_suffix('>'))
    {
        return format!("Option<{}>", normalize_scalar(inner.trim()));
    }
    normalize_scalar(trimmed).to_owned()
}

fn normalize_scalar(raw: &str) -> &str {
    match raw {
        "Int" | "i32" => "i32",
        "BigInt" | "i64" => "i64",
        "Float" | "f64" => "f64",
        "Boolean" | "bool" => "bool",
        "String" | "Text" => "String",
        "DateTime" | "DateTime<Utc>" => {
            "::ruprizzle::types::chrono::DateTime<::ruprizzle::types::chrono::Utc>"
        }
        "Uuid" => "::ruprizzle::types::Uuid",
        "Decimal" => "::ruprizzle::types::Decimal",
        "Json" | "JsonValue" => "::ruprizzle::serde_json::Value",
        "Bytes" => "Vec<u8>",
        other => other,
    }
}

fn parse_type_tokens(ty: &str) -> Result<TokenStream, String> {
    syn::parse_str::<syn::Type>(ty)
        .map(|t| quote! { #t })
        .map_err(|e| format!("invalid TypedSQL type `{ty}`: {e}"))
}

fn to_pascal(s: &str) -> String {
    let mut out = String::new();
    for part in s.split('_').filter(|p| !p.is_empty()) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.extend(chars);
        }
    }
    out
}

/// Generate the `sql.rs` module source for all parsed TypedSQL queries.
///
/// # Errors
///
/// Returns an error if any TypedSQL file or type annotation is invalid.
pub fn generate_typed_sql_mod(files: &[TypedSqlFile]) -> Result<String, String> {
    let mut items = Vec::new();
    for file in files {
        let parsed = parse_typed_sql(file)?;
        items.push(emit_query(&parsed)?);
    }

    let tokens = quote! {
        // @generated by ruprizzle — DO NOT EDIT.
        // Regenerate with: ruprizzle generate
        #![allow(clippy::all, clippy::pedantic, unused_imports)]

        use ::ruprizzle::serde::{Deserialize, Serialize};
        use ::ruprizzle::sqlx::Row as _;
        use ::ruprizzle::{CompiledSql, Encodable, Error, Executor, Value};

        #( #items )*
    };

    Ok(format(tokens))
}

fn emit_query(q: &ParsedSqlQuery) -> Result<TokenStream, String> {
    let fn_ident = format_ident!("{}", q.name);
    let sql_fn_ident = format_ident!("{}_sql", q.name);

    let mut fn_args = Vec::new();
    let mut arg_names = Vec::new();
    let mut bind_pushes = Vec::new();
    for p in &q.params {
        let p_ident = format_ident!("{}", p.name);
        let p_ty = parse_type_tokens(&p.ty)?;
        fn_args.push(quote! { #p_ident: #p_ty });
        arg_names.push(quote! { #p_ident });
        bind_pushes.push(quote! { #p_ident.to_value() });
    }

    let mut sql_build_stmts = Vec::new();
    let mut param_counter = 0usize;
    for seg in &q.segments {
        match seg {
            SqlSegment::Literal(lit) => {
                sql_build_stmts.push(quote! { sql.push_str(#lit); });
            }
            SqlSegment::Param(idx) => {
                param_counter = param_counter.saturating_add(1);
                let bind_expr = arg_names
                    .get(*idx)
                    .ok_or_else(|| "parameter index out of bounds".to_owned())?;
                sql_build_stmts.push(quote! {
                    if dialect.name() == "postgres" {
                        sql.push('$');
                        sql.push_str(&#param_counter.to_string());
                    } else {
                        sql.push('?');
                    }
                    binds.push(#bind_expr.to_value());
                });
            }
        }
    }

    let sql_builder = quote! {
        /// Compile this TypedSQL query for `dialect`.
        #[must_use]
        pub fn #sql_fn_ident(dialect: &dyn ::ruprizzle_dialect::DbDialect, #( #fn_args ),*) -> CompiledSql {
            let mut sql = String::new();
            let mut binds: Vec<Value> = Vec::new();
            #( #sql_build_stmts )*
            CompiledSql::new(sql, binds)
        }
    };

    if q.returns.is_empty() {
        return Ok(quote! {
            #sql_builder

            /// Execute this TypedSQL statement and return the affected row count.
            pub async fn #fn_ident(
                exec: &dyn Executor,
                #( #fn_args ),*
            ) -> Result<u64, Error> {
                let compiled = #sql_fn_ident(exec.dialect(), #( #arg_names ),*);
                exec.execute_raw(compiled.sql, compiled.binds).await
            }
        });
    }

    let row_ident = format_ident!("{}Row", to_pascal(&q.name));
    let mut struct_fields = Vec::new();
    let mut any_fields = Vec::new();
    let mut pg_fields = Vec::new();
    let mut sqlite_fields = Vec::new();
    let mut mysql_fields = Vec::new();
    let mut rusqlite_fields = Vec::new();
    let mut owned_fields = Vec::new();
    let mut tokio_pg_fields = Vec::new();

    for (idx, col) in q.returns.iter().enumerate() {
        let c_ident = format_ident!("{}", sanitize_ident(&col.name));
        let c_ty = parse_type_tokens(&col.ty)?;
        let idx_lit = syn::Index::from(idx);
        struct_fields.push(quote! { pub #c_ident: #c_ty, });
        any_fields.push(quote! { #c_ident: row.try_get(#idx_lit)?, });
        pg_fields.push(quote! { #c_ident: row.try_get(#idx_lit)?, });
        sqlite_fields.push(quote! { #c_ident: row.try_get(#idx_lit)?, });
        mysql_fields.push(quote! { #c_ident: row.try_get(#idx_lit)?, });
        rusqlite_fields
            .push(quote! { #c_ident: ::ruprizzle::rusqlite::get::<_, #c_ty>(row, #idx_lit)?, });
        owned_fields
            .push(quote! { #c_ident: ::ruprizzle::rusqlite::Row::get::<#c_ty>(row, #idx_lit)?, });
        tokio_pg_fields.push(
            quote! { #c_ident: row.try_get::<usize, #c_ty>(#idx_lit).map_err(Error::TokioPostgres)?, },
        );
    }

    Ok(quote! {
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(crate = "::ruprizzle::serde")]
        pub struct #row_ident {
            #( #struct_fields )*
        }

        impl<'r> ::ruprizzle::sqlx::FromRow<'r, ::ruprizzle::sqlx::any::AnyRow> for #row_ident {
            fn from_row(row: &'r ::ruprizzle::sqlx::any::AnyRow) -> Result<Self, ::ruprizzle::sqlx::Error> {
                Ok(Self { #( #any_fields )* })
            }
        }

        impl<'r> ::ruprizzle::sqlx::FromRow<'r, ::ruprizzle::sqlx::postgres::PgRow> for #row_ident {
            fn from_row(row: &'r ::ruprizzle::sqlx::postgres::PgRow) -> Result<Self, ::ruprizzle::sqlx::Error> {
                Ok(Self { #( #pg_fields )* })
            }
        }

        impl<'r> ::ruprizzle::sqlx::FromRow<'r, ::ruprizzle::sqlx::sqlite::SqliteRow> for #row_ident {
            fn from_row(row: &'r ::ruprizzle::sqlx::sqlite::SqliteRow) -> Result<Self, ::ruprizzle::sqlx::Error> {
                Ok(Self { #( #sqlite_fields )* })
            }
        }

        impl<'r> ::ruprizzle::sqlx::FromRow<'r, ::ruprizzle::sqlx::mysql::MySqlRow> for #row_ident {
            fn from_row(row: &'r ::ruprizzle::sqlx::mysql::MySqlRow) -> Result<Self, ::ruprizzle::sqlx::Error> {
                Ok(Self { #( #mysql_fields )* })
            }
        }

        #[cfg(feature = "sqlite-rusqlite")]
        impl ::ruprizzle::rusqlite::FromRusqliteRow for #row_ident {
            fn from_rusqlite_row(row: &::ruprizzle::rusqlite::RusqliteRow) -> Result<Self, Error> {
                Ok(Self { #( #rusqlite_fields )* })
            }
        }

        #[cfg(feature = "sqlite-rusqlite")]
        impl ::ruprizzle::rusqlite::FromOwnedRow for #row_ident {
            fn from_owned_row(row: &::ruprizzle::rusqlite::Row) -> Result<Self, Error> {
                Ok(Self { #( #owned_fields )* })
            }
        }

        #[cfg(feature = "postgres-tokio-postgres")]
        impl ::ruprizzle::tokio_postgres::FromTokioPostgresRow for #row_ident {
            fn from_tokio_postgres_row(row: &::ruprizzle::tokio_postgres::Row) -> Result<Self, Error> {
                Ok(Self { #( #tokio_pg_fields )* })
            }
        }

        #sql_builder

        /// Execute this TypedSQL query and decode all matching rows.
        pub async fn #fn_ident(
            exec: &dyn Executor,
            #( #fn_args ),*
        ) -> Result<Vec<#row_ident>, Error> {
            let compiled = #sql_fn_ident(exec.dialect(), #( #arg_names ),*);
            let batch = exec.fetch_all_raw(compiled.sql, compiled.binds).await?;
            ::ruprizzle::decode_rows::<#row_ident>(batch)
        }
    })
}
