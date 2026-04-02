pub mod change;
pub mod input;

use kagari_vfs::{FileId, Vfs};

pub use change::{Change, Durability, SourceRoot};
pub use input::AnalysisInput;

#[derive(Debug, Clone, Default)]
pub struct RootDatabase {
    vfs: Vfs,
    source_roots: Vec<SourceRoot>,
}

impl RootDatabase {
    // This crate owns analyzer-side inputs and query boundaries. Real parsing/HIR
    // should later come from kagari-lang rather than being duplicated here.
    pub fn apply_change(&mut self, change: Change) {
        self.vfs.apply_change(&change.vfs_change);
        if !change.source_roots.is_empty() {
            self.source_roots = change.source_roots;
        }
    }

    pub fn analysis_input(&self, file_id: FileId) -> Option<AnalysisInput> {
        let entry = self.vfs.file(file_id)?;
        Some(AnalysisInput {
            file_id,
            path: entry.path.clone(),
            text: entry.text.clone(),
        })
    }

    pub fn file_text(&self, file_id: FileId) -> Option<&str> {
        self.vfs.file_text(file_id)
    }

    pub fn source_roots(&self) -> &[SourceRoot] {
        &self.source_roots
    }
}
