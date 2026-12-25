use std::fs::File;
use std::io::Read;
use std::path::Path;

use ades_domain::*;
use ades_ports::*;
use rusqlite::Connection;
use sha2::{Digest, Sha256};

use crate::schema::{inspect_schema_with_conn, schema_fingerprint};

pub struct SqliteAdapter;

impl SqliteAdapter {
    pub fn new() -> Self {
        Self
    }

    fn engine_identity() -> EngineIdentity {
        EngineIdentity {
            engine_family: "SQLite".to_string(),
            engine_version: String::new(),
            edition: None,
            mode: Some("embedded".to_string()),
            driver: Some("rusqlite/libsqlite3-sys bundled".to_string()),
            architecture: Some(std::env::consts::ARCH.to_string()),
        }
    }

    fn adapter_identity() -> AdapterIdentity {
        AdapterIdentity {
            adapter_id: "ades-adapter-sqlite".to_string(),
            adapter_version: "0.1.0".to_string(),
            contract_version: "1.0".to_string(),
            capability_profile_version: "1.0".to_string(),
        }
    }

    fn open_read_only(path: &Path) -> AppResult<Connection> {
        if !path.exists() {
            return Err(AppError::SourceNotFound(path.display().to_string()));
        }
        let conn = Connection::open_with_flags(
            path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
        Ok(conn)
    }

    fn hash_file(path: &Path) -> AppResult<String> {
        let mut file = File::open(path)?;
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 64 * 1024];
        loop {
            let read = file.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
        }
        Ok(hex::encode(hasher.finalize()))
    }

    fn consistency(
        descriptor: &SourceDescriptor,
        engine: &EngineIdentity,
        started: &str,
        ended: &str,
        fingerprint: &str,
        completeness: CompletenessState,
    ) -> ConsistencyStatement {
        ConsistencyStatement {
            source_id: descriptor.source_id.clone(),
            engine_version: engine.engine_version.clone(),
            observation_start: started.to_string(),
            observation_end: ended.to_string(),
            isolation: Some("SQLite read transaction".to_string()),
            schema_fingerprint: fingerprint.to_string(),
            completeness,
            freshness: "observed at observation time".to_string(),
            guarantees: vec![
                "single-source read-only observation".to_string(),
                "schema metadata read within a read transaction".to_string(),
                "source file hash before/after unchanged".to_string(),
            ],
            non_guarantees: vec![
                "cross-source ACID".to_string(),
                "global snapshot".to_string(),
                "global ordering".to_string(),
                "external source changes during observation".to_string(),
            ],
            failure_behavior: "fail closed; abort observation if hash/fingerprint changes".to_string(),
        }
    }
}

impl SourceAdapter for SqliteAdapter {
    fn engine_identity(&self) -> EngineIdentity {
        Self::engine_identity()
    }

    fn adapter_identity(&self) -> AdapterIdentity {
        Self::adapter_identity()
    }

    fn inspect_schema(&self, descriptor: &SourceDescriptor) -> AppResult<SchemaObservation> {
        let path = Path::new(&descriptor.connection_reference);
        let before = Self::hash_file(path)?;
        let started = chrono::Utc::now().to_rfc3339();
        let conn = Self::open_read_only(path)?;
        let engine_version: String = conn.query_row("SELECT sqlite_version()", [], |row| row.get(0))?;
        let mut engine = Self::engine_identity();
        engine.engine_version = engine_version;

        let tx = conn.unchecked_transaction()?;
        let tables = inspect_schema_with_conn(&tx)?;
        let fingerprint = schema_fingerprint(&tables)?;
        let ended = chrono::Utc::now().to_rfc3339();
        let after = Self::hash_file(path)?;
        drop(tx);

        if before != after {
            return Err(AppError::SourceChanged(
                "source file hash changed during observation".to_string(),
            ));
        }

        let completeness = CompletenessState::Complete;
        let consistency = Self::consistency(
            descriptor,
            &engine,
            &started,
            &ended,
            &fingerprint,
            completeness,
        );

        Ok(SchemaObservation {
            tables,
            engine,
            adapter: Self::adapter_identity(),
            completeness,
            consistency,
            source_sha256_before: before,
            source_sha256_after: after,
            unsupported: vec![
                "cross-source federation".to_string(),
                "CDC/replay".to_string(),
                "schema evolution replay".to_string(),
            ],
            warnings: Vec::new(),
        })
    }

