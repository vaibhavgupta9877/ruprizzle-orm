//! Optional `ruprizzle.toml` project configuration loader.
//!
//! Centralizes paths for `schema`, `migrations`, `sql_dir`, and `seed` so teams
//! do not need to pass `--schema` or `--dir` flags on every invocation.

use std::path::{Path, PathBuf};

/// Project configuration loaded from `ruprizzle.toml` (when present).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectConfig {
    /// Path to `schema.ruprizzle`.
    pub schema: String,
    /// Path to the migrations directory.
    pub migrations: String,
    /// Path to the `TypedSQL` `.sql` queries directory.
    pub sql_dir: String,
    /// Path to the default seed JSON file.
    pub seed: String,
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            schema: "schema.ruprizzle".to_owned(),
            migrations: "migrations".to_owned(),
            sql_dir: "sql".to_owned(),
            seed: "seed.json".to_owned(),
        }
    }
}

impl ProjectConfig {
    /// Load `ruprizzle.toml` from `dir` if it exists; otherwise return defaults.
    ///
    /// # Errors
    ///
    /// Returns an error if `ruprizzle.toml` exists but cannot be read or contains
    /// malformed key/value lines.
    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {
        let path = dir.join("ruprizzle.toml");
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
        Self::parse(&raw)
    }

    /// Parse `ruprizzle.toml` text.
    ///
    /// # Errors
    ///
    /// Returns an error if a non-empty, non-comment line lacks `=`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let mut cfg = Self::default();
        for (line_no, line) in raw.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
                continue;
            }
            let (key, val) = trimmed.split_once('=').ok_or_else(|| {
                format!(
                    "ruprizzle.toml:{}: expected `key = \"value\"`",
                    line_no.saturating_add(1)
                )
            })?;
            let key = key.trim();
            let val = strip_quotes(val.trim());
            match key {
                "schema" if !val.is_empty() => val.clone_into(&mut cfg.schema),
                "migrations" if !val.is_empty() => val.clone_into(&mut cfg.migrations),
                "sql_dir" if !val.is_empty() => val.clone_into(&mut cfg.sql_dir),
                "seed" if !val.is_empty() => val.clone_into(&mut cfg.seed),
                _ => {}
            }
        }
        Ok(cfg)
    }

    /// Render a canonical `ruprizzle.toml` file.
    #[must_use]
    pub fn render_default() -> &'static str {
        "# Ruprizzle project configuration\nschema = \"schema.ruprizzle\"\nmigrations = \"migrations\"\nsql_dir = \"sql\"\nseed = \"seed.json\"\n"
    }

    /// Resolve `sql_dir` relative to the schema file's parent when `ruprizzle.toml`
    /// is not overriding it, or directly as configured.
    #[must_use]
    pub fn sql_dir_for_schema(&self, schema_path: &str) -> PathBuf {
        if Path::new("ruprizzle.toml").exists() {
            return PathBuf::from(&self.sql_dir);
        }
        Path::new(schema_path)
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&self.sql_dir)
    }
}

fn strip_quotes(s: &str) -> &str {
    s.strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .or_else(|| {
            s.strip_prefix('\'')
                .and_then(|rest| rest.strip_suffix('\''))
        })
        .unwrap_or(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ruprizzle_toml_overrides() {
        let raw = r#"
# Project config
schema = "prisma/schema.ruprizzle"
migrations = "db/migrations"
sql_dir = "db/sql"
seed = "db/seed.json"
"#;
        let cfg = ProjectConfig::parse(raw).expect("parse ruprizzle.toml");
        assert_eq!(cfg.schema, "prisma/schema.ruprizzle");
        assert_eq!(cfg.migrations, "db/migrations");
        assert_eq!(cfg.sql_dir, "db/sql");
        assert_eq!(cfg.seed, "db/seed.json");
    }
}
