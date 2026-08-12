use std::collections::HashSet;

use jarvis_exec_server::MAX_SELECTED_CAPABILITY_ROOTS;
use jarvis_exec_server::SelectedCapabilityRootsStatus;
use jarvis_protocol::capabilities::CapabilityRootLocation;
use jarvis_protocol::error::JarvisErr;
use jarvis_protocol::error::Result as JarvisResult;
use jarvis_protocol::protocol::TurnEnvironmentSelection;

use crate::environment_config::EnvironmentConfig;
use crate::session::session::Session;

impl Session {
    pub(crate) async fn environment_ready(
        &self,
        selection: &TurnEnvironmentSelection,
        config: EnvironmentConfig,
    ) -> JarvisResult<()> {
        if config.selected_capability_roots.len() > MAX_SELECTED_CAPABILITY_ROOTS {
            return Err(JarvisErr::InvalidRequest(format!(
                "environment readiness contains more than {MAX_SELECTED_CAPABILITY_ROOTS} selected capability roots"
            )));
        }

        let mut root_ids = HashSet::with_capacity(config.selected_capability_roots.len());
        for root in &config.selected_capability_roots {
            let CapabilityRootLocation::Environment { environment_id, .. } = &root.location;
            if root.id.trim().is_empty()
                || environment_id != &selection.environment_id
                || !root_ids.insert(root.id.as_str())
            {
                return Err(JarvisErr::InvalidRequest(format!(
                    "selected capability roots must have unique non-empty IDs and belong to environment `{}`",
                    selection.environment_id
                )));
            }
        }

        // grab session lock so installation can't race w/ thread settings updates
        let _state = self.state.lock().await;
        self.services
            .turn_environments
            .environment_ready(selection, config)?;
        // mark mcp runtime for refresh because available capabilities could've changed
        self.mark_mcp_runtime_dirty();
        Ok(())
    }

    /// Combines this session's persisted roots with ready environment attachments.
    pub(crate) fn inspect_selected_capability_roots(&self) -> SelectedCapabilityRootsStatus {
        self.services
            .turn_environments
            .inspect_selected_capability_roots(&self.services.selected_capability_roots)
    }
}
