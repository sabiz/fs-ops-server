use crate::allow_filter::AllowFilter;
use crate::fs_filter::FsFilter;
use std::sync::Arc;

use crate::FsOpsResult;
use crate::fs_ops;
use crate::Change;

/// A service that provides file system operations with filtering.
/// This service applies a series of filters to check permissions before
/// performing any file system operation.
#[derive(Clone)]
pub struct FsOpsService {
    filters: Vec<Arc<dyn FsFilter>>,
}

impl FsOpsService {
    /// Creates a new `FsOpsService` with the given allowed directories.
    /// Initializes with an `AllowFilter` that restricts operations to the specified directories.
    pub fn new(allowed_dirs: Vec<String>) -> Self {
        let filters: Vec<Arc<dyn FsFilter>> = vec![Arc::new(AllowFilter::new(allowed_dirs))];
        Self { filters }
    }

    /// Reads the entire content of a file as a string.
    /// Applies all filters before performing the operation.
    pub fn perform_read_file(&self, path: &str) -> FsOpsResult<String> {
        for filter in &self.filters {
            filter
                .check_read(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::read_file(path).map_err(|e| format!("Error: {}", e).into())
    }

    /// Reads a portion of a file's content specified by start and end line numbers.
    /// Line numbers are 1-indexed. Applies all filters before performing the operation.
    pub fn perform_read_file_with_lines(
        &self,
        path: &str,
        start_line: Option<usize>,
        end_line: Option<usize>,
    ) -> FsOpsResult<String> {
        for filter in &self.filters {
            filter
                .check_read(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::read_file_with_lines(path, start_line, end_line)
            .map_err(|e| format!("Error: {}", e).into())
    }

    /// Writes or overwrites the entire content of a file with the provided string.
    /// Creates the file if it doesn't exist. Applies all filters before performing the operation.
    pub fn perform_write_file(&self, path: &str, content: &str) -> FsOpsResult<()> {
        for filter in &self.filters {
            filter
                .check_write(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::write_file(path, content).map_err(|e| format!("Error: {}", e).into())
    }

    /// Replaces a specific range of lines in a file with new content.
    /// Line numbers are 1-indexed. Applies all filters before performing the operation.
    pub fn perform_patch_file(
        &self,
        path: &str,
        start_line: usize,
        end_line: usize,
        content: &str,
    ) -> FsOpsResult<()> {
        for filter in &self.filters {
            filter
                .check_patch(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::patch_file(path, start_line, end_line, content)
            .map_err(|e| format!("Error: {}", e).into())
    }

    /// Applies a diff patch to a specified file.
    /// The diff should be in unified format for the file.
    /// Applies all filters before performing the operation.
    pub fn perform_apply_diff(&self, path: &str, diff: &str) -> FsOpsResult<()> {
        for filter in &self.filters {
            filter
                .check_patch(path)
                .map_err(|e| format!("Filter error for {}: {}", path, e))?;
        }

        fs_ops::apply_diff(path, diff).map_err(|e| format!("Error: {}", e).into())
    }

    /// Copies a file or directory from source to destination.
    /// Applies all filters to both source and destination before performing the operation.
    pub fn perform_copy_file(&self, source: &str, destination: &str) -> FsOpsResult<()> {
        for filter in &self.filters {
            filter
                .check_copy(source, destination)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::copy_file(source, destination).map_err(|e| format!("Error: {}", e).into())
    }

    /// Moves or renames a file or directory from source to destination.
    /// Applies all filters to both source and destination before performing the operation.
    pub fn perform_move_file(&self, source: &str, destination: &str) -> FsOpsResult<()> {
        for filter in &self.filters {
            filter
                .check_move(source, destination)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::move_file(source, destination).map_err(|e| format!("Error: {}", e).into())
    }

    /// Deletes a file or directory at the specified path.
    /// If recursive is true, deletes directories and their contents.
    /// Applies all filters before performing the operation.
    pub fn perform_delete_file(&self, path: &str, recursive: Option<bool>) -> FsOpsResult<()> {
        for filter in &self.filters {
            filter
                .check_delete(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::delete_file(path, recursive).map_err(|e| format!("Error: {}", e).into())
    }

    /// Lists the immediate contents of a directory, returning a list of file and subdirectory names.
    /// Applies all filters before performing the operation.
    pub fn perform_list_dir(&self, path: &str) -> FsOpsResult<Vec<String>> {
        for filter in &self.filters {
            filter
                .check_list(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::list_dir(path).map_err(|e| format!("Error: {}", e).into())
    }

    /// Recursively lists all files and directories under the specified path.
    /// Returns a flat list of relative paths. Applies all filters before performing the operation.
    pub fn perform_list_dir_recursive(&self, path: &str) -> FsOpsResult<Vec<String>> {
        for filter in &self.filters {
            filter
                .check_list(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::list_dir_recursive(path).map_err(|e| format!("Error: {}", e).into())
    }

    /// Creates a directory and all necessary parent directories at the specified path.
    /// Applies all filters before performing the operation.
    pub fn perform_create_dir_recursive(&self, path: &str) -> FsOpsResult<()> {
        for filter in &self.filters {
            filter
                .check_create_dir(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::create_dir_recursive(path).map_err(|e| format!("Error: {}", e).into())
    }

    /// Searches for files matching a glob pattern starting from the specified path.
    /// Returns a list of matching file paths. Applies all filters before performing the operation.
    pub fn perform_search_files(&self, pattern: &str, path: &str) -> FsOpsResult<Vec<String>> {
        for filter in &self.filters {
            filter
                .check_search(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::search_files(pattern, path).map_err(|e| format!("Error: {}", e).into())
    }

    /// Searches for content in files using a regular expression pattern, starting from the specified path.
    /// Returns matching lines with file paths. Applies all filters before performing the operation.
    pub fn perform_grep_search(&self, pattern: &str, path: &str) -> FsOpsResult<Vec<String>> {
        for filter in &self.filters {
            filter
                .check_grep(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::grep_search(pattern, path).map_err(|e| format!("Error: {}", e).into())
    }

    /// Gets metadata information about a file or directory, including size, modification time, and permissions.
    /// Applies all filters before performing the operation.
    pub fn perform_get_metadata(&self, path: &str) -> FsOpsResult<String> {
        for filter in &self.filters {
            filter
                .check_metadata(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::get_metadata(path).map_err(|e| format!("Error: {}", e).into())
    }

    /// Replaces occurrences of old_string with new_string in a file.
    /// If all_occurrences is true, replaces all matches; otherwise, replaces only the first.
    /// Applies all filters before performing the operation.
    pub fn perform_replace_in_file(
        &self,
        path: &str,
        old_string: &str,
        new_string: &str,
        all_occurrences: Option<bool>,
    ) -> FsOpsResult<()> {
        for filter in &self.filters {
            filter
                .check_replace(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::replace_in_file(path, old_string, new_string, all_occurrences)
            .map_err(|e| format!("Error: {}", e).into())
    }

    /// Reads the entire content of a file as binary data.
    /// Applies all filters before performing the operation.
    pub fn perform_read_binary_file(&self, path: &str) -> FsOpsResult<Vec<u8>> {
        for filter in &self.filters {
            filter
                .check_read(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::read_binary_file(path).map_err(|e| format!("Error: {}", e).into())
    }

    /// Reads a portion of a file's content as binary data specified by offset and length.
    /// Applies all filters before performing the operation.
    pub fn perform_read_binary_file_with_range(
        &self,
        path: &str,
        offset: usize,
        length: usize,
    ) -> FsOpsResult<Vec<u8>> {
        for filter in &self.filters {
            filter
                .check_read(path)
                .map_err(|e| format!("Filter error: {}", e))?;
        }
        fs_ops::read_binary_file_with_range(path, offset, length)
            .map_err(|e| format!("Error: {}", e).into())
    }

    /// Applies a list of changes to a specified file.
    /// Each change replaces old_string with new_string.
    /// Applies all filters before performing the operation.
    pub fn perform_apply_changes(&self, path: &str, changes: &[Change]) -> FsOpsResult<()> {
        for filter in &self.filters {
            filter
                .check_patch(path)
                .map_err(|e| format!("Filter error for {}: {}", path, e))?;
        }

        fs_ops::apply_changes(path, changes).map_err(|e| format!("Error: {}", e).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;
    use std::path::Path;

    fn create_temp_file(dir: &Path, name: &str, content: &str) -> String {
        let file_path = dir.join(name);
        fs::write(&file_path, content).unwrap();
        file_path.to_str().unwrap().to_string()
    }

    fn create_temp_dir() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn test_new_creates_service_with_filters() {
        let temp_dir = env::temp_dir();
        let temp_dir_str = temp_dir.to_str().unwrap().to_string();
        let service = FsOpsService::new(vec![temp_dir_str]);
        assert_eq!(service.filters.len(), 1);
    }

    #[test]
    fn test_perform_read_file_allowed() {
        let temp_dir = create_temp_dir();
        let temp_dir_str = temp_dir.path().to_str().unwrap().to_string();
        let service = FsOpsService::new(vec![temp_dir_str]);

        let file_path = create_temp_file(temp_dir.path(), "test.txt", "Hello, world!");
        let result = service.perform_read_file(&file_path);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Hello, world!");
    }

    #[test]
    fn test_perform_read_file_denied() {
        let temp_dir = create_temp_dir();
        let temp_dir_str = temp_dir.path().to_str().unwrap().to_string();
        let service = FsOpsService::new(vec![temp_dir_str]);

        let denied_path = "/root/denied.txt";
        let result = service.perform_read_file(denied_path);
        assert!(result.is_err());
    }

    #[test]
    fn test_perform_write_file_allowed() {
        let temp_dir = create_temp_dir();
        let temp_dir_str = temp_dir.path().to_str().unwrap().to_string();
        let service = FsOpsService::new(vec![temp_dir_str]);

        let file_path = temp_dir
            .path()
            .join("write_test.txt")
            .to_str()
            .unwrap()
            .to_string();
        let result = service.perform_write_file(&file_path, "New content");
        assert!(result.is_ok(), "Error: {:?}", result);
        assert_eq!(fs::read_to_string(&file_path).unwrap(), "New content");
    }

    #[test]
    fn test_perform_write_file_denied() {
        let temp_dir = create_temp_dir();
        let temp_dir_str = temp_dir.path().to_str().unwrap().to_string();
        let service = FsOpsService::new(vec![temp_dir_str]);

        let denied_path = "/root/denied_write.txt";
        let result = service.perform_write_file(denied_path, "Content");
        assert!(result.is_err());
    }

    #[test]
    fn test_perform_copy_file_allowed() {
        let temp_dir = create_temp_dir();
        let temp_dir_str = temp_dir.path().to_str().unwrap().to_string();
        let service = FsOpsService::new(vec![temp_dir_str]);

        let source_path = create_temp_file(temp_dir.path(), "source.txt", "Source content");
        let dest_path = temp_dir
            .path()
            .join("dest.txt")
            .to_str()
            .unwrap()
            .to_string();
        let result = service.perform_copy_file(&source_path, &dest_path);
        assert!(result.is_ok(), "Error: {:?}", result);
        assert_eq!(fs::read_to_string(&dest_path).unwrap(), "Source content");
    }

    #[test]
    fn test_perform_copy_file_denied() {
        let temp_dir = create_temp_dir();
        let temp_dir_str = temp_dir.path().to_str().unwrap().to_string();
        let service = FsOpsService::new(vec![temp_dir_str]);

        let source_path = "/root/source.txt";
        let dest_path = temp_dir
            .path()
            .join("dest.txt")
            .to_str()
            .unwrap()
            .to_string();
        let result = service.perform_copy_file(source_path, &dest_path);
        assert!(result.is_err());
    }

    #[test]
    fn test_perform_list_dir_allowed() {
        let temp_dir = create_temp_dir();
        let temp_dir_str = temp_dir.path().to_str().unwrap().to_string();
        let service = FsOpsService::new(vec![temp_dir_str.clone()]);

        let _ = create_temp_file(temp_dir.path(), "file1.txt", "content");
        let _ = create_temp_file(temp_dir.path(), "file2.txt", "content");

        let result = service.perform_list_dir(&temp_dir_str);
        assert!(result.is_ok());
        let contents = result.unwrap();
        assert!(contents.contains(&"file1.txt".to_string()));
        assert!(contents.contains(&"file2.txt".to_string()));
    }

    #[test]
    fn test_perform_list_dir_denied() {
        let temp_dir = create_temp_dir();
        let temp_dir_str = temp_dir.path().to_str().unwrap().to_string();
        let service = FsOpsService::new(vec![temp_dir_str]);

        let denied_path = "/root";
        let result = service.perform_list_dir(denied_path);
        assert!(result.is_err());
    }
}
