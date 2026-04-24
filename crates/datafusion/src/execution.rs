use crate::context::QueryContext;
use qengine_core::dataframe::DataFrame;
use qengine_core::error::{QueryEngineError, Result};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::physical_plan::{ExecutionPlan, SendableRecordBatchStream};
use datafusion::prelude::*;
use futures::StreamExt;
use std::sync::Arc;
use tracing::{debug, info};

pub struct ExecutionEngine {
    context: QueryContext,
}

impl ExecutionEngine {
    pub fn new(context: QueryContext) -> Self {
        Self { context }
    }

    pub async fn execute_sql(&self, sql: &str) -> Result<Vec<RecordBatch>> {
        info!("Executing SQL: {}", sql);
        
        let df = self.context.sql(sql).await?;
        let batches = df.collect().await?;
        
        debug!("Executed SQL, got {} batches", batches.len());
        Ok(batches)
    }

    pub async fn execute_dataframe(&self, df: DataFrame) -> Result<Vec<RecordBatch>> {
        debug!("Executing DataFrame");
        let batches = df.collect().await?;
        debug!("Executed DataFrame, got {} batches", batches.len());
        Ok(batches)
    }

    pub async fn execute_stream(&self, df: DataFrame) -> Result<SendableRecordBatchStream> {
        debug!("Executing DataFrame as stream");
        let task_ctx = self.context.session_state().task_ctx();
        let physical_plan = df.df.create_physical_plan().await?;
        let stream = physical_plan.execute(0, task_ctx)?;
        Ok(stream)
    }

    pub async fn explain(&self, df: DataFrame, verbose: bool) -> Result<()> {
        let plan = df.df.explain(verbose, false)?;
        plan.show().await?;
        Ok(())
    }

    pub fn context(&self) -> &QueryContext {
        &self.context
    }

    pub async fn create_physical_plan(&self, df: DataFrame) -> Result<Arc<dyn ExecutionPlan>> {
        let plan = df.df.create_physical_plan().await?;
        Ok(plan)
    }
}

pub struct QueryResult {
    batches: Vec<RecordBatch>,
}

impl QueryResult {
    pub fn new(batches: Vec<RecordBatch>) -> Self {
        Self { batches }
    }

    pub fn batches(&self) -> &[RecordBatch] {
        &self.batches
    }

    pub fn into_batches(self) -> Vec<RecordBatch> {
        self.batches
    }

    pub fn row_count(&self) -> usize {
        self.batches.iter().map(|b| b.num_rows()).sum()
    }

    pub fn schema(&self) -> Option<arrow::datatypes::SchemaRef> {
        self.batches.first().map(|b| b.schema())
    }
}

pub struct BatchIterator {
    batches: Vec<RecordBatch>,
    current: usize,
}

impl BatchIterator {
    pub fn new(batches: Vec<RecordBatch>) -> Self {
        Self { batches, current: 0 }
    }
}

impl Iterator for BatchIterator {
    type Item = RecordBatch;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current < self.batches.len() {
            let batch = self.batches[self.current].clone();
            self.current += 1;
            Some(batch)
        } else {
            None
        }
    }
}