    fn inspect_query_plan(
        &self,
        descriptor: &SourceDescriptor,
        query: &str,
    ) -> AppResult<QueryPlanResult> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Err(AppError::InvalidInput("query is empty".to_string()));
        }
        if trimmed.contains(';') {
            return Err(AppError::InvalidInput(
                "query must be a single statement without a trailing semicolon".to_string(),
            ));
        }

        let path = Path::new(&descriptor.connection_reference);
        let before = Self::hash_file(path)?;
        let started = chrono::Utc::now().to_rfc3339();
        let conn = Self::open_read_only(path)?;
        let engine_version: String = conn.query_row("SELECT sqlite_version()", [], |row| row.get(0))?;
        let mut engine = Self::engine_identity();
        engine.engine_version = engine_version;

        let tx = conn.unchecked_transaction()?;
        let explain_sql = format!("EXPLAIN QUERY PLAN {trimmed}");
        let mut stmt = tx.prepare(&explain_sql)?;
        let mut rows = stmt.query([])?;
        let mut steps = Vec::new();
        while let Some(row) = rows.next()? {
            steps.push(QueryPlanStep {
                id: row.get(0)?,
                parent: row.get(1)?,
                detail: row.get(3)?,
            });
        }
        drop(rows);
        drop(stmt);
        let ended = chrono::Utc::now().to_rfc3339();
        let after = Self::hash_file(path)?;
        drop(tx);

        if before != after {
            return Err(AppError::SourceChanged(
                "source file hash changed during query-plan inspection".to_string(),
            ));
        }

        let query_digest = {
            let mut hasher = Sha256::new();
            hasher.update(trimmed.as_bytes());
            hex::encode(hasher.finalize())
        };
        let completeness = CompletenessState::Complete;
        let consistency = Self::consistency(
            descriptor,
            &engine,
            &started,
            &ended,
            &query_digest,
            completeness,
        );

        Ok(QueryPlanResult {
            query: trimmed.to_string(),
            steps,
            engine,
            adapter: Self::adapter_identity(),
            completeness,
            consistency,
            warnings: vec![
                "EXPLAIN QUERY PLAN is not query execution; it does not return rows or run the query.".to_string(),
                "schema_fingerprint for query-plan consistency is the digest of the inspected query.".to_string(),
            ],
        })
    }
}

mod schema {
    use super::*;

    pub fn inspect_schema_with_conn(
        conn: &rusqlite::Transaction<'_>,
    ) -> AppResult<Vec<crate::SchemaTable>> {
        let mut stmt = conn.prepare(
            "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )?;
        let table_names: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut tables = Vec::new();
        for table_name in table_names {
            let mut col_stmt = conn.prepare(
                "SELECT cid, name, type, \"notnull\", dflt_value, pk FROM pragma_table_info(?1)",
            )?;
            let columns = col_stmt
                .query_map(rusqlite::params![table_name], |row| {
                    Ok(crate::ColumnInfo {
                        name: row.get(1)?,
                        data_type: row.get(2)?,
                        notnull: row.get::<_, i64>(3)? != 0,
                        default_value: row.get(4)?,
                        pk_position: row.get(5)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;

            let mut pk_stmt = conn.prepare(
                "SELECT name FROM pragma_table_info(?1) WHERE pk > 0 ORDER BY pk",
            )?;
            let primary_key = pk_stmt
                .query_map(rusqlite::params![table_name], |row| row.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;

            let mut fk_stmt = conn.prepare(
                "SELECT id, seq, \"table\", \"from\", \"to\", on_update, on_delete, \"match\" FROM pragma_foreign_key_list(?1)",
            )?;
            let rows = fk_stmt
                .query_map(rusqlite::params![table_name], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, String>(7)?,
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()?;

            let mut grouped: std::collections::BTreeMap<i64, Vec<(i64, String, String, String, String, String, String)>> =
                std::collections::BTreeMap::new();
            for (id, seq, target, from, to, on_update, on_delete, match_rule) in rows {
                grouped.entry(id).or_default().push((
                    seq,
                    target,
                    from,
                    to.unwrap_or_default(),
                    on_update,
                    on_delete,
                    match_rule,
                ));
            }

            let foreign_keys = grouped
                .into_iter()
                .map(|(_id, mut parts)| {
                    parts.sort_by_key(|(seq, _, _, _, _, _, _)| *seq);
                    let target_table = parts[0].1.clone();
                    let from_columns = parts.iter().map(|p| p.2.clone()).collect();
                    let to_columns = parts.iter().map(|p| p.3.clone()).collect();
                    let on_update = parts[0].4.clone();
                    let on_delete = parts[0].5.clone();
                    let match_rule = parts[0].6.clone();
                    crate::ForeignKeyInfo {
                        id: _id,
                        target_table,
                        from_columns,
                        to_columns,
                        on_update,
                        on_delete,
                        match_rule,
                    }
                })
                .collect::<Vec<_>>();

            let mut index_stmt = conn.prepare(
                "SELECT seq, name, \"unique\", origin, partial FROM pragma_index_list(?1)",
            )?;
            let index_rows = index_stmt
                .query_map(rusqlite::params![table_name], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)? != 0,
                        row.get::<_, String>(3)?,
                        row.get::<_, i64>(4)? != 0,
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()?;

            let mut indexes = Vec::new();
            for (_seq, index_name, unique, origin, partial) in index_rows {
                let mut info_stmt =
                    conn.prepare("SELECT seqno, cid, name FROM pragma_index_info(?1)")?;
                let columns = info_stmt
                    .query_map(rusqlite::params![index_name], |row| {
                        row.get::<_, Option<String>>(2)
                    })?
                    .collect::<Result<Vec<_>, _>>()?
                    .into_iter()
                    .filter_map(|v| v)
                    .collect();
                indexes.push(crate::IndexInfo {
                    name: index_name,
                    unique,
                    origin,
                    partial,
                    columns,
                });
            }

            tables.push(crate::SchemaTable {
                name: table_name,
                columns,
                primary_key,
                foreign_keys,
                indexes,
            });
        }
        Ok(tables)
    }

    pub fn schema_fingerprint(tables: &[crate::SchemaTable]) -> AppResult<String> {
        let value = serde_json::to_value(tables)?;
        let digest = Sha256::digest(serde_json::to_vec(&value)?);
        Ok(hex::encode(digest))
    }
}
