use kagari_ide::IdeDiagnostic;

#[derive(Debug, Clone)]
pub enum ClientMessage {
    Initialize,
    DidOpenTextDocument { uri: String, text: String },
    DidChangeTextDocument { uri: String, text: String },
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum ServerMessage {
    Initialized(ServerCapabilities),
    PublishDiagnostics {
        uri: String,
        diagnostics: Vec<IdeDiagnostic>,
    },
    Shutdown,
}

#[derive(Debug, Clone)]
pub struct ServerCapabilities {
    pub text_document_sync: TextDocumentSyncKind,
    pub definition_provider: bool,
    pub hover_provider: bool,
    pub document_symbol_provider: bool,
}

impl Default for ServerCapabilities {
    fn default() -> Self {
        Self {
            text_document_sync: TextDocumentSyncKind::Full,
            definition_provider: false,
            hover_provider: false,
            document_symbol_provider: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextDocumentSyncKind {
    None,
    Full,
    Incremental,
}
