use std::sync::Arc;

use ades_adapter_sqlite::SqliteAdapter;
use ades_domain::{EngineIdentity, AdapterIdentity};
use ades_ports::SourceAdapter;

pub struct Fabric {
    sqlite: Arc<SqliteAdapter>,
}

impl Fabric {
    pub fn new() -> Self {
        Self {
            sqlite: Arc::new(SqliteAdapter::new()),
        }
    }

    pub fn sqlite(&self) -> Arc<dyn SourceAdapter> {
        self.sqlite.clone()
    }

    pub fn engine_identity(&self) -> EngineIdentity {
        self.sqlite.engine_identity()
    }

    pub fn adapter_identity(&self) -> AdapterIdentity {
        self.sqlite.adapter_identity()
    }
}
