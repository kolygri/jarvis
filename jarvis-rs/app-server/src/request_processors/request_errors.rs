use super::*;
use jarvis_protocol::error::JarvisErrorDetails;

pub(super) fn environment_selection_error(err: JarvisErr) -> JSONRPCErrorError {
    match err.details() {
        JarvisErrorDetails::InvalidRequest(message) => invalid_request(message.clone()),
        _ => internal_error(format!("failed to validate environment selections: {err}")),
    }
}
