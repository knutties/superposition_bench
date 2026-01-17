use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use rand::Rng;

/// Supported key types for default configs
#[derive(Debug, Clone, Copy)]
pub enum KeyType {
    Integer,
    Number,
    String,
    Boolean,
    ArrayOfStrings,
    Object,
}

impl KeyType {
    /// Get all key types for round-robin assignment
    pub fn all() -> &'static [KeyType] {
        &[
            KeyType::Integer,
            KeyType::Number,
            KeyType::String,
            KeyType::Boolean,
            KeyType::ArrayOfStrings,
            KeyType::Object,
        ]
    }

    /// Generate JSON schema for this type
    pub fn schema(&self) -> Value {
        match self {
            KeyType::Integer => json!({"type": "integer"}),
            KeyType::Number => json!({"type": "number"}),
            KeyType::String => json!({"type": "string"}),
            KeyType::Boolean => json!({"type": "boolean"}),
            KeyType::ArrayOfStrings => json!({
                "type": "array",
                "items": {"type": "string"}
            }),
            KeyType::Object => json!({
                "type": "object",
                "properties": {
                    "field1": {"type": "string"},
                    "field2": {"type": "integer"}
                }
            }),
        }
    }

    /// Generate a default value for this type
    pub fn default_value(&self) -> Value {
        match self {
            KeyType::Integer => json!(42),
            KeyType::Number => json!(3.14),
            KeyType::String => json!("default_value"),
            KeyType::Boolean => json!(true),
            KeyType::ArrayOfStrings => json!(["a", "b", "c"]),
            KeyType::Object => json!({"field1": "value", "field2": 10}),
        }
    }

    /// Generate a random override value for this type
    pub fn random_value(&self, rng: &mut impl Rng) -> Value {
        match self {
            KeyType::Integer => json!(rng.gen_range(1..1000)),
            KeyType::Number => json!(rng.gen_range(0.0..100.0)),
            KeyType::String => json!(format!("override_{}", rng.gen_range(1..1000))),
            KeyType::Boolean => json!(rng.gen_bool(0.5)),
            KeyType::ArrayOfStrings => {
                let count = rng.gen_range(1..5);
                let arr: Vec<String> = (0..count)
                    .map(|i| format!("item_{}", i))
                    .collect();
                json!(arr)
            }
            KeyType::Object => json!({
                "field1": format!("val_{}", rng.gen_range(1..100)),
                "field2": rng.gen_range(1..100)
            }),
        }
    }
}

/// Represents a dimension configuration
#[derive(Debug, Clone)]
pub struct DimensionConfig {
    pub name: String,
    pub position: i32,
    pub schema: Value,
    pub is_enum: bool,
    pub enum_values: Option<Vec<String>>,
}

impl DimensionConfig {
    /// Create a plain string dimension
    pub fn plain_string(name: String, position: i32) -> Self {
        Self {
            name,
            position,
            schema: json!({"type": "string"}),
            is_enum: false,
            enum_values: None,
        }
    }

    /// Create an enum dimension with up to 100 values
    pub fn enum_string(name: String, position: i32, enum_count: usize) -> Self {
        let values: Vec<String> = (0..enum_count)
            .map(|i| format!("val_{}", i))
            .collect();
        Self {
            name,
            position,
            schema: json!({
                "type": "string",
                "enum": values
            }),
            is_enum: true,
            enum_values: Some(values),
        }
    }

    /// Get a valid value for this dimension
    pub fn random_value(&self, rng: &mut impl Rng) -> String {
        if let Some(ref values) = self.enum_values {
            values[rng.gen_range(0..values.len())].clone()
        } else {
            format!("str_{}", rng.gen_range(1..10000))
        }
    }
}

/// Holds metadata about created keys for override generation
#[derive(Debug, Clone)]
pub struct KeyConfig {
    pub name: String,
    pub key_type: KeyType,
}
