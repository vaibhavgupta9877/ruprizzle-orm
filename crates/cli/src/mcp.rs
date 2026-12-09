//! Model Context Protocol (MCP) server over stdio (`ruprizzle mcp`).
//!
//! Exposes read-only schema inspection, query-manifest verification, and
//! read-only SQL `EXPLAIN` tools over JSON-RPC 2.0 on stdin/stdout so AI
//! coding assistants (Antigravity, Cursor, Claude, etc.) can inspect
//! `schema.ruprizzle` and validate queries directly.

use std::io::{BufRead, Write};

use ruprizzle::Executor as _;
use ruprizzle_check::{QueryManifest, validate_manifest};
use serde_json::{Value, json};

use crate::parse_schema;

/// Run the stdio MCP JSON-RPC loop until EOF.
///
/// # Errors
///
/// Returns an error if reading stdin or writing stdout fails.
pub async fn run_stdio(
    default_schema: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();

    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(resp) = handle_line(trimmed, default_schema).await {
            let encoded = serde_json::to_string(&resp)?;
            writeln!(out, "{encoded}")?;
            out.flush()?;
        }
    }
    Ok(())
}

/// Handle a single JSON-RPC 2.0 request line. Returns `None` for notifications.
pub async fn handle_line(line: &str, default_schema: &str) -> Option<Value> {
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("parse error: {e}") }
            }));
        }
    };

    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(Value::Null);

    // Notifications carry no `id` and expect no response.
    let id = id?;

    let response = match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "ruprizzle-mcp",
                    "version": env!("CARGO_PKG_VERSION"),
                }
            }
        }),
        "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": { "tools": tool_definitions() }
        }),
        "tools/call" => {
            let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match call_tool(tool_name, &args, default_schema).await {
                Ok(text) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": text }],
                        "isError": false
                    }
                }),
                Err(err) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": err }],
                        "isError": true
                    }
                }),
            }
        }
        other => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("method not found: {other}") }
        }),
    };

    Some(response)
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "schema_inspect",
            "description": "Parse schema.ruprizzle and return models, fields, relations, enums, and schema fingerprint.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "schema_path": { "type": "string", "description": "Optional path to schema.ruprizzle" }
                }
            }
        },
        {
            "name": "check_manifest",
            "description": "Validate a query-manifest.json against schema.ruprizzle without a database connection.",
            "inputSchema": {
                "type": "object",
                "required": ["manifest_path"],
                "properties": {
                    "manifest_path": { "type": "string", "description": "Path to query-manifest.json" },
                    "schema_path": { "type": "string", "description": "Optional path to schema.ruprizzle" }
                }
            }
        },
        {
            "name": "explain_sql",
            "description": "Run read-only EXPLAIN on a SELECT query against a database URL.",
            "inputSchema": {
                "type": "object",
                "required": ["sql", "database_url"],
                "properties": {
                    "sql": { "type": "string", "description": "Read-only SELECT statement to explain" },
                    "database_url": { "type": "string", "description": "Target database connection URL" }
                }
            }
        }
    ])
}

