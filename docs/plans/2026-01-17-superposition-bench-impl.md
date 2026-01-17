# Superposition Bench Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a Rust CLI tool that exercises SuperpositionProvider with configurable test data for memory profiling.

**Architecture:** Single tokio runtime with SuperpositionProvider (self-spawning poller) and sequential data creation via superposition_sdk. App idles after creation for heaptrack profiling.

**Tech Stack:** Rust, tokio, clap, superposition_provider, superposition_sdk, open_feature, serde_json, rand

---

## Task 1: Set Up Project Dependencies

**Files:**
- Modify: `Cargo.toml`

**Step 1: Update Cargo.toml with all dependencies**

```toml
[package]
name = "superposition_bench"
version = "0.1.0"
edition = "2021"

[dependencies]
tokio = { version = "1", features = ["full", "signal"] }
clap = { version = "4", features = ["derive"] }
superposition_provider = "0.3"
superposition_sdk = "0.4"
open_feature = "0.2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rand = "0.8"
anyhow = "1"
env_logger = "0.11"
log = "0.4"
```

**Step 2: Verify dependencies resolve**

Run: `cargo check`
Expected: Dependencies download and resolve (may need version adjustments)

**Step 3: Commit**

```bash
git add Cargo.toml
git commit -m "chore: add project dependencies"
```

---

## Task 2: Implement CLI Argument Parsing

**Files:**
- Create: `src/main.rs`

**Step 1: Write the CLI args struct and main skeleton**

```rust
use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "superposition_bench")]
#[command(about = "Memory profiling tool for SuperpositionProvider")]
struct Args {
    /// Superposition server URL
    #[arg(long, default_value = "http://localhost:8080/")]
    host: String,

    /// Organization ID
    #[arg(long, default_value = "localorg")]
    org: String,

    /// Workspace ID
    #[arg(long, default_value = "perf")]
    workspace: String,

    /// API bearer token
    #[arg(long, default_value = "12345")]
    token: String,

    /// Number of dimensions to create
    #[arg(long, default_value = "5")]
    dimensions: usize,

    /// Number of config keys to create
    #[arg(long, default_value = "5")]
    keys: usize,

    /// Number of context overrides to create
    #[arg(long, default_value = "5")]
    overrides: usize,

    /// Polling interval in seconds
    #[arg(long, default_value = "60")]
    poll_interval: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    log::info!("Starting superposition_bench");
    log::info!("Host: {}", args.host);
    log::info!("Org: {}, Workspace: {}", args.org, args.workspace);
    log::info!("Creating {} dimensions, {} keys, {} overrides",
               args.dimensions, args.keys, args.overrides);

    Ok(())
}
```

**Step 2: Verify it compiles and runs**

Run: `cargo run -- --help`
Expected: Shows help with all arguments and defaults

Run: `cargo run`
Expected: Prints the default configuration

**Step 3: Commit**

```bash
git add src/main.rs
git commit -m "feat: add CLI argument parsing with clap"
```

---

## Task 3: Implement Types Module

**Files:**
- Create: `src/types.rs`
- Modify: `src/main.rs` (add module)

**Step 1: Create types module with key type definitions**

```rust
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
```

**Step 2: Add module to main.rs**

Add at the top of `src/main.rs`:
```rust
mod types;
```

**Step 3: Verify it compiles**

Run: `cargo check`
Expected: Compiles without errors

**Step 4: Commit**

```bash
git add src/types.rs src/main.rs
git commit -m "feat: add types module with KeyType and DimensionConfig"
```

---

## Task 4: Implement Provider Module

**Files:**
- Create: `src/provider.rs`
- Modify: `src/main.rs` (add module and initialization)

**Step 1: Create provider module**

