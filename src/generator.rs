use anyhow::{Context, Result};
use aws_smithy_types::Document;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use serde_json::Value;
use std::collections::HashMap;
use superposition_sdk::config::BehaviorVersion;
use superposition_sdk::{types::ContextPut, Client, Config};

use crate::types::{DimensionConfig, KeyConfig, KeyType};

pub struct Generator {
    client: Client,
    org_id: String,
    workspace_id: String,
    rng: StdRng,
    run_id: String,
}

impl Generator {
    pub fn new(
        endpoint: String,
        token: String,
        org_id: String,
        workspace_id: String,
    ) -> Result<Self> {
        // Create SDK client with Config builder
        let config = Config::builder()
            .endpoint_url(endpoint)
            .bearer_token(superposition_sdk::config::Token::new(token, None))
            .behavior_version(BehaviorVersion::latest())
            .build();

        let client = Client::from_conf(config);

        // Initialize RNG from entropy
        let mut rng = StdRng::from_entropy();

        // Generate unique run ID to avoid conflicts with previous runs
        let run_id = format!("{:08x}", rng.gen::<u32>());
        log::info!("Generator run_id: {}", run_id);

        Ok(Self {
            client,
            org_id,
            workspace_id,
            rng,
            run_id,
        })
    }

    pub async fn create_keys(&mut self, count: usize) -> Result<Vec<KeyConfig>> {
        let key_types = KeyType::all();
        let mut keys = Vec::with_capacity(count);

        for i in 0..count {
            // Round-robin type selection
            let key_type = key_types[i % key_types.len()];
            let key_name = format!("key_{}_{}", self.run_id, i);

            let schema = key_type.schema();
            let default_value = key_type.default_value();

            // Convert serde_json schema to HashMap<String, Document>
            let schema_map = json_to_schema_map(&schema)?;

            // Call SDK to create default config
            self.client
                .create_default_config()
                .workspace_id(&self.workspace_id)
                .org_id(&self.org_id)
                .key(&key_name)
                .value(json_to_document(&default_value))
                .set_schema(Some(schema_map))
                .description(format!("Benchmark key {} of type {:?}", key_name, key_type))
                .change_reason("benchmark setup")
                .send()
                .await
                .with_context(|| format!("Failed to create default config for key '{}'", key_name))?;

            log::info!("Created key {}/{}: {} ({:?})", i + 1, count, key_name, key_type);

            keys.push(KeyConfig {
                name: key_name,
                key_type,
            });
        }

        Ok(keys)
    }

    pub async fn create_dimensions(&mut self, count: usize) -> Result<Vec<DimensionConfig>> {
        let mut dimensions = Vec::with_capacity(count);

        for i in 0..count {
            let dim_name = format!("dim_{}_{}", self.run_id, i);
            let position = (i + 1) as i32;  // Position 0 is reserved for variantIds

            // 50% plain string, 50% enum (10-100 values)
            let is_enum = self.rng.gen_bool(0.5);

            let dim_config = if is_enum {
                let enum_count = self.rng.gen_range(10..=100);
                DimensionConfig::enum_string(dim_name.clone(), position, enum_count)
            } else {
                DimensionConfig::plain_string(dim_name.clone(), position)
            };

            // Convert schema to HashMap<String, Document>
            let schema_map = json_to_schema_map(&dim_config.schema)?;

            // Call SDK to create dimension
            let type_desc = if dim_config.is_enum {
                format!("enum({} values)", dim_config.enum_values.as_ref().map(|v| v.len()).unwrap_or(0))
            } else {
                "string".to_string()
            };

            self.client
                .create_dimension()
                .workspace_id(&self.workspace_id)
                .org_id(&self.org_id)
                .dimension(&dim_name)
                .position(position)
                .set_schema(Some(schema_map))
                .description(format!("Benchmark dimension {} ({})", dim_name, type_desc))
                .change_reason("benchmark setup")
                .send()
                .await
                .with_context(|| format!("Failed to create dimension '{}'", dim_name))?;

            log::info!("Created dimension {}/{}: {} ({})", i + 1, count, dim_name, type_desc);

            dimensions.push(dim_config);
        }

        Ok(dimensions)
    }

