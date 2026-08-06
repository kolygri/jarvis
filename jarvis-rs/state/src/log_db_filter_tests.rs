use jarvis_utils_absolute_path::test_support::PathExt;
use pretty_assertions::assert_eq;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use uuid::Uuid;

use super::*;

#[tokio::test]
async fn sqlite_sink_drops_low_level_opentelemetry_sdk_logs() {
    let jarvis_home =
        std::env::temp_dir().join(format!("jarvis-state-log-db-filter-{}", Uuid::new_v4()));
    let runtime = StateRuntime::init(
        crate::SqliteConfig::new_for_testing(jarvis_home.as_path().abs()),
        "test-provider".to_string(),
    )
    .await
    .expect("initialize runtime");
    let layer = start(runtime.clone());

    let guard = tracing_subscriber::registry()
        .with(layer.clone().with_filter(default_filter()))
        .set_default();

    tracing::trace!(target: "opentelemetry_sdk", "dropped-trace");
    tracing::debug!(target: "opentelemetry_sdk", "dropped-debug");
    tracing::info!(target: "opentelemetry_sdk", "retained-info");
    tracing::debug!(target: "rmcp::transport", "dropped-rmcp-debug");
    tracing::info!(target: "rmcp::transport", "retained-rmcp-info");
    tracing::debug!(
        target: "jarvis_rmcp_client::oauth",
        "dropped-jarvis-rmcp-client-debug"
    );
    tracing::info!(
        target: "jarvis_rmcp_client::oauth",
        "retained-jarvis-rmcp-client-info"
    );
    tracing::trace!(target: "jarvis_state", "retained-trace");
    tracing::trace!(
        target: "jarvis_api::responses_websocket_timing",
        payload = "complete timing payload",
        "dropped-websocket-timing"
    );

    layer.flush().await;
    drop(guard);

    let logs = runtime
        .query_logs(&crate::LogQuery::default())
        .await
        .expect("query logs after flush");
    assert_eq!(
        logs.iter()
            .map(|row| (
                row.level.as_str(),
                row.target.as_str(),
                row.message.as_deref()
            ))
            .collect::<Vec<_>>(),
        vec![
            ("INFO", "opentelemetry_sdk", Some("retained-info")),
            ("INFO", "rmcp::transport", Some("retained-rmcp-info")),
            (
                "INFO",
                "jarvis_rmcp_client::oauth",
                Some("retained-jarvis-rmcp-client-info")
            ),
            ("TRACE", "jarvis_state", Some("retained-trace")),
        ]
    );

    let _ = tokio::fs::remove_dir_all(jarvis_home).await;
}
