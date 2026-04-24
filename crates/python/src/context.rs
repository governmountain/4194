use super::dataframe::PyDataFrame;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};
use qengine_datafusion::context::QueryContext;
use qengine_core::config::EngineConfig;
use std::sync::Arc;
use tokio::runtime::Runtime;

#[pyclass]
pub struct PySessionContext {
    inner: QueryContext,
    runtime: Arc<Runtime>,
}

#[pymethods]
impl PySessionContext {
    #[new]
    #[pyo3(signature = (config=None))]
    fn new(config: Option<&PyDict>) -> PyResult<Self> {
        let engine_config = if let Some(cfg) = config {
            Self::parse_config(cfg)?
        } else {
            EngineConfig::default()
        };

        let runtime = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(num_cpus::get())
                .enable_all()
                .build()
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?,
        );

        let inner = QueryContext::with_config(engine_config);

        Ok(Self { inner, runtime })
    }

    #[staticmethod]
    fn parse_config(config: &PyDict) -> PyResult<EngineConfig> {
        let mut engine_config = EngineConfig::default();

        if let Some(exec_cfg) = config.get_item("execution") {
            if let Ok(dict) = exec_cfg.downcast::<PyDict>() {
                if let Some(val) = dict.get_item("target_partitions") {
                    if let Ok(v) = val.extract::<usize>() {
                        engine_config.execution.target_partitions = v;
                    }
                }
                if let Some(val) = dict.get_item("batch_size") {
                    if let Ok(v) = val.extract::<usize>() {
                        engine_config.execution.batch_size = v;
                    }
                }
            }
        }

        if let Some(opt_cfg) = config.get_item("optimizer") {
            if let Ok(dict) = opt_cfg.downcast::<PyDict>() {
                if let Some(val) = dict.get_item("enable_filter_pushdown") {
                    if let Ok(v) = val.extract::<bool>() {
                        engine_config.optimizer.enable_filter_pushdown = v;
                    }
                }
                if let Some(val) = dict.get_item("enable_predicate_pushdown") {
                    if let Ok(v) = val.extract::<bool>() {
                        engine_config.optimizer.enable_predicate_pushdown = v;
                    }
                }
                if let Some(val) = dict.get_item("enable_join_reordering") {
                    if let Ok(v) = val.extract::<bool>() {
                        engine_config.optimizer.enable_join_reordering = v;
                    }
                }
            }
        }

        Ok(engine_config)
    }

    fn sql(&self, py: Python, sql: &str) -> PyResult<PyDataFrame> {
        let inner = self.inner.clone();
        let sql = sql.to_string();

        let result = self.runtime.block_on(async move {
            inner.sql(&sql).await
        });

        match result {
            Ok(df) => Ok(PyDataFrame::new(df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn table(&self, py: Python, name: &str) -> PyResult<PyDataFrame> {
        let inner = self.inner.clone();
        let name = name.to_string();

        let result = self.runtime.block_on(async move {
            inner.table(&name).await
        });

        match result {
            Ok(df) => Ok(PyDataFrame::new(df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn read_csv(&self, path: &str) -> PyResult<PyDataFrame> {
        match self.inner.read_csv(path) {
            Ok(df) => Ok(PyDataFrame::new(df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn read_parquet(&self, path: &str) -> PyResult<PyDataFrame> {
        match self.inner.read_parquet(path) {
            Ok(df) => Ok(PyDataFrame::new(df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn read_json(&self, path: &str) -> PyResult<PyDataFrame> {
        match self.inner.read_json(path) {
            Ok(df) => Ok(PyDataFrame::new(df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    #[pyo3(signature = (name, path, options=None))]
    fn register_csv(
        &self,
        py: Python,
        name: &str,
        path: &str,
        options: Option<&PyDict>,
    ) -> PyResult<()> {
        let inner = self.inner.clone();
        let name = name.to_string();
        let path = path.to_string();

        use datafusion::prelude::CsvReadOptions;
        let mut opts = CsvReadOptions::new();

        if let Some(opt_dict) = options {
            if let Some(val) = opt_dict.get_item("has_header") {
                if let Ok(v) = val.extract::<bool>() {
                    opts = opts.has_header(v);
                }
            }
            if let Some(val) = opt_dict.get_item("delimiter") {
                if let Ok(v) = val.extract::<u8>() {
                    opts = opts.delimiter(v);
                }
            }
        }

        let result = self.runtime.block_on(async move {
            inner.register_csv(&name, &path, opts).await
        });

        match result {
            Ok(_) => Ok(()),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn __repr__(&self) -> String {
        format!("PySessionContext(target_partitions={})", self.inner.config().execution.target_partitions)
    }
}

impl Clone for PySessionContext {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            runtime: self.runtime.clone(),
        }
    }
}