    pub async fn create_overrides(
        &mut self,
        count: usize,
        dimensions: &[DimensionConfig],
        keys: &[KeyConfig],
    ) -> Result<()> {
        if dimensions.is_empty() || keys.is_empty() {
            log::warn!("No dimensions or keys available for creating overrides");
            return Ok(());
        }

        for i in 0..count {
            // Pick 1 to dimensions.len() random dimensions
            let dim_count = self.rng.gen_range(1..=dimensions.len());
            let mut selected_dims: Vec<&DimensionConfig> = dimensions.choose_multiple(&mut self.rng, dim_count).collect();
            selected_dims.sort_by_key(|d| d.position);

            // Pick 1-3 random keys
            let key_count = self.rng.gen_range(1..=3.min(keys.len()));
            let selected_keys: Vec<&KeyConfig> = keys.choose_multiple(&mut self.rng, key_count).collect();

            // Build context map (dimension conditions)
            let mut context_map: HashMap<String, Document> = HashMap::new();
            for dim in &selected_dims {
                let value = dim.random_value(&mut self.rng);
                context_map.insert(dim.name.clone(), Document::String(value));
            }

            // Build override map (key-value overrides)
            let mut override_map: HashMap<String, Document> = HashMap::new();
            for key in &selected_keys {
                let value = key.key_type.random_value(&mut self.rng);
                override_map.insert(key.name.clone(), json_to_document(&value));
            }

            // Create ContextPut request
            let context_put = ContextPut::builder()
                .set_context(Some(context_map.clone()))
                .set_override(Some(override_map))
                .description(format!("Benchmark override {} with {} dimensions", i, selected_dims.len()))
                .change_reason("benchmark setup")
                .build()
                .context("Failed to build ContextPut")?;

            // Call SDK to create context/override
            self.client
                .create_context()
                .workspace_id(&self.workspace_id)
                .org_id(&self.org_id)
                .request(context_put)
                .send()
                .await
                .with_context(|| format!("Failed to create override {}", i))?;

            let dim_names: Vec<&str> = selected_dims.iter().map(|d| d.name.as_str()).collect();
            let key_names: Vec<&str> = selected_keys.iter().map(|k| k.name.as_str()).collect();
            log::info!(
                "Created override {}/{}: dims={:?}, keys={:?}",
                i + 1,
                count,
                dim_names,
                key_names
            );
        }

        Ok(())
    }
}

/// Convert a serde_json::Value to aws_smithy_types::Document
fn json_to_document(value: &Value) -> Document {
    match value {
        Value::Null => Document::Null,
        Value::Bool(b) => Document::Bool(*b),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Document::Number(aws_smithy_types::Number::NegInt(i))
            } else if let Some(u) = n.as_u64() {
                Document::Number(aws_smithy_types::Number::PosInt(u))
            } else if let Some(f) = n.as_f64() {
                Document::Number(aws_smithy_types::Number::Float(f))
            } else {
                Document::Null
            }
        }
        Value::String(s) => Document::String(s.clone()),
        Value::Array(arr) => Document::Array(arr.iter().map(json_to_document).collect()),
        Value::Object(obj) => {
            let map: HashMap<String, Document> = obj
                .iter()
                .map(|(k, v)| (k.clone(), json_to_document(v)))
                .collect();
            Document::Object(map)
        }
    }
}

/// Convert a JSON schema (object) to HashMap<String, Document> for SDK schema fields
fn json_to_schema_map(schema: &Value) -> Result<HashMap<String, Document>> {
    match schema {
        Value::Object(obj) => {
            let map: HashMap<String, Document> = obj
                .iter()
                .map(|(k, v)| (k.clone(), json_to_document(v)))
                .collect();
            Ok(map)
        }
        _ => anyhow::bail!("Schema must be a JSON object"),
    }
}
