use crate::types::*;
use crate::task::*;
use qengine_core::error::{QueryEngineError, Result};
use async_trait::async_trait;
use std::collections::{HashMap, VecDeque, BinaryHeap};
use std::cmp::Ordering;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

#[async_trait]
pub trait TaskScheduler: Send + Sync {
    async fn submit_task(&self, task: TaskSpec) -> Result<()>;
    
    async fn cancel_task(&self, task_id: &TaskId) -> Result<()>;
    
    async fn get_task_status(&self, task_id: &TaskId) -> Result<TaskStatus>;
    
    async fn list_tasks(&self, query_id: Option<&QueryId>) -> Result<Vec<TaskInfo>>;
    
    async fn available_executors(&self) -> Vec<ExecutorInfo>;
    
    async fn schedule(&self);
}

pub struct SimpleTaskScheduler {
    config: CoordinatorConfig,
    pending_tasks: RwLock<VecDeque<PendingTask>>,
    running_tasks: RwLock<HashMap<TaskId, RunningTaskInfo>>,
    completed_tasks: RwLock<HashMap<TaskId, TaskResult>>,
    executors: RwLock<HashMap<ExecutorId, ExecutorInfo>>,
}

struct PendingTask {
    task: TaskSpec,
    priority: u32,
    submitted_at: u64,
}

impl Ord for PendingTask {
    fn cmp(&self, other: &Self) -> Ordering {
        other.priority.cmp(&self.priority)
            .then_with(|| self.submitted_at.cmp(&other.submitted_at))
    }
}

impl PartialOrd for PendingTask {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for PendingTask {
    fn eq(&self, other: &Self) -> bool {
        self.task.task_id == other.task.task_id
    }
}

impl Eq for PendingTask {}

struct RunningTaskInfo {
    task: TaskSpec,
    executor_id: ExecutorId,
    started_at: u64,
}

impl SimpleTaskScheduler {
    pub fn new(config: CoordinatorConfig) -> Self {
        Self {
            config,
            pending_tasks: RwLock::new(VecDeque::new()),
            running_tasks: RwLock::new(HashMap::new()),
            completed_tasks: RwLock::new(HashMap::new()),
            executors: RwLock::new(HashMap::new()),
        }
    }

    pub async fn register_executor(&self, executor: ExecutorInfo) -> Result<()> {
        info!("Registering executor: {:?}", executor.id);
        let mut executors = self.executors.write().await;
        executors.insert(executor.id.clone(), executor);
        Ok(())
    }

    pub async fn unregister_executor(&self, executor_id: &ExecutorId) -> Result<()> {
        info!("Unregistering executor: {:?}", executor_id);
        let mut executors = self.executors.write().await;
        executors.remove(executor_id);
        Ok(())
    }

    pub async fn update_executor_heartbeat(&self, executor_id: &ExecutorId) -> Result<()> {
        let mut executors = self.executors.write().await;
        if let Some(executor) = executors.get_mut(executor_id) {
            executor.last_heartbeat_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64;
        }
        Ok(())
    }

    async fn select_executor(&self, task: &TaskSpec) -> Option<ExecutorInfo> {
        let executors = self.executors.read().await;
        
        let mut available: Vec<_> = executors.values()
            .filter(|e| e.status == ExecutorStatus::Idle || e.status == ExecutorStatus::Active)
            .filter(|e| e.running_tasks < e.max_tasks)
            .cloned()
            .collect();
        
        available.sort_by(|a, b| {
            let a_load = a.running_tasks as f64 / a.max_tasks as f64;
            let b_load = b.running_tasks as f64 / b.max_tasks as f64;
            a_load.partial_cmp(&b_load).unwrap_or(Ordering::Equal)
        });
        
        available.first().cloned()
    }
}

#[async_trait]
impl TaskScheduler for SimpleTaskScheduler {
    async fn submit_task(&self, task: TaskSpec) -> Result<()> {
        info!("Submitting task: {:?} for query: {:?}", task.task_id, task.query_id);
        
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        
        let priority = task.resources.priority.unwrap_or(0);
        
        let pending = PendingTask {
            task,
            priority,
            submitted_at: now,
        };
        
        let mut pending_tasks = self.pending_tasks.write().await;
        pending_tasks.push_back(pending);
        
        Ok(())
    }

    async fn cancel_task(&self, task_id: &TaskId) -> Result<()> {
        info!("Cancelling task: {:?}", task_id);
        
        let mut running_tasks = self.running_tasks.write().await;
        running_tasks.remove(task_id);
        
        let mut pending_tasks = self.pending_tasks.write().await;
        pending_tasks.retain(|t| &t.task.task_id != task_id);
        
        Ok(())
    }

