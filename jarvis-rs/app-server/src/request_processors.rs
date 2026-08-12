use crate::bespoke_event_handling::apply_bespoke_event_handling;
use crate::command_exec::CommandExecManager;
use crate::command_exec::StartCommandExecParams;
use crate::config_manager::ConfigManager;
use crate::error_code::INPUT_TOO_LARGE_ERROR_CODE;
use crate::error_code::invalid_params;
use crate::models::supported_models;
use crate::outgoing_message::ConnectionId;
use crate::outgoing_message::ConnectionRequestId;
use crate::outgoing_message::OutgoingMessageSender;
use crate::outgoing_message::RequestContext;
use crate::outgoing_message::ThreadScopedOutgoingMessageSender;
use crate::skills_watcher::SkillsWatcher;
use crate::thread_status::ThreadWatchManager;
use crate::thread_status::resolve_thread_status;
use chrono::Duration as ChronoDuration;
use chrono::SecondsFormat;
use jarvis_analytics::AnalyticsEventsClient;
use jarvis_analytics::AnalyticsJsonRpcError;
use jarvis_analytics::InputError;
use jarvis_analytics::TurnSteerRequestError;
use jarvis_app_server_protocol::Account;
use jarvis_app_server_protocol::AccountLoginCompletedNotification;
use jarvis_app_server_protocol::AccountTokenUsageDailyBucket;
use jarvis_app_server_protocol::AccountTokenUsageSummary;
use jarvis_app_server_protocol::AccountUpdatedNotification;
use jarvis_app_server_protocol::AddCreditsNudgeCreditType;
use jarvis_app_server_protocol::AddCreditsNudgeEmailStatus;
use jarvis_app_server_protocol::AdditionalContextEntry;
use jarvis_app_server_protocol::AdditionalContextKind;
use jarvis_app_server_protocol::AppListUpdatedNotification;
use jarvis_app_server_protocol::AppSummary;
use jarvis_app_server_protocol::AppTemplateSummary;
use jarvis_app_server_protocol::AppTemplateUnavailableReason;
use jarvis_app_server_protocol::AppsInstalledParams;
use jarvis_app_server_protocol::AppsInstalledResponse;
use jarvis_app_server_protocol::AppsListParams;
use jarvis_app_server_protocol::AppsListResponse;
use jarvis_app_server_protocol::AppsReadParams;
use jarvis_app_server_protocol::AppsReadResponse;
use jarvis_app_server_protocol::AskForApproval;
use jarvis_app_server_protocol::AuthMode;
use jarvis_app_server_protocol::CancelLoginAccountParams;
use jarvis_app_server_protocol::CancelLoginAccountResponse;
use jarvis_app_server_protocol::CancelLoginAccountStatus;
use jarvis_app_server_protocol::ClientInfo;
use jarvis_app_server_protocol::ClientRequest;
use jarvis_app_server_protocol::ClientResponsePayload;
use jarvis_app_server_protocol::CollaborationModeListParams;
use jarvis_app_server_protocol::CollaborationModeListResponse;
use jarvis_app_server_protocol::CommandExecParams;
use jarvis_app_server_protocol::CommandExecResizeParams;
use jarvis_app_server_protocol::CommandExecTerminateParams;
use jarvis_app_server_protocol::CommandExecWriteParams;
use jarvis_app_server_protocol::ConfigWarningNotification;
use jarvis_app_server_protocol::ConsumeAccountRateLimitResetCreditOutcome;
use jarvis_app_server_protocol::ConsumeAccountRateLimitResetCreditParams;
use jarvis_app_server_protocol::ConsumeAccountRateLimitResetCreditResponse;
use jarvis_app_server_protocol::ConversationGitInfo;
use jarvis_app_server_protocol::ConversationSummary;
use jarvis_app_server_protocol::DeprecationNoticeNotification;
use jarvis_app_server_protocol::DynamicToolFunctionSpec;
use jarvis_app_server_protocol::DynamicToolNamespaceTool;
use jarvis_app_server_protocol::DynamicToolSpec;
use jarvis_app_server_protocol::EnvironmentAddParams;
use jarvis_app_server_protocol::EnvironmentAddResponse;
use jarvis_app_server_protocol::EnvironmentInfoParams;
use jarvis_app_server_protocol::EnvironmentInfoResponse;
use jarvis_app_server_protocol::EnvironmentShellInfo;
use jarvis_app_server_protocol::EnvironmentStatusKind;
use jarvis_app_server_protocol::EnvironmentStatusParams;
use jarvis_app_server_protocol::EnvironmentStatusResponse;
use jarvis_app_server_protocol::ExperimentalFeature as ApiExperimentalFeature;
use jarvis_app_server_protocol::ExperimentalFeatureListParams;
use jarvis_app_server_protocol::ExperimentalFeatureListResponse;
use jarvis_app_server_protocol::ExperimentalFeatureStage as ApiExperimentalFeatureStage;
use jarvis_app_server_protocol::FeedbackUploadParams;
use jarvis_app_server_protocol::FeedbackUploadResponse;
use jarvis_app_server_protocol::GetAccountParams;
use jarvis_app_server_protocol::GetAccountRateLimitsResponse;
use jarvis_app_server_protocol::GetAccountResponse;
use jarvis_app_server_protocol::GetAccountTokenUsageResponse;
use jarvis_app_server_protocol::GetAuthStatusParams;
use jarvis_app_server_protocol::GetAuthStatusResponse;
use jarvis_app_server_protocol::GetConversationSummaryParams;
use jarvis_app_server_protocol::GetConversationSummaryResponse;
use jarvis_app_server_protocol::GetWorkspaceMessagesResponse;
use jarvis_app_server_protocol::GitDiffToRemoteParams;
use jarvis_app_server_protocol::GitDiffToRemoteResponse;
use jarvis_app_server_protocol::GitInfo as ApiGitInfo;
use jarvis_app_server_protocol::HookMetadata;
use jarvis_app_server_protocol::HooksListParams;
use jarvis_app_server_protocol::HooksListResponse;
use jarvis_app_server_protocol::InitializeParams;
use jarvis_app_server_protocol::InitializeResponse;
use jarvis_app_server_protocol::InstalledApp;
use jarvis_app_server_protocol::JSONRPCErrorError;
use jarvis_app_server_protocol::JarvisErrorInfo;
use jarvis_app_server_protocol::ListMcpServerStatusParams;
use jarvis_app_server_protocol::ListMcpServerStatusResponse;
use jarvis_app_server_protocol::LoginAccountParams;
use jarvis_app_server_protocol::LoginAccountResponse;
use jarvis_app_server_protocol::LoginApiKeyParams;
use jarvis_app_server_protocol::LoginAppBrand;
use jarvis_app_server_protocol::LogoutAccountResponse;
use jarvis_app_server_protocol::MarketplaceAddParams;
use jarvis_app_server_protocol::MarketplaceAddResponse;
use jarvis_app_server_protocol::MarketplaceInterface;
use jarvis_app_server_protocol::MarketplaceRemoveParams;
use jarvis_app_server_protocol::MarketplaceRemoveResponse;
use jarvis_app_server_protocol::MarketplaceUpgradeErrorInfo;
use jarvis_app_server_protocol::MarketplaceUpgradeParams;
use jarvis_app_server_protocol::MarketplaceUpgradeResponse;
use jarvis_app_server_protocol::McpResourceReadParams;
use jarvis_app_server_protocol::McpResourceReadResponse;
use jarvis_app_server_protocol::McpServerOauthClientRegistration;
use jarvis_app_server_protocol::McpServerOauthLoginCompletedNotification;
use jarvis_app_server_protocol::McpServerOauthLoginParams;
use jarvis_app_server_protocol::McpServerOauthLoginResponse;
use jarvis_app_server_protocol::McpServerRefreshResponse;
use jarvis_app_server_protocol::McpServerStatus;
use jarvis_app_server_protocol::McpServerStatusDetail;
use jarvis_app_server_protocol::McpServerToolCallParams;
use jarvis_app_server_protocol::McpServerToolCallResponse;
use jarvis_app_server_protocol::MemoryResetResponse;
use jarvis_app_server_protocol::MockExperimentalMethodParams;
use jarvis_app_server_protocol::MockExperimentalMethodResponse;
use jarvis_app_server_protocol::ModelListParams;
use jarvis_app_server_protocol::ModelListResponse;
use jarvis_app_server_protocol::PermissionProfileListParams;
use jarvis_app_server_protocol::PermissionProfileListResponse;
use jarvis_app_server_protocol::PermissionProfileSummary;
use jarvis_app_server_protocol::PluginDetail;
use jarvis_app_server_protocol::PluginInstallParams;
use jarvis_app_server_protocol::PluginInstallResponse;
use jarvis_app_server_protocol::PluginInstalledParams;
use jarvis_app_server_protocol::PluginInstalledResponse;
use jarvis_app_server_protocol::PluginInterface;
use jarvis_app_server_protocol::PluginListMarketplaceKind;
use jarvis_app_server_protocol::PluginListParams;
use jarvis_app_server_protocol::PluginListResponse;
use jarvis_app_server_protocol::PluginMarketplaceEntry;
use jarvis_app_server_protocol::PluginReadParams;
use jarvis_app_server_protocol::PluginReadResponse;
use jarvis_app_server_protocol::PluginShareCheckoutParams;
use jarvis_app_server_protocol::PluginShareCheckoutResponse;
use jarvis_app_server_protocol::PluginShareContext;
use jarvis_app_server_protocol::PluginShareDeleteParams;
use jarvis_app_server_protocol::PluginShareDeleteResponse;
use jarvis_app_server_protocol::PluginShareDiscoverability;
use jarvis_app_server_protocol::PluginShareListItem;
use jarvis_app_server_protocol::PluginShareListParams;
use jarvis_app_server_protocol::PluginShareListResponse;
use jarvis_app_server_protocol::PluginSharePrincipal;
use jarvis_app_server_protocol::PluginSharePrincipalType;
use jarvis_app_server_protocol::PluginShareSaveParams;
use jarvis_app_server_protocol::PluginShareSaveResponse;
use jarvis_app_server_protocol::PluginShareTarget;
use jarvis_app_server_protocol::PluginShareUpdateDiscoverability;
use jarvis_app_server_protocol::PluginShareUpdateTargetsParams;
use jarvis_app_server_protocol::PluginShareUpdateTargetsResponse;
use jarvis_app_server_protocol::PluginSkillReadParams;
use jarvis_app_server_protocol::PluginSkillReadResponse;
use jarvis_app_server_protocol::PluginSource;
use jarvis_app_server_protocol::PluginSummary;
use jarvis_app_server_protocol::PluginUninstallParams;
use jarvis_app_server_protocol::PluginUninstallResponse;
use jarvis_app_server_protocol::RateLimitResetCredit;
use jarvis_app_server_protocol::RateLimitResetCreditStatus;
use jarvis_app_server_protocol::RateLimitResetCreditsSummary;
use jarvis_app_server_protocol::RateLimitResetType;
use jarvis_app_server_protocol::RequestId;
use jarvis_app_server_protocol::ReviewDelivery as ApiReviewDelivery;
use jarvis_app_server_protocol::ReviewStartParams;
use jarvis_app_server_protocol::ReviewStartResponse;
use jarvis_app_server_protocol::ReviewTarget as ApiReviewTarget;
use jarvis_app_server_protocol::SandboxMode;
use jarvis_app_server_protocol::SendAddCreditsNudgeEmailParams;
use jarvis_app_server_protocol::SendAddCreditsNudgeEmailResponse;
use jarvis_app_server_protocol::ServerNotification;
use jarvis_app_server_protocol::ServerRequestResolvedNotification;
use jarvis_app_server_protocol::SkillSummary;
use jarvis_app_server_protocol::SkillsConfigWriteParams;
use jarvis_app_server_protocol::SkillsConfigWriteResponse;
use jarvis_app_server_protocol::SkillsExtraRootsSetParams;
use jarvis_app_server_protocol::SkillsExtraRootsSetResponse;
use jarvis_app_server_protocol::SkillsListParams;
use jarvis_app_server_protocol::SkillsListResponse;
use jarvis_app_server_protocol::SortDirection;
use jarvis_app_server_protocol::Thread;
use jarvis_app_server_protocol::ThreadApproveGuardianDeniedActionParams;
use jarvis_app_server_protocol::ThreadApproveGuardianDeniedActionResponse;
use jarvis_app_server_protocol::ThreadArchiveParams;
use jarvis_app_server_protocol::ThreadArchiveResponse;
use jarvis_app_server_protocol::ThreadArchivedNotification;
use jarvis_app_server_protocol::ThreadBackgroundTerminal;
use jarvis_app_server_protocol::ThreadBackgroundTerminalsCleanParams;
use jarvis_app_server_protocol::ThreadBackgroundTerminalsCleanResponse;
use jarvis_app_server_protocol::ThreadBackgroundTerminalsListParams;
use jarvis_app_server_protocol::ThreadBackgroundTerminalsListResponse;
use jarvis_app_server_protocol::ThreadBackgroundTerminalsTerminateParams;
use jarvis_app_server_protocol::ThreadBackgroundTerminalsTerminateResponse;
use jarvis_app_server_protocol::ThreadClosedNotification;
use jarvis_app_server_protocol::ThreadCompactStartParams;
use jarvis_app_server_protocol::ThreadCompactStartResponse;
use jarvis_app_server_protocol::ThreadDecrementElicitationParams;
use jarvis_app_server_protocol::ThreadDecrementElicitationResponse;
use jarvis_app_server_protocol::ThreadDeleteParams;
use jarvis_app_server_protocol::ThreadDeleteResponse;
use jarvis_app_server_protocol::ThreadDeletedNotification;
use jarvis_app_server_protocol::ThreadForkParams;
use jarvis_app_server_protocol::ThreadForkResponse;
use jarvis_app_server_protocol::ThreadGoal;
use jarvis_app_server_protocol::ThreadGoalClearParams;
use jarvis_app_server_protocol::ThreadGoalClearResponse;
use jarvis_app_server_protocol::ThreadGoalClearedNotification;
use jarvis_app_server_protocol::ThreadGoalGetParams;
use jarvis_app_server_protocol::ThreadGoalGetResponse;
use jarvis_app_server_protocol::ThreadGoalSetParams;
use jarvis_app_server_protocol::ThreadGoalSetResponse;
use jarvis_app_server_protocol::ThreadGoalStatus;
use jarvis_app_server_protocol::ThreadGoalUpdatedNotification;
use jarvis_app_server_protocol::ThreadHistoryBuilder;
#[cfg(test)]
use jarvis_app_server_protocol::ThreadHistoryMode;
use jarvis_app_server_protocol::ThreadIncrementElicitationParams;
use jarvis_app_server_protocol::ThreadIncrementElicitationResponse;
use jarvis_app_server_protocol::ThreadInjectItemsParams;
use jarvis_app_server_protocol::ThreadInjectItemsResponse;
use jarvis_app_server_protocol::ThreadItem;
use jarvis_app_server_protocol::ThreadItemEntry;
use jarvis_app_server_protocol::ThreadItemsListParams;
use jarvis_app_server_protocol::ThreadItemsListResponse;
use jarvis_app_server_protocol::ThreadListCwdFilter;
use jarvis_app_server_protocol::ThreadListParams;
use jarvis_app_server_protocol::ThreadListResponse;
use jarvis_app_server_protocol::ThreadLoadedListParams;
use jarvis_app_server_protocol::ThreadLoadedListResponse;
use jarvis_app_server_protocol::ThreadMemoryModeSetParams;
use jarvis_app_server_protocol::ThreadMemoryModeSetResponse;
use jarvis_app_server_protocol::ThreadMetadataGitInfoUpdateParams;
use jarvis_app_server_protocol::ThreadMetadataUpdateParams;
use jarvis_app_server_protocol::ThreadMetadataUpdateResponse;
use jarvis_app_server_protocol::ThreadNameUpdatedNotification;
use jarvis_app_server_protocol::ThreadReadParams;
use jarvis_app_server_protocol::ThreadReadResponse;
use jarvis_app_server_protocol::ThreadRealtimeAppendAudioParams;
use jarvis_app_server_protocol::ThreadRealtimeAppendAudioResponse;
use jarvis_app_server_protocol::ThreadRealtimeAppendSpeechParams;
use jarvis_app_server_protocol::ThreadRealtimeAppendSpeechResponse;
use jarvis_app_server_protocol::ThreadRealtimeAppendTextParams;
use jarvis_app_server_protocol::ThreadRealtimeAppendTextResponse;
use jarvis_app_server_protocol::ThreadRealtimeListVoicesResponse;
use jarvis_app_server_protocol::ThreadRealtimeStartParams;
use jarvis_app_server_protocol::ThreadRealtimeStartResponse;
use jarvis_app_server_protocol::ThreadRealtimeStartTransport;
use jarvis_app_server_protocol::ThreadRealtimeStopParams;
use jarvis_app_server_protocol::ThreadRealtimeStopResponse;
use jarvis_app_server_protocol::ThreadResumeInitialTurnsPageParams;
use jarvis_app_server_protocol::ThreadResumeParams;
use jarvis_app_server_protocol::ThreadResumeResponse;
use jarvis_app_server_protocol::ThreadRollbackParams;
use jarvis_app_server_protocol::ThreadSearchOccurrence;
use jarvis_app_server_protocol::ThreadSearchOccurrencesParams;
use jarvis_app_server_protocol::ThreadSearchOccurrencesResponse;
use jarvis_app_server_protocol::ThreadSearchParams;
use jarvis_app_server_protocol::ThreadSearchResponse;
use jarvis_app_server_protocol::ThreadSearchResult;
use jarvis_app_server_protocol::ThreadSearchSortKey;
use jarvis_app_server_protocol::ThreadSearchTextRange;
use jarvis_app_server_protocol::ThreadSetNameParams;
use jarvis_app_server_protocol::ThreadSetNameResponse;
use jarvis_app_server_protocol::ThreadSettings;
use jarvis_app_server_protocol::ThreadSettingsUpdateParams;
use jarvis_app_server_protocol::ThreadSettingsUpdateResponse;
use jarvis_app_server_protocol::ThreadShellCommandParams;
use jarvis_app_server_protocol::ThreadShellCommandResponse;
use jarvis_app_server_protocol::ThreadSortKey;
use jarvis_app_server_protocol::ThreadSourceKind;
use jarvis_app_server_protocol::ThreadStartParams;
use jarvis_app_server_protocol::ThreadStartResponse;
use jarvis_app_server_protocol::ThreadStartedNotification;
use jarvis_app_server_protocol::ThreadStatus;
use jarvis_app_server_protocol::ThreadTurnsListParams;
use jarvis_app_server_protocol::ThreadTurnsListResponse;
use jarvis_app_server_protocol::ThreadUnarchiveParams;
use jarvis_app_server_protocol::ThreadUnarchiveResponse;
use jarvis_app_server_protocol::ThreadUnarchivedNotification;
use jarvis_app_server_protocol::ThreadUnsubscribeParams;
use jarvis_app_server_protocol::ThreadUnsubscribeResponse;
use jarvis_app_server_protocol::ThreadUnsubscribeStatus;
use jarvis_app_server_protocol::Turn;
use jarvis_app_server_protocol::TurnEnvironmentParams;
use jarvis_app_server_protocol::TurnError;
use jarvis_app_server_protocol::TurnInterruptParams;
use jarvis_app_server_protocol::TurnInterruptResponse;
use jarvis_app_server_protocol::TurnItemsView;
use jarvis_app_server_protocol::TurnStartParams;
use jarvis_app_server_protocol::TurnStartResponse;
use jarvis_app_server_protocol::TurnStatus;
use jarvis_app_server_protocol::TurnSteerParams;
use jarvis_app_server_protocol::TurnSteerResponse;
use jarvis_app_server_protocol::UserInput as V2UserInput;
use jarvis_app_server_protocol::WindowsSandboxReadiness;
use jarvis_app_server_protocol::WindowsSandboxReadinessResponse;
use jarvis_app_server_protocol::WindowsSandboxSetupCompletedNotification;
use jarvis_app_server_protocol::WindowsSandboxSetupMode;
use jarvis_app_server_protocol::WindowsSandboxSetupStartParams;
use jarvis_app_server_protocol::WindowsSandboxSetupStartResponse;
use jarvis_app_server_protocol::WorkspaceMessage;
use jarvis_app_server_protocol::WorkspaceMessageType;
use jarvis_arg0::Arg0DispatchPaths;
use jarvis_backend_client::AddCreditsNudgeCreditType as BackendAddCreditsNudgeCreditType;
use jarvis_backend_client::Client as BackendClient;
use jarvis_backend_client::ConsumeRateLimitResetCreditCode as BackendConsumeRateLimitResetCreditCode;
use jarvis_backend_client::JarvisWorkspaceMessage as BackendWorkspaceMessage;
use jarvis_backend_client::JarvisWorkspaceMessageType as BackendWorkspaceMessageType;
use jarvis_backend_client::JarvisWorkspaceMessagesResponse as BackendWorkspaceMessagesResponse;
use jarvis_backend_client::RateLimitResetCreditDetails as BackendRateLimitResetCreditDetails;
use jarvis_backend_client::RateLimitResetCreditsDetails as BackendRateLimitResetCreditsDetails;
use jarvis_backend_client::RequestError as BackendRequestError;
use jarvis_backend_client::TokenUsageProfile;
use jarvis_chatgpt::connectors;
use jarvis_chatgpt::workspace_settings;
use jarvis_config::CloudConfigBundleLoadError;
use jarvis_config::CloudConfigBundleLoadErrorCode;
use jarvis_config::ConfigLayerStack;
use jarvis_config::loader::project_trust_key;
use jarvis_config::types::McpServerTransportConfig;
use jarvis_connectors::AppInfo;
use jarvis_core::ForkSnapshot;
use jarvis_core::JarvisThread;
use jarvis_core::JarvisThreadSettingsOverrides;
use jarvis_core::McpManager;
use jarvis_core::NewThread;
#[cfg(test)]
use jarvis_core::SessionMeta;
use jarvis_core::StartThreadOptions;
use jarvis_core::SteerInputError;
use jarvis_core::ThreadConfigSnapshot;
use jarvis_core::ThreadManager;
use jarvis_core::config::Config;
use jarvis_core::config::ConfigOverrides;
use jarvis_core::config::NetworkProxyAuditMetadata;
use jarvis_core::config::edit::ConfigEdit;
use jarvis_core::config::edit::ConfigEditsBuilder;
use jarvis_core::connectors::AccessibleConnectorsStatus;
use jarvis_core::exec::ExecCapturePolicy;
use jarvis_core::exec::ExecExpiration;
use jarvis_core::exec::ExecParams;
use jarvis_core::exec_env::create_env;
use jarvis_core::path_utils;
#[cfg(test)]
use jarvis_core::read_head_for_summary;
use jarvis_core::sandboxing::SandboxPermissions;
use jarvis_core::truncate_rollout_after_turn_id;
use jarvis_core::truncate_rollout_before_turn_id;
use jarvis_core::windows_sandbox::WindowsSandboxLevelExt;
use jarvis_core::windows_sandbox::WindowsSandboxSetupMode as CoreWindowsSandboxSetupMode;
use jarvis_core::windows_sandbox::WindowsSandboxSetupRequest;
use jarvis_core::windows_sandbox::sandbox_setup_is_complete;
use jarvis_core_plugins::PluginInstallError as CorePluginInstallError;
use jarvis_core_plugins::PluginInstallRequest;
use jarvis_core_plugins::PluginReadRequest;
use jarvis_core_plugins::PluginUninstallError as CorePluginUninstallError;
use jarvis_core_plugins::PluginsManager;
use jarvis_core_plugins::loader::load_plugin_apps;
use jarvis_core_plugins::manifest::PluginManifestInterface;
use jarvis_core_plugins::marketplace::MarketplaceError;
use jarvis_core_plugins::marketplace::MarketplacePluginSource;
use jarvis_core_plugins::marketplace_add::MarketplaceAddError;
use jarvis_core_plugins::marketplace_add::MarketplaceAddRequest;
use jarvis_core_plugins::marketplace_add::add_marketplace as add_marketplace_to_jarvis_home;
use jarvis_core_plugins::marketplace_remove::MarketplaceRemoveError;
use jarvis_core_plugins::marketplace_remove::MarketplaceRemoveRequest as CoreMarketplaceRemoveRequest;
use jarvis_core_plugins::marketplace_remove::remove_marketplace;
use jarvis_core_plugins::remote::RemoteMarketplace;
use jarvis_core_plugins::remote::RemoteMarketplaceSource;
use jarvis_core_plugins::remote::RemotePluginCatalogError;
use jarvis_core_plugins::remote::RemotePluginDetail as RemoteCatalogPluginDetail;
use jarvis_core_plugins::remote::RemotePluginServiceConfig;
use jarvis_core_plugins::remote::RemotePluginShareContext as RemoteCatalogPluginShareContext;
use jarvis_core_plugins::remote::RemotePluginShareSummary as RemoteCatalogPluginShareSummary;
use jarvis_core_plugins::remote::RemotePluginSummary as RemoteCatalogPluginSummary;
use jarvis_exec_server::EnvironmentManager;
use jarvis_exec_server::EnvironmentObservedStatus;
use jarvis_exec_server::LOCAL_ENVIRONMENT_ID;
use jarvis_exec_server::LOCAL_FS;
use jarvis_features::FEATURES;
use jarvis_features::Feature;
use jarvis_features::Stage;
use jarvis_feedback::FeedbackAttachmentPath;
use jarvis_feedback::FeedbackUploadOptions;
use jarvis_feedback::JarvisFeedback;
use jarvis_git_utils::git_diff_to_remote;
use jarvis_git_utils::resolve_root_git_project_for_trust;
use jarvis_login::AuthManager;
use jarvis_login::JARVIS_OPEN_APP_URL;
use jarvis_login::JarvisAuth;
use jarvis_login::LoginSuccessPage;
use jarvis_login::LoginSuccessPageBrand;
use jarvis_login::ServerOptions as LoginServerOptions;
use jarvis_login::ShutdownHandle;
use jarvis_login::complete_device_code_login;
use jarvis_login::login_with_api_key;
use jarvis_login::login_with_bedrock_api_key;
use jarvis_login::oauth_client_id;
use jarvis_login::request_device_code;
use jarvis_login::run_login_server;
use jarvis_mcp::McpRuntimeContext;
use jarvis_mcp::McpServerStatusSnapshot;
use jarvis_mcp::McpSnapshotDetail;
use jarvis_mcp::collect_mcp_server_status_snapshot_with_detail;
use jarvis_mcp::discover_supported_scopes;
use jarvis_mcp::read_mcp_resource as read_mcp_resource_without_thread;
use jarvis_mcp::resolve_oauth_scopes;
use jarvis_memories_write::clear_memory_roots_contents;
use jarvis_model_provider::create_model_provider;
use jarvis_models_manager::collaboration_mode_presets::builtin_collaboration_mode_presets;
use jarvis_protocol::ThreadId;
use jarvis_protocol::config_types::CollaborationMode;
use jarvis_protocol::config_types::ForcedLoginMethod;
use jarvis_protocol::config_types::Personality;
use jarvis_protocol::config_types::ReasoningSummary;
use jarvis_protocol::config_types::TrustLevel;
use jarvis_protocol::config_types::WindowsSandboxLevel;
use jarvis_protocol::error::JarvisErr;
use jarvis_protocol::error::Result as JarvisResult;
#[cfg(test)]
use jarvis_protocol::items::TurnItem;
use jarvis_protocol::models::ResponseItem;
use jarvis_protocol::openai_models::ReasoningEffort;
#[cfg(test)]
use jarvis_protocol::permissions::FileSystemSandboxPolicy;
use jarvis_protocol::protocol::AgentStatus;
use jarvis_protocol::protocol::ConversationAudioParams;
use jarvis_protocol::protocol::ConversationSpeechParams;
use jarvis_protocol::protocol::ConversationStartParams;
use jarvis_protocol::protocol::ConversationStartTransport;
use jarvis_protocol::protocol::ConversationTextParams;
use jarvis_protocol::protocol::EventMsg;
#[cfg(test)]
use jarvis_protocol::protocol::GitInfo as CoreGitInfo;
use jarvis_protocol::protocol::McpAuthStatus as CoreMcpAuthStatus;
use jarvis_protocol::protocol::Op;
use jarvis_protocol::protocol::RealtimeVoicesList;
use jarvis_protocol::protocol::ReviewDelivery as CoreReviewDelivery;
use jarvis_protocol::protocol::ReviewRequest;
use jarvis_protocol::protocol::ReviewTarget as CoreReviewTarget;
use jarvis_protocol::protocol::SessionConfiguredEvent;
#[cfg(test)]
use jarvis_protocol::protocol::SessionMetaLine;
use jarvis_protocol::protocol::TurnEnvironmentSelection;
use jarvis_protocol::protocol::TurnEnvironmentSelections;
use jarvis_protocol::protocol::W3cTraceContext;
use jarvis_protocol::protocol::strip_user_message_prefix;
use jarvis_protocol::user_input::MAX_USER_INPUT_TEXT_CHARS;
use jarvis_protocol::user_input::UserInput as CoreInputItem;
use jarvis_rmcp_client::McpOAuthClientRegistration;
use jarvis_rmcp_client::StreamableHttpRedirectMode;
use jarvis_rmcp_client::perform_oauth_login_return_url;
use jarvis_rollout::InitialHistory;
use jarvis_rollout::ResumedHistory;
use jarvis_rollout::RolloutItem;
use jarvis_rollout::is_persisted_rollout_item;
use jarvis_rollout::state_db::StateDbHandle;
use jarvis_rollout::state_db::reconcile_rollout;
use jarvis_state::ThreadMetadata;
use jarvis_state::log_db::LogDbLayer;
use jarvis_thread_store::ArchiveThreadParams as StoreArchiveThreadParams;
use jarvis_thread_store::ArchiveThreadsParams as StoreArchiveThreadsParams;
use jarvis_thread_store::DeleteThreadsParams as StoreDeleteThreadsParams;
use jarvis_thread_store::GitInfoPatch as StoreGitInfoPatch;
use jarvis_thread_store::ItemSortKey as StoreItemSortKey;
use jarvis_thread_store::ListItemsParams as StoreListItemsParams;
use jarvis_thread_store::ListThreadsParams as StoreListThreadsParams;
use jarvis_thread_store::ListTurnsParams as StoreListTurnsParams;
use jarvis_thread_store::LoadThreadHistoryParams as StoreLoadThreadHistoryParams;
use jarvis_thread_store::LocalThreadStore;
use jarvis_thread_store::ReadThreadByRolloutPathParams as StoreReadThreadByRolloutPathParams;
use jarvis_thread_store::ReadThreadParams as StoreReadThreadParams;
use jarvis_thread_store::SearchThreadOccurrencesParams as StoreSearchThreadOccurrencesParams;
use jarvis_thread_store::SearchThreadsParams as StoreSearchThreadsParams;
use jarvis_thread_store::SortDirection as StoreSortDirection;
use jarvis_thread_store::StoredThread;
use jarvis_thread_store::StoredTurn;
use jarvis_thread_store::StoredTurnItemsView;
use jarvis_thread_store::StoredTurnStatus;
use jarvis_thread_store::ThreadMetadataPatch as StoreThreadMetadataPatch;
use jarvis_thread_store::ThreadRelationFilter as StoreThreadRelationFilter;
use jarvis_thread_store::ThreadSortKey as StoreThreadSortKey;
use jarvis_thread_store::ThreadStore;
use jarvis_thread_store::ThreadStoreError;
use jarvis_utils_absolute_path::AbsolutePathBuf;
use jarvis_utils_pty::DEFAULT_OUTPUT_BYTES_CAP;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::io::Error as IoError;
use std::path::Path;
use std::path::PathBuf;
use std::result::Result;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;
use tokio::sync::Mutex;
use tokio::sync::Semaphore;
use tokio::sync::SemaphorePermit;
use tokio::sync::broadcast;
use tokio::sync::oneshot;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;
use tokio_util::sync::DropGuard;
use tokio_util::task::TaskTracker;
use toml::Value as TomlValue;
use tracing::Instrument;
use tracing::error;
use tracing::info;
use tracing::warn;
use uuid::Uuid;

