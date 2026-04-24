use crate::types::*;
use crate::multimodal::*;
use arrow::array::{
    Array, BooleanArray, Int8Array, Int16Array, Int32Array, Int64Array,
    UInt8Array, UInt16Array, UInt32Array, UInt64Array,
    Float32Array, Float64Array, StringArray, LargeStringArray,
    BinaryArray, LargeBinaryArray, ListArray,
};
use arrow::datatypes::{
    DataType as ArrowDataType, Field as ArrowField,
};
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ScalarValue {
    Null,
    Boolean(bool),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    UInt8(u8),
    UInt16(u16),
    UInt32(u32),
    UInt64(u64),
    Float32(f32),
    Float64(f64),
    Utf8(String),
    LargeUtf8(String),
    Binary(Bytes),
    LargeBinary(Bytes),
    
    Image(ImageValue),
    Url(UrlValue),
    Tensor(TensorValue),
    Audio(AudioValue),
    Video(VideoValue),
    PointCloud(PointCloudValue),
    Geometry(GeometryValue),
    Document(DocumentValue),
    Embedding(EmbeddingValue),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ImageValue {
    pub data: Bytes,
    pub format: ImageFormat,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub channels: Option<u8>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl ImageValue {
    pub fn new(data: impl Into<Bytes>, format: ImageFormat) -> Self {
        Self {
            data: data.into(),
            format,
            width: None,
            height: None,
            channels: None,
            metadata: HashMap::new(),
        }
    }

    pub fn with_dimensions(mut self, width: u32, height: u32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    pub fn with_channels(mut self, channels: u8) -> Self {
        self.channels = Some(channels);
        self
    }

    pub fn with_metadata(mut self, metadata: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = metadata;
        self
    }

    pub fn info(&self) -> ImageInfo {
        ImageInfo {
            width: self.width.unwrap_or(0),
            height: self.height.unwrap_or(0),
            channels: self.channels.unwrap_or(3),
            bit_depth: 8,
            format: self.format.clone(),
            color_space: None,
            orientation: None,
        }
    }

    pub fn data_type(&self) -> DataType {
        DataType::Image(Some(self.info()))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UrlValue {
    pub url: String,
    #[serde(default)]
    pub info: Option<UrlInfo>,
    #[serde(default)]
    pub cache: Option<Bytes>,
}

impl UrlValue {
    pub fn new(url: impl Into<String>) -> Self {
        let url = url.into();
        let info = UrlInfo::parse(&url).ok();
        Self {
            url,
            info,
            cache: None,
        }
    }

    pub fn from_info(info: UrlInfo) -> Self {
        let url = info.to_url();
        Self {
            url,
            info: Some(info),
            cache: None,
        }
    }

    pub fn with_cache(mut self, cache: Bytes) -> Self {
        self.cache = Some(cache);
        self
    }

    pub fn scheme(&self) -> &UrlScheme {
        static DEFAULT_SCHEME: UrlScheme = UrlScheme::Unknown("".to_string());
        self.info.as_ref()
            .map(|i| &i.scheme)
            .unwrap_or(&DEFAULT_SCHEME)
    }

    pub fn is_local(&self) -> bool {
        matches!(self.scheme(), UrlScheme::File)
    }

    pub fn is_remote(&self) -> bool {
        matches!(self.scheme(), 
            UrlScheme::Http | 
            UrlScheme::Https | 
            UrlScheme::S3 | 
            UrlScheme::Gcs | 
            UrlScheme::AzureBlob
        )
    }

    pub fn data_type(&self) -> DataType {
        DataType::Url(self.info.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TensorValue {
    pub data: Bytes,
    pub shape: Vec<usize>,
    pub data_type: TensorDataType,
    pub strides: Option<Vec<usize>>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl TensorValue {
    pub fn new(data: impl Into<Bytes>, shape: Vec<usize>, data_type: TensorDataType) -> Self {
        Self {
            data: data.into(),
            shape,
            data_type,
            strides: None,
            metadata: HashMap::new(),
        }
    }

    pub fn from_f32(values: &[f32], shape: Vec<usize>) -> Self {
        let data = Bytes::from(unsafe {
            std::slice::from_raw_parts(
                values.as_ptr() as *const u8,
                values.len() * std::mem::size_of::<f32>(),
            ).to_vec()
        });
        Self::new(data, shape, TensorDataType::Float32)
    }

    pub fn from_f64(values: &[f64], shape: Vec<usize>) -> Self {
        let data = Bytes::from(unsafe {
            std::slice::from_raw_parts(
                values.as_ptr() as *const u8,
                values.len() * std::mem::size_of::<f64>(),
            ).to_vec()
        });
        Self::new(data, shape, TensorDataType::Float64)
    }

    pub fn rank(&self) -> usize {
        self.shape.len()
    }

    pub fn num_elements(&self) -> usize {
        self.shape.iter().product()
    }

    pub fn element_size_bytes(&self) -> usize {
        match self.data_type {
            TensorDataType::Bool => 1,
            TensorDataType::UInt8 | TensorDataType::Int8 => 1,
            TensorDataType::UInt16 | TensorDataType::Int16 => 2,
            TensorDataType::UInt32 | TensorDataType::Int32 => 4,
            TensorDataType::UInt64 | TensorDataType::Int64 => 8,
            TensorDataType::Float16 | TensorDataType::BFloat16 => 2,
            TensorDataType::Float32 => 4,
            TensorDataType::Float64 => 8,
        }
    }

    pub fn num_bytes(&self) -> usize {
        self.num_elements() * self.element_size_bytes()
    }

    pub fn as_f32(&self) -> Option<Vec<f32>> {
        if self.data_type != TensorDataType::Float32 {
            return None;
        }
        if self.data.len() != self.num_bytes() {
            return None;
        }
        let values: Vec<f32> = unsafe {
            std::slice::from_raw_parts(
                self.data.as_ptr() as *const f32,
                self.num_elements(),
            ).to_vec()
        };
        Some(values)
    }

    pub fn info(&self) -> TensorInfo {
        TensorInfo {
            shape: self.shape.clone(),
            data_type: self.data_type.clone(),
            strides: self.strides.clone(),
            layout: TensorLayout::Contiguous,
        }
    }

    pub fn data_type_enum(&self) -> DataType {
        DataType::Tensor(Some(self.info()))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioValue {
    pub data: Bytes,
    pub format: AudioFormat,
    pub sample_rate: u32,
    pub channels: u16,
    pub bit_depth: Option<u8>,
    pub duration_ms: Option<u64>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl AudioValue {
    pub fn new(
        data: impl Into<Bytes>,
        format: AudioFormat,
        sample_rate: u32,
        channels: u16,
    ) -> Self {
        Self {
            data: data.into(),
            format,
            sample_rate,
            channels,
            bit_depth: None,
            duration_ms: None,
            metadata: HashMap::new(),
        }
    }

    pub fn info(&self) -> AudioInfo {
        AudioInfo {
            format: self.format.clone(),
            sample_rate: self.sample_rate,
            channels: self.channels,
            bit_depth: self.bit_depth,
            duration_ms: self.duration_ms,
            num_samples: None,
        }
    }

    pub fn data_type(&self) -> DataType {
        DataType::Audio(Some(self.info()))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoValue {
    pub data: Bytes,
    pub format: VideoFormat,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub duration_ms: u64,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl VideoValue {
    pub fn new(
        data: impl Into<Bytes>,
        format: VideoFormat,
        width: u32,
        height: u32,
        fps: f64,
        duration_ms: u64,
    ) -> Self {
        Self {
            data: data.into(),
            format,
            width,
            height,
            fps,
            duration_ms,
            video_codec: None,
            audio_codec: None,
            metadata: HashMap::new(),
        }
    }

    pub fn info(&self) -> VideoInfo {
        VideoInfo {
            format: self.format.clone(),
            width: self.width,
            height: self.height,
            fps: self.fps,
            duration_ms: self.duration_ms,
            video_codec: self.video_codec.clone(),
            audio_codec: self.audio_codec.clone(),
            bitrate: None,
            num_frames: None,
        }
    }

    pub fn data_type(&self) -> DataType {
        DataType::Video(Some(self.info()))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PointCloudValue {
    pub points: Vec<PointXYZ>,
    #[serde(default)]
    pub colors: Option<Vec<PointColor>>,
    #[serde(default)]
    pub normals: Option<Vec<PointNormal>>,
    #[serde(default)]
    pub intensities: Option<Vec<f32>>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PointXYZ {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PointColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PointNormal {
    pub nx: f32,
    pub ny: f32,
    pub nz: f32,
}

impl PointCloudValue {
    pub fn new(points: Vec<PointXYZ>) -> Self {
        Self {
            points,
            colors: None,
            normals: None,
            intensities: None,
            metadata: HashMap::new(),
        }
    }

    pub fn with_colors(mut self, colors: Vec<PointColor>) -> Self {
        self.colors = Some(colors);
        self
    }

    pub fn with_normals(mut self, normals: Vec<PointNormal>) -> Self {
        self.normals = Some(normals);
        self
    }

    pub fn with_intensities(mut self, intensities: Vec<f32>) -> Self {
        self.intensities = Some(intensities);
        self
    }

    pub fn num_points(&self) -> usize {
        self.points.len()
    }

    pub fn bounds(&self) -> Option<PointCloudBounds> {
        if self.points.is_empty() {
            return None;
        }
        
        let mut min_x = f64::MAX;
        let mut min_y = f64::MAX;
        let mut min_z = f64::MAX;
        let mut max_x = f64::MIN;
        let mut max_y = f64::MIN;
        let mut max_z = f64::MIN;
        
        for p in &self.points {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            min_z = min_z.min(p.z);
            max_x = max_x.max(p.x);
            max_y = max_y.max(p.y);
            max_z = max_z.max(p.z);
        }
        
        Some(PointCloudBounds {
            min_x,
            min_y,
            min_z,
            max_x,
            max_y,
            max_z,
        })
    }

    pub fn info(&self) -> PointCloudInfo {
        PointCloudInfo {
            num_points: self.num_points() as u64,
            has_colors: self.colors.is_some(),
            has_normals: self.normals.is_some(),
            has_intensities: self.intensities.is_some(),
            bounds: self.bounds(),
        }
    }

    pub fn data_type(&self) -> DataType {
        DataType::PointCloud(Some(self.info()))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeometryValue {
    pub geo_type: GeoType,
    pub wkb: Option<Bytes>,
    pub wkt: Option<String>,
    pub srid: Option<i32>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl GeometryValue {
    pub fn from_wkt(wkt: impl Into<String>, srid: Option<i32>) -> Self {
        Self {
            geo_type: GeoType::Point,
            wkb: None,
            wkt: Some(wkt.into()),
            srid,
            metadata: HashMap::new(),
        }
    }

    pub fn from_wkb(wkb: impl Into<Bytes>, srid: Option<i32>) -> Self {
        Self {
            geo_type: GeoType::Point,
            wkb: Some(wkb.into()),
            wkt: None,
            srid,
            metadata: HashMap::new(),
        }
    }

    pub fn info(&self) -> GeoInfo {
        GeoInfo {
            geo_type: self.geo_type.clone(),
            srid: self.srid,
            has_z: false,
            has_m: false,
        }
    }

    pub fn data_type(&self) -> DataType {
        DataType::Geometry(Some(self.info()))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentValue {
    pub content: Bytes,
    pub format: DocumentFormat,
    pub text_content: Option<String>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl DocumentValue {
    pub fn new(content: impl Into<Bytes>, format: DocumentFormat) -> Self {
        Self {
            content: content.into(),
            format,
            text_content: None,
            metadata: HashMap::new(),
        }
    }

    pub fn from_text(text: impl Into<String>) -> Self {
        Self {
            content: Bytes::from(text.into().into_bytes()),
            format: DocumentFormat::PlainText,
            text_content: None,
            metadata: HashMap::new(),
        }
    }

    pub fn info(&self) -> DocumentInfo {
        DocumentInfo {
            format: self.format.clone(),
            num_pages: None,
            num_words: None,
            num_characters: None,
            language: None,
            encoding: None,
        }
    }

    pub fn data_type(&self) -> DataType {
        DataType::Document(Some(self.info()))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmbeddingValue {
    pub vector: Vec<f32>,
    pub model_name: Option<String>,
    pub model_version: Option<String>,
    pub distance_metric: Option<EmbeddingDistanceMetric>,
    #[serde(default)]
    pub metadata: HashMap<String, serde_json::Value>,
}

impl EmbeddingValue {
    pub fn new(vector: Vec<f32>) -> Self {
        Self {
            vector,
            model_name: None,
            model_version: None,
            distance_metric: None,
            metadata: HashMap::new(),
        }
    }

    pub fn with_model(mut self, name: impl Into<String>, version: Option<String>) -> Self {
        self.model_name = Some(name.into());
        self.model_version = version;
        self
    }

    pub fn with_distance_metric(mut self, metric: EmbeddingDistanceMetric) -> Self {
        self.distance_metric = Some(metric);
        self
    }

    pub fn dimension(&self) -> usize {
        self.vector.len()
    }

    pub fn norm(&self) -> f32 {
        self.vector.iter().map(|&x| x * x).sum::<f32>().sqrt()
    }

    pub fn normalize(&self) -> Self {
        let norm = self.norm();
        if norm == 0.0 {
            return self.clone();
        }
        let normalized: Vec<f32> = self.vector.iter().map(|&x| x / norm).collect();
        Self {
            vector: normalized,
            model_name: self.model_name.clone(),
            model_version: self.model_version.clone(),
            distance_metric: self.distance_metric.clone(),
            metadata: self.metadata.clone(),
        }
    }

    pub fn dot(&self, other: &Self) -> Option<f32> {
        if self.vector.len() != other.vector.len() {
            return None;
        }
        Some(self.vector.iter().zip(other.vector.iter()).map(|(a, b)| a * b).sum())
    }

    pub fn cosine_similarity(&self, other: &Self) -> Option<f32> {
        let dot = self.dot(other)?;
        let norm_self = self.norm();
        let norm_other = other.norm();
        if norm_self == 0.0 || norm_other == 0.0 {
            return None;
        }
        Some(dot / (norm_self * norm_other))
    }

    pub fn euclidean_distance(&self, other: &Self) -> Option<f32> {
        if self.vector.len() != other.vector.len() {
            return None;
        }
        let sum: f32 = self.vector.iter()
            .zip(other.vector.iter())
            .map(|(a, b)| (a - b).powi(2))
            .sum();
        Some(sum.sqrt())
    }

    pub fn info(&self) -> EmbeddingInfo {
        EmbeddingInfo {
            dimension: self.dimension(),
            model_name: self.model_name.clone(),
            model_version: self.model_version.clone(),
            distance_metric: self.distance_metric.clone(),
        }
    }

    pub fn data_type(&self) -> DataType {
        DataType::Embedding(Some(self.info()))
    }
}

impl ScalarValue {
    pub fn data_type(&self) -> DataType {
        match self {
            ScalarValue::Null => DataType::Null,
            ScalarValue::Boolean(_) => DataType::Boolean,
            ScalarValue::Int8(_) => DataType::Int8,
            ScalarValue::Int16(_) => DataType::Int16,
            ScalarValue::Int32(_) => DataType::Int32,
            ScalarValue::Int64(_) => DataType::Int64,
            ScalarValue::UInt8(_) => DataType::UInt8,
            ScalarValue::UInt16(_) => DataType::UInt16,
            ScalarValue::UInt32(_) => DataType::UInt32,
            ScalarValue::UInt64(_) => DataType::UInt64,
            ScalarValue::Float32(_) => DataType::Float32,
            ScalarValue::Float64(_) => DataType::Float64,
            ScalarValue::Utf8(_) => DataType::Utf8,
            ScalarValue::LargeUtf8(_) => DataType::LargeUtf8,
            ScalarValue::Binary(_) => DataType::Binary,
            ScalarValue::LargeBinary(_) => DataType::LargeBinary,
            
            ScalarValue::Image(v) => v.data_type(),
            ScalarValue::Url(v) => v.data_type(),
            ScalarValue::Tensor(v) => v.data_type_enum(),
            ScalarValue::Audio(v) => v.data_type(),
            ScalarValue::Video(v) => v.data_type(),
            ScalarValue::PointCloud(v) => v.data_type(),
            ScalarValue::Geometry(v) => v.data_type(),
            ScalarValue::Document(v) => v.data_type(),
            ScalarValue::Embedding(v) => v.data_type(),
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, ScalarValue::Null)
    }

    pub fn is_multimodal(&self) -> bool {
        self.data_type().is_multimodal()
    }

    pub fn try_into_image(self) -> Result<ImageValue, Self> {
        match self {
            ScalarValue::Image(v) => Ok(v),
            _ => Err(self),
        }
    }

    pub fn try_into_url(self) -> Result<UrlValue, Self> {
        match self {
            ScalarValue::Url(v) => Ok(v),
            _ => Err(self),
        }
    }

    pub fn try_into_tensor(self) -> Result<TensorValue, Self> {
        match self {
            ScalarValue::Tensor(v) => Ok(v),
            _ => Err(self),
        }
    }

    pub fn try_into_embedding(self) -> Result<EmbeddingValue, Self> {
        match self {
            ScalarValue::Embedding(v) => Ok(v),
            _ => Err(self),
        }
    }
}
