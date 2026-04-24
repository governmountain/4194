use crate::types::*;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

#[async_trait]
pub trait ServiceDiscovery: Send + Sync {
    async fn register(&self, service: ServiceInfo) -> Result<(), DiscoveryError>;
    
    async fn deregister(&self, service_id: &str) -> Result<(), DiscoveryError>;
    
    async fn discover(&self, service_type: &str) -> Result<Vec<ServiceInfo>, DiscoveryError>;
    
    async fn get_service(&self, service_id: &str) -> Result<Option<ServiceInfo>, DiscoveryError>;
    
    async fn health_check(&self, service_id: &str) -> Result<HealthStatus, DiscoveryError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInfo {
    pub service_id: String,
    pub service_type: String,
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub tags: HashMap<String, String>,
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealthStatus {
    Healthy,
    Unhealthy,
    Unknown,
}

#[derive(Debug, thiserror::Error)]
pub enum DiscoveryError {
    #[error("Service not found: {0}")]
    NotFound(String),
    
    #[error("Service already exists: {0}")]
    AlreadyExists(String),
    
    #[error("Discovery backend error: {0}")]
    BackendError(String),
    
    #[error("Timeout: {0}")]
    Timeout(String),
}

pub struct InMemoryDiscovery {
    services: RwLock<HashMap<String, ServiceInfo>>,
    health_status: RwLock<HashMap<String, (HealthStatus, u64)>>,
}

impl InMemoryDiscovery {
    pub fn new() -> Self {
        Self {
            services: RwLock::new(HashMap::new()),
            health_status: RwLock::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl ServiceDiscovery for InMemoryDiscovery {
    async fn register(&self, service: ServiceInfo) -> Result<(), DiscoveryError> {
        info!("Registering service: {} ({})", service.service_id, service.service_type);
        
        let mut services = self.services.write().await;
        
        if services.contains_key(&service.service_id) {
            return Err(DiscoveryError::AlreadyExists(service.service_id));
        }
        
        services.insert(service.service_id.clone(), service.clone());
        
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        
        let mut health = self.health_status.write().await;
        health.insert(service.service_id, (HealthStatus::Healthy, now));
        
        Ok(())
    }

    async fn deregister(&self, service_id: &str) -> Result<(), DiscoveryError> {
        info!("Deregistering service: {}", service_id);
        
        let mut services = self.services.write().await;
        
        if !services.contains_key(service_id) {
            return Err(DiscoveryError::NotFound(service_id.to_string()));
        }
        
        services.remove(service_id);
        
        let mut health = self.health_status.write().await;
        health.remove(service_id);
        
        Ok(())
    }

    async fn discover(&self, service_type: &str) -> Result<Vec<ServiceInfo>, DiscoveryError> {
        debug!("Discovering services of type: {}", service_type);
        
        let services = self.services.read().await;
        
        let matching: Vec<ServiceInfo> = services.values()
            .filter(|s| s.service_type == service_type)
            .cloned()
            .collect();
        
        Ok(matching)
    }

    async fn get_service(&self, service_id: &str) -> Result<Option<ServiceInfo>, DiscoveryError> {
        let services = self.services.read().await;
        Ok(services.get(service_id).cloned())
    }

    async fn health_check(&self, service_id: &str) -> Result<HealthStatus, DiscoveryError> {
        let health = self.health_status.read().await;
        
        match health.get(service_id) {
            Some((status, _)) => Ok(status.clone()),
            None => Err(DiscoveryError::NotFound(service_id.to_string())),
        }
    }
}

impl Default for InMemoryDiscovery {
    fn default() -> Self {
        Self::new()
    }
}

pub struct DiscoveryClient {
    discovery: Arc<dyn ServiceDiscovery>,
    service_type: String,
}

impl DiscoveryClient {
    pub fn new(discovery: Arc<dyn ServiceDiscovery>, service_type: &str) -> Self {
        Self {
            discovery,
            service_type: service_type.to_string(),
        }
    }

    pub async fn register_executor(
        &self,
        executor_id: &ExecutorId,
        host: &str,
        port: u16,
        tags: HashMap<String, String>,
    ) -> Result<(), DiscoveryError> {
        let service = ServiceInfo {
            service_id: executor_id.to_string(),
            service_type: "executor".to_string(),
            host: host.to_string(),
            port,
            tags,
            metadata: HashMap::new(),
        };
        
        self.discovery.register(service).await
    }

    pub async fn register_coordinator(
        &self,
        host: &str,
        port: u16,
    ) -> Result<(), DiscoveryError> {
        let service = ServiceInfo {
            service_id: format!("coordinator-{}", uuid::Uuid::new_v4()),
            service_type: "coordinator".to_string(),
            host: host.to_string(),
            port,
            tags: HashMap::new(),
            metadata: HashMap::new(),
        };
        
        self.discovery.register(service).await
    }

    pub async fn discover_executors(&self) -> Result<Vec<ServiceInfo>, DiscoveryError> {
        self.discovery.discover("executor").await
    }

    pub async fn discover_coordinators(&self) -> Result<Vec<ServiceInfo>, DiscoveryError> {
        self.discovery.discover("coordinator").await
    }
}