#[cfg(test)]
use jarvis_app_server_protocol::ServerRequest;

mod account_processor;
mod apps_processor;
mod bedrock_auth;
mod catalog_processor;
mod command_exec_processor;
mod config_processor;
mod diagnostics;
mod environment_processor;
mod feedback_doctor_report;
mod feedback_processor;
mod fs_processor;
mod git_processor;
mod initialize_processor;
mod marketplace_processor;
mod mcp_processor;
mod plugins;
mod process_exec_processor;
mod remote_control_processor;
mod search;
mod thread_enrichment;
mod thread_fork_goal;
mod thread_processor;
mod thread_sections;
mod token_usage_replay;
mod turn_processor;
mod windows_sandbox_processor;

pub(crate) use account_processor::AccountRequestProcessor;
pub(crate) use apps_processor::AppsRequestProcessor;
pub(crate) use catalog_processor::CatalogRequestProcessor;
pub(crate) use command_exec_processor::CommandExecRequestProcessor;
pub(crate) use config_processor::ConfigRequestProcessor;
pub(crate) use diagnostics::read_server_diagnostics;
pub(crate) use environment_processor::EnvironmentRequestProcessor;
pub(crate) use feedback_processor::FeedbackRequestProcessor;
pub(crate) use fs_processor::FsRequestProcessor;
pub(crate) use git_processor::GitRequestProcessor;
pub(crate) use initialize_processor::InitializeRequestProcessor;
pub(crate) use marketplace_processor::MarketplaceRequestProcessor;
pub(crate) use mcp_processor::McpRequestProcessor;
pub(crate) use plugins::PluginRequestProcessor;
pub(crate) use process_exec_processor::ProcessExecRequestProcessor;
pub(crate) use remote_control_processor::RemoteControlRequestProcessor;
pub(crate) use search::SearchRequestProcessor;
pub(crate) use thread_goal_processor::ThreadGoalRequestProcessor;
pub(crate) use thread_processor::ThreadRequestProcessor;
pub(crate) use turn_processor::TurnRequestProcessor;
pub(crate) use windows_sandbox_processor::WindowsSandboxRequestProcessor;