```rust
use anyhow::Result;
use open_feature::OpenFeature;
use superposition_provider::{
    SuperpositionProvider, SuperpositionProviderOptions,
    RefreshStrategy, PollingStrategy,
};

pub async fn init_provider(
    endpoint: String,
    token: String,
    org_id: String,
    workspace_id: String,
    poll_interval: u64,
) -> Result<()> {
    let mut api = OpenFeature::singleton_mut().await;

    let options = SuperpositionProviderOptions {
        endpoint,
        token,
        org_id,
        workspace_id,
        fallback_config: None,
        evaluation_cache: None,
        refresh_strategy: RefreshStrategy::Polling(PollingStrategy {
            interval: poll_interval,
            timeout: Some(30),
        }),
        experimentation_options: None,
    };

    api.set_provider(SuperpositionProvider::new(options)).await;

    log::info!("SuperpositionProvider initialized with {}s polling interval", poll_interval);

    Ok(())
}
```

**Step 2: Add module to main.rs and call init**

Update `src/main.rs`:
```rust
use anyhow::Result;
use clap::Parser;

mod provider;
mod types;

#[derive(Parser, Debug)]
#[command(name = "superposition_bench")]
#[command(about = "Memory profiling tool for SuperpositionProvider")]
struct Args {
    /// Superposition server URL
    #[arg(long, default_value = "http://localhost:8080/")]
    host: String,

    /// Organization ID
    #[arg(long, default_value = "localorg")]
    org: String,

    /// Workspace ID
    #[arg(long, default_value = "perf")]
    workspace: String,

    /// API bearer token
    #[arg(long, default_value = "12345")]
    token: String,

    /// Number of dimensions to create
    #[arg(long, default_value = "5")]
    dimensions: usize,

    /// Number of config keys to create
    #[arg(long, default_value = "5")]
    keys: usize,

    /// Number of context overrides to create
    #[arg(long, default_value = "5")]
    overrides: usize,

    /// Polling interval in seconds
    #[arg(long, default_value = "60")]
    poll_interval: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    log::info!("Starting superposition_bench");
    log::info!("Host: {}", args.host);
    log::info!("Org: {}, Workspace: {}", args.org, args.workspace);
    log::info!("Creating {} dimensions, {} keys, {} overrides",
               args.dimensions, args.keys, args.overrides);

    // Initialize SuperpositionProvider (starts internal polling)
    provider::init_provider(
        args.host.clone(),
        args.token.clone(),
        args.org.clone(),
        args.workspace.clone(),
        args.poll_interval,
    ).await?;

    log::info!("Data creation complete. Running for profiling... (Ctrl+C to exit)");
    tokio::signal::ctrl_c().await?;
    log::info!("Shutting down");

    Ok(())
}
```

**Step 3: Verify it compiles**

Run: `cargo check`
Expected: Compiles (may fail at runtime without server, but should compile)

**Step 4: Commit**

```bash
git add src/provider.rs src/main.rs
git commit -m "feat: add provider module with SuperpositionProvider init"
```

---

## Task 5: Implement Generator Module - SDK Client

**Files:**
- Create: `src/generator.rs`
- Modify: `src/main.rs` (add module)

**Step 1: Create generator module with SDK client setup**

