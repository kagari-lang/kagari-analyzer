use std::sync::Arc;

use kagari_vfs::{FileId, VfsPath};

#[derive(Debug, Clone)]
pub struct AnalysisInput {
    pub file_id: FileId,
    pub path: VfsPath,
    pub text: Arc<str>,
}
