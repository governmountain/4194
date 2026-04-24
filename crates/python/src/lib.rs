use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};
use std::sync::Arc;

mod dataframe;
mod context;
mod types;
mod errors;

use dataframe::PyDataFrame;
use context::PySessionContext;

#[pymodule]
fn qengine(py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<PySessionContext>()?;
    m.add_class::<PyDataFrame>()?;
    
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    
    Ok(())
}