```rust
use anyhow::Result;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use superposition_sdk::{Client, Config};

use crate::types::{DimensionConfig, KeyConfig, KeyType};

pub struct Generator {
    client: Client,
    org_id: String,
    workspace_id: String,
    rng: StdRng,
}

impl Generator {
    pub fn new(endpoint: String, token: String, org_id: String, workspace_id: String) -> Result<Self> {
        let config = Config::builder()
            .endpoint_url(endpoint)
            .bearer_token(token.into())
            .behavior_version_latest()
            .build();

        let client = Client::from_conf(config);
        let rng = StdRng::from_entropy();

        Ok(Self {
            client,
            org_id,
            workspace_id,
            rng,
        })
    }

    /// Create y keys with varying types
    pub async fn create_keys(&mut self, count: usize) -> Result<Vec<KeyConfig>> {
        let mut keys = Vec::with_capacity(count);
        let types = KeyType::all();

        for i in 0..count {
            let key_type = types[i % types.len()];
            let name = format!("k{}", i + 1);

            log::info!("Creating key {}/{}: {} ({:?})", i + 1, count, name, key_type);

            self.client
                .create_default_config()
                .workspace_id(&self.workspace_id)
                .org_id(&self.org_id)
                .key(&name)
                .value(key_type.default_value())
                .schema(key_type.schema())
                .change_reason("superposition_bench: initial creation")
                .send()
                .await
                .map_err(|e| anyhow::anyhow!("Failed to create key {}: {}", name, e))?;

            keys.push(KeyConfig { name, key_type });
        }

        log::info!("Created {} keys", keys.len());
        Ok(keys)
    }

    /// Create x dimensions (mix of plain string and enum)
    pub async fn create_dimensions(&mut self, count: usize) -> Result<Vec<DimensionConfig>> {
        let mut dimensions = Vec::with_capacity(count);

        for i in 0..count {
            let name = format!("d{}", i + 1);
            let position = (i + 1) as i32;

            // ~50% enum, ~50% plain string
            let dim = if self.rng.gen_bool(0.5) {
                let enum_count = self.rng.gen_range(10..=100);
                log::info!("Creating dimension {}/{}: {} (enum with {} values)",
                          i + 1, count, name, enum_count);
                DimensionConfig::enum_string(name, position, enum_count)
            } else {
                log::info!("Creating dimension {}/{}: {} (plain string)",
                          i + 1, count, name);
                DimensionConfig::plain_string(name, position)
            };

            self.client
                .create_dimension()
                .workspace_id(&self.workspace_id)
                .org_id(&self.org_id)
                .dimension(&dim.name)
                .position(dim.position)
                .schema(dim.schema.clone())
                .change_reason("superposition_bench: initial creation")
                .send()
                .await
                .map_err(|e| anyhow::anyhow!("Failed to create dimension {}: {}", dim.name, e))?;

            dimensions.push(dim);
        }

        log::info!("Created {} dimensions", dimensions.len());
        Ok(dimensions)
    }

    /// Create z overrides using combinations of dimensions
    pub async fn create_overrides(
        &mut self,
        count: usize,
        dimensions: &[DimensionConfig],
        keys: &[KeyConfig],
    ) -> Result<()> {
        if dimensions.is_empty() || keys.is_empty() {
            log::warn!("No dimensions or keys available for overrides");
            return Ok(());
        }

        for i in 0..count {
            // Pick 1 to x dimensions for this override
            let dim_count = self.rng.gen_range(1..=dimensions.len());
            let mut context = serde_json::Map::new();

            // Randomly select dimensions
            let mut selected_dims: Vec<usize> = (0..dimensions.len()).collect();
            selected_dims.shuffle(&mut self.rng);
            selected_dims.truncate(dim_count);

            for &dim_idx in &selected_dims {
                let dim = &dimensions[dim_idx];
                let value = dim.random_value(&mut self.rng);
                context.insert(dim.name.clone(), serde_json::Value::String(value));
            }

            // Pick 1-3 keys to override
            let key_count = self.rng.gen_range(1..=3.min(keys.len()));
            let mut selected_keys: Vec<usize> = (0..keys.len()).collect();
            selected_keys.shuffle(&mut self.rng);
            selected_keys.truncate(key_count);

            let mut override_map = serde_json::Map::new();
            for &key_idx in &selected_keys {
                let key = &keys[key_idx];
                let value = key.key_type.random_value(&mut self.rng);
                override_map.insert(key.name.clone(), value);
            }

            log::info!("Creating override {}/{}: {} dimensions, {} keys",
                      i + 1, count, dim_count, key_count);

            self.client
                .create_context()
                .workspace_id(&self.workspace_id)
                .org_id(&self.org_id)
                .context(serde_json::Value::Object(context))
                .r#override(serde_json::Value::Object(override_map))
                .change_reason("superposition_bench: initial creation")
                .send()
                .await
                .map_err(|e| anyhow::anyhow!("Failed to create override {}: {}", i + 1, e))?;
        }

        log::info!("Created {} overrides", count);
        Ok(())
    }
}

// Need this for Vec shuffle
use rand::seq::SliceRandom;
```

**Step 2: Add module to main.rs**

