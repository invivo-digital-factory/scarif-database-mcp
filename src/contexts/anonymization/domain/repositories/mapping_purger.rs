use std::path::PathBuf;

pub type PurgeError = Box<dyn std::error::Error + Send + Sync>;

pub trait MappingPurger: Send + Sync {
    fn purge(&self) -> Result<Vec<PathBuf>, PurgeError>;
}
