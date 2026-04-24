use qengine_core::error::{QueryEngineError, Result};
use async_trait::async_trait;
use bytes::Bytes;
use object_store::path::Path as ObjectPath;
use object_store::local::LocalFileSystem;
use object_store::memory::InMemory;
use object_store::aws::AmazonS3;
use object_store::azure::MicrosoftAzure;
use object_store::gcp::GoogleCloudStorage;
use object_store::ObjectStore;
use std::sync::Arc;
use tracing::debug;

#[async_trait]
pub trait StorageBackend: Send + Sync {
    fn name(&self) -> &str;
    
    async fn read(&self, path: &str) -> Result<Bytes>;
    
    async fn read_range(&self, path: &str, start: u64, end: u64) -> Result<Bytes>;
    
    async fn write(&self, path: &str, data: Bytes) -> Result<()>;
    
    async fn delete(&self, path: &str) -> Result<()>;
    
    async fn exists(&self, path: &str) -> Result<bool>;
    
    async fn list(&self, prefix: &str) -> Result<Vec<String>>;
}

pub struct LocalStorage {
    store: LocalFileSystem,
    base_path: String,
}

impl LocalStorage {
    pub fn new(base_path: impl Into<String>) -> Self {
        let base_path = base_path.into();
        let store = LocalFileSystem::new();
        Self { store, base_path }
    }

    fn full_path(&self, path: &str) -> Result<ObjectPath> {
        let full = if path.starts_with(&self.base_path) {
            path.to_string()
        } else {
            format!("{}/{}", self.base_path.trim_end_matches('/'), path)
        };
        ObjectPath::from_url_path(&full)
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::InvalidInput, e)))
    }
}

#[async_trait]
impl StorageBackend for LocalStorage {
    fn name(&self) -> &str {
        "local"
    }

    async fn read(&self, path: &str) -> Result<Bytes> {
        debug!("Reading from local storage: {}", path);
        let full_path = self.full_path(path)?;
        let result = self.store.get(&full_path).await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        let bytes = result.bytes().await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        Ok(bytes)
    }

    async fn read_range(&self, path: &str, start: u64, end: u64) -> Result<Bytes> {
        debug!("Reading range from local storage: {} ({}..{})", path, start, end);
        let full_path = self.full_path(path)?;
        let result = self.store.get_range(&full_path, start as usize..end as usize).await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        Ok(result)
    }

    async fn write(&self, path: &str, data: Bytes) -> Result<()> {
        debug!("Writing to local storage: {} ({} bytes)", path, data.len());
        let full_path = self.full_path(path)?;
        self.store.put(&full_path, data).await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        Ok(())
    }

    async fn delete(&self, path: &str) -> Result<()> {
        debug!("Deleting from local storage: {}", path);
        let full_path = self.full_path(path)?;
        self.store.delete(&full_path).await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        Ok(())
    }

    async fn exists(&self, path: &str) -> Result<bool> {
        let full_path = self.full_path(path)?;
        match self.store.head(&full_path).await {
            Ok(_) => Ok(true),
            Err(object_store::Error::NotFound { .. }) => Ok(false),
            Err(e) => Err(QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e))),
        }
    }

    async fn list(&self, prefix: &str) -> Result<Vec<String>> {
        debug!("Listing local storage with prefix: {}", prefix);
        let full_prefix = self.full_path(prefix)?;
        let mut results = Vec::new();
        
        let list_stream = self.store.list(Some(&full_prefix));
        futures::pin_mut!(list_stream);
        
        while let Some(item) = list_stream.next().await {
            match item {
                Ok(meta) => results.push(meta.location.to_string()),
                Err(e) => return Err(QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e))),
            }
        }
        
        Ok(results)
    }
}

pub struct MemoryStorage {
    store: InMemory,
}

impl MemoryStorage {
    pub fn new() -> Self {
        Self { store: InMemory::new() }
    }
}

#[async_trait]
impl StorageBackend for MemoryStorage {
    fn name(&self) -> &str {
        "memory"
    }

    async fn read(&self, path: &str) -> Result<Bytes> {
        debug!("Reading from memory storage: {}", path);
        let object_path = ObjectPath::from(path);
        let result = self.store.get(&object_path).await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        let bytes = result.bytes().await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        Ok(bytes)
    }

    async fn read_range(&self, path: &str, start: u64, end: u64) -> Result<Bytes> {
        debug!("Reading range from memory storage: {} ({}..{})", path, start, end);
        let object_path = ObjectPath::from(path);
        let result = self.store.get_range(&object_path, start as usize..end as usize).await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        Ok(result)
    }

    async fn write(&self, path: &str, data: Bytes) -> Result<()> {
        debug!("Writing to memory storage: {} ({} bytes)", path, data.len());
        let object_path = ObjectPath::from(path);
        self.store.put(&object_path, data).await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        Ok(())
    }

    async fn delete(&self, path: &str) -> Result<()> {
        debug!("Deleting from memory storage: {}", path);
        let object_path = ObjectPath::from(path);
        self.store.delete(&object_path).await
            .map_err(|e| QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
        Ok(())
    }

    async fn exists(&self, path: &str) -> Result<bool> {
        let object_path = ObjectPath::from(path);
        match self.store.head(&object_path).await {
            Ok(_) => Ok(true),
            Err(object_store::Error::NotFound { .. }) => Ok(false),
            Err(e) => Err(QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e))),
        }
    }

    async fn list(&self, prefix: &str) -> Result<Vec<String>> {
        debug!("Listing memory storage with prefix: {}", prefix);
        let object_prefix = ObjectPath::from(prefix);
        let mut results = Vec::new();
        
        let list_stream = self.store.list(Some(&object_prefix));
        futures::pin_mut!(list_stream);
        
        while let Some(item) = list_stream.next().await {
            match item {
                Ok(meta) => results.push(meta.location.to_string()),
                Err(e) => return Err(QueryEngineError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e))),
            }
        }
        
        Ok(results)
    }
}

impl Default for MemoryStorage {
    fn default() -> Self {
        Self::new()
    }
}

pub enum StorageBackendType {
    Local,
    Memory,
    S3,
    Azure,
    GCS,
}

impl StorageBackendType {
    pub fn from_scheme(scheme: &str) -> Option<Self> {
        match scheme {
            "file" => Some(StorageBackendType::Local),
            "memory" => Some(StorageBackendType::Memory),
            "s3" | "s3a" => Some(StorageBackendType::S3),
            "abfs" | "abfss" => Some(StorageBackendType::Azure),
            "gs" => Some(StorageBackendType::GCS),
            _ => None,
        }
    }
}
