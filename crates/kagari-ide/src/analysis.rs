use kagari_base_db::{Change, RootDatabase};
use kagari_vfs::FileId;

use crate::{IdeDiagnostic, diagnostics};

#[derive(Debug, Default)]
pub struct AnalysisHost {
    db: RootDatabase,
}

#[derive(Debug, Clone)]
pub struct Analysis {
    db: RootDatabase,
}

impl AnalysisHost {
    pub fn new() -> Self {
        Self::default()
    }

    // The host owns mutable database state, while `Analysis` snapshots are the
    // query-facing handle consumed by editor features.
    pub fn apply_change(&mut self, change: Change) {
        self.db.apply_change(change);
    }

    pub fn analysis(&self) -> Analysis {
        Analysis {
            db: self.db.clone(),
        }
    }
}

impl Analysis {
    pub fn diagnostics(&self, file_id: FileId) -> Vec<IdeDiagnostic> {
        diagnostics::collect_diagnostics(&self.db, file_id)
    }
}
