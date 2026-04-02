use std::{collections::HashMap, sync::Arc};

use crate::{ChangedFile, FileId, VfsChange, VfsPath};

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: VfsPath,
    pub text: Arc<str>,
}

#[derive(Debug, Clone, Default)]
pub struct Vfs {
    files: HashMap<FileId, FileEntry>,
}

impl Vfs {
    pub fn apply_change(&mut self, change: &VfsChange) {
        for file in &change.files {
            self.apply_file_change(file);
        }
    }

    pub fn set_file_content(
        &mut self,
        file_id: FileId,
        path: VfsPath,
        text: Option<impl Into<Arc<str>>>,
    ) {
        match text {
            Some(text) => {
                self.files.insert(
                    file_id,
                    FileEntry {
                        path,
                        text: text.into(),
                    },
                );
            }
            None => {
                self.files.remove(&file_id);
            }
        }
    }

    pub fn file(&self, file_id: FileId) -> Option<&FileEntry> {
        self.files.get(&file_id)
    }

    pub fn file_text(&self, file_id: FileId) -> Option<&str> {
        self.file(file_id).map(|entry| entry.text.as_ref())
    }

    fn apply_file_change(&mut self, file: &ChangedFile) {
        self.set_file_content(file.file_id, file.path.clone(), file.text.clone());
    }
}
