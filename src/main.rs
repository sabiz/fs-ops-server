use clap::Parser;
use fs_ops_server::{FsOpsResult, FsOpsServer, FsOpsServerOptions};
use rmcp::ServiceExt;
use rmcp::transport::stdio;
use std::{env, fs, path::Path};

#[derive(Parser)]
#[command(name = "fs-ops-server")]
#[command(about = "A Model Context Protocol server for file system operations")]
struct Args {
    /// Comma-separated list of allowed directories
    #[arg(long, value_delimiter = ',')]
    allowed_dirs: Vec<String>,
}

fn validate_and_normalize_dirs(dirs: Vec<String>) -> FsOpsResult<Vec<String>> {
    let mut normalized = Vec::new();
    for dir in dirs {
        let path = Path::new(&dir);
        match fs::canonicalize(path) {
            Ok(abs_path) => {
                if abs_path.is_dir() {
                    normalized.push(abs_path.to_string_lossy().to_string());
                } else {
                    return Err(format!("Path '{}' is not a directory", dir).into());
                }
            }
            Err(e) => {
                return Err(format!("Failed to canonicalize path '{}': {}", dir, e).into());
            }
        }
    }
    normalized.sort();
    normalized.dedup();
    Ok(normalized)
}

#[tokio::main]
async fn main() -> FsOpsResult<()> {
    let args = Args::parse();

    // Get allowed dirs from FS_OPS_ALLOWED_DIRS environment variable
    let env_dirs: Vec<String> = env::var("FS_OPS_ALLOWED_DIRS")
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    // Merge args and env
    let mut allowed_dirs = args.allowed_dirs;
    allowed_dirs.extend(env_dirs);
    allowed_dirs.sort();
    allowed_dirs.dedup();

    // Validate and normalize directories
    let allowed_dirs = validate_and_normalize_dirs(allowed_dirs)?;
    let service = FsOpsServer::new_with_options(FsOpsServerOptions { allowed_dirs })
        .serve(stdio())
        .await
        .inspect_err(|e| {
            println!("Error starting server: {}", e);
        })?;
    service.waiting().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;

    #[test]
    fn test_validate_and_normalize_dirs_valid_absolute() {
        let temp_dir = env::temp_dir();
        let temp_dir_str = temp_dir.to_string_lossy().to_string();
        let result = validate_and_normalize_dirs(vec![temp_dir_str.clone()]);
        assert!(result.is_ok());
        let normalized = result.unwrap();
        assert_eq!(normalized.len(), 1);
        // Compare canonicalized paths
        let expected_canonical = std::fs::canonicalize(&temp_dir).unwrap();
        let actual_canonical = Path::new(&normalized[0]);
        assert_eq!(actual_canonical, expected_canonical);
    }

    #[test]
    fn test_validate_and_normalize_dirs_valid_relative() {
        // Create a temporary directory for testing
        let temp_dir = env::temp_dir().join("test_fs_ops");
        fs::create_dir_all(&temp_dir).unwrap();
        env::set_current_dir(&temp_dir).unwrap();

        let result = validate_and_normalize_dirs(vec![".".to_string()]);
        assert!(result.is_ok());
        let normalized = result.unwrap();
        assert_eq!(normalized.len(), 1);
        assert!(normalized[0].ends_with("test_fs_ops"));

        // Cleanup
        env::set_current_dir(env::temp_dir()).unwrap();
        fs::remove_dir_all(&temp_dir).unwrap();
    }

    #[test]
    fn test_validate_and_normalize_dirs_invalid_path() {
        let result = validate_and_normalize_dirs(vec!["/nonexistent/path".to_string()]);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("Failed to canonicalize")
        );
    }

    #[test]
    fn test_validate_and_normalize_dirs_file_not_dir() {
        let temp_file = env::temp_dir().join("test_file.txt");
        fs::write(&temp_file, "test").unwrap();

        let result = validate_and_normalize_dirs(vec![temp_file.to_string_lossy().to_string()]);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("is not a directory")
        );

        // Cleanup
        fs::remove_file(&temp_file).unwrap();
    }

    #[test]
    fn test_validate_and_normalize_dirs_deduplication() {
        let temp_dir = env::temp_dir();
        let temp_dir_str = temp_dir.to_string_lossy().to_string();
        let result = validate_and_normalize_dirs(vec![temp_dir_str.clone(), temp_dir_str.clone()]);
        assert!(result.is_ok());
        let normalized = result.unwrap();
        assert_eq!(normalized.len(), 1);
    }
}
