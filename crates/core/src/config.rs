use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineConfig {
    pub execution: ExecutionConfig,
    pub optimizer: OptimizerConfig,
    pub storage: StorageConfig,
    pub distributed: DistributedConfig,
    #[serde(default)]
    pub custom: HashMap<String, String>,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            execution: ExecutionConfig::default(),
            optimizer: OptimizerConfig::default(),
            storage: StorageConfig::default(),
            distributed: DistributedConfig::default(),
            custom: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionConfig {
    pub target_partitions: usize,
    pub batch_size: usize,
    pub memory_limit: Option<usize>,
    pub enable_parallelism: bool,
    pub enable_repartition: bool,
}

impl Default for ExecutionConfig {
    fn default() -> Self {
        Self {
            target_partitions: num_cpus::get(),
            batch_size: 8192,
            memory_limit: None,
            enable_parallelism: true,
            enable_repartition: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizerConfig {
    pub enable_filter_pushdown: bool,
    pub enable_predicate_pushdown: bool,
    pub enable_projection_pushdown: bool,
    pub enable_constant_folding: bool,
    pub enable_common_subexpression_elimination: bool,
    pub enable_filter_combining: bool,
    pub enable_join_reordering: bool,
    pub enable_statistics_based_optimization: bool,
    pub max_passes: usize,
}

impl Default for OptimizerConfig {
    fn default() -> Self {
        Self {
            enable_filter_pushdown: true,
            enable_predicate_pushdown: true,
            enable_projection_pushdown: true,
            enable_constant_folding: true,
            enable_common_subexpression_elimination: true,
            enable_filter_combining: true,
            enable_join_reordering: true,
            enable_statistics_based_optimization: true,
            max_passes: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    pub default_catalog: String,
    pub default_schema: String,
    pub data_dir: Option<String>,
    pub enable_caching: bool,
    pub cache_dir: Option<String>,
    pub cache_size: usize,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            default_catalog: "default".to_string(),
            default_schema: "public".to_string(),
            data_dir: None,
            enable_caching: true,
            cache_dir: None,
            cache_size: 1024 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributedConfig {
    pub enable_distributed_execution: bool,
    pub coordinator_address: Option<String>,
    pub executor_count: usize,
    pub heartbeat_interval_ms: u64,
    pub task_timeout_ms: u64,
}

impl Default for DistributedConfig {
    fn default() -> Self {
        Self {
            enable_distributed_execution: false,
            coordinator_address: None,
            executor_count: num_cpus::get(),
            heartbeat_interval_ms: 1000,
            task_timeout_ms: 30000,
        }
    }
}

impl EngineConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_execution(mut self, execution: ExecutionConfig) -> Self {
        self.execution = execution;
        self
    }

    pub fn with_optimizer(mut self, optimizer: OptimizerConfig) -> Self {
        self.optimizer = optimizer;
        self
    }

    pub fn with_storage(mut self, storage: StorageConfig) -> Self {
        self.storage = storage;
        self
    }

    pub fn with_distributed(mut self, distributed: DistributedConfig) -> Self {
        self.distributed = distributed;
        self
    }

    pub fn set_custom(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.custom.insert(key.into(), value.into());
    }

    pub fn get_custom(&self, key: &str) -> Option<&String> {
        self.custom.get(key)
    }
}
