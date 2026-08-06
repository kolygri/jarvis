use anyhow::Result;
use core_test_support::responses::start_mock_server;
use core_test_support::responses::start_websocket_server;
use core_test_support::skip_if_no_network;
use core_test_support::test_jarvis::test_jarvis;
use core_test_support::wait_for_event;
use core_test_support::wait_for_event_match;
use jarvis_config::config_toml::RealtimeWsVersion;
use jarvis_protocol::protocol::ConversationStartParams;
use jarvis_protocol::protocol::ConversationTextParams;
use jarvis_protocol::protocol::ConversationTextRole;
use jarvis_protocol::protocol::EventMsg;
use jarvis_protocol::protocol::JarvisResponseHandoffMode;
use jarvis_protocol::protocol::Op;
use jarvis_protocol::protocol::RealtimeConversationRealtimeEvent;
use jarvis_protocol::protocol::RealtimeConversationVersion;
use jarvis_protocol::protocol::RealtimeEvent;
use jarvis_protocol::protocol::RealtimeOutputModality;
use pretty_assertions::assert_eq;
use serde_json::json;
use std::time::Duration;
use tokio::time::timeout;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn frameless_v3_sends_initial_items_in_session_bootstrap() -> Result<()> {
    skip_if_no_network!(Ok(()));

    let api_server = start_mock_server().await;
    let realtime_server = start_websocket_server(vec![vec![vec![json!({
        "type": "session.started",
        "session": { "id": "sess_initial_items", "instructions": "backend prompt" }
    })]]])
    .await;
    let mut builder = test_jarvis().with_config({
        let realtime_base_url = realtime_server.uri().to_string();
        move |config| {
            config.experimental_realtime_ws_base_url = Some(realtime_base_url);
            config.experimental_realtime_ws_startup_context = Some(String::new());
            config.realtime.version = RealtimeWsVersion::V3;
        }
    });
    let test = builder.build_with_auto_env(&api_server).await?;

    test.jarvis
        .submit(Op::RealtimeConversationStart(start_params(
            RealtimeConversationVersion::V3,
        )))
        .await?;

    wait_for_event(&test.jarvis, |event| {
        matches!(event, EventMsg::RealtimeConversationStarted(_))
    })
    .await;
    let request = timeout(
        Duration::from_secs(2),
        realtime_server.wait_for_request(/*connection_index*/ 0, /*request_index*/ 0),
    )
    .await?;
    let body = request.body_json();

    assert_eq!(body["type"], "session.update");
    assert_eq!(body["session"]["instructions"], "backend prompt");
    assert_eq!(
        body["session"]["initial_items"],
        json!([
            {
                "type": "message",
                "role": "developer",
                "content": [{"type": "input_text", "text": "Remember this."}],
            },
            {
                "type": "message",
                "role": "user",
                "content": [{"type": "input_text", "text": "What do you remember?"}],
            },
            {
                "type": "message",
                "role": "assistant",
                "content": [{"type": "output_text", "text": "I remember."}],
            },
        ])
    );

    realtime_server.shutdown().await;
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn initial_items_require_frameless_v3() -> Result<()> {
    skip_if_no_network!(Ok(()));

    assert_start_error(
        start_params(RealtimeConversationVersion::V2),
        "initial realtime items require realtime v3",
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn initial_items_enforce_count_limit() -> Result<()> {
    skip_if_no_network!(Ok(()));

    let mut params = start_params(RealtimeConversationVersion::V3);
    params.initial_items = vec![
        ConversationTextParams {
            text: "item".to_string(),
            role: ConversationTextRole::User,
        };
        129
    ];
    assert_start_error(
        params,
        "initial realtime items must contain no more than 128 items",
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn initial_items_enforce_per_item_token_limit() -> Result<()> {
    skip_if_no_network!(Ok(()));

    let mut params = start_params(RealtimeConversationVersion::V3);
    params.initial_items = vec![ConversationTextParams {
        text: "x".repeat(8_192 * 4 + 1),
        role: ConversationTextRole::User,
    }];
    assert_start_error(
        params,
        "each initial realtime item must not exceed 8192 estimated tokens",
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn initial_items_enforce_aggregate_token_limit() -> Result<()> {
    skip_if_no_network!(Ok(()));

    let mut params = start_params(RealtimeConversationVersion::V3);
    params.initial_items = vec![
        ConversationTextParams {
            text: "x".repeat(8_192 * 2 + 1),
            role: ConversationTextRole::User,
        };
        2
    ];
    assert_start_error(
        params,
        "initial realtime items must not exceed 8192 estimated tokens in total",
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn realtime_start_instructions_enforce_token_limit() -> Result<()> {
    skip_if_no_network!(Ok(()));

    let mut params = start_params(RealtimeConversationVersion::V3);
    params.realtime_start_instructions = Some("x".repeat(8_192 * 4 + 1));
    assert_start_error(
        params,
        "realtime start instructions must not exceed 8192 estimated tokens",
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn realtime_end_instructions_enforce_token_limit() -> Result<()> {
    skip_if_no_network!(Ok(()));

    let mut params = start_params(RealtimeConversationVersion::V3);
    params.realtime_end_instructions = Some("x".repeat(8_192 * 4 + 1));
    assert_start_error(
        params,
        "realtime end instructions must not exceed 8192 estimated tokens",
    )
    .await
}

async fn assert_start_error(params: ConversationStartParams, expected_error: &str) -> Result<()> {
    let api_server = start_mock_server().await;
    let test = test_jarvis().build_with_auto_env(&api_server).await?;
    test.jarvis
        .submit(Op::RealtimeConversationStart(params))
        .await?;
    let error = wait_for_event_match(&test.jarvis, |msg| match msg {
        EventMsg::RealtimeConversationRealtime(RealtimeConversationRealtimeEvent {
            payload: RealtimeEvent::Error(message),
        }) => Some(message.clone()),
        _ => None,
    })
    .await;
    assert!(
        error.contains(expected_error),
        "expected error to contain {expected_error:?}, got {error:?}"
    );
    Ok(())
}

fn start_params(version: RealtimeConversationVersion) -> ConversationStartParams {
    ConversationStartParams {
        client_managed_handoffs: false,
        delegation_ack_filler: None,
        flush_transcript_tail_on_session_end: false,
        jarvis_responses_as_items: false,
        jarvis_response_item_prefix: None,
        jarvis_response_handoff_mode: JarvisResponseHandoffMode::Thinking,
        jarvis_response_handoff_channel_prefixes: None,
        model: None,
        output_modality: RealtimeOutputModality::Audio,
        include_startup_context: true,
        initial_items: vec![
            ConversationTextParams {
                text: "Remember this.".to_string(),
                role: ConversationTextRole::Developer,
            },
            ConversationTextParams {
                text: "What do you remember?".to_string(),
                role: ConversationTextRole::User,
            },
            ConversationTextParams {
                text: "I remember.".to_string(),
                role: ConversationTextRole::Assistant,
            },
        ],
        realtime_start_instructions: None,
        realtime_end_instructions: None,
        prompt: Some(Some("backend prompt".to_string())),
        realtime_session_id: None,
        transport: None,
        version: Some(version),
        voice: None,
    }
}
