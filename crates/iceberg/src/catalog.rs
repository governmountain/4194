use crate::table::IcebergTable;
use crate::types::*;
use qengine_core::error::{QueryEngineError, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tracing::debug;

#[async_trait]
pub trait IcebergCatalog: Send + Sync {
    fn name(&self) -> &str;
    
    async fn list_namespaces(&self) -> Result<Vec<String>>;
    
    async fn create_namespace(
        &self,
        namespace: &str,
        properties: Option<HashMap<String, String>>,
    ) -> Result<()>;
    
    async fn drop_namespace(&self, namespace: &str) -> Result<()>;
    
    async fn load_namespace_metadata(&self, namespace: &str) -> Result<HashMap<String, String>>;
    
    async fn update_namespace_metadata(
        &self,
        namespace: &str,
        properties: HashMap<String, String>,
    ) -> Result<()>;
    
    async fn list_tables(&self, namespace: &str) -> Result<Vec<TableIdentifier>>;
    
    async fn create_table(
        &self,
        identifier: &TableIdentifier,
        schema: IcebergSchema,
        partition_spec: Option<PartitionSpec>,
        sort_order: Option<SortOrder>,
        location: Option<&str>,
        properties: Option<HashMap<String, String>>,
    ) -> Result<IcebergTable>;
    
    async fn load_table(&self, identifier: &TableIdentifier) -> Result<IcebergTable>;
    
    async fn drop_table(&self, identifier: &TableIdentifier, purge_data: bool) -> Result<()>;
    
    async fn rename_table(
        &self,
        from: &TableIdentifier,
        to: &TableIdentifier,
    ) -> Result<IcebergTable>;
    
    async fn table_exists(&self, identifier: &TableIdentifier) -> Result<bool>;
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TableIdentifier {
    pub namespace: Vec<String>,
    pub name: String,
}

impl TableIdentifier {
    pub fn new(namespace: &[&str], name: &str) -> Self {
        Self {
            namespace: namespace.iter().map(|s| s.to_string()).collect(),
            name: name.to_string(),
        }
    }

    pub fn simple(name: &str) -> Self {
        Self {
            namespace: Vec::new(),
            name: name.to_string(),
        }
    }

    pub fn with_namespace(namespace: &str, name: &str) -> Self {
        Self {
            namespace: vec![namespace.to_string()],
            name: name.to_string(),
        }
    }

    pub fn to_string(&self) -> String {
        if self.namespace.is_empty() {
            self.name.clone()
        } else {
            format!("{}.{}", self.namespace.join("."), self.name)
        }
    }
}

#[derive(Debug, Clone)]
pub struct InMemoryIcebergCatalog {
    name: String,
    tables: parking_lot::RwLock<HashMap<TableIdentifier, IcebergTable>>,
}

impl InMemoryIcebergCatalog {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tables: parking_lot::RwLock::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl IcebergCatalog for InMemoryIcebergCatalog {
    fn name(&self) -> &str {
        &self.name
    }

    async fn list_namespaces(&self) -> Result<Vec<String>> {
        let tables = self.tables.read();
        let mut namespaces = HashMap::new();
        for id in tables.keys() {
            for ns in &id.namespace {
                namespaces.insert(ns.clone(), ());
            }
        }
        Ok(namespaces.into_keys().collect())
    }

    async fn create_namespace(
        &self,
        _namespace: &str,
        _properties: Option<HashMap<String, String>>,
    ) -> Result<()> {
        Ok(())
    }

    async fn drop_namespace(&self, _namespace: &str) -> Result<()> {
        Ok(())
    }

    async fn load_namespace_metadata(&self, _namespace: &str) -> Result<HashMap<String, String>> {
        Ok(HashMap::new())
    }

    async fn update_namespace_metadata(
        &self,
        _namespace: &str,
        _properties: HashMap<String, String>,
    ) -> Result<()> {
        Ok(())
    }

    async fn list_tables(&self, namespace: &str) -> Result<Vec<TableIdentifier>> {
        let tables = self.tables.read();
        let mut result = Vec::new();
        for id in tables.keys() {
            if id.namespace.iter().any(|ns| ns == namespace) {
                result.push(id.clone());
            }
        }
        Ok(result)
    }

    async fn create_table(
        &self,
        identifier: &TableIdentifier,
        schema: IcebergSchema,
        partition_spec: Option<PartitionSpec>,
        sort_order: Option<SortOrder>,
        location: Option<&str>,
        properties: Option<HashMap<String, String>>,
    ) -> Result<IcebergTable> {
        debug!("Creating Iceberg table: {}", identifier.to_string());
        
        let table = IcebergTable::new(
            identifier.clone(),
            schema,
            partition_spec,
            sort_order,
            location.map(|s| s.to_string()),
            properties,
        )?;
        
        let mut tables = self.tables.write();
        if tables.contains_key(identifier) {
            return Err(QueryEngineError::IcebergError(format!(
                "Table already exists: {}",
                identifier.to_string()
            )));
        }
        
        tables.insert(identifier.clone(), table.clone());
        
        Ok(table)
    }

    async fn load_table(&self, identifier: &TableIdentifier) -> Result<IcebergTable> {
        debug!("Loading Iceberg table: {}", identifier.to_string());
        
        let tables = self.tables.read();
        tables.get(identifier)
            .cloned()
            .ok_or_else(|| QueryEngineError::IcebergError(format!(
                "Table not found: {}",
                identifier.to_string()
            )))
    }

    async fn drop_table(&self, identifier: &TableIdentifier, _purge_data: bool) -> Result<()> {
        debug!("Dropping Iceberg table: {}", identifier.to_string());
        
        let mut tables = self.tables.write();
        tables.remove(identifier)
            .ok_or_else(|| QueryEngineError::IcebergError(format!(
                "Table not found: {}",
                identifier.to_string()
            )))?;
        
        Ok(())
    }

    async fn rename_table(
        &self,
        from: &TableIdentifier,
        to: &TableIdentifier,
    ) -> Result<IcebergTable> {
        debug!("Renaming Iceberg table: {} -> {}", from.to_string(), to.to_string());
        
        let mut tables = self.tables.write();
        
        let table = tables.remove(from)
            .ok_or_else(|| QueryEngineError::IcebergError(format!(
                "Table not found: {}",
                from.to_string()
            )))?;
        
        if tables.contains_key(to) {
            tables.insert(from.clone(), table);
            return Err(QueryEngineError::IcebergError(format!(
                "Target table already exists: {}",
                to.to_string()
            )));
        }
        
        tables.insert(to.clone(), table.clone());
        
        Ok(table)
    }

    async fn table_exists(&self, identifier: &TableIdentifier) -> Result<bool> {
        let tables = self.tables.read();
        Ok(tables.contains_key(identifier))
    }
}
