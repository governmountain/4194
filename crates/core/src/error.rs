use thiserror::Error;

#[derive(Error, Debug)]
pub enum QueryEngineError {
    #[error("Arrow error: {0}")]
    ArrowError(#[from] arrow::error::ArrowError),

    #[error("DataFusion error: {0}")]
    DataFusionError(#[from] datafusion::error::DataFusionError),

    #[error("SQL parsing error: {0}")]
    SqlParserError(#[from] sqlparser::parser::ParserError),

    #[error("Catalog error: {0}")]
    CatalogError(String),

    #[error("Schema error: {0}")]
    SchemaError(String),

    #[error("Type error: {0}")]
    TypeError(String),

    #[error("Plan error: {0}")]
    PlanError(String),

    #[error("Optimization error: {0}")]
    OptimizationError(String),

    #[error("Execution error: {0}")]
    ExecutionError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("Python error: {0}")]
    PythonError(String),

    #[error("Iceberg error: {0}")]
    IcebergError(String),

    #[error("Not implemented: {0}")]
    NotImplemented(String),

    #[error("Internal error: {0}")]
    InternalError(String),
}

pub type Result<T> = std::result::Result<T, QueryEngineError>;
