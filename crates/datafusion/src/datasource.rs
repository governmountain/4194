use qengine_core::error::{QueryEngineError, Result};
use qengine_core::schema::Schema;
use arrow::datatypes::SchemaRef;
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::datasource::{TableProvider, TableType};
use datafusion::error::DataFusionError;
use datafusion::execution::context::SessionState;
use datafusion::logical_expr::{Expr, TableProviderFilterPushDown};
use datafusion::physical_plan::ExecutionPlan;
use async_trait::async_trait;
use std::any::Any;
use std::sync::Arc;
use tracing::debug;

#[async_trait]
pub trait DataSource: Send + Sync {
    fn name(&self) -> &str;
    
    fn schema(&self) -> Schema;
    
    async fn scan(
        &self,
        projection: Option<&Vec<usize>>,
        filters: &[Expr],
        limit: Option<usize>,
    ) -> Result<Vec<RecordBatch>>;
    
    async fn supports_filter_pushdown(&self, filter: &Expr) -> TableProviderFilterPushDown;
}

pub struct MemoryDataSource {
    name: String,
    schema: Schema,
    batches: Vec<RecordBatch>,
}

impl MemoryDataSource {
    pub fn new(name: impl Into<String>, schema: Schema, batches: Vec<RecordBatch>) -> Self {
        Self {
            name: name.into(),
            schema,
            batches,
        }
    }

    pub fn from_batches(name: impl Into<String>, batches: Vec<RecordBatch>) -> Self {
        let schema = if let Some(first) = batches.first() {
            Schema::from(first.schema().as_ref().clone())
        } else {
            Schema::new(Vec::new())
        };
        Self {
            name: name.into(),
            schema,
            batches,
        }
    }
}

#[async_trait]
impl DataSource for MemoryDataSource {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn schema(&self) -> Schema {
        self.schema.clone()
    }
    
    async fn scan(
        &self,
        projection: Option<&Vec<usize>>,
        _filters: &[Expr],
        limit: Option<usize>,
    ) -> Result<Vec<RecordBatch>> {
        let mut result = Vec::new();
        
        for batch in &self.batches {
            let projected = if let Some(proj) = projection {
                let columns: Vec<_> = proj.iter()
                    .map(|&i| batch.column(i).clone())
                    .collect();
                let projected_schema = Arc::new(
                    arrow::datatypes::Schema::new(
                        proj.iter()
                            .map(|&i| batch.schema().field(i).clone())
                            .collect()
                    )
                );
                RecordBatch::try_new(projected_schema, columns)?
            } else {
                batch.clone()
            };
            
            result.push(projected);
            
            if let Some(limit) = limit {
                if result.len() >= limit {
                    break;
                }
            }
        }
        
        Ok(result)
    }
    
    async fn supports_filter_pushdown(&self, _filter: &Expr) -> TableProviderFilterPushDown {
        TableProviderFilterPushDown::Unsupported
    }
}

pub struct DataSourceTableProvider {
    datasource: Arc<dyn DataSource>,
}

impl DataSourceTableProvider {
    pub fn new(datasource: Arc<dyn DataSource>) -> Self {
        Self { datasource }
    }
}

#[async_trait]
impl TableProvider for DataSourceTableProvider {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn schema(&self) -> SchemaRef {
        self.datasource.schema().to_arrow()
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
        debug!("Scanning datasource: {}", self.datasource.name());
        
        let batches = self.datasource.scan(projection, filters, limit).await
            .map_err(|e| DataFusionError::External(Box::new(e)))?;
        
        let schema = self.schema();
        
        let mem_table = datafusion::datasource::memory::MemTable::try_new(
            schema,
            vec![batches],
        )?;
        
        mem_table.scan(state, projection, filters, limit).await
    }

    fn supports_filter_pushdown(
        &self,
        filter: &Expr,
    ) -> datafusion::error::Result<TableProviderFilterPushDown> {
        let runtime = tokio::runtime::Runtime::new()
            .map_err(|e| DataFusionError::External(Box::new(e)))?;
        
        let result = runtime.block_on(self.datasource.supports_filter_pushdown(filter));
        Ok(result)
    }
}
