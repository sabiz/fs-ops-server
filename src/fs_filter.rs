use crate::FsOpsResult;

/// A trait for filtering file system operations.
/// Implementors of this trait can check permissions or other conditions
/// before allowing file system operations to proceed.
pub trait FsFilter: Send + Sync {
    /// Checks if reading from the given path is allowed.
    fn check_read(&self, path: &str) -> FsOpsResult<()>;
    /// Checks if writing to the given path is allowed.
    fn check_write(&self, path: &str) -> FsOpsResult<()>;
    /// Checks if listing the contents of the given directory path is allowed.
    fn check_list(&self, path: &str) -> FsOpsResult<()>;
    /// Checks if deleting the given path is allowed.
    fn check_delete(&self, path: &str) -> FsOpsResult<()>;
    /// Checks if copying from source to destination is allowed.
    fn check_copy(&self, source: &str, destination: &str) -> FsOpsResult<()>;
    /// Checks if moving from source to destination is allowed.
    fn check_move(&self, source: &str, destination: &str) -> FsOpsResult<()>;
    /// Checks if searching files starting from the given path is allowed.
    fn check_search(&self, path: &str) -> FsOpsResult<()>;
    /// Checks if performing a grep search starting from the given path is allowed.
    fn check_grep(&self, path: &str) -> FsOpsResult<()>;
    /// Checks if getting metadata for the given path is allowed.
    fn check_metadata(&self, path: &str) -> FsOpsResult<()>;
    /// Checks if creating a directory at the given path is allowed.
    fn check_create_dir(&self, path: &str) -> FsOpsResult<()>;
    /// Checks if replacing content in the given path is allowed.
    fn check_replace(&self, path: &str) -> FsOpsResult<()>;
    /// Checks if patching content in the given path is allowed.
    fn check_patch(&self, path: &str) -> FsOpsResult<()>;
}