Add to imports in `src/main.rs`:
```rust
mod generator;
```

**Step 3: Verify it compiles**

Run: `cargo check`
Expected: Compiles without errors

**Step 4: Commit**

```bash
git add src/generator.rs src/main.rs
git commit -m "feat: add generator module with SDK-based data creation"
```

---

## Task 6: Integrate Generator into Main Flow

**Files:**
- Modify: `src/main.rs`

**Step 1: Update main.rs to use generator**

```rust
use anyhow::Result;
use clap::Parser;

mod generator;
mod provider;
mod types;

#[derive(Parser, Debug)]
#[command(name = "superposition_bench")]
#[command(about = "Memory profiling tool for SuperpositionProvider")]
struct Args {
    /// Superposition server URL
    #[arg(long, default_value = "http://localhost:8080/")]
    host: String,

    /// Organization ID
    #[arg(long, default_value = "localorg")]
    org: String,

    /// Workspace ID
    #[arg(long, default_value = "perf")]
    workspace: String,

    /// API bearer token
    #[arg(long, default_value = "12345")]
    token: String,

    /// Number of dimensions to create
    #[arg(long, default_value = "5")]
    dimensions: usize,

    /// Number of config keys to create
    #[arg(long, default_value = "5")]
    keys: usize,

    /// Number of context overrides to create
    #[arg(long, default_value = "5")]
    overrides: usize,

    /// Polling interval in seconds
    #[arg(long, default_value = "60")]
    poll_interval: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    log::info!("Starting superposition_bench");
    log::info!("Host: {}", args.host);
    log::info!("Org: {}, Workspace: {}", args.org, args.workspace);
    log::info!("Creating {} dimensions, {} keys, {} overrides",
               args.dimensions, args.keys, args.overrides);

    // Initialize SuperpositionProvider (starts internal polling)
    provider::init_provider(
        args.host.clone(),
        args.token.clone(),
        args.org.clone(),
        args.workspace.clone(),
        args.poll_interval,
    ).await?;

    // Create generator for data creation
    let mut gen = generator::Generator::new(
        args.host,
        args.token,
        args.org,
        args.workspace,
    )?;

    // Create keys first
    let keys = gen.create_keys(args.keys).await?;

    // Create dimensions
    let dimensions = gen.create_dimensions(args.dimensions).await?;

    // Create overrides using the dimensions and keys
    gen.create_overrides(args.overrides, &dimensions, &keys).await?;

    log::info!("Data creation complete. Running for profiling... (Ctrl+C to exit)");
    tokio::signal::ctrl_c().await?;
    log::info!("Shutting down");

    Ok(())
}
```

**Step 2: Verify it compiles**

Run: `cargo check`
Expected: Compiles without errors

**Step 3: Commit**

```bash
git add src/main.rs
git commit -m "feat: integrate generator into main flow"
```

---

## Task 7: Build and Test

**Files:**
- None (verification only)

**Step 1: Build release binary**

Run: `cargo build --release`
Expected: Builds successfully

**Step 2: Run with --help**

Run: `./target/release/superposition_bench --help`
Expected: Shows all CLI options with defaults

**Step 3: Run against test server (if available)**

Run: `RUST_LOG=info ./target/release/superposition_bench --dimensions 2 --keys 3 --overrides 2`
Expected: Creates data and waits for Ctrl+C (will fail if no server running - that's OK)

**Step 4: Final commit**

```bash
git add -A
git commit -m "chore: verify build and CLI help"
```

---

## Summary

| Task | Description |
|------|-------------|
| 1 | Set up Cargo.toml with dependencies |
| 2 | Implement CLI with clap derive |
| 3 | Create types module (KeyType, DimensionConfig) |
| 4 | Create provider module (SuperpositionProvider init) |
| 5 | Create generator module (SDK-based data creation) |
| 6 | Integrate generator into main flow |
| 7 | Build and test |

**Note:** The SDK method names (`create_default_config`, `create_dimension`, `create_context`) are based on the API documentation. Actual method names may vary slightly - check the SDK docs or use IDE autocomplete during implementation.
