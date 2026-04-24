use crate::multimodal::*;
use arrow::datatypes::{
    DataType as ArrowDataType,
    TimeUnit,
    IntervalUnit,
    Field as ArrowField,
    Schema as ArrowSchema,
};
use serde::{Deserialize, Serialize};

pub mod multimodal;

pub use multimodal::*;

const EXTENSION_TYPE_PREFIX: &str = "qengine.";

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
    Image(Option<ImageInfo>),
    Url(Option<UrlInfo>),
    Tensor(Option<TensorInfo>),
    Audio(Option<AudioInfo>),
    Video(Option<VideoInfo>),
    PointCloud(Option<PointCloudInfo>),
    Geometry(Option<GeoInfo>),
    Document(Option<DocumentInfo>),
    Embedding(Option<EmbeddingInfo>),
    BinaryWithType(String, Option<serde_json::Value>),
    Utf8WithType(String, Option<serde_json::Value>),
}

impl DataType {
    pub fn is_multimodal(&self) -> bool {
        matches!(self,
            DataType::Image(_) |
            DataType::Url(_) |
            DataType::Tensor(_) |
            DataType::Audio(_) |
            DataType::Video(_) |
            DataType::PointCloud(_) |
            DataType::Geometry(_) |
            DataType::Document(_) |
            DataType::Embedding(_) |
            DataType::BinaryWithType(_, _) |
            DataType::Utf8WithType(_, _)
        )
    }

    pub fn multimodal_type(&self) -> Option<MultimodalType> {
        match self {
            DataType::Image(_) => Some(MultimodalType::Image),
            DataType::Url(_) => Some(MultimodalType::Url),
            DataType::Tensor(_) => Some(MultimodalType::Tensor),
            DataType::Audio(_) => Some(MultimodalType::Audio),
            DataType::Video(_) => Some(MultimodalType::Video),
            DataType::PointCloud(_) => Some(MultimodalType::PointCloud),
            DataType::Geometry(_) => Some(MultimodalType::Geometry),
            DataType::Document(_) => Some(MultimodalType::Document),
            DataType::Embedding(_) => Some(MultimodalType::Embedding),
            _ => None,
        }
    }

    pub fn image(info: Option<ImageInfo>) -> Self {
        DataType::Image(info)
    }

    pub fn url(info: Option<UrlInfo>) -> Self {
        DataType::Url(info)
    }

    pub fn tensor(info: Option<TensorInfo>) -> Self {
        DataType::Tensor(info)
    }

    pub fn audio(info: Option<AudioInfo>) -> Self {
        DataType::Audio(info)
    }

    pub fn video(info: Option<VideoInfo>) -> Self {
        DataType::Video(info)
    }

    pub fn point_cloud(info: Option<PointCloudInfo>) -> Self {
        DataType::PointCloud(info)
    }

    pub fn geometry(info: Option<GeoInfo>) -> Self {
        DataType::Geometry(info)
    }

    pub fn document(info: Option<DocumentInfo>) -> Self {
        DataType::Document(info)
    }

    pub fn embedding(info: Option<EmbeddingInfo>) -> Self {
        DataType::Embedding(info)
    }

    pub fn binary_with_type(type_name: impl Into<String>, metadata: Option<serde_json::Value>) -> Self {
        DataType::BinaryWithType(type_name.into(), metadata)
    }

    pub fn utf8_with_type(type_name: impl Into<String>, metadata: Option<serde_json::Value>) -> Self {
        DataType::Utf8WithType(type_name.into(), metadata)
    }

    pub fn storage_type(&self) -> ArrowDataType {
        match self {
            DataType::Image(_) |
            DataType::Tensor(_) |
            DataType::Audio(_) |
            DataType::Video(_) |
            DataType::PointCloud(_) |
            DataType::BinaryWithType(_, _) => ArrowDataType::Binary,
            
            DataType::Url(_) |
            DataType::Geometry(_) |
            DataType::Document(_) |
            DataType::Utf8WithType(_, _) => ArrowDataType::Utf8,
            
            DataType::Embedding(_) => ArrowDataType::List(Box::new(ArrowField::new(
                "item",
                ArrowDataType::Float32,
                true,
            ))),
            
            _ => self.clone().into(),
        }
    }

    pub fn extension_name(&self) -> Option<String> {
        match self {
            DataType::Image(_) => Some(MultimodalType::Image.extension_name()),
            DataType::Url(_) => Some(MultimodalType::Url.extension_name()),
            DataType::Tensor(_) => Some(MultimodalType::Tensor.extension_name()),
            DataType::Audio(_) => Some(MultimodalType::Audio.extension_name()),
            DataType::Video(_) => Some(MultimodalType::Video.extension_name()),
            DataType::PointCloud(_) => Some(MultimodalType::PointCloud.extension_name()),
            DataType::Geometry(_) => Some(MultimodalType::Geometry.extension_name()),
            DataType::Document(_) => Some(MultimodalType::Document.extension_name()),
            DataType::Embedding(_) => Some(MultimodalType::Embedding.extension_name()),
            DataType::BinaryWithType(type_name, _) => Some(format!("{}{}", EXTENSION_TYPE_PREFIX, type_name)),
            DataType::Utf8WithType(type_name, _) => Some(format!("{}{}", EXTENSION_TYPE_PREFIX, type_name)),
            _ => None,
        }
    }

