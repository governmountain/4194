use crate::optimizer::CustomOptimizer;
use qengine_core::config::EngineConfig;
use qengine_core::dataframe::DataFrame;
use qengine_core::error::{QueryEngineError, Result};
use qengine_core::schema::Schema;
use datafusion::catalog::CatalogProvider;
use datafusion::prelude::*;
use std::sync::Arc;

pub struct QueryContext {
    pub(crate) inner: SessionContext,
    config: EngineConfig,
}

impl QueryContext {
    pub fn new() -> Self {
        Self::with_config(EngineConfig::default())
    }

    pub fn with_config(config: EngineConfig) -> Self {
        let mut session_config = SessionConfig::new()
            .with_target_partitions(config.execution.target_partitions)
            .with_batch_size(config.execution.batch_size)
            .with_create_default_catalog_and_schema(true)
            .with_default_catalog_and_schema(
                &config.storage.default_catalog,
                &config.storage.default_schema,
            );

        session_config.options_mut().optimizer.max_passes = config.optimizer.max_passes;
        session_config.options_mut().optimizer.enable_glob = true;

        let runtime = Arc::new(
            tokio::runtime::Runtime::new()
                .expect("Failed to create tokio runtime"),
        );

        let inner = SessionContext::new_with_config_rt(session_config, runtime);

        let optimizer = CustomOptimizer::new(&config);
        inner.register_optimizer_rule(Arc::new(optimizer));

        Self { inner, config }
    }

    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    pub async fn sql(&self, sql: &str) -> Result<DataFrame> {
        let df = self.inner.sql(sql).await?;
        Ok(DataFrame::new(df))
    }

    pub async fn table(&self, name: &str) -> Result<DataFrame> {
        let df = self.inner.table(name).await?;
        Ok(DataFrame::new(df))
    }

    pub fn read_csv(&self, path: &str) -> Result<DataFrame> {
        let df = self.inner.read_csv(path, CsvReadOptions::new())?;
        Ok(DataFrame::new(df))
    }

    pub fn read_csv_with_options(
        &self,
        path: &str,
        options: CsvReadOptions,
    ) -> Result<DataFrame> {
        let df = self.inner.read_csv(path, options)?;
        Ok(DataFrame::new(df))
    }

    pub fn read_parquet(&self, path: &str) -> Result<DataFrame> {
        let df = self.inner.read_parquet(path, ParquetReadOptions::default())?;
        Ok(DataFrame::new(df))
    }

    pub fn read_parquet_with_options(
        &self,
        path: &str,
        options: ParquetReadOptions,
    ) -> Result<DataFrame> {
        let df = self.inner.read_parquet(path, options)?;
        Ok(DataFrame::new(df))
    }

    pub fn read_json(&self, path: &str) -> Result<DataFrame> {
        let df = self.inner.read_json(path, NdJsonReadOptions::default())?;
        Ok(DataFrame::new(df))
    }

    pub async fn register_csv(
        &self,
        name: &str,
        path: &str,
        options: CsvReadOptions,
    ) -> Result<()> {
        self.inner.register_csv(name, path, options).await?;
        Ok(())
    }

    pub async fn register_parquet(
        &self,
        name: &str,
        path: &str,
        options: ParquetReadOptions,
    ) -> Result<()> {
        self.inner.register_parquet(name, path, options).await?;
        Ok(())
    }

    pub fn register_catalog(
        &self,
        name: &str,
        catalog: Arc<dyn CatalogProvider>,
    ) -> Result<()> {
        self.inner.register_catalog(name, catalog);
        Ok(())
    }

    pub async fn register_table(
        &self,
        name: &str,
        table: datafusion::datasource::TableProviderRef,
    ) -> Result<()> {
        self.inner.register_table(name, table)?;
        Ok(())
    }

    pub fn empty_dataframe(&self, schema: Schema) -> Result<DataFrame> {
        let arrow_schema = schema.to_arrow();
        let provider = datafusion::datasource::empty::EmptyTable::new(arrow_schema);
        let df = self.inner.read_table(Arc::new(provider))?;
        Ok(DataFrame::new(df))
    }

    pub fn session_state(&self) -> SessionState {
        self.inner.state()
    }
}

impl Clone for QueryContext {
    fn clone(&self) -> Self {
        Self {
            inner: SessionContext::new(),
            config: self.config.clone(),
        }
    }
}

impl Default for QueryContext {
    fn default() -> Self {
        Self::new()
    }
}
