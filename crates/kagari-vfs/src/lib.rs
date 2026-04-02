pub mod change;
pub mod file_set;
pub mod path;
pub mod vfs;

pub use change::{ChangedFile, VfsChange};
pub use file_set::FileSet;
pub use path::VfsPath;
pub use vfs::{FileEntry, Vfs};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileId(pub u32);
