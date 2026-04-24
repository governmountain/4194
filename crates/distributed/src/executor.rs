use crate::types::*;
use crate::task::*;
use qengine_core::error::{QueryEngineError, Result};
use datafusion::execution::context::SessionState;
use datafusion::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

pub struct Executor {
    config: WorkerConfig,
    session_state: SessionState,
    running_tasks: RwLock<HashMap<TaskId, RunningTask>>,
    completed_tasks: RwLock<HashMap<TaskId, TaskResult>>,
}

impl Executor {
    pub fn new(config: WorkerConfig) -> Self {
        let session_config = SessionConfig::new()
            .with_target_partitions(config.cpu_cores)
            .with_batch_size(8192);
        
        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(config.cpu_cores)
                .enable_all()
                .build()
                .expect("Failed to create tokio runtime"),
        );
        
        let session_state = SessionContext::new_with_config_rt(session_config, runtime)
            .state();

        Self {
            config,
            session_state,
            running_tasks: RwLock::new(HashMap::new()),
            completed_tasks: RwLock::new(HashMap::new()),
        }
    }

    pub fn id(&self) -> &ExecutorId {
        &self.config.executor_id
    }

    pub fn config(&self) -> &WorkerConfig {
        &self.config
    }

    pub async fn info(&self) -> ExecutorInfo {
        let running = self.running_tasks.read().await;
        
        ExecutorInfo {
            id: self.config.executor_id.clone(),
            address: self.config.host.clone(),
            port: self.config.port,
            status: if running.len() >= self.config.max_concurrent_tasks {
                ExecutorStatus::Overloaded
            } else if running.is_empty() {
                ExecutorStatus::Idle
            } else {
                ExecutorStatus::Active
            },
            registered_at: 0,
            last_heartbeat_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            cpu_cores: self.config.cpu_cores,
            memory_bytes: self.config.memory_bytes,
            running_tasks: running.len(),
            max_tasks: self.config.max_concurrent_tasks,
            tags: self.config.tags.clone(),
        }
    }

    pub async fn submit_task(&self, task: TaskSpec) -> Result<TaskId> {
        info!("Executor {} received task: {:?}", self.id().to_string(), task.task_id);
        
        let running = self.running_tasks.read().await;
        if running.len() >= self.config.max_concurrent_tasks {
            return Err(QueryEngineError::InternalError(
                "Executor is overloaded".to_string()
            ));
        }
        drop(running);

        let running_task = RunningTask::new(task.task_id.clone(), task.query_id.clone());
        
        let mut running = self.running_tasks.write().await;
        running.insert(task.task_id.clone(), running_task);

        let task_id = task.task_id.clone();
        let query_id = task.query_id.clone();
        let executor_id = self.id().clone();
        let session_state = self.session_state.clone();

        tokio::spawn(async move {
            let runner = TaskRunner::new(task_id.clone(), query_id, executor_id);
            
            let result = match Self::deserialize_plan(&task.plan_bytes) {
                Ok(plan) => {
                    runner.execute(plan, session_state).await
                }
                Err(e) => {
                    error!("Failed to deserialize plan for task {:?}: {}", task_id, e);
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_millis() as u64;
                    Ok(TaskResult {
                        task_id: task_id.clone(),
                        query_id: task.query_id.clone(),
                        executor_id: runner.executor_id,
                        status: TaskStatus::Failed,
                        start_time_ms: now,
                        end_time_ms: now,
                        input_rows: 0,
                        output_rows: 0,
                        input_bytes: 0,
                        output_bytes: 0,
                        error_message: Some(e.to_string()),
                        output_locations: Vec::new(),
                    })
                }
            };

            match result {
                Ok(task_result) => {
                    info!("Task {:?} completed with status: {:?}", task_id, task_result.status);
                }
                Err(e) => {
                    error!("Task {:?} failed: {}", task_id, e);
                }
            }
        });

        Ok(task_id)
    }

    pub async fn get_task_status(&self, task_id: &TaskId) -> Result<TaskStatus> {
        let running = self.running_tasks.read().await;
        if running.contains_key(task_id) {
            return Ok(TaskStatus::Running);
        }

        let completed = self.completed_tasks.read().await;
        if let Some(result) = completed.get(task_id) {
            return Ok(result.status.clone());
        }

        Err(QueryEngineError::InternalError(format!("Task not found: {:?}", task_id)))
    }

    pub async fn get_task_result(&self, task_id: &TaskId) -> Result<Option<TaskResult>> {
        let completed = self.completed_tasks.read().await;
        Ok(completed.get(task_id).cloned())
    }

    pub async fn cancel_task(&self, task_id: &TaskId) -> Result<()> {
        info!("Cancelling task: {:?}", task_id);
        
        let mut running = self.running_tasks.write().await;
        running.remove(task_id);
        
        Ok(())
    }

    pub async fn running_task_count(&self) -> usize {
        let running = self.running_tasks.read().await;
        running.len()
    }

    fn deserialize_plan(_bytes: &[u8]) -> Result<Arc<dyn ExecutionPlan>> {
        Err(QueryEngineError::NotImplemented("Plan deserialization not implemented".to_string()))
    }
}
