use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyTuple};
use qengine_core::dataframe::DataFrame;
use datafusion::prelude::*;
use std::sync::Arc;
use tokio::runtime::Runtime;

#[pyclass]
pub struct PyDataFrame {
    inner: Option<DataFrame>,
    runtime: Arc<Runtime>,
}

impl PyDataFrame {
    pub fn new(df: DataFrame) -> Self {
        let runtime = Arc::new(
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("Failed to create tokio runtime"),
        );
        Self {
            inner: Some(df),
            runtime,
        }
    }

    fn take_inner(&mut self) -> DataFrame {
        self.inner.take().expect("DataFrame already consumed")
    }

    fn with_inner<F>(&mut self, f: F) -> Self
    where
        F: FnOnce(DataFrame) -> Result<DataFrame, Box<dyn std::error::Error>>,
    {
        let df = self.take_inner();
        match f(df) {
            Ok(new_df) => Self::new(new_df),
            Err(e) => panic!("DataFrame operation failed: {}", e),
        }
    }
}

#[pymethods]
impl PyDataFrame {
    fn select_columns(&mut self, columns: Vec<&str>) -> PyResult<Self> {
        let df = self.take_inner();
        match df.select_columns(&columns) {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn filter(&mut self, condition: &str) -> PyResult<Self> {
        let df = self.take_inner();
        match parse_expr(condition)
            .and_then(|expr| df.filter(expr).map_err(|e| e.into()))
        {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn aggregate(&mut self, group_by: Vec<&str>, aggr_exprs: Vec<&str>) -> PyResult<Self> {
        let df = self.take_inner();
        
        let group_by_exprs: Vec<Expr> = group_by.iter()
            .map(|&s| col(s))
            .collect();
        
        let mut aggrs = Vec::new();
        for expr_str in aggr_exprs {
            match parse_aggr_expr(expr_str) {
                Ok(expr) => aggrs.push(expr),
                Err(e) => return Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
            }
        }

        match df.aggregate(group_by_exprs, aggrs) {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn sort(&mut self, columns: Vec<&str>, ascending: Option<bool>) -> PyResult<Self> {
        let df = self.take_inner();
        
        let sort_exprs: Vec<Expr> = columns.iter()
            .map(|&s| col(s).sort(ascending.unwrap_or(true), false))
            .collect();

        match df.sort(sort_exprs) {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn limit(&mut self, n: usize) -> PyResult<Self> {
        let df = self.take_inner();
        match df.limit(0, Some(n)) {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn join(
        &mut self,
        other: &mut PyDataFrame,
        left_cols: Vec<&str>,
        right_cols: Vec<&str>,
        how: Option<&str>,
    ) -> PyResult<Self> {
        let df = self.take_inner();
        let other_df = other.take_inner();
        
        let join_type = match how.unwrap_or("inner") {
            "inner" => JoinType::Inner,
            "left" => JoinType::Left,
            "right" => JoinType::Right,
            "full" => JoinType::Full,
            "semi" => JoinType::LeftSemi,
            "anti" => JoinType::LeftAnti,
            _ => JoinType::Inner,
        };

        match df.join(other_df, join_type, &left_cols, &right_cols) {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn with_column(&mut self, name: &str, expr: &str) -> PyResult<Self> {
        let df = self.take_inner();
        match parse_expr(expr).and_then(|e| df.with_column(name, e).map_err(|e| e.into())) {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn with_column_renamed(&mut self, old_name: &str, new_name: &str) -> PyResult<Self> {
        let df = self.take_inner();
        match df.with_column_renamed(old_name, new_name) {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn drop_columns(&mut self, columns: Vec<&str>) -> PyResult<Self> {
        let df = self.take_inner();
        match df.drop_columns(&columns) {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn distinct(&mut self) -> PyResult<Self> {
        let df = self.take_inner();
        match df.distinct() {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn union(&mut self, other: &mut PyDataFrame) -> PyResult<Self> {
        let df = self.take_inner();
        let other_df = other.take_inner();
        match df.union(other_df) {
            Ok(new_df) => Ok(Self::new(new_df)),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn collect(&mut self, py: Python) -> PyResult<PyObject> {
        let df = self.take_inner();
        
        let result = self.runtime.block_on(async move {
            df.collect().await
        });

        match result {
            Ok(batches) => {
                let pyarrow = py.import("pyarrow")?;
                
                if batches.is_empty() {
                    return Ok(py.None());
                }

                let mut py_batches: Vec<PyObject> = Vec::new();
                for batch in batches {
                    let schema = pyarrow.getattr("schema")?
                        .call1((batch.schema().as_ref(),)?;
                    let arrays: Vec<PyObject> = batch.columns().iter()
                        .map(|col| {
                            pyarrow.getattr("array")?.call1((col,))
                        })
                        .collect::<PyResult<_>>()?;
                    
                    let py_batch = pyarrow.getattr("RecordBatch")?
                        .getattr("from_arrays")?
                        .call1((arrays, schema))?;
                    py_batches.push(py_batch.to_object(py));
                }

                let table = pyarrow.getattr("Table")?
                    .getattr("from_batches")?
                    .call1((py_batches,))?;
                
                Ok(table.to_object(py))
            }
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn show(&mut self, py: Python, limit: Option<usize>) -> PyResult<()> {
        let mut df = self.take_inner();
        
        if let Some(n) = limit {
            df = df.limit(0, Some(n))
                .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?;
        }

        let result = self.runtime.block_on(async move {
            df.show().await
        });

        match result {
            Ok(_) => Ok(()),
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn explain(&mut self, py: Python, verbose: Option<bool>) -> PyResult<()> {
        let df = self.take_inner();
        match df.explain(verbose.unwrap_or(false), false) {
            Ok(mut new_df) => {
                let result = self.runtime.block_on(async move {
                    new_df.show().await
                });
                match result {
                    Ok(_) => Ok(()),
                    Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
                }
            }
            Err(e) => Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())),
        }
    }

    fn schema(&self) -> PyResult<String> {
        if let Some(ref df) = self.inner {
            Ok(format!("{:?}", df.schema()))
        } else {
            Err(pyo3::exceptions::PyRuntimeError::new_err("DataFrame already consumed"))
        }
    }

    fn __repr__(&self) -> String {
        if let Some(ref df) = self.inner {
            format!("PyDataFrame(schema={:?})", df.schema())
        } else {
            "PyDataFrame(consumed)".to_string()
        }
    }
}

fn parse_expr(expr_str: &str) -> Result<Expr, Box<dyn std::error::Error>> {
    let parts: Vec<&str> = expr_str.split_whitespace().collect();
    
    if parts.len() == 1 {
        return Ok(col(parts[0]));
    }
    
    if parts.len() == 3 {
        let left = col(parts[0]);
        let op = parts[1];
        let right = if parts[2];

        let right_expr = if right.starts_with('\'') && right.ends_with('\'') {
            lit(right.trim_matches('\'').to_string())
        } else if let Ok(n) = right.parse::<i64>() {
            lit(n)
        } else if let Ok(f) = right.parse::<f64>() {
            lit(f)
        } else {
            col(right)
        };

        match op {
            "==" | "=" => Ok(left.eq(right_expr)),
            "!=" | "<>" => Ok(left.not_eq(right_expr)),
            "<" => Ok(left.lt(right_expr)),
            "<=" => Ok(left.lt_eq(right_expr)),
            ">" => Ok(left.gt(right_expr)),
            ">=" => Ok(left.gt_eq(right_expr)),
            _ => Err(format!("Unsupported operator: {}", op).into()),
        }
    } else {
        Err(format!("Cannot parse expression: {}", expr_str).into())
    }
}

fn parse_aggr_expr(expr_str: &str) -> Result<Expr, Box<dyn std::error::Error>> {
    let expr_str = expr_str.trim();
    
    if expr_str.to_lowercase().starts_with("count(*)") {
        return Ok(count(lit(1)));
    }
    
    if let Some(rest) = expr_str.to_lowercase().strip_prefix("count(") {
        if let Some(col_name) = rest.strip_suffix(")") {
            return Ok(count(col(col_name.trim())));
        }
    }
    
    if let Some(rest) = expr_str.to_lowercase().strip_prefix("sum(") {
        if let Some(col_name) = rest.strip_suffix(")") {
            return Ok(sum(col(col_name.trim())));
        }
    }
    
    if let Some(rest) = expr_str.to_lowercase().strip_prefix("avg(") {
        if let Some(col_name) = rest.strip_suffix(")") {
            return Ok(avg(col(col_name.trim())));
        }
    }
    
    if let Some(rest) = expr_str.to_lowercase().strip_prefix("min(") {
        if let Some(col_name) = rest.strip_suffix(")") {
            return Ok(min(col(col_name.trim())));
        }
    }
    
    if let Some(rest) = expr_str.to_lowercase().strip_prefix("max(") {
        if let Some(col_name) = rest.strip_suffix(")") {
            return Ok(max(col(col_name.trim())));
        }
    }
    
    Err(format!("Cannot parse aggregate expression: {}", expr_str).into())
}