use crate::error_code::internal_error;
use crate::error_code::invalid_request;
use crate::filters::compute_source_filters;
use crate::filters::source_kind_matches;
use crate::thread_state::ConnectionCapabilities;
use crate::thread_state::ThreadListenerCommand;
use crate::thread_state::ThreadState;
use crate::thread_state::ThreadStateManager;
use token_usage_replay::restored_token_usage_turn_id;
use token_usage_replay::send_thread_token_usage_update_to_connection;

fn resolve_request_cwd(cwd: Option<PathBuf>) -> Result<Option<AbsolutePathBuf>, JSONRPCErrorError> {
    cwd.map(|cwd| {
        AbsolutePathBuf::relative_to_current_dir(path_utils::normalize_for_native_workdir(cwd))
            .map_err(|err| invalid_request(format!("invalid cwd: {err}")))
    })
    .transpose()
}

fn resolve_turn_environment_selections(
    thread_manager: &ThreadManager,
    environments: Option<Vec<TurnEnvironmentParams>>,
) -> Result<Option<Vec<TurnEnvironmentSelection>>, JSONRPCErrorError> {
    let Some(environments) = environments else {
        return Ok(None);
    };
    let mut selections = Vec::with_capacity(environments.len());
    for environment in environments {
        let environment_id = environment.environment_id;
        let cwd = environment
            .cwd
            .to_inferred_path_uri()
            .ok_or_else(|| {
                invalid_request(format!(
                    "invalid cwd for environment `{environment_id}`: path `{}` does not use absolute POSIX or Windows path syntax",
                    environment.cwd
                ))
            })?;
        let workspace_roots = environment
            .runtime_workspace_roots
            .map(|roots| {
                let mut resolved_roots = Vec::new();
                for root in roots {
                    let root = root.to_inferred_path_uri().ok_or_else(|| {
                        invalid_request(format!(
                            "invalid runtime workspace root for environment `{environment_id}`: path `{root}` does not use absolute POSIX or Windows path syntax"
                        ))
                    })?;
                    if !resolved_roots.contains(&root) {
                        resolved_roots.push(root);
                    }
                }
                Ok::<_, JSONRPCErrorError>(resolved_roots)
            })
            .transpose()?
            .unwrap_or_else(|| vec![cwd.clone()]);
        selections.push(TurnEnvironmentSelection {
            environment_id,
            cwd,
            workspace_roots,
        });
    }
    thread_manager
        .validate_environment_selections(&selections)
        .map_err(environment_selection_error)?;
    Ok(Some(selections))
}

