# Superposition Bench Design

A Rust application for benchmarking memory footprint of the SuperpositionProvider.

## Purpose

1. Integrate SuperpositionProvider to poll configuration changes from a Superposition server
2. Create test data (dimensions, keys, overrides) in the same Superposition instance
3. Keep running indefinitely for external memory profiling with heaptrack

## CLI Interface

```
superposition_bench [OPTIONS]
```

| Argument | Default | Description |
|----------|---------|-------------|
| `--host` | `http://localhost:8080/` | Superposition server URL |
| `--org` | `localorg` | Organization ID |
| `--workspace` | `perf` | Workspace ID |
| `--token` | `12345` | API bearer token |
| `--dimensions` | `5` | Number of dimensions to create (x) |
| `--keys` | `5` | Number of config keys to create (y) |
| `--overrides` | `5` | Number of context overrides to create (z) |
| `--poll-interval` | `60` | Polling interval in seconds |

All arguments are optional with sensible defaults for local testing.

## Architecture

### Main Flow

```
main()
├── 1. Parse CLI args
├── 2. Initialize SuperpositionProvider (starts internal polling)
├── 3. Create SDK client
├── 4. Create y keys (k1..ky) with random types
├── 5. Create x dimensions (d1..dx) - string types, some with enums
├── 6. Create z overrides using dimension combinations
├── 7. Print "Data creation complete. Running for profiling..."
└── 8. Block on ctrl_c signal (keeps process alive for heaptrack)
```

The SuperpositionProvider handles its own internal spawn for config refresh polling. Steps 4-6 run sequentially using the SDK client. Once complete, the app idles while the provider continues polling in the background.

### Module Structure

```
src/
├── main.rs          # Entry point, CLI parsing, main flow
├── provider.rs      # SuperpositionProvider initialization
├── generator.rs     # Data generation (keys, dimensions, overrides)
└── types.rs         # Shared types and schema builders
```

## Data Generation

### Keys (y items)

Each key `k1`..`ky` gets a random type from this distribution:

| Type | JSON Schema | Example Default Value |
|------|-------------|----------------------|
| Integer | `{"type": "integer"}` | `42` |
| Number | `{"type": "number"}` | `3.14` |
| String | `{"type": "string"}` | `"default_value"` |
| Boolean | `{"type": "boolean"}` | `true` |
| Array of strings | `{"type": "array", "items": {"type": "string"}}` | `["a", "b"]` |
| Object | `{"type": "object", "properties": {...}}` | `{"field1": "val", "field2": 10}` |

Type selection uses round-robin to ensure all types are represented.

### Dimensions (x items)

All string type, named `d1`..`dx`:
- ~50% plain strings: `{"type": "string"}`
- ~50% enums with up to 100 values: `{"type": "string", "enum": ["val_0", "val_1", ... "val_99"]}`

### Overrides (z items)

Each override:
- Picks 1 to x random dimensions from `d1`..`dx` (varying count across overrides to test different context depths)
- Assigns valid values for those dimensions (respecting enums)
- Overrides 1-3 random keys from `k1`..`ky` with type-appropriate values

This creates a mix of shallow overrides (1-2 dimensions) and deep overrides (using most or all dimensions).

## Dependencies

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
clap = { version = "4", features = ["derive"] }
superposition_provider = "..."   # For polling config changes
superposition_sdk = "..."        # For creating dimensions/keys/overrides
open_feature = "..."             # Required by superposition_provider
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rand = "0.8"                     # For random type selection
anyhow = "1"                     # Error handling
env_logger = "0.11"              # Logging
log = "0.4"                      # Logging macros
```

## Error Handling

- Use `anyhow::Result` throughout for simple error propagation
- If SDK calls fail during data creation, log the error and continue with remaining items (best-effort creation)
- Provider initialization failure is fatal (exit with error)

## Logging

- Use `env_logger` for `RUST_LOG` based filtering
- INFO level: creation progress (`Created dimension d3/5`)
- DEBUG level: detailed API responses
- ERROR level: failed API calls

## Memory Profiling

The application keeps running after data creation by blocking on `tokio::signal::ctrl_c()`. This allows external tools like heaptrack to attach and profile the memory footprint of the SuperpositionProvider as it continues polling.

Usage:
```bash
heaptrack ./target/release/superposition_bench --dimensions 100 --keys 500 --overrides 1000
```
