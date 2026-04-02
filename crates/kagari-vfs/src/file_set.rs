use std::collections::HashMap;

use crate::{FileId, VfsPath};

#[derive(Debug, Clone, Default)]
pub struct FileSet {
    by_path: HashMap<VfsPath, FileId>,
}

impl FileSet {
    pub fn insert(&mut self, path: VfsPath, file_id: FileId) {
        self.by_path.insert(path, file_id);
    }

    pub fn get(&self, path: &VfsPath) -> Option<FileId> {
        self.by_path.get(path).copied()
    }
}