async fn call_tool(name: &str, args: &Value, default_schema: &str) -> Result<String, String> {
    match name {
        "schema_inspect" => tool_schema_inspect(args, default_schema),
        "check_manifest" => {
            let manifest_path = args
                .get("manifest_path")
                .and_then(Value::as_str)
                .ok_or_else(|| "missing `manifest_path` argument".to_owned())?;
            let schema_path = args
                .get("schema_path")
                .and_then(Value::as_str)
                .unwrap_or(default_schema);
            let (schema, _src, _warnings) =
                parse_schema(schema_path).map_err(|e| format!("failed to parse schema: {e}"))?;
            let raw = std::fs::read_to_string(manifest_path)
                .map_err(|e| format!("failed to read `{manifest_path}`: {e}"))?;
            let manifest: QueryManifest =
                serde_json::from_str(&raw).map_err(|e| format!("invalid manifest JSON: {e}"))?;
            let diags = validate_manifest(&schema, &manifest);
            let messages: Vec<String> = diags.iter().map(ToString::to_string).collect();
            let out = json!({
                "ok": messages.is_empty(),
                "diagnostics": messages,
            });
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())
        }
        "explain_sql" => {
            let sql = args
                .get("sql")
                .and_then(Value::as_str)
                .ok_or_else(|| "missing `sql` argument".to_owned())?;
            let database_url = args
                .get("database_url")
                .and_then(Value::as_str)
                .ok_or_else(|| "missing `database_url` argument".to_owned())?;

            if !is_read_only_select(sql) {
                return Err(
                    "explain_sql only permits a single read-only SELECT statement".to_owned(),
                );
            }

            let pool = ruprizzle::connect(database_url)
                .await
                .map_err(|e| format!("connection failed: {e}"))?;
            let explain_stmt = match pool.dialect().name() {
                "sqlite" => format!("EXPLAIN QUERY PLAN {sql}"),
                _ => format!("EXPLAIN {sql}"),
            };
            let batch = ruprizzle::Executor::fetch_all_raw(&pool, explain_stmt.into(), Vec::new())
                .await
                .map_err(|e| format!("EXPLAIN failed: {e}"))?;
            Ok(format!("EXPLAIN succeeded ({} plan row(s))", batch.len()))
        }
        other => Err(format!("unknown tool `{other}`")),
    }
}

fn tool_schema_inspect(args: &Value, default_schema: &str) -> Result<String, String> {
    let schema_path = args
        .get("schema_path")
        .and_then(Value::as_str)
        .unwrap_or(default_schema);
    let (schema, _src, warnings) =
        parse_schema(schema_path).map_err(|e| format!("failed to parse schema: {e}"))?;
    let models: Vec<Value> = schema
        .models
        .values()
        .map(|m| {
            let fields: Vec<Value> = m
                .fields
                .values()
                .map(|f| {
                    json!({
                        "name": f.name.as_str(),
                        "column": f.column,
                        "kind": format!("{:?}", f.kind),
                        "optional": f.optional,
                        "is_id": f.attrs.is_id,
                        "is_unique": f.attrs.is_unique,
                        "is_omitted": f.attrs.is_omitted,
                        "is_deleted_at": f.attrs.is_deleted_at,
                    })
                })
                .collect();
            json!({
                "name": m.name.as_str(),
                "table": m.table,
                "fields": fields,
            })
        })
        .collect();
    let enums: Vec<&str> = schema
        .enums
        .keys()
        .map(ruprizzle_core::EnumName::as_str)
        .collect();
    let out = json!({
        "provider": format!("{:?}", schema.datasource.provider),
        "fingerprint": schema.fingerprint(),
        "models": models,
        "enums": enums,
        "warning_count": warnings.len(),
    });
    serde_json::to_string_pretty(&out).map_err(|e| e.to_string())
}

fn is_read_only_select(sql: &str) -> bool {
    let trimmed = sql.trim().trim_end_matches(';').trim();
    if trimmed.contains(';') {
        return false;
    }
    let upper = trimmed.to_ascii_uppercase();
    upper.starts_with("SELECT ") || upper.starts_with("WITH ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mcp_initialize_and_tools_list() {
        let init = handle_line(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#,
            "schema.ruprizzle",
        )
        .await
        .expect("init response");
        assert_eq!(init["result"]["serverInfo"]["name"], "ruprizzle-mcp");

        let tools = handle_line(
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            "schema.ruprizzle",
        )
        .await
        .expect("tools response");
        let list = tools["result"]["tools"].as_array().expect("tools array");
        assert_eq!(list.len(), 3);
    }

    #[tokio::test]
    async fn mcp_explain_rejects_mutations() {
        let resp = handle_line(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"explain_sql","arguments":{"sql":"DELETE FROM users","database_url":"sqlite::memory:"}}}"#,
            "schema.ruprizzle",
        )
        .await
        .expect("call response");
        assert_eq!(resp["result"]["isError"], true);
    }
}
