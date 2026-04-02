use crate::{
    global_state::GlobalState,
    protocol::{ServerCapabilities, ServerMessage},
};

pub fn handle_initialize(state: &mut GlobalState) -> ServerCapabilities {
    state.initialize()
}

pub fn handle_did_open(state: &mut GlobalState, uri: String, text: String) -> ServerMessage {
    let diagnostics = state.did_open(uri.clone(), text);
    ServerMessage::PublishDiagnostics { uri, diagnostics }
}

pub fn handle_did_change(state: &mut GlobalState, uri: String, text: String) -> ServerMessage {
    let diagnostics = state.did_change(uri.clone(), text);
    ServerMessage::PublishDiagnostics { uri, diagnostics }
}
