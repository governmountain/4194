use crate::types::*;
use qengine_core::error::{QueryEngineError, Result};
use arrow::record_batch::RecordBatch;
use datafusion::physical_plan::{ExecutionPlan, SendableRecordBatchStream};
use datafusion::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::{mpsc, oneshot};
use tracing::{debug, error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskSpec {
    pub task_id: TaskId,
    pub query_id: QueryId,
    pub stage_id: usize,
    pub partition: usize,
    pub plan_bytes: Vec<u8>,
    pub input_partitions: Vec<usize>,
    pub output_partition: Option<usize>,
    #[serde(default)]
    pub dependencies: Vec<TaskId>,
    #[serde(default)]
    pub resources: TaskResourceRequirements,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TaskResourceRequirements {
    pub cpu_cores: Option<usize>,
    pub memory_bytes: Option<u64>,
    pub priority: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResult {
    pub task_id: TaskId,
    pub query_id: QueryId,
    pub executor_id: ExecutorId,
    pub status: TaskStatus,
    pub start_time_ms: u64,
    pub end_time_ms: u64,
    pub input_rows: u64,
    pub output_rows: u64,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub error_message: Option<String>,
    pub output_locations: Vec<String>,
}

#[derive(Debug)]
pub struct RunningTask {
    pub task_id: TaskId,
    pub query_id: QueryId,
    pub start_time: Instant,
    pub input_rows: u64,
    pub output_rows: u64,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub cancel_sender: Option<oneshot::Sender<()>>,
}

impl RunningTask {
    pub fn new(task_id: TaskId, query_id: QueryId) -> Self {
        Self {
            task_id,
            query_id,
            start_time: Instant::now(),
            input_rows: 0,
            output_rows: 0,
            input_bytes: 0,
            output_bytes: 0,
            cancel_sender: None,
        }
    }

    pub fn duration_ms(&self) -> u64 {
        self.start_time.elapsed().as_millis() as u64
    }
}

pub struct TaskRunner {
    task_id: TaskId,
    query_id: QueryId,
    executor_id: ExecutorId,
}

impl TaskRunner {
    pub fn new(task_id: TaskId, query_id: QueryId, executor_id: ExecutorId) -> Self {
        Self {
            task_id,
            query_id,
            executor_id,
        }
    }

    pub async fn execute(
        &self,
        plan: Arc<dyn ExecutionPlan>,
        context: SessionState,
    ) -> Result<TaskResult> {
        info!("Executing task {} for query {}", self.task_id.to_string(), self.query_id.to_string());

        let start_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        let task_ctx = context.task_ctx();
        let mut stream = plan.execute(0, task_ctx)
            .map_err(|e| QueryEngineError::ExecutionError(e.to_string()))?;

        let mut input_rows = 0;
        let mut output_rows = 0;
        let mut input_bytes = 0;
        let mut output_bytes = 0;
        let mut error_message = None;
        let output_locations = Vec::new();

        loop {
            match stream.next().await {
                Some(Ok(batch)) => {
                    output_rows += batch.num_rows() as u64;
                    output_bytes += batch.get_array_memory_size() as u64;
                    debug!("Task {} processed batch with {} rows", self.task_id.to_string(), batch.num_rows());
                }
                Some(Err(e)) => {
                    error!("Task {} failed: {}", self.task_id.to_string(), e);
                    error_message = Some(e.to_string());
                    break;
                }
                None => {
                    debug!("Task {} completed successfully", self.task_id.to_string());
                    break;
                }
            }
        }

        let end_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        let status = if error_message.is_some() {
            TaskStatus::Failed
        } else {
            TaskStatus::Completed
        };

        Ok(TaskResult {
            task_id: self.task_id.clone(),
            query_id: self.query_id.clone(),
            executor_id: self.executor_id.clone(),
            status,
            start_time_ms: start_time,
            end_time_ms: end_time,
            input_rows,
            output_rows,
            input_bytes,
            output_bytes,
            error_message,
            output_locations,
        })
    }
}

pub enum TaskEvent {
    TaskSubmitted(TaskSpec),
    TaskScheduled(TaskId, ExecutorId),
    TaskStarted(TaskId),
    TaskCompleted(TaskResult),
    TaskFailed(TaskId, String),
    TaskCancelled(TaskId),
}
