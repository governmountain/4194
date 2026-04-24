use crate::types::*;
use crate::task::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CoordinatorMessage {
    Heartbeat(HeartbeatRequest),
    RegisterExecutor(RegisterExecutorRequest),
    UnregisterExecutor(UnregisterExecutorRequest),
    SubmitTask(SubmitTaskRequest),
    CancelTask(CancelTaskRequest),
    GetTaskStatus(GetTaskStatusRequest),
    SubmitQuery(SubmitQueryRequest),
    GetQueryStatus(GetQueryStatusRequest),
    CancelQuery(CancelQueryRequest),
    ListQueries(ListQueriesRequest),
    ListExecutors(ListExecutorsRequest),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExecutorMessage {
    HeartbeatResponse(HeartbeatResponse),
    RegisterExecutorResponse(RegisterExecutorResponse),
    UnregisterExecutorResponse(UnregisterExecutorResponse),
    SubmitTaskResponse(SubmitTaskResponse),
    CancelTaskResponse(CancelTaskResponse),
    TaskStatusResponse(TaskStatusResponse),
    TaskComplete(TaskCompleteNotification),
    TaskFailed(TaskFailedNotification),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatRequest {
    pub executor_id: ExecutorId,
    pub timestamp_ms: u64,
    pub running_tasks: usize,
    pub max_tasks: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatResponse {
    pub accepted: bool,
    pub next_heartbeat_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterExecutorRequest {
    pub executor_id: ExecutorId,
    pub host: String,
    pub port: u16,
    pub cpu_cores: usize,
    pub memory_bytes: u64,
    pub max_tasks: usize,
    #[serde(default)]
    pub tags: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterExecutorResponse {
    pub success: bool,
    #[serde(default)]
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnregisterExecutorRequest {
    pub executor_id: ExecutorId,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnregisterExecutorResponse {
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitTaskRequest {
    pub task: TaskSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitTaskResponse {
    pub accepted: bool,
    #[serde(default)]
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelTaskRequest {
    pub task_id: TaskId,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelTaskResponse {
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTaskStatusRequest {
    pub task_id: TaskId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStatusResponse {
    pub task_id: TaskId,
    pub status: TaskStatus,
    #[serde(default)]
    pub info: Option<TaskInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskCompleteNotification {
    pub task_result: TaskResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskFailedNotification {
    pub task_id: TaskId,
    pub query_id: QueryId,
    pub error_message: String,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitQueryRequest {
    pub sql: String,
    #[serde(default)]
    pub options: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitQueryResponse {
    pub query_id: QueryId,
    pub success: bool,
    #[serde(default)]
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetQueryStatusRequest {
    pub query_id: QueryId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetQueryStatusResponse {
    pub query_id: QueryId,
    pub status: QueryStatus,
    #[serde(default)]
    pub info: Option<QueryInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelQueryRequest {
    pub query_id: QueryId,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelQueryResponse {
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListQueriesRequest {
    #[serde(default)]
    pub status_filter: Option<Vec<QueryStatus>>,
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListQueriesResponse {
    pub queries: Vec<QueryInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListExecutorsRequest {
    #[serde(default)]
    pub include_dead: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListExecutorsResponse {
    pub executors: Vec<ExecutorInfo>,
}
