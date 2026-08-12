pub const TOOL_CALL_COUNT_METRIC: &str = "jarvis.tool.call";
pub const TOOL_CALL_DURATION_METRIC: &str = "jarvis.tool.call.duration_ms";
pub const TOOL_CALL_UNIFIED_EXEC_METRIC: &str = "jarvis.tool.unified_exec";
pub const ARTIFACT_OPERATION_STARTED_METRIC: &str = "jarvis.artifact.operation.started";
pub const ARTIFACT_OPERATION_EXPECTED_OUTPUT_COUNT_METRIC: &str =
    "jarvis.artifact.operation.expected_output_count";
pub const PROCESS_START_METRIC: &str = "jarvis.process.start";
pub const API_CALL_COUNT_METRIC: &str = "jarvis.api_request";
pub const API_CALL_DURATION_METRIC: &str = "jarvis.api_request.duration_ms";
pub const SSE_EVENT_COUNT_METRIC: &str = "jarvis.sse_event";
pub const SSE_EVENT_DURATION_METRIC: &str = "jarvis.sse_event.duration_ms";
pub const WEBSOCKET_REQUEST_COUNT_METRIC: &str = "jarvis.websocket.request";
pub const WEBSOCKET_REQUEST_DURATION_METRIC: &str = "jarvis.websocket.request.duration_ms";
pub const WEBSOCKET_EVENT_COUNT_METRIC: &str = "jarvis.websocket.event";
pub const WEBSOCKET_EVENT_DURATION_METRIC: &str = "jarvis.websocket.event.duration_ms";
pub const RESPONSES_API_OVERHEAD_DURATION_METRIC: &str =
    "jarvis.responses_api_overhead.duration_ms";
pub const RESPONSES_API_INFERENCE_TIME_DURATION_METRIC: &str =
    "jarvis.responses_api_inference_time.duration_ms";
pub const RESPONSES_API_ENGINE_IAPI_TTFT_DURATION_METRIC: &str =
    "jarvis.responses_api_engine_iapi_ttft.duration_ms";
pub const RESPONSES_API_ENGINE_SERVICE_TTFT_DURATION_METRIC: &str =
    "jarvis.responses_api_engine_service_ttft.duration_ms";
pub const RESPONSES_API_ENGINE_IAPI_TBT_DURATION_METRIC: &str =
    "jarvis.responses_api_engine_iapi_tbt.duration_ms";
pub const RESPONSES_API_ENGINE_SERVICE_TBT_DURATION_METRIC: &str =
    "jarvis.responses_api_engine_service_tbt.duration_ms";
pub const TURN_E2E_DURATION_METRIC: &str = "jarvis.turn.e2e_duration_ms";
pub const TURN_TTFT_DURATION_METRIC: &str = "jarvis.turn.ttft.duration_ms";
pub const TURN_TTFM_DURATION_METRIC: &str = "jarvis.turn.ttfm.duration_ms";
pub const TURN_NETWORK_PROXY_METRIC: &str = "jarvis.turn.network_proxy";
pub const TURN_MEMORY_METRIC: &str = "jarvis.turn.memory";
pub const TURN_TOOL_CALL_METRIC: &str = "jarvis.turn.tool.call";
pub const TURN_TOKEN_USAGE_METRIC: &str = "jarvis.turn.token_usage";
pub const TURN_UNIFIED_EXEC_RUNNING_PROCESSES_METRIC: &str =
    "jarvis.turn.unified_exec.running_processes";
pub const GUARDIAN_REVIEW_COUNT_METRIC: &str = "jarvis.guardian.review";
pub const GUARDIAN_REVIEW_DURATION_METRIC: &str = "jarvis.guardian.review.duration_ms";
pub const GUARDIAN_REVIEW_TTFT_DURATION_METRIC: &str = "jarvis.guardian.review.ttft.duration_ms";
pub const GUARDIAN_REVIEW_TOKEN_USAGE_METRIC: &str = "jarvis.guardian.review.token_usage";
pub const GOAL_CREATED_METRIC: &str = "jarvis.goal.created";
pub const GOAL_RESUMED_METRIC: &str = "jarvis.goal.resumed";
pub const GOAL_COMPLETED_METRIC: &str = "jarvis.goal.completed";
pub const GOAL_BUDGET_LIMITED_METRIC: &str = "jarvis.goal.budget_limited";
pub const GOAL_USAGE_LIMITED_METRIC: &str = "jarvis.goal.usage_limited";
pub const GOAL_BLOCKED_METRIC: &str = "jarvis.goal.blocked";
pub const GOAL_TOKEN_COUNT_METRIC: &str = "jarvis.goal.token_count";
pub const GOAL_DURATION_SECONDS_METRIC: &str = "jarvis.goal.duration_s";
pub const PLUGIN_INSTALL_ELICITATION_SENT_METRIC: &str = "jarvis.plugins.install_elicitation.sent";
pub const PLUGIN_INSTALL_SUGGESTION_METRIC: &str = "jarvis.plugins.install_suggestion";
pub const CURATED_PLUGINS_STARTUP_SYNC_METRIC: &str = "jarvis.plugins.startup_sync";
pub const CURATED_PLUGINS_STARTUP_SYNC_FINAL_METRIC: &str = "jarvis.plugins.startup_sync.final";
pub const HOOK_RUN_METRIC: &str = "jarvis.hooks.run";
pub const HOOK_RUN_DURATION_METRIC: &str = "jarvis.hooks.run.duration_ms";
/// Duration for coarse startup phases, tagged by low-cardinality phase and status.
pub const STARTUP_PHASE_DURATION_METRIC: &str = "jarvis.startup.phase.duration_ms";
/// Total runtime of a startup prewarm attempt until it completes, tagged by final status.
pub const STARTUP_PREWARM_DURATION_METRIC: &str = "jarvis.startup_prewarm.duration_ms";
/// Age of the startup prewarm attempt when the first real turn resolves it, tagged by outcome.
pub const STARTUP_PREWARM_AGE_AT_FIRST_TURN_METRIC: &str =
    "jarvis.startup_prewarm.age_at_first_turn_ms";
pub const THREAD_STARTED_METRIC: &str = "jarvis.thread.started";
pub const THREAD_SKILLS_ENABLED_TOTAL_METRIC: &str = "jarvis.thread.skills.enabled_total";
pub const THREAD_SKILLS_KEPT_TOTAL_METRIC: &str = "jarvis.thread.skills.kept_total";
pub const THREAD_SKILLS_DESCRIPTION_TRUNCATED_CHARS_METRIC: &str =
    "jarvis.thread.skills.description_truncated_chars";
pub const THREAD_SKILLS_TRUNCATED_METRIC: &str = "jarvis.thread.skills.truncated";
