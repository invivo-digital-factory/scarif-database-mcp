use std::path::{Path, PathBuf};

use jaqen::infrastructure::errors::DataDirError;

#[derive(Debug, thiserror::Error)]
pub enum DataDirectoryError {
    #[error("no data directory could be determined for scarif-database-mcp; set SCARIF_DATA_DIR")]
    NoDataDir,
    #[error("cannot {action} {}: {source}", path.display())]
    Io {
        action: &'static str,
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error(transparent)]
    Open(#[from] DataDirError),
}

impl DataDirectoryError {
    pub fn io(action: &'static str, path: &Path, source: std::io::Error) -> Self {
        Self::Io {
            action,
            path: path.to_path_buf(),
            source,
        }
    }
}