    async fn get_task_status(&self, task_id: &TaskId) -> Result<TaskStatus> {
        let running = self.running_tasks.read().await;
        if running.contains_key(task_id) {
            return Ok(TaskStatus::Running);
        }
        
        let completed = self.completed_tasks.read().await;
        if let Some(result) = completed.get(task_id) {
            return Ok(result.status.clone());
        }
        
        let pending = self.pending_tasks.read().await;
        if pending.iter().any(|t| &t.task.task_id == task_id) {
            return Ok(TaskStatus::Pending);
        }
        
        Err(QueryEngineError::InternalError(format!("Task not found: {:?}", task_id)))
    }

    async fn list_tasks(&self, query_id: Option<&QueryId>) -> Result<Vec<TaskInfo>> {
        let mut tasks = Vec::new();
        
        let pending = self.pending_tasks.read().await;
        for pending_task in pending.iter() {
            if query_id.is_none() || Some(&pending_task.task.query_id) == query_id {
                tasks.push(TaskInfo {
                    id: pending_task.task.task_id.clone(),
                    query_id: pending_task.task.query_id.clone(),
                    status: TaskStatus::Pending,
                    stage_id: pending_task.task.stage_id,
                    partition: pending_task.task.partition,
                    executor_id: None,
                    created_at: pending_task.submitted_at,
                    scheduled_at: None,
                    started_at: None,
                    completed_at: None,
                    duration_ms: None,
                    input_rows: None,
                    output_rows: None,
                    input_bytes: None,
                    output_bytes: None,
                    error_message: None,
                });
            }
        }
        
        let running = self.running_tasks.read().await;
        for (task_id, info) in running.iter() {
            if query_id.is_none() || Some(&info.task.query_id) == query_id {
                tasks.push(TaskInfo {
                    id: task_id.clone(),
                    query_id: info.task.query_id.clone(),
                    status: TaskStatus::Running,
                    stage_id: info.task.stage_id,
                    partition: info.task.partition,
                    executor_id: Some(info.executor_id.clone()),
                    created_at: info.started_at,
                    scheduled_at: Some(info.started_at),
                    started_at: Some(info.started_at),
                    completed_at: None,
                    duration_ms: None,
                    input_rows: None,
                    output_rows: None,
                    input_bytes: None,
                    output_bytes: None,
                    error_message: None,
                });
            }
        }
        
        let completed = self.completed_tasks.read().await;
        for (task_id, result) in completed.iter() {
            if query_id.is_none() || Some(&result.query_id) == query_id {
                tasks.push(TaskInfo {
                    id: task_id.clone(),
                    query_id: result.query_id.clone(),
                    status: result.status.clone(),
                    stage_id: 0,
                    partition: 0,
                    executor_id: Some(result.executor_id.clone()),
                    created_at: result.start_time_ms,
                    scheduled_at: Some(result.start_time_ms),
                    started_at: Some(result.start_time_ms),
                    completed_at: Some(result.end_time_ms),
                    duration_ms: Some(result.end_time_ms - result.start_time_ms),
                    input_rows: Some(result.input_rows),
                    output_rows: Some(result.output_rows),
                    input_bytes: Some(result.input_bytes),
                    output_bytes: Some(result.output_bytes),
                    error_message: result.error_message.clone(),
                });
            }
        }
        
        Ok(tasks)
    }

    async fn available_executors(&self) -> Vec<ExecutorInfo> {
        let executors = self.executors.read().await;
        executors.values()
            .filter(|e| e.status == ExecutorStatus::Idle || e.status == ExecutorStatus::Active)
            .cloned()
            .collect()
    }

    async fn schedule(&self) {
        debug!("Running scheduler iteration");
        
        let mut pending_tasks = self.pending_tasks.write().await;
        
        while let Some(pending) = pending_tasks.pop_front() {
            if let Some(executor) = self.select_executor(&pending.task).await {
                info!("Scheduling task {:?} to executor {:?}", pending.task.task_id, executor.id);
                
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis() as u64;
                
                let running_info = RunningTaskInfo {
                    task: pending.task,
                    executor_id: executor.id.clone(),
                    started_at: now,
                };
                
                let mut running = self.running_tasks.write().await;
                running.insert(running_info.task.task_id.clone(), running_info);
                
                let mut executors = self.executors.write().await;
                if let Some(e) = executors.get_mut(&executor.id) {
                    e.running_tasks += 1;
                    if e.running_tasks >= e.max_tasks {
                        e.status = ExecutorStatus::Overloaded;
                    } else {
                        e.status = ExecutorStatus::Active;
                    }
                }
            } else {
                pending_tasks.push_front(pending);
                break;
            }
        }
    }
}
