use std::sync::Arc;

use crate::{FileId, VfsPath};

#[derive(Debug, Clone)]
pub struct ChangedFile {
    pub file_id: FileId,
    pub path: VfsPath,
    pub text: Option<Arc<str>>,
}

#[derive(Debug, Clone, Default)]
pub struct VfsChange {
    pub files: Vec<ChangedFile>,
}

impl VfsChange {
    pub fn change_file(
        &mut self,
        file_id: FileId,
        path: VfsPath,
        text: Option<impl Into<Arc<str>>>,
    ) -> &mut Self {
        self.files.push(ChangedFile {
            file_id,
            path,
            text: text.map(Into::into),
        });
        self
    }
}