fn resolve_runtime_workspace_roots(workspace_roots: Vec<AbsolutePathBuf>) -> Vec<AbsolutePathBuf> {
    let mut resolved_roots = Vec::new();
    for root in workspace_roots {
        if !resolved_roots.iter().any(|existing| existing == &root) {
            resolved_roots.push(root);
        }
    }
    resolved_roots
}

mod config_errors;
mod request_errors;
mod thread_delete;
mod thread_goal_processor;
mod thread_lifecycle;
mod thread_resume_redaction;
mod thread_summary;

use self::config_errors::*;
use self::request_errors::*;
use self::thread_goal_processor::api_thread_goal_from_state;
use self::thread_lifecycle::*;
use self::thread_resume_redaction::*;
use self::thread_summary::*;

pub(crate) use self::thread_lifecycle::populate_thread_turns_from_history;
pub(crate) use self::thread_processor::thread_from_stored_thread;
#[cfg(test)]
pub(crate) use self::thread_summary::read_summary_from_rollout;
#[cfg(test)]
pub(crate) use self::thread_summary::summary_to_thread;
pub(crate) use self::thread_summary::thread_settings_from_config_snapshot;
pub(crate) use self::thread_summary::thread_settings_from_core_snapshot;

pub(crate) fn build_legacy_api_turns_from_rollout_items(items: &[RolloutItem]) -> Vec<Turn> {
    let mut builder = ThreadHistoryBuilder::new();
    for item in items {
        if is_persisted_rollout_item(item, jarvis_protocol::protocol::ThreadHistoryMode::Legacy) {
            builder.handle_rollout_item(item);
        }
    }
    builder.finish()
}
