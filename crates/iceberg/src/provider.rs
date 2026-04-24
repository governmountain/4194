use crate::table::IcebergTable;
use crate::types::*;
use qengine_core::error::{QueryEngineError, Result};
use arrow::datatypes::SchemaRef;
use async_trait::async_trait;
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::datasource::{TableProvider, TableType};
use datafusion::error::DataFusionError;
use datafusion::execution::context::SessionState;
use datafusion::logical_expr::{Expr, TableProviderFilterPushDown};
use datafusion::physical_plan::ExecutionPlan;
use std::any::Any;
use std::sync::Arc;
use tracing::debug;

pub struct IcebergTableProvider {
    table: IcebergTable,
    schema: SchemaRef,
}

impl IcebergTableProvider {
    pub fn new(table: IcebergTable) -> Result<Self> {
        let qengine_schema = table.qengine_schema()?;
        let schema = qengine_schema.to_arrow();
        
        Ok(Self { table, schema })
    }

    pub fn table(&self) -> &IcebergTable {
        &self.table
    }

    async fn scan_data_files(
        &self,
        _projection: Option<&Vec<usize>>,
        _filters: &[Expr],
        _limit: Option<usize>,
    ) -> Result<Vec<DataFile>> {
        debug!("Scanning Iceberg table: {:?}", self.table.identifier());
        
        let current_snapshot = self.table.current_snapshot();
        if current_snapshot.is_none() {
            debug!("No current snapshot, returning empty files");
            return Ok(Vec::new());
        }
        
        Ok(Vec::new())
    }

    async fn create_execution_plan(
        &self,
        _state: &SessionState,
        _projection: Option<&Vec<usize>>,
        _filters: &[Expr],
        _limit: Option<usize>,
    ) -> Result<Arc<dyn ExecutionPlan>> {
        let empty_plan = datafusion::physical_plan::empty::EmptyExec::new(
            self.schema.clone(),
        );
        
        Ok(Arc::new(empty_plan))
    }
}

#[async_trait]
impl TableProvider for IcebergTableProvider {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn schema(&self) -> SchemaRef {
        self.schema.clone()
    }

    fn table_type(&self) -> TableType {
        TableType::Base
    }

    async fn scan(
        &self,
        state: &SessionState,
        projection: Option<&Vec<usize>>,
        filters: &[Expr],
        limit: Option<usize>,
    ) -> datafusion::error::Result<Arc<dyn ExecutionPlan>> {
        self.create_execution_plan(state, projection, filters, limit)
            .await
            .map_err(|e| DataFusionError::External(Box::new(e)))
    }

    fn supports_filter_pushdown(
        &self,
        filter: &Expr,
    ) -> datafusion::error::Result<TableProviderFilterPushDown> {
        match filter {
            Expr::Column(_) => Ok(TableProviderFilterPushDown::Exact),
            Expr::BinaryExpr(binary) => {
                if let (Expr::Column(_), Expr::Literal(_)) = (&*binary.left, &*binary.right) {
                    Ok(TableProviderFilterPushDown::Exact)
                } else if let (Expr::Literal(_), Expr::Column(_)) = (&*binary.left, &*binary.right) {
                    Ok(TableProviderFilterPushDown::Exact)
                } else {
                    Ok(TableProviderFilterPushDown::Unsupported)
                }
            }
            _ => Ok(TableProviderFilterPushDown::Unsupported),
        }
    }
}

pub struct IcebergCatalogProvider {
    catalog: Arc<dyn crate::catalog::IcebergCatalog>,
}

impl IcebergCatalogProvider {
    pub fn new(catalog: Arc<dyn crate::catalog::IcebergCatalog>) -> Self {
        Self { catalog }
    }

    pub fn catalog(&self) -> &Arc<dyn crate::catalog::IcebergCatalog> {
        &self.catalog
    }
}

#[async_trait]
impl datafusion::catalog::CatalogProvider for IcebergCatalogProvider {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn schema_names(&self) -> Vec<String> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("Failed to create runtime");
        
        runtime.block_on(async {
            self.catalog.list_namespaces().await.unwrap_or_default()
        })
    }

    fn schema(&self, name: &str) -> Option<Arc<dyn datafusion::catalog::SchemaProvider>> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("Failed to create runtime");
        
        runtime.block_on(async {
            match self.catalog.list_tables(name).await {
                Ok(tables) => {
                    let schema_provider = IcebergSchemaProvider::new(
                        self.catalog.clone(),
                        name.to_string(),
                        tables,
                    );
                    Some(Arc::new(schema_provider) as Arc<dyn datafusion::catalog::SchemaProvider>)
                }
                Err(_) => None,
            }
        })
    }

    fn register_schema(
        &self,
        _name: &str,
        _schema: Arc<dyn datafusion::catalog::SchemaProvider>,
    ) -> datafusion::error::Result<Option<Arc<dyn datafusion::catalog::SchemaProvider>>> {
        Err(DataFusionError::NotImplemented("Registering schemas not implemented".to_string()))
    }

    fn deregister_schema(
        &self,
        _name: &str,
        _cascade: bool,
    ) -> datafusion::error::Result<Option<Arc<dyn datafusion::catalog::SchemaProvider>>> {
        Err(DataFusionError::NotImplemented("Deregistering schemas not implemented".to_string()))
    }
}

struct IcebergSchemaProvider {
    catalog: Arc<dyn crate::catalog::IcebergCatalog>,
    namespace: String,
    tables: Vec<crate::catalog::TableIdentifier>,
}

impl IcebergSchemaProvider {
    fn new(
        catalog: Arc<dyn crate::catalog::IcebergCatalog>,
        namespace: String,
        tables: Vec<crate::catalog::TableIdentifier>,
    ) -> Self {
        Self { catalog, namespace, tables }
    }
}

#[async_trait]
impl datafusion::catalog::SchemaProvider for IcebergSchemaProvider {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn table_names(&self) -> Vec<String> {
        self.tables.iter().map(|t| t.name.clone()).collect()
    }

    async fn table(&self, name: &str) -> Option<Arc<dyn TableProvider>> {
        let identifier = crate::catalog::TableIdentifier::with_namespace(&self.namespace, name);
        
        match self.catalog.load_table(&identifier).await {
            Ok(table) => {
                match IcebergTableProvider::new(table) {
                    Ok(provider) => Some(Arc::new(provider)),
                    Err(_) => None,
                }
            }
            Err(_) => None,
        }
    }

    fn register_table(
        &self,
        _name: String,
        _table: Arc<dyn TableProvider>,
    ) -> datafusion::error::Result<Option<Arc<dyn TableProvider>>> {
        Err(DataFusionError::NotImplemented("Registering tables not implemented".to_string()))
    }

    fn deregister_table(
        &self,
        _name: &str,
    ) -> datafusion::error::Result<Option<Arc<dyn TableProvider>>> {
        Err(DataFusionError::NotImplemented("Deregistering tables not implemented".to_string()))
    }
}
