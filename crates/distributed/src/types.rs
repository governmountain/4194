use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct QueryId(pub Uuid);

impl QueryId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn to_string(&self) -> String {
        self.0.to_string()
    }

    pub fn parse_str(s: &str) -> Result<Self, uuid::Error> {
        Uuid::parse_str(s).map(Self::from_uuid)
    }
}

impl Default for QueryId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TaskId(pub Uuid);

impl TaskId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn to_string(&self) -> String {
        self.0.to_string()
    }
}

impl Default for TaskId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExecutorId(pub String);

impl ExecutorId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn to_string(&self) -> String {
        self.0.clone()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStatus {
    Pending,
    Scheduled,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueryStatus {
    Queued,
    Planning,
    Optimizing,
    Scheduling,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryInfo {
    pub id: QueryId,
    pub status: QueryStatus,
    pub sql: Option<String>,
    pub submitted_at: u64,
    pub started_at: Option<u64>,
    pub completed_at: Option<u64>,
    pub total_tasks: usize,
    pub completed_tasks: usize,
    pub failed_tasks: usize,
    pub error_message: Option<String>,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskInfo {
    pub id: TaskId,
    pub query_id: QueryId,
    pub status: TaskStatus,
    pub stage_id: usize,
    pub partition: usize,
    pub executor_id: Option<ExecutorId>,
    pub created_at: u64,
    pub scheduled_at: Option<u64>,
    pub started_at: Option<u64>,
    pub completed_at: Option<u64>,
    pub duration_ms: Option<u64>,
    pub input_rows: Option<u64>,
    pub output_rows: Option<u64>,
    pub input_bytes: Option<u64>,
    pub output_bytes: Option<u64>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutorInfo {
    pub id: ExecutorId,
    pub address: String,
    pub port: u16,
    pub status: ExecutorStatus,
    pub registered_at: u64,
    pub last_heartbeat_at: u64,
    pub cpu_cores: usize,
    pub memory_bytes: u64,
    pub running_tasks: usize,
    pub max_tasks: usize,
    #[serde(default)]
    pub tags: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExecutorStatus {
    Idle,
    Active,
    Overloaded,
    Unresponsive,
    Dead,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerConfig {
    pub executor_id: ExecutorId,
    pub host: String,
    pub port: u16,
    pub coordinator_address: String,
    pub coordinator_port: u16,
    pub cpu_cores: usize,
    pub memory_bytes: u64,
    pub max_concurrent_tasks: usize,
    pub heartbeat_interval_ms: u64,
    pub task_timeout_ms: u64,
    #[serde(default)]
    pub tags: HashMap<String, String>,
}

impl Default for WorkerConfig {
    fn default() -> Self {
        let num_cpus = num_cpus::get();
        Self {
            executor_id: ExecutorId::new(format!("executor-{}", Uuid::new_v4())),
            host: "127.0.0.1".to_string(),
            port: 0,
            coordinator_address: "127.0.0.1".to_string(),
            coordinator_port: 50051,
            cpu_cores: num_cpus,
            memory_bytes: 1024 * 1024 * 1024,
            max_concurrent_tasks: num_cpus,
            heartbeat_interval_ms: 1000,
            task_timeout_ms: 30000,
            tags: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoordinatorConfig {
    pub host: String,
    pub port: u16,
    pub scheduler_threads: usize,
    pub max_concurrent_queries: usize,
    pub query_timeout_ms: u64,
    pub task_heartbeat_timeout_ms: u64,
    pub executor_heartbeat_timeout_ms: u64,
    pub enable_task_retries: bool,
    pub max_task_retries: usize,
}

impl Default for CoordinatorConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 50051,
            scheduler_threads: num_cpus::get(),
            max_concurrent_queries: 100,
            query_timeout_ms: 300000,
            task_heartbeat_timeout_ms: 30000,
            executor_heartbeat_timeout_ms: 60000,
            enable_task_retries: true,
            max_task_retries: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionStats {
    pub total_queries: u64,
    pub succeeded_queries: u64,
    pub failed_queries: u64,
    pub total_tasks: u64,
    pub succeeded_tasks: u64,
    pub failed_tasks: u64,
    pub total_executors: usize,
    pub active_executors: usize,
    pub total_rows_processed: u64,
    pub total_bytes_processed: u64,
    pub avg_query_duration_ms: Option<u64>,
    pub avg_task_duration_ms: Option<u64>,
}

impl Default for ExecutionStats {
    fn default() -> Self {
        Self {
            total_queries: 0,
            succeeded_queries: 0,
            failed_queries: 0,
            total_tasks: 0,
            succeeded_tasks: 0,
            failed_tasks: 0,
            total_executors: 0,
            active_executors: 0,
            total_rows_processed: 0,
            total_bytes_processed: 0,
            avg_query_duration_ms: None,
            avg_task_duration_ms: None,
        }
    }
}
