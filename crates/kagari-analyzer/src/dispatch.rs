use crate::{
    global_state::GlobalState,
    handlers,
    protocol::{ClientMessage, ServerMessage},
};

pub fn dispatch_message(state: &mut GlobalState, message: ClientMessage) -> ServerMessage {
    match message {
        ClientMessage::Initialize => ServerMessage::Initialized(handlers::handle_initialize(state)),
        ClientMessage::DidOpenTextDocument { uri, text } => {
            handlers::handle_did_open(state, uri, text)
        }
        ClientMessage::DidChangeTextDocument { uri, text } => {
            handlers::handle_did_change(state, uri, text)
        }
        ClientMessage::Shutdown => ServerMessage::Shutdown,
    }
}
