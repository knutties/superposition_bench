mod generator;
mod provider;
mod types;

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

    /// Skip data creation and only run the provider (useful for profiling with existing data)
    #[arg(long, default_value = "false")]
    skip_data_creation: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let args = Args::parse();

    log::info!("Starting superposition_bench");
    log::info!("Host: {}", args.host);
    log::info!("Org: {}, Workspace: {}", args.org, args.workspace);

    // Initialize SuperpositionProvider (starts internal polling)
    provider::init_provider(
        args.host.clone(),
        args.token.clone(),
        args.org.clone(),
        args.workspace.clone(),
        args.poll_interval,
    ).await?;

    if args.skip_data_creation {
        log::info!("Skipping data creation (--skip-data-creation). Running for profiling... (Ctrl+C to exit)");
    } else {
        log::info!("Creating {} dimensions, {} keys, {} overrides",
                   args.dimensions, args.keys, args.overrides);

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
    }
    tokio::signal::ctrl_c().await?;
    log::info!("Shutting down");

    Ok(())
}
