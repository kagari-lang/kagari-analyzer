use std::collections::HashMap;

use kagari_base_db::{Change, Durability, SourceRoot};
use kagari_ide::{Analysis, AnalysisHost, IdeDiagnostic};
use kagari_vfs::{FileId, FileSet, VfsPath};

use crate::{config::Config, protocol::ServerCapabilities, session::Session};

#[derive(Debug)]
pub struct GlobalState {
    analysis_host: AnalysisHost,
    file_set: FileSet,
    file_ids_by_uri: HashMap<String, FileId>,
    next_file_id: u32,
    session: Session,
    config: Config,
}

impl GlobalState {
    pub fn new(config: Config) -> Self {
        Self {
            analysis_host: AnalysisHost::new(),
            file_set: FileSet::default(),
            file_ids_by_uri: HashMap::new(),
            next_file_id: 0,
            session: Session::new(None),
            config,
        }
    }

    pub fn initialize(&mut self) -> ServerCapabilities {
        self.analysis_host
            .apply_change(Change::default().set_source_roots(vec![SourceRoot {
                name: "workspace".to_string(),
                files: Vec::new(),
                durability: Durability::Volatile,
            }]));
        ServerCapabilities::default()
    }

    pub fn did_open(&mut self, uri: String, text: String) -> Vec<IdeDiagnostic> {
        let file_id = self.file_id_for_uri(&uri);
        self.analysis_host
            .apply_change(Change::default().change_file(
                file_id,
                VfsPath::new(uri.clone()),
                Some(text),
            ));
        self.analysis().diagnostics(file_id)
    }

    pub fn did_change(&mut self, uri: String, text: String) -> Vec<IdeDiagnostic> {
        let file_id = self.file_id_for_uri(&uri);
        self.analysis_host
            .apply_change(Change::default().change_file(
                file_id,
                VfsPath::new(uri.clone()),
                Some(text),
            ));
        self.analysis().diagnostics(file_id)
    }

    pub fn analysis(&self) -> Analysis {
        self.analysis_host.analysis()
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    fn file_id_for_uri(&mut self, uri: &str) -> FileId {
        if let Some(file_id) = self.file_ids_by_uri.get(uri).copied() {
            return file_id;
        }

        let file_id = FileId(self.next_file_id);
        self.next_file_id += 1;
        self.file_ids_by_uri.insert(uri.to_string(), file_id);
        self.file_set.insert(VfsPath::new(uri.to_string()), file_id);
        file_id
    }
}
