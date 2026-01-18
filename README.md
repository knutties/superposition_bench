# Superposition Bench

A Rust-based memory profiling tool for benchmarking the memory footprint of SuperpositionProvider during configuration polling operations.

## Overview

Superposition Bench is designed for performance testing and memory analysis. It:

1. **Initializes SuperpositionProvider** - Continuously polls configuration changes from a Superposition server
2. **Generates test data** - Creates configurable volumes of dimensions, keys, and context overrides
3. **Enables memory profiling** - Runs indefinitely to allow external tools like `heaptrack` to attach and measure memory consumption

## Prerequisites

- Rust toolchain (nightly recommended)
- A running Superposition server
- (Optional) `heaptrack` for memory profiling

## Installation

```bash
cargo build --release
```

The binary will be at `target/release/superposition_bench`.

## Quick Start

```bash
# Run with default settings (5 dimensions, 5 keys, 5 overrides)
./target/release/superposition_bench

# Run with custom configuration
./target/release/superposition_bench \
  --host http://localhost:8080 \
  --dimensions 100 \
  --keys 500 \
  --overrides 1000

# Profile existing data without creating new data
./target/release/superposition_bench --skip-data-creation
```

Press `Ctrl+C` to gracefully shut down.

## CLI Options

| Option | Default | Description |
|--------|---------|-------------|
| `--host` | `http://localhost:8080/` | Superposition server URL |
| `--org` | `localorg` | Organization ID |
| `--workspace` | `perf` | Workspace ID |
| `--token` | `12345` | API bearer token |
| `--dimensions` | `5` | Number of dimensions to create |
| `--keys` | `5` | Number of config keys to create |
| `--overrides` | `5` | Number of context overrides to create |
| `--poll-interval` | `60` | Polling interval in seconds |
| `--skip-data-creation` | `false` | Skip data creation, only run provider |

## Data Model

- **Dimensions**: Context attributes used for targeting (50% plain strings, 50% enums with 10-100 values)
- **Keys**: Configuration keys with varying types (integer, number, string, boolean, array, object)
- **Overrides**: Context-based configuration overrides that target 1-N dimensions and override 1-3 keys

Each run uses a unique ID to namespace created resources, avoiding conflicts between runs.

## Memory Profiling

Use with `heaptrack` to profile memory consumption:

```bash
heaptrack ./target/release/superposition_bench \
  --dimensions 100 \
  --keys 500 \
  --overrides 1000
```

For profiling with existing data:

```bash
heaptrack ./target/release/superposition_bench --skip-data-creation
```

## Logging

Enable logging with the `RUST_LOG` environment variable:

```bash
RUST_LOG=info ./target/release/superposition_bench
RUST_LOG=debug ./target/release/superposition_bench
```

## Project Structure

```
src/
├── main.rs       # CLI entry point and orchestration
├── provider.rs   # SuperpositionProvider initialization
├── generator.rs  # SDK-based data generation
└── types.rs      # Shared types (KeyType, DimensionConfig)
```

## License

See LICENSE file for details.
