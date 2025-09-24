mod allow_filter;
mod fs_filter;
mod fs_ops;
mod fs_ops_service;
mod types;

use base64::{Engine as _, engine::general_purpose};
use rmcp::{
    ErrorData as McpError, handler::server::router::tool::ToolRouter,
    handler::server::wrapper::Parameters, model::*, tool, tool_handler, tool_router,
};

use fs_ops_service::FsOpsService;
pub use types::FsOpsResult;
pub use types::FsOpsServerOptions;
use types::*;

#[derive(Clone)]
pub struct FsOpsServer {
    tool_router: ToolRouter<Self>,
    service: FsOpsService,
}

#[tool_router]
impl FsOpsServer {
    pub fn new(allowed_dirs: Vec<String>) -> Self {
        Self {
            tool_router: Self::tool_router(),
            service: FsOpsService::new(allowed_dirs),
        }
    }

    pub fn new_with_options(options: FsOpsServerOptions) -> Self {
        let service = FsOpsService::new(options.allowed_dirs);
        Self {
            tool_router: Self::tool_router(),
            service,
        }
    }

    #[tool(
        description = "Read the entire contents of a specified file as a string.
The file path must be within the allowed directories configured for this server.
Parameters: path (String) - The path to the file to read."
    )]
    fn read_file(
        &self,
        Parameters(args): Parameters<ReadFileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ReadFileArgs { path } = args;
        match self.service.perform_read_file(&path) {
            Ok(content) => Ok(CallToolResult::success(vec![Content::text(content)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Read a portion of a file's contents specified by start and end line numbers (1-indexed).
Returns the content as a string.
The file path must be within the allowed directories.
Parameters: path (String) - The path to the file to read,
start_line (Option<usize>) - The starting line number (1-indexed),
end_line (Option<usize>) - The ending line number (1-indexed)."
    )]
    fn read_file_with_lines(
        &self,
        Parameters(args): Parameters<ReadFileWithLinesArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ReadFileWithLinesArgs {
            path,
            start_line,
            end_line,
        } = args;
        match self
            .service
            .perform_read_file_with_lines(&path, start_line, end_line)
        {
            Ok(content) => Ok(CallToolResult::success(vec![Content::text(content)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Write or overwrite the entire content of a file with the provided string.
Creates the file if it doesn't exist.
The file path must be within the allowed directories.
Parameters: path (String) - The path to the file to write,
content (String) - The content to write to the file."
    )]
    fn write_file(
        &self,
        Parameters(args): Parameters<WriteFileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let WriteFileArgs { path, content } = args;
        match self.service.perform_write_file(&path, &content) {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(
                "File written successfully".to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Replace a specific range of lines in a file with new content.
Line numbers are 1-indexed.
The file path must be within the allowed directories.
Parameters: path (String) - The path to the file to patch,
start_line (usize) - The starting line number,
end_line (usize) - The ending line number,
content (String) - The new content to replace the range."
    )]
    fn patch_file(
        &self,
        Parameters(args): Parameters<PatchFileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let PatchFileArgs {
            path,
            start_line,
            end_line,
            content,
        } = args;
        match self
            .service
            .perform_patch_file(&path, start_line, end_line, &content)
        {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(
                "File patched successfully".to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Apply a diff patch to a file. The diff should be in unified format for the specified file. The file path must be within the allowed directories. (Deprecated: Use apply_changes instead for easier usage.)

Unified diff format details:
- Header (optional): --- a/old_path +++ b/new_path
- Hunk: @@ -old_start,old_count +new_start,new_count @@
  - old_start: Original file starting line number
  - old_count: Number of lines in original file for this hunk
  - new_start: New file starting line number
  - new_count: Number of lines in new file for this hunk
- Lines in hunk:
  - Lines starting with ' ': Context lines (unchanged)
  - Lines starting with '-': Lines to be removed
  - Lines starting with '+': Lines to be added

Example:
--- a/file.txt
+++ b/file.txt
@@ -1,3 +1,3 @@
 old line 1
-old line 2
+new line 2
 old line 3

Note: Hunk header counts are automatically corrected if they don't match the actual hunk content, allowing manually created diffs to work.
Parameters: path (String) - The path to the file to apply the diff, diff (String) - The diff content in unified format."
    )]
    fn apply_diff(
        &self,
        Parameters(args): Parameters<ApplyDiffArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ApplyDiffArgs { path, diff } = args;
        match self.service.perform_apply_diff(&path, &diff) {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(
                "Diff applied successfully".to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Copy a file or directory from source path to destination path.
Both paths must be within the allowed directories.
Parameters: source (String) - The source path to copy from,
destination (String) - The destination path to copy to."
    )]
    fn copy_file(
        &self,
        Parameters(args): Parameters<CopyFileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let CopyFileArgs {
            source,
            destination,
        } = args;
        match self.service.perform_copy_file(&source, &destination) {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(
                "File copied successfully".to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Move or rename a file or directory from source path to destination path.
Both paths must be within the allowed directories.
Parameters: source (String) - The source path to move from,
destination (String) - The destination path to move to."
    )]
    fn move_file(
        &self,
        Parameters(args): Parameters<MoveFileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let MoveFileArgs {
            source,
            destination,
        } = args;
        match self.service.perform_move_file(&source, &destination) {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(
                "File moved successfully".to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(description = "Delete a file or directory at the specified path.
If recursive is true, deletes directories and their contents.
The path must be within the allowed directories.
Parameters: path (String) - The path to the file or directory to delete,
recursive (Option<bool>) - Whether to delete recursively.")]
    fn delete_file(
        &self,
        Parameters(args): Parameters<DeleteFileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let DeleteFileArgs { path, recursive } = args;
        match self.service.perform_delete_file(&path, recursive) {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(
                "File deleted successfully".to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "List the immediate contents of a directory, returning a list of file and subdirectory names.
The directory path must be within the allowed directories.
Parameters: path (String) - The path to the directory to list."
    )]
    fn list_dir(
        &self,
        Parameters(args): Parameters<ListDirArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ListDirArgs { path } = args;
        match self.service.perform_list_dir(&path) {
            Ok(contents) => Ok(CallToolResult::success(vec![Content::text(
                contents.join("\n"),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Recursively list all files and directories under the specified path, returning a flat list of relative paths.
The root path must be within the allowed directories.
Parameters: path (String) - The root path to list recursively."
    )]
    fn list_dir_recursive(
        &self,
        Parameters(args): Parameters<ListDirRecursiveArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ListDirRecursiveArgs { path } = args;
        match self.service.perform_list_dir_recursive(&path) {
            Ok(contents) => Ok(CallToolResult::success(vec![Content::text(
                contents.join("\n"),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Create a directory and all necessary parent directories at the specified path.
The path must be within the allowed directories.
Parameters: path (String) - The path to the directory to create."
    )]
    fn create_dir_recursive(
        &self,
        Parameters(args): Parameters<CreateDirRecursiveArgs>,
    ) -> Result<CallToolResult, McpError> {
        let CreateDirRecursiveArgs { path } = args;
        match self.service.perform_create_dir_recursive(&path) {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(
                "Directory created recursively".to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Search for files matching a glob pattern starting from the specified path.
Returns a list of matching file paths.
The search path must be within the allowed directories.
Parameters: pattern (String) - The glob pattern to match,
path (String) - The starting path for the search."
    )]
    fn search_files(
        &self,
        Parameters(args): Parameters<SearchFilesArgs>,
    ) -> Result<CallToolResult, McpError> {
        let SearchFilesArgs { pattern, path } = args;
        match self.service.perform_search_files(&pattern, &path) {
            Ok(results) => Ok(CallToolResult::success(vec![Content::text(format!(
                "Found files: {:?}",
                results
            ))])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Search for content in files using a regular expression pattern, starting from the specified path.
Returns matching lines with file paths.
The search path must be within the allowed directories.
Parameters: pattern (String) - The regex pattern to search for,
path (String) - The starting path for the search."
    )]
    fn grep_search(
        &self,
        Parameters(args): Parameters<GrepSearchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let GrepSearchArgs { pattern, path } = args;
        match self.service.perform_grep_search(&pattern, &path) {
            Ok(results) => Ok(CallToolResult::success(vec![Content::text(
                results.join("\n"),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Get metadata information about a file or directory, including size, modification time, and permissions.
The path must be within the allowed directories.
Parameters: path (String) - The path to the file or directory to get metadata for."
    )]
    fn get_metadata(
        &self,
        Parameters(args): Parameters<GetMetadataArgs>,
    ) -> Result<CallToolResult, McpError> {
        let GetMetadataArgs { path } = args;
        match self.service.perform_get_metadata(&path) {
            Ok(info) => Ok(CallToolResult::success(vec![Content::text(info)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Replace occurrences of old_string with new_string in a file.
If all_occurrences is true, replaces all matches; otherwise, replaces only the first.
The file path must be within the allowed directories.
Parameters: path (String) - The path to the file to modify,
old_string (String) - The string to replace,
new_string (String) - The replacement string,
all_occurrences (Option<bool>) - Whether to replace all occurrences."
    )]
    fn replace_in_file(
        &self,
        Parameters(args): Parameters<ReplaceInFileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ReplaceInFileArgs {
            path,
            old_string,
            new_string,
            all_occurrences,
        } = args;
        match self
            .service
            .perform_replace_in_file(&path, &old_string, &new_string, all_occurrences)
        {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(
                "Text replaced successfully".to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Read the entire contents of a specified file as binary data and return it base64-encoded.
The file path must be within the allowed directories configured for this server.
Parameters: path (String) - The path to the file to read."
    )]
    fn read_binary_file(
        &self,
        Parameters(args): Parameters<ReadBinaryFileArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ReadBinaryFileArgs { path } = args;
        match self.service.perform_read_binary_file(&path) {
            Ok(data) => {
                // Convert binary data to base64 for safe transmission
                let base64_data = general_purpose::STANDARD.encode(&data);
                Ok(CallToolResult::success(vec![Content::text(format!(
                    "Binary data ({} bytes): {}",
                    data.len(),
                    base64_data
                ))]))
            }
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Read a portion of a file's content as binary data, specified by offset and length, and return it base64-encoded.
The file path must be within the allowed directories configured for this server.
Parameters: path (String) - The path to the file to read,
offset (usize) - The byte offset to start reading from,
length (usize) - The number of bytes to read."
    )]
    fn read_binary_file_with_range(
        &self,
        Parameters(args): Parameters<ReadBinaryFileWithRangeArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ReadBinaryFileWithRangeArgs {
            path,
            offset,
            length,
        } = args;
        match self
            .service
            .perform_read_binary_file_with_range(&path, offset, length)
        {
            Ok(data) => {
                // Convert binary data to base64 for safe transmission
                let base64_data = general_purpose::STANDARD.encode(&data);
                Ok(CallToolResult::success(vec![Content::text(format!(
                    "Binary data ({} bytes, offset: {}, requested length: {}): {}",
                    data.len(),
                    offset,
                    length,
                    base64_data
                ))]))
            }
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }

    #[tool(
        description = "Apply a list of changes to a file. Each change replaces old_string with new_string.
If occurrence is specified, replaces only that occurrence (1-indexed); otherwise, replaces all occurrences.
This is an alternative to apply_diff for cases where generating unified diff is difficult.
Parameters: path (String) - The path to the file to apply changes, changes (Array of Change) - List of changes to apply.
Change: { old_string (String), new_string (String), occurrence (Option<usize>) }"
    )]
    fn apply_changes(
        &self,
        Parameters(args): Parameters<ApplyChangesArgs>,
    ) -> Result<CallToolResult, McpError> {
        let ApplyChangesArgs { path, changes } = args;
        match self.service.perform_apply_changes(&path, &changes) {
            Ok(_) => Ok(CallToolResult::success(vec![Content::text(
                "Changes applied successfully".to_string(),
            )])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }
}

#[tool_handler]
impl rmcp::ServerHandler for FsOpsServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "This server provides tools for file system operations.".to_string(),
            ),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}
