use anyhow::Context;
use anyhow::Result;
use jarvis_cloud_config::cloud_config_bundle_loader_for_storage;
use jarvis_config::CloudConfigBundleLoader;
use jarvis_config::ConfigLoadOptions;
use jarvis_core::config::Config;
use jarvis_core::config::ConfigBuilder;
use jarvis_core::config::LoaderOverrides;
use jarvis_core::config::bootstrap_auth_config;
use jarvis_core::config::find_jarvis_home;
use jarvis_core::config::load_config_toml_with_layer_stack;
use jarvis_utils_absolute_path::AbsolutePathBuf;
use jarvis_utils_cli::CliConfigOverrides;

pub(super) async fn load_mcp_config(
    config_overrides: &CliConfigOverrides,
    loader_overrides: LoaderOverrides,
) -> Result<Config> {
    let cli_overrides = config_overrides
        .parse_overrides()
        .map_err(anyhow::Error::msg)?;
    let jarvis_home = find_jarvis_home().context("failed to resolve JARVIS_HOME")?;
    let cwd = AbsolutePathBuf::current_dir().context("failed to resolve current directory")?;
    let bootstrap_config = load_config_toml_with_layer_stack(
        jarvis_home.as_path(),
        Some(&cwd),
        cli_overrides.clone(),
        ConfigLoadOptions {
            loader_overrides: loader_overrides.clone(),
            strict_config: false,
            cloud_config_bundle: CloudConfigBundleLoader::default(),
        },
    )
    .await
    .context("failed to load bootstrap configuration")?;
    let cloud_config_bundle = cloud_config_bundle_loader_for_storage(
        bootstrap_auth_config(jarvis_home.as_path(), &bootstrap_config)
            .context("failed to resolve cloud configuration authentication")?,
        /*enable_jarvis_api_key_env*/ false,
    )
    .await;

    ConfigBuilder::default()
        .jarvis_home(jarvis_home.to_path_buf())
        .cli_overrides(cli_overrides)
        .loader_overrides(loader_overrides)
        .cloud_config_bundle(cloud_config_bundle)
        .build()
        .await
        .context("failed to load configuration")
}
