use qengine_core::types::DataType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IcebergSchema {
    #[serde(rename = "type")]
    pub schema_type: String,
    pub fields: Vec<IcebergField>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier_field_ids: Option<Vec<i32>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IcebergField {
    pub id: i32,
    pub name: String,
    #[serde(rename = "type")]
    pub field_type: IcebergType,
    #[serde(default)]
    pub required: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_default: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub write_default: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IcebergType {
    Primitive(String),
    Struct(IcebergStructType),
    List(IcebergListType),
    Map(IcebergMapType),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IcebergStructType {
    #[serde(rename = "type")]
    pub type_: String,
    pub fields: Vec<IcebergField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IcebergListType {
    #[serde(rename = "type")]
    pub type_: String,
    pub element_id: i32,
    pub element: Box<IcebergType>,
    pub element_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IcebergMapType {
    #[serde(rename = "type")]
    pub type_: String,
    pub key_id: i32,
    pub key: Box<IcebergType>,
    pub value_id: i32,
    pub value: Box<IcebergType>,
    pub value_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartitionSpec {
    pub spec_id: i32,
    pub fields: Vec<PartitionField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartitionField {
    pub source_id: i32,
    pub field_id: i32,
    pub name: String,
    pub transform: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortOrder {
    pub order_id: i32,
    pub fields: Vec<SortField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortField {
    pub source_id: i32,
    pub transform: String,
    pub direction: SortDirection,
    pub null_order: NullOrder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SortDirection {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NullOrder {
    #[serde(rename = "nulls-first")]
    NullsFirst,
    #[serde(rename = "nulls-last")]
    NullsLast,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableMetadata {
    #[serde(rename = "format-version")]
    pub format_version: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(rename = "last-updated-ms")]
    pub last_updated_ms: i64,
    #[serde(rename = "last-column-id")]
    pub last_column_id: i32,
    pub schemas: Vec<IcebergSchema>,
    #[serde(rename = "current-schema-id")]
    pub current_schema_id: i32,
    #[serde(rename = "partition-specs")]
    pub partition_specs: Vec<PartitionSpec>,
    #[serde(rename = "default-spec-id")]
    pub default_spec_id: i32,
    #[serde(rename = "last-partition-id")]
    pub last_partition_id: i32,
    #[serde(rename = "sort-orders")]
    pub sort_orders: Vec<SortOrder>,
    #[serde(rename = "default-sort-order-id")]
    pub default_sort_order_id: i32,
    #[serde(default)]
    pub snapshots: Vec<Snapshot>,
    #[serde(rename = "current-snapshot-id")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_snapshot_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refs: Option<HashMap<String, SnapshotRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "snapshot-log")]
    pub snapshot_log: Option<Vec<SnapshotLogEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "metadata-log")]
    pub metadata_log: Option<Vec<MetadataLogEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(rename = "snapshot-id")]
    pub snapshot_id: i64,
    #[serde(rename = "parent-snapshot-id")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_snapshot_id: Option<i64>,
    #[serde(rename = "sequence-number")]
    pub sequence_number: i64,
    #[serde(rename = "timestamp-ms")]
    pub timestamp_ms: i64,
    #[serde(rename = "manifest-list")]
    pub manifest_list: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "schema-id")]
    pub schema_id: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotRef {
    #[serde(rename = "snapshot-id")]
    pub snapshot_id: i64,
    #[serde(rename = "type")]
    pub ref_type: String,
    #[serde(rename = "max-ref-age-ms")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_ref_age_ms: Option<i64>,
    #[serde(rename = "max-snapshot-age-ms")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_snapshot_age_ms: Option<i64>,
    #[serde(rename = "min-snapshots-to-keep")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_snapshots_to_keep: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotLogEntry {
    #[serde(rename = "snapshot-id")]
    pub snapshot_id: i64,
    #[serde(rename = "timestamp-ms")]
    pub timestamp_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataLogEntry {
    pub metadata_file: String,
    #[serde(rename = "timestamp-ms")]
    pub timestamp_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestListEntry {
    #[serde(rename = "manifest_path")]
    pub manifest_path: String,
    #[serde(rename = "manifest_length")]
    pub manifest_length: i64,
    #[serde(rename = "partition_spec_id")]
    pub partition_spec_id: i32,
    #[serde(rename = "content")]
    pub content: i32,
    #[serde(rename = "sequence_number")]
    pub sequence_number: i64,
    #[serde(rename = "min_sequence_number")]
    pub min_sequence_number: i64,
    #[serde(rename = "added_snapshot_id")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_snapshot_id: Option<i64>,
    #[serde(rename = "added_data_files_count")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_data_files_count: Option<i32>,
    #[serde(rename = "existing_data_files_count")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existing_data_files_count: Option<i32>,
    #[serde(rename = "deleted_data_files_count")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deleted_data_files_count: Option<i32>,
    #[serde(rename = "partitions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partitions: Option<Vec<PartitionSummary>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartitionSummary {
    #[serde(rename = "contains_null")]
    pub contains_null: bool,
    #[serde(rename = "lower_bound")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lower_bound: Option<serde_json::Value>,
    #[serde(rename = "upper_bound")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper_bound: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataFile {
    #[serde(rename = "file_path")]
    pub file_path: String,
    #[serde(rename = "file_format")]
    pub file_format: String,
    #[serde(rename = "record_count")]
    pub record_count: i64,
    #[serde(rename = "file_size_in_bytes")]
    pub file_size_in_bytes: i64,
    #[serde(rename = "block_size_in_bytes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_size_in_bytes: Option<i64>,
    #[serde(rename = "column_sizes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column_sizes: Option<HashMap<i32, i64>>,
    #[serde(rename = "value_counts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_counts: Option<HashMap<i32, i64>>,
    #[serde(rename = "null_value_counts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub null_value_counts: Option<HashMap<i32, i64>>,
    #[serde(rename = "nan_value_counts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nan_value_counts: Option<HashMap<i32, i64>>,
    #[serde(rename = "lower_bounds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lower_bounds: Option<HashMap<i32, serde_json::Value>>,
    #[serde(rename = "upper_bounds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper_bounds: Option<HashMap<i32, serde_json::Value>>,
    #[serde(rename = "key_metadata")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_metadata: Option<String>,
    #[serde(rename = "split_offsets")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split_offsets: Option<Vec<i64>>,
    #[serde(rename = "equality_ids")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equality_ids: Option<Vec<i32>>,
    #[serde(rename = "sort_order_id")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order_id: Option<i32>,
}
