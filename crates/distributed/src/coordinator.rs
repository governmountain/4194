use crate::types::*;
use crate::scheduler::*;
use crate::task::*;
use qengine_core::error::{QueryEngineError, Result};
use qengine_datafusion::context::QueryContext;
use datafusion::physical_plan::ExecutionPlan;
use datafusion::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

pub struct Coordinator {
    config: CoordinatorConfig,
    scheduler: Arc<SimpleTaskScheduler>,
    query_context: QueryContext,
    queries: RwLock<HashMap<QueryId, QueryInfo>>,
}

impl Coordinator {
    pub fn new(config: CoordinatorConfig, query_context: QueryContext) -> Self {
        let scheduler = Arc::new(SimpleTaskScheduler::new(config.clone()));
        
        Self {
            config,
            scheduler,
            query_context,
            queries: RwLock::new(HashMap::new()),
        }
    }

    pub fn scheduler(&self) -> Arc<SimpleTaskScheduler> {
        self.scheduler.clone()
    }

    pub async fn submit_query(&self, sql: &str) -> Result<QueryId> {
        let query_id = QueryId::new();
        info!("Submitting query {}: {}", query_id.to_string(), sql);

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        let query_info = QueryInfo {
            id: query_id.clone(),
            status: QueryStatus::Queued,
            sql: Some(sql.to_string()),
            submitted_at: now,
            started_at: None,
            completed_at: None,
            total_tasks: 0,
            completed_tasks: 0,
            failed_tasks: 0,
            error_message: None,
            metadata: HashMap::new(),
        };

        let mut queries = self.queries.write().await;
        queries.insert(query_id.clone(), query_info);

        let scheduler = self.scheduler.clone();
        let query_id_clone = query_id.clone();
        let sql_clone = sql.to_string();
        let query_context = self.query_context.clone();

        tokio::spawn(async move {
            if let Err(e) = Self::execute_query_plan(
                query_id_clone,
                sql_clone,
                query_context,
                scheduler,
            ).await {
                error!("Query execution failed: {}", e);
            }
        });

        Ok(query_id)
    }

    async fn execute_query_plan(
        query_id: QueryId,
        sql: String,
        query_context: QueryContext,
        scheduler: Arc<SimpleTaskScheduler>,
    ) -> Result<()> {
        info!("Planning query: {}", query_id.to_string());

        let df = query_context.sql(&sql).await?;
        let physical_plan = df.df.create_physical_plan().await?;

        let tasks = Self::split_plan_to_tasks(
            query_id.clone(),
            physical_plan,
        )?;

        info!("Query {} split into {} tasks", query_id.to_string(), tasks.len());

        for task in tasks {
            scheduler.submit_task(task).await?;
        }

        Ok(())
    }

    fn split_plan_to_tasks(
        query_id: QueryId,
        plan: Arc<dyn ExecutionPlan>,
    ) -> Result<Vec<TaskSpec>> {
        let output_partitioning = plan.output_partitioning();
        let partition_count = output_partitioning.partition_count();

        let mut tasks = Vec::new();

        for partition in 0..partition_count {
            let task_id = TaskId::new();
            
            let plan_bytes = Vec::new();

            let task = TaskSpec {
                task_id,
                query_id: query_id.clone(),
                stage_id: 0,
                partition,
                plan_bytes,
                input_partitions: Vec::new(),
                output_partition: Some(partition),
                dependencies: Vec::new(),
                resources: TaskResourceRequirements::default(),
            };

            tasks.push(task);
        }

        Ok(tasks)
    }

    pub async fn get_query_status(&self, query_id: &QueryId) -> Result<QueryStatus> {
        let queries = self.queries.read().await;
        queries.get(query_id)
            .map(|q| q.status.clone())
            .ok_or_else(|| QueryEngineError::InternalError(format!("Query not found: {:?}", query_id)))
    }

    pub async fn get_query_info(&self, query_id: &QueryId) -> Result<QueryInfo> {
        let queries = self.queries.read().await;
        queries.get(query_id)
            .cloned()
            .ok_or_else(|| QueryEngineError::InternalError(format!("Query not found: {:?}", query_id)))
    }

    pub async fn cancel_query(&self, query_id: &QueryId) -> Result<()> {
        info!("Cancelling query: {}", query_id.to_string());

        let tasks = self.scheduler.list_tasks(Some(query_id)).await?;
        for task in tasks {
            self.scheduler.cancel_task(&task.id).await?;
        }

        let mut queries = self.queries.write().await;
        if let Some(info) = queries.get_mut(query_id) {
            info.status = QueryStatus::Cancelled;
        }

        Ok(())
    }

    pub async fn list_queries(&self) -> Result<Vec<QueryInfo>> {
        let queries = self.queries.read().await;
        Ok(queries.values().cloned().collect())
    }

    pub async fn register_executor(&self, executor: ExecutorInfo) -> Result<()> {
        self.scheduler.register_executor(executor).await
    }

    pub async fn unregister_executor(&self, executor_id: &ExecutorId) -> Result<()> {
        self.scheduler.unregister_executor(executor_id).await
    }

    pub async fn list_executors(&self) -> Result<Vec<ExecutorInfo>> {
        Ok(self.scheduler.available_executors().await)
    }

    pub async fn stats(&self) -> Result<ExecutionStats> {
        let queries = self.queries.read().await;
        
        let mut succeeded = 0;
        let mut failed = 0;
        let mut total_duration = 0u64;
        let mut completed_count = 0;

        for query in queries.values() {
            match query.status {
                QueryStatus::Completed => {
                    succeeded += 1;
                    if let (Some(start), Some(end)) = (query.started_at, query.completed_at) {
                        total_duration += end - start;
                        completed_count += 1;
                    }
                }
                QueryStatus::Failed => {
                    failed += 1;
                }
                _ => {}
            }
        }

        let executors = self.list_executors().await?;
        let active_executors = executors.len();

        let avg_query_duration = if completed_count > 0 {
            Some(total_duration / completed_count)
        } else {
            None
        };

        Ok(ExecutionStats {
            total_queries: queries.len() as u64,
            succeeded_queries: succeeded,
            failed_queries: failed,
            total_tasks: 0,
            succeeded_tasks: 0,
            failed_tasks: 0,
            total_executors: active_executors,
            active_executors,
            total_rows_processed: 0,
            total_bytes_processed: 0,
            avg_query_duration_ms: avg_query_duration,
            avg_task_duration_ms: None,
        })
    }
}
