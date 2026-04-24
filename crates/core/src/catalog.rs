use crate::error::{QueryEngineError, Result};
use crate::schema::TableSchema;
use async_trait::async_trait;
use datafusion::catalog::{CatalogProvider, SchemaProvider, TableProvider};
use datafusion::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

#[async_trait]
pub trait Catalog: Send + Sync {
    fn name(&self) -> &str;
    
    fn list_schemas(&self) -> Vec<String>;
    
    async fn get_schema(&self, name: &str) -> Result<Arc<dyn SchemaCatalog>>;
    
    async fn list_tables(&self, schema: Option<&str>) -> Result<Vec<String>>;
    
    async fn get_table(&self, schema: Option<&str>, table: &str) -> Result<Arc<dyn Table>>;
}

#[async_trait]
pub trait SchemaCatalog: Send + Sync {
    fn name(&self) -> &str;
    
    async fn list_tables(&self) -> Result<Vec<String>>;
    
    async fn get_table(&self, name: &str) -> Result<Arc<dyn Table>>;
    
    async fn create_table(&self, table: TableSchema) -> Result<()>;
    
    async fn drop_table(&self, name: &str) -> Result<()>;
}

#[async_trait]
pub trait Table: Send + Sync {
    fn name(&self) -> &str;
    
    fn schema(&self) -> &TableSchema;
    
    async fn scan(&self) -> Result<Arc<dyn TableProvider>>;
    
    async fn count(&self) -> Result<u64>;
}

pub struct InMemoryCatalog {
    name: String,
    schemas: parking_lot::RwLock<HashMap<String, Arc<InMemorySchemaCatalog>>>,
}

impl InMemoryCatalog {
    pub fn new(name: impl Into<String>) -> Self {
        let mut schemas = HashMap::new();
        schemas.insert(
            "public".to_string(),
            Arc::new(InMemorySchemaCatalog::new("public")),
        );
        
        Self {
            name: name.into(),
            schemas: parking_lot::RwLock::new(schemas),
        }
    }
}

#[async_trait]
impl Catalog for InMemoryCatalog {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn list_schemas(&self) -> Vec<String> {
        self.schemas.read().keys().cloned().collect()
    }
    
    async fn get_schema(&self, name: &str) -> Result<Arc<dyn SchemaCatalog>> {
        let schemas = self.schemas.read();
        schemas.get(name)
            .cloned()
            .map(|s| s as Arc<dyn SchemaCatalog>)
            .ok_or_else(|| QueryEngineError::CatalogError(format!("Schema not found: {}", name)))
    }
    
    async fn list_tables(&self, schema: Option<&str>) -> Result<Vec<String>> {
        let schema_name = schema.unwrap_or("public");
        let schemas = self.schemas.read();
        let schema = schemas.get(schema_name)
            .ok_or_else(|| QueryEngineError::CatalogError(format!("Schema not found: {}", schema_name)))?;
        schema.list_tables().await
    }
    
    async fn get_table(&self, schema: Option<&str>, table: &str) -> Result<Arc<dyn Table>> {
        let schema_name = schema.unwrap_or("public");
        let schemas = self.schemas.read();
        let schema = schemas.get(schema_name)
            .ok_or_else(|| QueryEngineError::CatalogError(format!("Schema not found: {}", schema_name)))?;
        schema.get_table(table).await
    }
}

pub struct InMemorySchemaCatalog {
    name: String,
    tables: parking_lot::RwLock<HashMap<String, Arc<InMemoryTable>>>,
}

impl InMemorySchemaCatalog {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tables: parking_lot::RwLock::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl SchemaCatalog for InMemorySchemaCatalog {
    fn name(&self) -> &str {
        &self.name
    }
    
    async fn list_tables(&self) -> Result<Vec<String>> {
        Ok(self.tables.read().keys().cloned().collect())
    }
    
    async fn get_table(&self, name: &str) -> Result<Arc<dyn Table>> {
        let tables = self.tables.read();
        tables.get(name)
            .cloned()
            .map(|t| t as Arc<dyn Table>)
            .ok_or_else(|| QueryEngineError::CatalogError(format!("Table not found: {}", name)))
    }
    
    async fn create_table(&self, table: TableSchema) -> Result<()> {
        let mut tables = self.tables.write();
        if tables.contains_key(&table.name) {
            return Err(QueryEngineError::CatalogError(format!("Table already exists: {}", table.name)));
        }
        tables.insert(table.name.clone(), Arc::new(InMemoryTable::new(table)));
        Ok(())
    }
    
    async fn drop_table(&self, name: &str) -> Result<()> {
        let mut tables = self.tables.write();
        tables.remove(name)
            .ok_or_else(|| QueryEngineError::CatalogError(format!("Table not found: {}", name)))?;
        Ok(())
    }
}

pub struct InMemoryTable {
    schema: TableSchema,
}

impl InMemoryTable {
    pub fn new(schema: TableSchema) -> Self {
        Self { schema }
    }
}

#[async_trait]
impl Table for InMemoryTable {
    fn name(&self) -> &str {
        &self.schema.name
    }
    
    fn schema(&self) -> &TableSchema {
        &self.schema
    }
    
    async fn scan(&self) -> Result<Arc<dyn TableProvider>> {
        let arrow_schema = self.schema.schema.to_arrow();
        let provider = datafusion::datasource::empty::EmptyTable::new(arrow_schema);
        Ok(Arc::new(provider))
    }
    
    async fn count(&self) -> Result<u64> {
        Ok(0)
    }
}