    pub fn extension_metadata(&self) -> Option<serde_json::Value> {
        match self {
            DataType::Image(Some(info)) => serde_json::to_value(info).ok(),
            DataType::Url(Some(info)) => serde_json::to_value(info).ok(),
            DataType::Tensor(Some(info)) => serde_json::to_value(info).ok(),
            DataType::Audio(Some(info)) => serde_json::to_value(info).ok(),
            DataType::Video(Some(info)) => serde_json::to_value(info).ok(),
            DataType::PointCloud(Some(info)) => serde_json::to_value(info).ok(),
            DataType::Geometry(Some(info)) => serde_json::to_value(info).ok(),
            DataType::Document(Some(info)) => serde_json::to_value(info).ok(),
            DataType::Embedding(Some(info)) => serde_json::to_value(info).ok(),
            DataType::BinaryWithType(_, Some(meta)) => Some(meta.clone()),
            DataType::Utf8WithType(_, Some(meta)) => Some(meta.clone()),
            _ => None,
        }
    }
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

    pub fn image(name: impl Into<String>, info: Option<ImageInfo>, nullable: bool) -> Self {
        Self::new(name, DataType::Image(info), nullable)
    }

    pub fn url(name: impl Into<String>, info: Option<UrlInfo>, nullable: bool) -> Self {
        Self::new(name, DataType::Url(info), nullable)
    }

    pub fn tensor(name: impl Into<String>, info: Option<TensorInfo>, nullable: bool) -> Self {
        Self::new(name, DataType::Tensor(info), nullable)
    }

    pub fn audio(name: impl Into<String>, info: Option<AudioInfo>, nullable: bool) -> Self {
        Self::new(name, DataType::Audio(info), nullable)
    }

    pub fn video(name: impl Into<String>, info: Option<VideoInfo>, nullable: bool) -> Self {
        Self::new(name, DataType::Video(info), nullable)
    }

