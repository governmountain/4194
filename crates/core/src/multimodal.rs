use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageFormat {
    JPEG,
    PNG,
    GIF,
    BMP,
    TIFF,
    WebP,
    AVIF,
    HEIC,
    Raw,
    Unknown(String),
}

impl ImageFormat {
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "jpg" | "jpeg" => ImageFormat::JPEG,
            "png" => ImageFormat::PNG,
            "gif" => ImageFormat::GIF,
            "bmp" => ImageFormat::BMP,
            "tif" | "tiff" => ImageFormat::TIFF,
            "webp" => ImageFormat::WebP,
            "avif" => ImageFormat::AVIF,
            "heic" | "heif" => ImageFormat::HEIC,
            "raw" => ImageFormat::Raw,
            other => ImageFormat::Unknown(other.to_string()),
        }
    }

    pub fn to_extension(&self) -> &'static str {
        match self {
            ImageFormat::JPEG => "jpg",
            ImageFormat::PNG => "png",
            ImageFormat::GIF => "gif",
            ImageFormat::BMP => "bmp",
            ImageFormat::TIFF => "tiff",
            ImageFormat::WebP => "webp",
            ImageFormat::AVIF => "avif",
            ImageFormat::HEIC => "heic",
            ImageFormat::Raw => "raw",
            ImageFormat::Unknown(_) => "bin",
        }
    }

    pub fn to_mime_type(&self) -> &'static str {
        match self {
            ImageFormat::JPEG => "image/jpeg",
            ImageFormat::PNG => "image/png",
            ImageFormat::GIF => "image/gif",
            ImageFormat::BMP => "image/bmp",
            ImageFormat::TIFF => "image/tiff",
            ImageFormat::WebP => "image/webp",
            ImageFormat::AVIF => "image/avif",
            ImageFormat::HEIC => "image/heic",
            ImageFormat::Raw => "image/x-raw",
            ImageFormat::Unknown(_) => "application/octet-stream",
        }
    }
}

