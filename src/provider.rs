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
