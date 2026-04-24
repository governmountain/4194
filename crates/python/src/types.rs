use pyo3::prelude::*;
use qengine_core::types::DataType;
use qengine_core::schema::Schema;

#[pyclass]
pub struct PyDataType {
    inner: DataType,
}

#[pymethods]
impl PyDataType {
    #[staticmethod]
    fn null() -> Self {
        Self { inner: DataType::Null }
    }

    #[staticmethod]
    fn boolean() -> Self {
        Self { inner: DataType::Boolean }
    }

    #[staticmethod]
    fn int8() -> Self {
        Self { inner: DataType::Int8 }
    }

    #[staticmethod]
    fn int16() -> Self {
        Self { inner: DataType::Int16 }
    }

    #[staticmethod]
    fn int32() -> Self {
        Self { inner: DataType::Int32 }
    }

    #[staticmethod]
    fn int64() -> Self {
        Self { inner: DataType::Int64 }
    }

    #[staticmethod]
    fn uint8() -> Self {
        Self { inner: DataType::UInt8 }
    }

    #[staticmethod]
    fn uint16() -> Self {
        Self { inner: DataType::UInt16 }
    }

    #[staticmethod]
    fn uint32() -> Self {
        Self { inner: DataType::UInt32 }
    }

    #[staticmethod]
    fn uint64() -> Self {
        Self { inner: DataType::UInt64 }
    }

    #[staticmethod]
    fn float32() -> Self {
        Self { inner: DataType::Float32 }
    }

    #[staticmethod]
    fn float64() -> Self {
        Self { inner: DataType::Float64 }
    }

    #[staticmethod]
    fn utf8() -> Self {
        Self { inner: DataType::Utf8 }
    }

    #[staticmethod]
    fn list(inner: &PyDataType) -> Self {
        Self { inner: DataType::List(Box::new(inner.inner.clone())) }
    }

    #[staticmethod]
    fn decimal(precision: u8, scale: i8) -> Self {
        Self { inner: DataType::Decimal128(precision, scale) }
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self.inner)
    }
}

#[pyclass]
pub struct PySchema {
    inner: Schema,
}

#[pymethods]
impl PySchema {
    fn fields(&self) -> Vec<String> {
        self.inner.fields().iter().map(|f| f.name.clone()).collect()
    }

    fn field_names(&self) -> Vec<String> {
        self.inner.fields().iter().map(|f| f.name.clone()).collect()
    }

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    fn __repr__(&self) -> String {
        format!("PySchema(fields={:?})", self.field_names())
    }
}
