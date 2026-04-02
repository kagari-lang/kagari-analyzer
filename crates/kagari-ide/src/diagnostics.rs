use kagari_base_db::RootDatabase;
use kagari_vfs::FileId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdeDiagnostic {
    pub file_id: FileId,
    pub message: String,
}

pub fn collect_diagnostics(db: &RootDatabase, file_id: FileId) -> Vec<IdeDiagnostic> {
    let Some(text) = db.file_text(file_id) else {
        return vec![IdeDiagnostic {
            file_id,
            message: "file is not loaded".to_string(),
        }];
    };

    if text.trim().is_empty() {
        vec![IdeDiagnostic {
            file_id,
            message: "file is empty".to_string(),
        }]
    } else {
        Vec::new()
    }
}
