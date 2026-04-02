use crate::{
    config::Config,
    dispatch::dispatch_message,
    global_state::GlobalState,
    protocol::{ClientMessage, ServerMessage},
};

pub fn run_server() -> Result<(), String> {
    let mut state = GlobalState::new(Config::default());

    let _ = dispatch_message(&mut state, ClientMessage::Initialize);

    match dispatch_message(
        &mut state,
        ClientMessage::DidOpenTextDocument {
            uri: "memory://bootstrap.kgr".to_string(),
            text: String::new(),
        },
    ) {
        ServerMessage::PublishDiagnostics { diagnostics, .. } => {
            println!(
                "kagari-analyzer skeleton initialized with {} diagnostic(s)",
                diagnostics.len()
            );
            Ok(())
        }
        _ => Err("unexpected server response during bootstrap".to_string()),
    }
}
