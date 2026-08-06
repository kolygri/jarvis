use crate::config::Config;
pub use jarvis_rollout::ARCHIVED_SESSIONS_SUBDIR;
pub use jarvis_rollout::Cursor;
pub use jarvis_rollout::INTERACTIVE_SESSION_SOURCES;
pub use jarvis_rollout::RolloutRecorder;
pub use jarvis_rollout::RolloutRecorderParams;
pub use jarvis_rollout::SESSIONS_SUBDIR;
pub use jarvis_rollout::SessionMeta;
pub use jarvis_rollout::SortDirection;
pub use jarvis_rollout::ThreadItem;
pub use jarvis_rollout::ThreadSortKey;
pub use jarvis_rollout::ThreadsPage;
pub use jarvis_rollout::append_thread_name;
pub use jarvis_rollout::find_archived_thread_path_by_id_str;
#[deprecated(note = "use find_thread_path_by_id_str")]
pub use jarvis_rollout::find_conversation_path_by_id_str;
pub use jarvis_rollout::find_thread_meta_by_name_str;
pub use jarvis_rollout::find_thread_name_by_id;
pub use jarvis_rollout::find_thread_names_by_ids;
pub use jarvis_rollout::find_thread_path_by_id_str;
pub use jarvis_rollout::parse_cursor;
pub use jarvis_rollout::read_head_for_summary;
pub use jarvis_rollout::read_session_meta_line;
pub use jarvis_rollout::rollout_date_parts;

impl jarvis_rollout::RolloutConfigView for Config {
    fn jarvis_home(&self) -> &std::path::Path {
        self.jarvis_home.as_path()
    }

    fn sqlite_config(&self) -> &jarvis_state::SqliteConfig {
        self.sqlite_config()
    }

    fn cwd(&self) -> &std::path::Path {
        self.cwd.as_path()
    }

    fn model_provider_id(&self) -> &str {
        self.model_provider_id.as_str()
    }

    fn generate_memories(&self) -> bool {
        self.memories.generate_memories
    }
}

pub(crate) mod list {
    pub use jarvis_rollout::find_thread_path_by_id_str;
}

#[cfg(test)]
pub(crate) mod recorder {
    pub use jarvis_rollout::RolloutRecorder;
}

pub(crate) use crate::session_rollout_init_error::map_session_init_error;

pub(crate) mod truncation {
    pub(crate) use crate::thread_rollout_truncation::*;
}
