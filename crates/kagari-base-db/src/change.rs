use std::sync::Arc;

use kagari_vfs::{FileId, VfsChange, VfsPath};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Durability {
    Volatile,
    Stable,
}

#[derive(Debug, Clone)]
pub struct SourceRoot {
    pub name: String,
    pub files: Vec<FileId>,
    pub durability: Durability,
}

#[derive(Debug, Clone, Default)]
pub struct Change {
    pub(crate) vfs_change: VfsChange,
    pub(crate) source_roots: Vec<SourceRoot>,
}

impl Change {
    pub fn change_file(
        mut self,
        file_id: FileId,
        path: impl Into<VfsPath>,
        text: Option<impl Into<Arc<str>>>,
    ) -> Self {
        self.vfs_change.change_file(file_id, path.into(), text);
        self
    }

    pub fn set_source_roots(mut self, source_roots: Vec<SourceRoot>) -> Self {
        self.source_roots = source_roots;
        self
    }
}
