use std::path::{Path, PathBuf};

use crate::FsOpsResult;
use crate::fs_filter::FsFilter;

/// A filter that allows file system operations only within specified allowed directories.
/// This filter canonicalizes the allowed directories at initialization for efficiency,
/// and checks if paths are within those directories before allowing operations.
#[derive(Clone)]
pub struct AllowFilter {
    allowed_dirs: Vec<PathBuf>,
}

impl AllowFilter {
    /// Creates a new `AllowFilter` with the given list of allowed directories.
    /// Invalid directories (those that cannot be canonicalized) are filtered out.
    /// If the list is empty, all operations are allowed.
    pub fn new(allowed_dirs: Vec<String>) -> Self {
        let allowed_dirs = allowed_dirs
            .into_iter()
            .filter_map(|dir| Path::new(&dir).canonicalize().ok())
            .collect();
        Self { allowed_dirs }
    }

    /// Checks if the given path is within one of the allowed directories.
    /// Returns `true` if allowed, `false` otherwise.
    /// If no allowed directories are set, always returns `true`.
    fn is_path_allowed(&self, path: &str) -> bool {
        if self.allowed_dirs.is_empty() {
            return true;
        }
        let path = Path::new(path);
        let canonical_path = match path.canonicalize() {
            Ok(p) => p,
            Err(_) => {
                // If canonicalize fails (e.g., file doesn't exist), check parent directories
                let mut current = path.parent();
                while let Some(parent) = current {
                    if let Ok(canonical_parent) = parent.canonicalize() {
                        for allowed in &self.allowed_dirs {
                            if canonical_parent.starts_with(allowed) {
                                return true;
                            }
                        }
                    }
                    current = parent.parent();
                }
                return false;
            }
        };
        for allowed in &self.allowed_dirs {
            if canonical_path.starts_with(allowed) {
                return true;
            }
        }
        false
    }
}

impl FsFilter for AllowFilter {
    fn check_read(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_write(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_list(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_delete(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_copy(&self, source: &str, destination: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(source) && self.is_path_allowed(destination) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_move(&self, source: &str, destination: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(source) && self.is_path_allowed(destination) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_search(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_grep(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_metadata(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_create_dir(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_replace(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }

    fn check_patch(&self, path: &str) -> FsOpsResult<()> {
        if self.is_path_allowed(path) {
            Ok(())
        } else {
            Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "Access denied",
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_new_filters_invalid_dirs() {
        let temp_dir = env::temp_dir();
        let valid_dir = temp_dir.to_str().unwrap().to_string();
        let invalid_dir = "/nonexistent/path".to_string();

        let filter = AllowFilter::new(vec![valid_dir.clone(), invalid_dir]);
        assert_eq!(filter.allowed_dirs.len(), 1);
        // Check that the canonicalized path starts with the original temp_dir
        let canonical_temp = temp_dir.canonicalize().unwrap();
        assert!(filter.allowed_dirs[0].starts_with(&canonical_temp));
    }

    #[test]
    fn test_new_empty_list_allows_all() {
        let filter = AllowFilter::new(vec![]);
        assert!(filter.allowed_dirs.is_empty());
        assert!(filter.is_path_allowed("/any/path"));
    }

    #[test]
    fn test_is_path_allowed_within_allowed_dir() {
        let temp_dir = env::temp_dir();
        let temp_dir_str = temp_dir.to_str().unwrap().to_string();
        let filter = AllowFilter::new(vec![temp_dir_str]);

        // Use the temp_dir itself, which exists
        let allowed_path = temp_dir.to_str().unwrap();
        assert!(filter.is_path_allowed(allowed_path));
    }

    #[test]
    fn test_is_path_allowed_outside_allowed_dir() {
        let temp_dir = env::temp_dir();
        let temp_dir_str = temp_dir.to_str().unwrap().to_string();
        let filter = AllowFilter::new(vec![temp_dir_str]);

        let disallowed_path = "/root/test_file.txt";
        assert!(!filter.is_path_allowed(disallowed_path));
    }

    #[test]
    fn test_check_read_allowed() {
        let temp_dir = env::temp_dir();
        let temp_dir_str = temp_dir.to_str().unwrap().to_string();
        let filter = AllowFilter::new(vec![temp_dir_str]);

        let allowed_path = temp_dir.to_str().unwrap();
        assert!(filter.check_read(allowed_path).is_ok());
    }

    #[test]
    fn test_check_read_denied() {
        let temp_dir = env::temp_dir();
        let temp_dir_str = temp_dir.to_str().unwrap().to_string();
        let filter = AllowFilter::new(vec![temp_dir_str]);

        let disallowed_path = "/root/test_file.txt";
        assert!(filter.check_read(disallowed_path).is_err());
    }

    #[test]
    fn test_check_copy_both_allowed() {
        let temp_dir = env::temp_dir();
        let temp_dir_str = temp_dir.to_str().unwrap().to_string();
        let filter = AllowFilter::new(vec![temp_dir_str]);

        let source = temp_dir.to_str().unwrap();
        let dest = temp_dir.to_str().unwrap();
        assert!(filter.check_copy(source, dest).is_ok());
    }

    #[test]
    fn test_check_copy_source_denied() {
        let temp_dir = env::temp_dir();
        let temp_dir_str = temp_dir.to_str().unwrap().to_string();
        let filter = AllowFilter::new(vec![temp_dir_str]);

        let source = "/root/source.txt";
        let dest = temp_dir.to_str().unwrap();
        assert!(filter.check_copy(source, dest).is_err());
    }
}
