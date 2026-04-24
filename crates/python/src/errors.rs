use pyo3::exceptions::*;
use pyo3::prelude::*;

#[pyclass(extends=PyException)]
pub struct QueryEngineError {
    message: String,
}

#[pymethods]
impl QueryEngineError {
    #[new]
    fn new(message: String) -> Self {
        Self { message }
    }

    fn __str__(&self) -> String {
        self.message.clone()
    }
}

#[pyclass(extends=QueryEngineError)]
pub struct SchemaError {
    message: String,
}

#[pymethods]
impl SchemaError {
    #[new]
    fn new(message: String) -> Self {
        Self { message }
    }

    fn __str__(&self) -> String {
        self.message.clone()
    }
}

#[pyclass(extends=QueryEngineError)]
pub struct ExecutionError {
    message: String,
}

#[pymethods]
impl ExecutionError {
    #[new]
    fn new(message: String) -> Self {
        Self { message }
    }

    fn __str__(&self) -> String {
        self.message.clone()
    }
}

#[pyclass(extends=QueryEngineError)]
pub struct OptimizationError {
    message: String,
}

#[pymethods]
impl OptimizationError {
    #[new]
    fn new(message: String) -> Self {
        Self { message }
    }

    fn __str__(&self) -> String {
        self.message.clone()
    }
}
