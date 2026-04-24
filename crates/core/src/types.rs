use arrow::datatypes::{
    DataType as ArrowDataType,
    TimeUnit,
    IntervalUnit,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DataType {
    Null,
    Boolean,
    Int8,
    Int16,
    Int32,
    Int64,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Float16,
    Float32,
    Float64,
    Timestamp(TimeUnit, Option<String>),
    Date32,
    Date64,
    Time32(TimeUnit),
    Time64(TimeUnit),
    Duration(TimeUnit),
    Interval(IntervalUnit),
    Binary,
    LargeBinary,
    FixedSizeBinary(usize),
    Utf8,
    LargeUtf8,
    List(Box<DataType>),
    LargeList(Box<DataType>),
    FixedSizeList(Box<DataType>, usize),
    Struct(Vec<Field>),
    Union(Vec<Field>),
    Dictionary(Box<DataType>, Box<DataType>),
    Decimal128(u8, i8),
    Decimal256(u8, i8),
    Map(Box<Field>, bool),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    pub data_type: DataType,
    pub nullable: bool,
    #[serde(default)]
    pub metadata: std::collections::HashMap<String, String>,
}

impl Field {
    pub fn new(name: impl Into<String>, data_type: DataType, nullable: bool) -> Self {
        Self {
            name: name.into(),
            data_type,
            nullable,
            metadata: Default::default(),
        }
    }

    pub fn with_metadata(mut self, metadata: std::collections::HashMap<String, String>) -> Self {
        self.metadata = metadata;
        self
    }
}

impl From<DataType> for ArrowDataType {
    fn from(dt: DataType) -> Self {
        match dt {
            DataType::Null => ArrowDataType::Null,
            DataType::Boolean => ArrowDataType::Boolean,
            DataType::Int8 => ArrowDataType::Int8,
            DataType::Int16 => ArrowDataType::Int16,
            DataType::Int32 => ArrowDataType::Int32,
            DataType::Int64 => ArrowDataType::Int64,
            DataType::UInt8 => ArrowDataType::UInt8,
            DataType::UInt16 => ArrowDataType::UInt16,
            DataType::UInt32 => ArrowDataType::UInt32,
            DataType::UInt64 => ArrowDataType::UInt64,
            DataType::Float16 => ArrowDataType::Float16,
            DataType::Float32 => ArrowDataType::Float32,
            DataType::Float64 => ArrowDataType::Float64,
            DataType::Timestamp(unit, tz) => ArrowDataType::Timestamp(unit, tz),
            DataType::Date32 => ArrowDataType::Date32,
            DataType::Date64 => ArrowDataType::Date64,
            DataType::Time32(unit) => ArrowDataType::Time32(unit),
            DataType::Time64(unit) => ArrowDataType::Time64(unit),
            DataType::Duration(unit) => ArrowDataType::Duration(unit),
            DataType::Interval(unit) => ArrowDataType::Interval(unit),
            DataType::Binary => ArrowDataType::Binary,
            DataType::LargeBinary => ArrowDataType::LargeBinary,
            DataType::FixedSizeBinary(size) => ArrowDataType::FixedSizeBinary(size),
            DataType::Utf8 => ArrowDataType::Utf8,
            DataType::LargeUtf8 => ArrowDataType::LargeUtf8,
            DataType::List(inner) => ArrowDataType::List(Box::new(arrow::datatypes::Field::new(
                "item",
                (*inner).into(),
                true,
            ))),
            DataType::LargeList(inner) => ArrowDataType::LargeList(Box::new(arrow::datatypes::Field::new(
                "item",
                (*inner).into(),
                true,
            ))),
            DataType::FixedSizeList(inner, size) => ArrowDataType::FixedSizeList(
                Box::new(arrow::datatypes::Field::new("item", (*inner).into(), true)),
                size,
            ),
            DataType::Struct(fields) => ArrowDataType::Struct(
                fields.into_iter().map(|f| f.into()).collect(),
            ),
            DataType::Union(fields) => ArrowDataType::Union(
                fields.into_iter().map(|f| (f.name, f.into())).collect(),
                None,
            ),
            DataType::Dictionary(key, value) => ArrowDataType::Dictionary(
                Box::new((*key).into()),
                Box::new((*value).into()),
            ),
            DataType::Decimal128(precision, scale) => ArrowDataType::Decimal128(precision, scale),
            DataType::Decimal256(precision, scale) => ArrowDataType::Decimal256(precision, scale),
            DataType::Map(field, sorted) => ArrowDataType::Map(field.into(), sorted),
        }
    }
}

impl From<ArrowDataType> for DataType {
    fn from(dt: ArrowDataType) -> Self {
        match dt {
            ArrowDataType::Null => DataType::Null,
            ArrowDataType::Boolean => DataType::Boolean,
            ArrowDataType::Int8 => DataType::Int8,
            ArrowDataType::Int16 => DataType::Int16,
            ArrowDataType::Int32 => DataType::Int32,
            ArrowDataType::Int64 => DataType::Int64,
            ArrowDataType::UInt8 => DataType::UInt8,
            ArrowDataType::UInt16 => DataType::UInt16,
            ArrowDataType::UInt32 => DataType::UInt32,
            ArrowDataType::UInt64 => DataType::UInt64,
            ArrowDataType::Float16 => DataType::Float16,
            ArrowDataType::Float32 => DataType::Float32,
            ArrowDataType::Float64 => DataType::Float64,
            ArrowDataType::Timestamp(unit, tz) => DataType::Timestamp(unit, tz),
            ArrowDataType::Date32 => DataType::Date32,
            ArrowDataType::Date64 => DataType::Date64,
            ArrowDataType::Time32(unit) => DataType::Time32(unit),
            ArrowDataType::Time64(unit) => DataType::Time64(unit),
            ArrowDataType::Duration(unit) => DataType::Duration(unit),
            ArrowDataType::Interval(unit) => DataType::Interval(unit),
            ArrowDataType::Binary => DataType::Binary,
            ArrowDataType::LargeBinary => DataType::LargeBinary,
            ArrowDataType::FixedSizeBinary(size) => DataType::FixedSizeBinary(size),
            ArrowDataType::Utf8 => DataType::Utf8,
            ArrowDataType::LargeUtf8 => DataType::LargeUtf8,
            ArrowDataType::List(field) => DataType::List(Box::new(DataType::from(field.data_type()))),
            ArrowDataType::LargeList(field) => DataType::LargeList(Box::new(DataType::from(field.data_type()))),
            ArrowDataType::FixedSizeList(field, size) => DataType::FixedSizeList(
                Box::new(DataType::from(field.data_type())),
                size,
            ),
            ArrowDataType::Struct(fields) => DataType::Struct(
                fields.iter().map(|f| f.clone().into()).collect(),
            ),
            ArrowDataType::Union(fields, _) => DataType::Union(
                fields.iter().map(|(_, f)| f.clone().into()).collect(),
            ),
            ArrowDataType::Dictionary(key, value) => DataType::Dictionary(
                Box::new(DataType::from(*key)),
                Box::new(DataType::from(*value)),
            ),
            ArrowDataType::Decimal128(precision, scale) => DataType::Decimal128(precision, scale),
            ArrowDataType::Decimal256(precision, scale) => DataType::Decimal256(precision, scale),
            ArrowDataType::Map(field, sorted) => DataType::Map(Box::new((*field).into()), sorted),
            _ => unimplemented!("Unsupported Arrow data type: {:?}", dt),
        }
    }
}

impl From<Field> for arrow::datatypes::Field {
    fn from(field: Field) -> Self {
        let mut arrow_field = arrow::datatypes::Field::new(
            field.name,
            field.data_type.into(),
            field.nullable,
        );
        if !field.metadata.is_empty() {
            arrow_field.set_metadata(field.metadata);
        }
        arrow_field
    }
}

impl From<arrow::datatypes::Field> for Field {
    fn from(field: arrow::datatypes::Field) -> Self {
        Self {
            name: field.name().to_string(),
            data_type: DataType::from(field.data_type().clone()),
            nullable: field.is_nullable(),
            metadata: field.metadata().clone(),
        }
    }
}
