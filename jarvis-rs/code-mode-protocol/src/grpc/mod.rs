#[cfg(jarvis_bazel)]
pub use code_mode_proto::jarvis::code_mode::v1::*;

#[cfg(not(jarvis_bazel))]
tonic::include_proto!("jarvis.code_mode.v1");

pub const MAX_IDENTIFIER_BYTES: usize = 256;
pub const MAX_TOOL_ERROR_BYTES: usize = 64 * 1_024;