impl std::fmt::Display for ImageFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_extension())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    pub channels: u8,
    pub bit_depth: u8,
    pub format: ImageFormat,
    pub color_space: Option<ColorSpace>,
    pub orientation: Option<ImageOrientation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorSpace {
    RGB,
    RGBA,
    BGR,
    BGRA,
    Grayscale,
    GrayscaleAlpha,
    YUV,
    YCbCr,
    CMYK,
    HSV,
    HSL,
    Lab,
    XYZ,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageOrientation {
    Normal,
    Rotate90,
    Rotate180,
    Rotate270,
    FlipHorizontal,
    FlipVertical,
    Transpose,
    Transverse,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UrlScheme {
    Http,
    Https,
    Ftp,
    Ftps,
    File,
    S3,
    Gcs,
    AzureBlob,
    Data,
    Unknown(String),
}

impl UrlScheme {
    pub fn from_str(scheme: &str) -> Self {
        match scheme.to_lowercase().as_str() {
            "http" => UrlScheme::Http,
            "https" => UrlScheme::Https,
            "ftp" => UrlScheme::Ftp,
            "ftps" => UrlScheme::Ftps,
            "file" => UrlScheme::File,
            "s3" => UrlScheme::S3,
            "gs" => UrlScheme::Gcs,
            "abfs" | "abfss" | "azure" => UrlScheme::AzureBlob,
            "data" => UrlScheme::Data,
            other => UrlScheme::Unknown(other.to_string()),
        }
    }

    pub fn to_str(&self) -> &'static str {
        match self {
            UrlScheme::Http => "http",
            UrlScheme::Https => "https",
            UrlScheme::Ftp => "ftp",
            UrlScheme::Ftps => "ftps",
            UrlScheme::File => "file",
            UrlScheme::S3 => "s3",
            UrlScheme::Gcs => "gs",
            UrlScheme::AzureBlob => "abfss",
            UrlScheme::Data => "data",
            UrlScheme::Unknown(s) => s,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UrlInfo {
    pub scheme: UrlScheme,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub path: String,
    pub query: Option<String>,
    pub fragment: Option<String>,
}

impl UrlInfo {
    pub fn to_url(&self) -> String {
        let mut url = format!("{}://", self.scheme.to_str());
        
        if let Some(host) = &self.host {
            url.push_str(host);
            if let Some(port) = self.port {
                url.push_str(&format!(":{}", port));
            }
        }
        
        url.push_str(&self.path);
        
        if let Some(query) = &self.query {
            url.push_str(&format!("?{}", query));
        }
        
        if let Some(fragment) = &self.fragment {
            url.push_str(&format!("#{}", fragment));
        }
        
        url
    }

    pub fn parse(url_str: &str) -> Result<Self, String> {
        let parts: Vec<&str> = url_str.splitn(2, "://").collect();
        if parts.len() != 2 {
            return Err(format!("Invalid URL: missing scheme"));
        }
        
        let scheme = UrlScheme::from_str(parts[0]);
        let rest = parts[1];
        
        let mut host = None;
        let mut port = None;
        let mut path = String::from("/");
        let mut query = None;
        let mut fragment = None;
        
        let (host_path, frag) = if let Some(idx) = rest.find('#') {
            fragment = Some(rest[idx + 1..].to_string());
            (&rest[..idx], true)
        } else {
            (rest, false)
        };
        
        let (host_path_part, q) = if let Some(idx) = host_path.find('?') {
            query = Some(host_path[idx + 1..].to_string());
            (&host_path[..idx], true)
        } else {
            (host_path, false)
        };
        
        if !host_path_part.is_empty() && !host_path_part.starts_with('/') {
            let slash_idx = host_path_part.find('/');
            let (host_part, path_part) = if let Some(idx) = slash_idx {
                (&host_path_part[..idx], &host_path_part[idx..])
            } else {
                (host_path_part, "/")
            };
            
            if !host_part.is_empty() {
                let colon_idx = host_part.rfind(':');
                if let Some(idx) = colon_idx {
                    if let Some(bracket_close) = host_part.rfind(']') {
                        if idx > bracket_close {
                            let port_str = &host_part[idx + 1..];
                            if let Ok(p) = port_str.parse::<u16>() {
                                port = Some(p);
                                host = Some(host_part[..idx].to_string());
                            } else {
                                host = Some(host_part.to_string());
                            }
                        } else {
                            host = Some(host_part.to_string());
                        }
                    } else {
                        let port_str = &host_part[idx + 1..];
                        if let Ok(p) = port_str.parse::<u16>() {
                            port = Some(p);
                            host = Some(host_part[..idx].to_string());
                        } else {
                            host = Some(host_part.to_string());
                        }
                    }
                } else {
                    host = Some(host_part.to_string());
                }
                
                path = path_part.to_string();
            }
        } else {
            path = host_path_part.to_string();
        }
        
        Ok(UrlInfo {
            scheme,
            host,
            port,
            path,
            query,
            fragment,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TensorDataType {
    Bool,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Int8,
    Int16,
    Int32,
    Int64,
    Float16,
    Float32,
    Float64,
    BFloat16,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TensorInfo {
    pub shape: Vec<usize>,
    pub data_type: TensorDataType,
    pub strides: Option<Vec<usize>>,
    pub layout: TensorLayout,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TensorLayout {
    Strided,
    Contiguous,
    ChannelFirst,
    ChannelLast,
    Custom(String),
}

impl TensorInfo {
    pub fn rank(&self) -> usize {
        self.shape.len()
    }

    pub fn num_elements(&self) -> usize {
        self.shape.iter().product()
    }

    pub fn num_bytes(&self) -> usize {
        let element_size = match self.data_type {
            TensorDataType::Bool => 1,
            TensorDataType::UInt8 | TensorDataType::Int8 => 1,
            TensorDataType::UInt16 | TensorDataType::Int16 => 2,
            TensorDataType::UInt32 | TensorDataType::Int32 => 4,
            TensorDataType::UInt64 | TensorDataType::Int64 => 8,
            TensorDataType::Float16 => 2,
            TensorDataType::Float32 => 4,
            TensorDataType::Float64 => 8,
            TensorDataType::BFloat16 => 2,
        };
        self.num_elements() * element_size
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AudioFormat {
    WAV,
    MP3,
    FLAC,
    AAC,
    OGG,
    Opus,
    WMA,
    AIFF,
    Raw,
    Unknown(String),
}

impl AudioFormat {
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "wav" => AudioFormat::WAV,
            "mp3" => AudioFormat::MP3,
            "flac" => AudioFormat::FLAC,
            "aac" => AudioFormat::AAC,
            "ogg" => AudioFormat::OGG,
            "opus" => AudioFormat::Opus,
            "wma" => AudioFormat::WMA,
            "aiff" | "aif" => AudioFormat::AIFF,
            "raw" => AudioFormat::Raw,
            other => AudioFormat::Unknown(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AudioInfo {
    pub format: AudioFormat,
    pub sample_rate: u32,
    pub channels: u16,
    pub bit_depth: Option<u8>,
    pub duration_ms: Option<u64>,
    pub num_samples: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoFormat {
    MP4,
    AVI,
    MKV,
    MOV,
    FLV,
    WMV,
    WebM,
    MPEG,
    Unknown(String),
}

impl VideoFormat {
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "mp4" | "m4v" => VideoFormat::MP4,
            "avi" => VideoFormat::AVI,
            "mkv" => VideoFormat::MKV,
            "mov" => VideoFormat::MOV,
            "flv" => VideoFormat::FLV,
            "wmv" => VideoFormat::WMV,
            "webm" => VideoFormat::WebM,
            "mpg" | "mpeg" => VideoFormat::MPEG,
            other => VideoFormat::Unknown(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VideoInfo {
    pub format: VideoFormat,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub duration_ms: u64,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub bitrate: Option<u64>,
    pub num_frames: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PointCloudInfo {
    pub num_points: u64,
    pub has_colors: bool,
    pub has_normals: bool,
    pub has_intensities: bool,
    pub bounds: Option<PointCloudBounds>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PointCloudBounds {
    pub min_x: f64,
    pub min_y: f64,
    pub min_z: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub max_z: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GeoType {
    Point,
    LineString,
    Polygon,
    MultiPoint,
    MultiLineString,
    MultiPolygon,
    GeometryCollection,
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GeoInfo {
    pub geo_type: GeoType,
    pub srid: Option<i32>,
    pub has_z: bool,
    pub has_m: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DocumentFormat {
    PDF,
    Word,
    Excel,
    PowerPoint,
    HTML,
    XML,
    JSON,
    CSV,
    TSV,
    PlainText,
    Markdown,
    RTF,
    Unknown(String),
}

impl DocumentFormat {
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "pdf" => DocumentFormat::PDF,
            "doc" | "docx" => DocumentFormat::Word,
            "xls" | "xlsx" => DocumentFormat::Excel,
            "ppt" | "pptx" => DocumentFormat::PowerPoint,
            "html" | "htm" => DocumentFormat::HTML,
            "xml" => DocumentFormat::XML,
            "json" => DocumentFormat::JSON,
            "csv" => DocumentFormat::CSV,
            "tsv" => DocumentFormat::TSV,
            "txt" | "text" => DocumentFormat::PlainText,
            "md" | "markdown" => DocumentFormat::Markdown,
            "rtf" => DocumentFormat::RTF,
            other => DocumentFormat::Unknown(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DocumentInfo {
    pub format: DocumentFormat,
    pub num_pages: Option<u32>,
    pub num_words: Option<u64>,
    pub num_characters: Option<u64>,
    pub language: Option<String>,
    pub encoding: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EmbeddingInfo {
    pub dimension: usize,
    pub model_name: Option<String>,
    pub model_version: Option<String>,
    pub distance_metric: Option<EmbeddingDistanceMetric>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EmbeddingDistanceMetric {
    Cosine,
    Euclidean,
    Manhattan,
    DotProduct,
    Hamming,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MultimodalType {
    Image,
    Url,
    Tensor,
    Audio,
    Video,
    PointCloud,
    Geometry,
    Document,
    Embedding,
}

impl MultimodalType {
    pub fn type_name(&self) -> &'static str {
        match self {
            MultimodalType::Image => "image",
            MultimodalType::Url => "url",
            MultimodalType::Tensor => "tensor",
            MultimodalType::Audio => "audio",
            MultimodalType::Video => "video",
            MultimodalType::PointCloud => "pointcloud",
            MultimodalType::Geometry => "geometry",
            MultimodalType::Document => "document",
            MultimodalType::Embedding => "embedding",
        }
    }

    pub fn extension_name(&self) -> String {
        format!("qengine.{}", self.type_name())
    }
}
