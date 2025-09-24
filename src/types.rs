use rmcp::schemars;
use serde::Deserialize;
use std::error;

pub type FsOpsResult<T> = Result<T, Box<dyn error::Error>>;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReadFileArgs {
    pub path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReadFileWithLinesArgs {
    pub path: String,
    pub start_line: Option<usize>,
    pub end_line: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct WriteFileArgs {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PatchFileArgs {
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub content: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CopyFileArgs {
    pub source: String,
    pub destination: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct MoveFileArgs {
    pub source: String,
    pub destination: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DeleteFileArgs {
    pub path: String,
    pub recursive: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListDirArgs {
    pub path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListDirRecursiveArgs {
    pub path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CreateDirRecursiveArgs {
    pub path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SearchFilesArgs {
    pub pattern: String,
    pub path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GrepSearchArgs {
    pub pattern: String,
    pub path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetMetadataArgs {
    pub path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReplaceInFileArgs {
    pub path: String,
    pub old_string: String,
    pub new_string: String,
    pub all_occurrences: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct FsOpsServerOptions {
    pub allowed_dirs: Vec<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReadBinaryFileArgs {
    pub path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReadBinaryFileWithRangeArgs {
    pub path: String,
    pub offset: usize,
    pub length: usize,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ApplyDiffArgs {
    pub path: String,
    pub diff: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Change {
    pub old_string: String,
    pub new_string: String,
    pub occurrence: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ApplyChangesArgs {
    pub path: String,
    pub changes: Vec<Change>,
}