    pub fn embedding(name: impl Into<String>, info: Option<EmbeddingInfo>, nullable: bool) -> Self {
        Self::new(name, DataType::Embedding(info), nullable)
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
            DataType::List(inner) => ArrowDataType::List(Box::new(ArrowField::new(
                "item",
                (*inner).into(),
                true,
            ))),
            DataType::LargeList(inner) => ArrowDataType::LargeList(Box::new(ArrowField::new(
                "item",
                (*inner).into(),
                true,
            ))),
            DataType::FixedSizeList(inner, size) => ArrowDataType::FixedSizeList(
                Box::new(ArrowField::new("item", (*inner).into(), true)),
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
            
            DataType::Image(_) |
            DataType::Tensor(_) |
            DataType::Audio(_) |
            DataType::Video(_) |
            DataType::PointCloud(_) |
            DataType::BinaryWithType(_, _) => ArrowDataType::Binary,
            
            DataType::Url(_) |
            DataType::Geometry(_) |
            DataType::Document(_) |
            DataType::Utf8WithType(_, _) => ArrowDataType::Utf8,
            
            DataType::Embedding(_) => ArrowDataType::List(Box::new(ArrowField::new(
                "item",
                ArrowDataType::Float32,
                true,
            ))),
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

impl From<Field> for ArrowField {
    fn from(field: Field) -> Self {
        let storage_type = field.data_type.storage_type();
        let mut arrow_field = ArrowField::new(
            field.name,
            storage_type,
            field.nullable,
        );
        
        if let Some(ext_name) = field.data_type.extension_name() {
            arrow_field = arrow_field.with_extension_type_name(ext_name);
        }
        
        if let Some(meta) = field.data_type.extension_metadata() {
            if let Ok(meta_str) = serde_json::to_string(&meta) {
                let mut metadata = field.metadata.clone();
                metadata.insert("extension_metadata".to_string(), meta_str);
                arrow_field.set_metadata(metadata);
            }
        } else if !field.metadata.is_empty() {
            arrow_field.set_metadata(field.metadata);
        }
        
        arrow_field
    }
}

impl From<ArrowField> for Field {
    fn from(field: ArrowField) -> Self {
        let extension_name = field.extension_type_name();
        let data_type = if let Some(ext_name) = extension_name {
            if ext_name.starts_with(EXTENSION_TYPE_PREFIX) {
                let type_name = &ext_name[EXTENSION_TYPE_PREFIX.len()..];
                
                let metadata = field.metadata().get("extension_metadata")
                    .and_then(|s| serde_json::from_str(s).ok());
                
                match type_name {
                    "image" => {
                        let info: Option<ImageInfo> = metadata.and_then(|m| serde_json::from_value(m).ok());
                        DataType::Image(info)
                    }
                    "url" => {
                        let info: Option<UrlInfo> = metadata.and_then(|m| serde_json::from_value(m).ok());
                        DataType::Url(info)
                    }
                    "tensor" => {
                        let info: Option<TensorInfo> = metadata.and_then(|m| serde_json::from_value(m).ok());
                        DataType::Tensor(info)
                    }
                    "audio" => {
                        let info: Option<AudioInfo> = metadata.and_then(|m| serde_json::from_value(m).ok());
                        DataType::Audio(info)
                    }
                    "video" => {
                        let info: Option<VideoInfo> = metadata.and_then(|m| serde_json::from_value(m).ok());
                        DataType::Video(info)
                    }
                    "pointcloud" => {
                        let info: Option<PointCloudInfo> = metadata.and_then(|m| serde_json::from_value(m).ok());
                        DataType::PointCloud(info)
                    }
                    "geometry" => {
                        let info: Option<GeoInfo> = metadata.and_then(|m| serde_json::from_value(m).ok());
                        DataType::Geometry(info)
                    }
                    "document" => {
                        let info: Option<DocumentInfo> = metadata.and_then(|m| serde_json::from_value(m).ok());
                        DataType::Document(info)
                    }
                    "embedding" => {
                        let info: Option<EmbeddingInfo> = metadata.and_then(|m| serde_json::from_value(m).ok());
                        DataType::Embedding(info)
                    }
                    custom_type => {
                        match field.data_type() {
                            ArrowDataType::Binary | ArrowDataType::LargeBinary => {
                                DataType::BinaryWithType(custom_type.to_string(), metadata)
                            }
                            ArrowDataType::Utf8 | ArrowDataType::LargeUtf8 => {
                                DataType::Utf8WithType(custom_type.to_string(), metadata)
                            }
                            _ => DataType::from(field.data_type().clone()),
                        }
                    }
                }
            } else {
                DataType::from(field.data_type().clone())
            }
        } else {
            DataType::from(field.data_type().clone())
        };
        
        Self {
            name: field.name().to_string(),
            data_type,
            nullable: field.is_nullable(),
            metadata: field.metadata().clone(),
        }
    }
}

pub fn parse_extension_type(
    extension_name: &str,
    storage_type: &ArrowDataType,
    metadata: Option<&serde_json::Value>,
) -> Option<DataType> {
    if !extension_name.starts_with(EXTENSION_TYPE_PREFIX) {
        return None;
    }
    
    let type_name = &extension_name[EXTENSION_TYPE_PREFIX.len()..];
    
    let info: Option<serde_json::Value> = metadata.cloned();
    
    match type_name {
        "image" => {
            let image_info: Option<ImageInfo> = info.and_then(|m| serde_json::from_value(m).ok());
            Some(DataType::Image(image_info))
        }
        "url" => {
            let url_info: Option<UrlInfo> = info.and_then(|m| serde_json::from_value(m).ok());
            Some(DataType::Url(url_info))
        }
        "tensor" => {
            let tensor_info: Option<TensorInfo> = info.and_then(|m| serde_json::from_value(m).ok());
            Some(DataType::Tensor(tensor_info))
        }
        "audio" => {
            let audio_info: Option<AudioInfo> = info.and_then(|m| serde_json::from_value(m).ok());
            Some(DataType::Audio(audio_info))
        }
        "video" => {
            let video_info: Option<VideoInfo> = info.and_then(|m| serde_json::from_value(m).ok());
            Some(DataType::Video(video_info))
        }
        "pointcloud" => {
            let pc_info: Option<PointCloudInfo> = info.and_then(|m| serde_json::from_value(m).ok());
            Some(DataType::PointCloud(pc_info))
        }
        "geometry" => {
            let geo_info: Option<GeoInfo> = info.and_then(|m| serde_json::from_value(m).ok());
            Some(DataType::Geometry(geo_info))
        }
        "document" => {
            let doc_info: Option<DocumentInfo> = info.and_then(|m| serde_json::from_value(m).ok());
            Some(DataType::Document(doc_info))
        }
        "embedding" => {
            let emb_info: Option<EmbeddingInfo> = info.and_then(|m| serde_json::from_value(m).ok());
            Some(DataType::Embedding(emb_info))
        }
        custom_type => {
            let meta = info;
            match storage_type {
                ArrowDataType::Binary | ArrowDataType::LargeBinary => {
                    Some(DataType::BinaryWithType(custom_type.to_string(), meta))
                }
                ArrowDataType::Utf8 | ArrowDataType::LargeUtf8 => {
                    Some(DataType::Utf8WithType(custom_type.to_string(), meta))
                }
                _ => None,
            }
        }
    }
}
