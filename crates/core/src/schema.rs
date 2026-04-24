use crate::error::Result;
use crate::types::Field;
use arrow::datatypes::{Schema as ArrowSchema, SchemaRef};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Schema {
    fields: Vec<Field>,
    #[serde(default)]
    metadata: HashMap<String, String>,
    #[serde(skip)]
    arrow_schema: Option<SchemaRef>,
}

impl Schema {
    pub fn new(fields: Vec<Field>) -> Self {
        Self {
            fields,
            metadata: HashMap::new(),
            arrow_schema: None,
        }
    }

    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = metadata;
        self
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    pub fn metadata(&self) -> &HashMap<String, String> {
        &self.metadata
    }

    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == name)
    }

    pub fn field_with_name(&self, name: &str) -> Result<&Field> {
        self.field(name)
            .ok_or_else(|| crate::error::QueryEngineError::SchemaError(format!("Field not found: {}", name)))
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|f| f.name == name)
    }

    pub fn len(&self) -> usize {
        self.fields.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    pub fn project(&self, indices: &[usize]) -> Result<Self> {
        let mut projected_fields = Vec::with_capacity(indices.len());
        for &idx in indices {
            projected_fields.push(
                self.fields.get(idx)
                    .ok_or_else(|| crate::error::QueryEngineError::SchemaError(format!("Invalid field index: {}", idx)))?
                    .clone(),
            );
        }
        Ok(Self::new(projected_fields).with_metadata(self.metadata.clone()))
    }

    pub fn select(&self, names: &[&str]) -> Result<Self> {
        let indices: Vec<usize> = names.iter()
            .map(|name| {
                self.index_of(name)
                    .ok_or_else(|| crate::error::QueryEngineError::SchemaError(format!("Field not found: {}", name)))
            })
            .collect::<Result<_>>()?;
        self.project(&indices)
    }

    pub fn to_arrow(&self) -> SchemaRef {
        if let Some(ref schema) = self.arrow_schema {
            return schema.clone();
        }
        let arrow_fields: Vec<arrow::datatypes::Field> = self.fields.iter()
            .cloned()
            .map(|f| f.into())
            .collect();
        let mut arrow_schema = ArrowSchema::new(arrow_fields);
        if !self.metadata.is_empty() {
            arrow_schema.set_metadata(self.metadata.clone());
        }
        Arc::new(arrow_schema)
    }
}

impl From<ArrowSchema> for Schema {
    fn from(schema: ArrowSchema) -> Self {
        let fields: Vec<Field> = schema.fields()
            .iter()
            .cloned()
            .map(|f| f.into())
            .collect();
        let metadata = schema.metadata().clone();
        Self {
            fields,
            metadata,
            arrow_schema: Some(Arc::new(schema)),
        }
    }
}

impl From<SchemaRef> for Schema {
    fn from(schema: SchemaRef) -> Self {
        let fields: Vec<Field> = schema.fields()
            .iter()
            .cloned()
            .map(|f| f.into())
            .collect();
        let metadata = schema.metadata().clone();
        Self {
            fields,
            metadata,
            arrow_schema: Some(schema),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableSchema {
    pub name: String,
    pub schema: Schema,
    #[serde(default)]
    pub partition_keys: Vec<String>,
    #[serde(default)]
    pub sort_keys: Vec<String>,
    #[serde(default)]
    pub properties: HashMap<String, String>,
}

impl TableSchema {
    pub fn new(name: impl Into<String>, schema: Schema) -> Self {
        Self {
            name: name.into(),
            schema,
            partition_keys: Vec::new(),
            sort_keys: Vec::new(),
            properties: HashMap::new(),
        }
    }

    pub fn with_partition_keys(mut self, keys: Vec<String>) -> Self {
        self.partition_keys = keys;
        self
    }

    pub fn with_sort_keys(mut self, keys: Vec<String>) -> Self {
        self.sort_keys = keys;
        self
    }

    pub fn with_properties(mut self, props: HashMap<String, String>) -> Self {
        self.properties = props;
        self
    }
}
