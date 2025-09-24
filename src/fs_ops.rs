use crate::Change;
use diffy;
use fs_extra::dir;
use fs_extra::file;
use glob::glob;
use memchr::memmem;
use memmap2::Mmap;
use regex::Regex;
use std::fs;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;
use walkdir::WalkDir;

use crate::FsOpsResult;

/// Reads the entire content of a file as a string.
pub fn read_file(path: &str) -> FsOpsResult<String> {
    fs::read_to_string(path).map_err(|e| e.into())
}

/// Reads a portion of a file's content specified by start and end line numbers.
/// Line numbers are 1-indexed. If start_line is None, starts from the beginning.
/// If end_line is None, reads to the end.
pub fn read_file_with_lines(
    path: &str,
    start_line: Option<usize>,
    end_line: Option<usize>,
) -> FsOpsResult<String> {
    let file = fs::File::open(path)?;
    let mut reader = BufReader::new(file);
    let start = start_line.unwrap_or(1);
    let mut result = String::new();
    let mut buf = String::new();
    let mut line_num = 0;
    loop {
        buf.clear();
        let bytes_read = reader.read_line(&mut buf)?;
        if bytes_read == 0 {
            break;
        }
        line_num += 1;
        if line_num >= start {
            if let Some(end) = end_line {
                if line_num > end {
                    break;
                }
            }
            result.push_str(&buf);
        }
    }
    Ok(result)
}

/// Writes or overwrites the entire content of a file with the provided string.
/// Creates the file if it doesn't exist.
pub fn write_file(path: &str, content: &str) -> FsOpsResult<()> {
    fs::write(path, content).map_err(|e| e.into())
}

/// Replaces a specific range of lines in a file with new content.
/// Line numbers are 1-indexed.
pub fn patch_file(
    path: &str,
    start_line: usize,
    end_line: usize,
    content: &str,
) -> FsOpsResult<()> {
    let input_file = fs::File::open(path)?;
    let reader = BufReader::new(input_file);
    let temp_path = format!("{}.tmp", path);
    let output_file = fs::File::create(&temp_path)?;
    let mut writer = BufWriter::new(output_file);

    let mut line_iter = reader.lines().enumerate();
    while let Some((idx, line_result)) = line_iter.next() {
        let line_num = idx + 1;
        let line = line_result?;
        if line_num < start_line {
            writeln!(writer, "{}", line)?;
        } else if line_num == start_line {
            // Write new content
            for new_line in content.lines() {
                writeln!(writer, "{}", new_line)?;
            }
            // Skip lines from start_line+1 to end_line
            for _ in (start_line + 1)..=end_line {
                let _ = line_iter.next();
            }
        } else if line_num > end_line {
            writeln!(writer, "{}", line)?;
        }
    }
    writer.flush()?;
    fs::rename(&temp_path, path)?;
    Ok(())
}

/// Copies a file or directory from source to destination.
/// Automatically detects if the source is a file or directory.
pub fn copy_file(source: &str, destination: &str) -> FsOpsResult<()> {
    if Path::new(source).is_dir() {
        dir::copy(source, destination, &dir::CopyOptions::new())?;
    } else {
        file::copy(source, destination, &file::CopyOptions::new())?;
    }
    Ok(())
}

/// Moves or renames a file or directory from source to destination.
pub fn move_file(source: &str, destination: &str) -> FsOpsResult<()> {
    fs::rename(source, destination).map_err(|e| e.into())
}

/// Deletes a file or directory at the specified path.
/// If recursive is true, deletes directories and their contents.
/// If recursive is false or None, only deletes files or empty directories.
pub fn delete_file(path: &str, recursive: Option<bool>) -> FsOpsResult<()> {
    let recursive = recursive.unwrap_or(false);
    if Path::new(path).is_dir() && recursive {
        fs::remove_dir_all(path).map_err(|e| e.into())
    } else if Path::new(path).is_file() {
        fs::remove_file(path).map_err(|e| e.into())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Path not found or not a file/directory",
        )
        .into())
    }
}

/// Lists the immediate contents of a directory, returning a list of file and subdirectory names.
pub fn list_dir(path: &str) -> FsOpsResult<Vec<String>> {
    let mut contents = Vec::new();
    for entry in fs::read_dir(path)? {
        if let Ok(entry) = entry {
            contents.push(entry.file_name().to_string_lossy().to_string());
        }
    }
    Ok(contents)
}

/// Recursively lists all files and directories under the specified path.
/// Returns a flat list of relative paths.
pub fn list_dir_recursive(path: &str) -> FsOpsResult<Vec<String>> {
    let mut contents = Vec::new();
    for entry in WalkDir::new(path) {
        if let Ok(entry) = entry {
            contents.push(entry.path().display().to_string());
        }
    }
    Ok(contents)
}

/// Creates a directory and all necessary parent directories at the specified path.
pub fn create_dir_recursive(path: &str) -> FsOpsResult<()> {
    fs::create_dir_all(path).map_err(|e| e.into())
}

/// Searches for files matching a glob pattern starting from the specified path.
/// Returns a list of matching file paths.
pub fn search_files(pattern: &str, path: &str) -> FsOpsResult<Vec<String>> {
    let pattern = format!("{}/{}", path.trim_end_matches('/'), pattern);
    let mut results = Vec::new();
    if let Ok(paths) = glob(&pattern) {
        for entry in paths {
            if let Ok(path) = entry {
                results.push(path.display().to_string());
            }
        }
    }
    Ok(results)
}

/// Searches for content in files using a regular expression pattern, starting from the specified path.
/// Returns matching lines with file paths and line numbers.
/// If path is a file, searches only that file. If a directory, searches recursively.
pub fn grep_search(pattern: &str, path: &str) -> FsOpsResult<Vec<String>> {
    let re = Regex::new(pattern)?;
    let mut results = Vec::new();
    if Path::new(path).is_file() {
        if let Ok(content) = fs::read_to_string(path) {
            for (i, line) in content.lines().enumerate() {
                if re.is_match(line) {
                    results.push(format!("{}:{}: {}", path, i + 1, line));
                }
            }
        }
    } else {
        for entry in WalkDir::new(path) {
            if let Ok(entry) = entry {
                if entry.file_type().is_file() {
                    if let Ok(content) = fs::read_to_string(entry.path()) {
                        for (i, line) in content.lines().enumerate() {
                            if re.is_match(line) {
                                results.push(format!(
                                    "{}:{}: {}",
                                    entry.path().display(),
                                    i + 1,
                                    line
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(results)
}

/// Gets metadata information about a file or directory, including size, modification time, and type.
pub fn get_metadata(path: &str) -> FsOpsResult<String> {
    let metadata = fs::metadata(path)?;
    let info = format!(
        "Size: {}, Modified: {:?}, Is dir: {}",
        metadata.len(),
        metadata
            .modified()
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH),
        metadata.is_dir()
    );
    Ok(info)
}

/// Replaces occurrences of old_string with new_string in a file.
/// If all_occurrences is true or None, replaces all matches. Otherwise, replaces only the first.
pub fn replace_in_file(
    path: &str,
    old_string: &str,
    new_string: &str,
    all_occurrences: Option<bool>,
) -> FsOpsResult<()> {
    let file = fs::File::open(path)?;
    let mmap = unsafe { Mmap::map(&file)? };
    let old_bytes = old_string.as_bytes();
    let new_bytes = new_string.as_bytes();
    let all = all_occurrences.unwrap_or(true);
    let temp_path = format!("{}.tmp", path);
    let output_file = fs::File::create(&temp_path)?;
    let mut writer = BufWriter::new(output_file);
    let finder = memmem::Finder::new(old_bytes);
    let mut start = 0;
    while let Some(pos) = finder.find(&mmap[start..]) {
        writer.write_all(&mmap[start..start + pos])?;
        writer.write_all(new_bytes)?;
        start += pos + old_bytes.len();
        if !all {
            writer.write_all(&mmap[start..])?;
            break;
        }
    }
    if all || start == 0 {
        writer.write_all(&mmap[start..])?;
    }
    writer.flush()?;
    fs::rename(&temp_path, path)?;
    Ok(())
}

/// Reads the entire content of a file as binary data.
pub fn read_binary_file(path: &str) -> FsOpsResult<Vec<u8>> {
    fs::read(path).map_err(|e| e.into())
}

/// Reads a portion of a file's content as binary data specified by offset and length.
pub fn read_binary_file_with_range(
    path: &str,
    offset: usize,
    length: usize,
) -> FsOpsResult<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = fs::File::open(path)?;
    file.seek(SeekFrom::Start(offset as u64))?;
    let mut buffer = vec![0; length];
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read);
    Ok(buffer)
}

/// Applies a diff patch to a specified file.
/// The diff should be in unified format for the file.
pub fn apply_diff(path: &str, diff: &str) -> FsOpsResult<()> {
    let corrected_diff = correct_diff_counts(diff);
    let patch = diffy::Patch::from_str(&corrected_diff)
        .map_err(|e| format!("Failed to parse diff: {}", e))?;

    if patch.hunks().is_empty() {
        return Ok(());
    }

    // Read the original file
    let original = read_file(path)?;

    // Apply the patch
    let patched =
        diffy::apply(&original, &patch).map_err(|e| format!("Failed to apply diff: {}", e))?;

    // Write back the patched content
    fs::write(path, patched)?;

    Ok(())
}

/// Applies a list of changes to a specified file.
/// Each change replaces old_string with new_string.
/// If occurrence is specified, replaces only that occurrence (1-indexed); otherwise, replaces all.
pub fn apply_changes(path: &str, changes: &[Change]) -> FsOpsResult<()> {
    let mut content = read_file(path)?;

    for change in changes {
        let Change { old_string, new_string, occurrence } = change;
        if let Some(occ) = occurrence {
            // Replace specific occurrence
            let mut count = 0;
            let mut result = String::new();
            let mut last_end = 0;
            while let Some(start) = content[last_end..].find(old_string) {
                count += 1;
                let start_abs = last_end + start;
                let end_abs = start_abs + old_string.len();
                if count == *occ {
                    result.push_str(&content[last_end..start_abs]);
                    result.push_str(new_string);
                    result.push_str(&content[end_abs..]);
                    content = result;
                    break;
                } else {
                    last_end = end_abs;
                }
            }
            if count < *occ {
                return Err(format!("Occurrence {} not found for '{}'", occ, old_string).into());
            }
        } else {
            // Replace all occurrences
            content = content.replace(old_string, new_string);
        }
    }

    fs::write(path, content)?;
    Ok(())
}

/// Corrects the count values in diff hunk headers to match the actual content.
/// This allows diffs with incorrect counts (common in manually created diffs) to be applied.
fn correct_diff_counts(diff: &str) -> String {
    let lines: Vec<&str> = diff.lines().collect();
    let mut result = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        if line.starts_with("@@ ") && line.contains(" @@") {
            // Parse hunk header
            if let Some(end) = line.find(" @@") {
                let header_part = &line[3..end];
                if let Some(comma_pos) = header_part.find(',') {
                    let start_part = &header_part[..comma_pos];
                    let count_part = &header_part[comma_pos + 1..];
                    if let Some(space_pos) = count_part.find(' ') {
                        let old_count_str = &count_part[..space_pos];
                        let new_part = &count_part[space_pos + 1..];
                        if let Some(plus_pos) = new_part.find('+') {
                            let new_count_str = &new_part[plus_pos + 1..];
                            // Parse counts (ignore them)
                            let _old_start: i32 = start_part.parse().unwrap_or(0);
                            let _old_count: usize = old_count_str.parse().unwrap_or(0);
                            let _new_start: i32 = new_part[..plus_pos].parse().unwrap_or(0);
                            let _new_count: usize = new_count_str.parse().unwrap_or(0);

                            // Count actual lines in hunk
                            let mut context_count = 0;
                            let mut remove_count = 0;
                            let mut add_count = 0;
                            let mut j = i + 1;
                            while j < lines.len() && !lines[j].starts_with("@@ ") {
                                let hunk_line = lines[j];
                                if hunk_line.starts_with(' ') {
                                    context_count += 1;
                                } else if hunk_line.starts_with('-') {
                                    remove_count += 1;
                                } else if hunk_line.starts_with('+') {
                                    add_count += 1;
                                }
                                j += 1;
                            }

                            // Correct counts
                            let corrected_old_count = context_count + remove_count;
                            let corrected_new_count = context_count + add_count;

                            // Rebuild header
                            let corrected_header = format!(
                                "@@ -{},{} +{},{} @@",
                                _old_start, corrected_old_count, _new_start, corrected_new_count
                            );
                            result.push(corrected_header);
                            i = j - 1; // Skip processed lines
                        } else {
                            result.push(line.to_string());
                        }
                    } else {
                        result.push(line.to_string());
                    }
                } else {
                    result.push(line.to_string());
                }
            } else {
                result.push(line.to_string());
            }
        } else {
            result.push(line.to_string());
        }
        i += 1;
    }

    result.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_grep_search_in_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        let content = "line 1\nline with pattern\nline 3\nanother pattern line";
        fs::write(&file_path, content).unwrap();

        let results = grep_search("pattern", &file_path.to_string_lossy()).unwrap();
        assert_eq!(results.len(), 2);
        assert!(results[0].contains("line with pattern"));
        assert!(results[1].contains("another pattern line"));
    }

    #[test]
    fn test_grep_search_in_directory() {
        let temp_dir = TempDir::new().unwrap();
        let file1_path = temp_dir.path().join("file1.txt");
        let file2_path = temp_dir.path().join("file2.txt");
        fs::write(&file1_path, "pattern in file1").unwrap();
        fs::write(&file2_path, "no pattern\npattern in file2").unwrap();

        let results = grep_search("pattern", &temp_dir.path().to_string_lossy()).unwrap();
        assert_eq!(results.len(), 3);
        assert!(
            results
                .iter()
                .any(|r| r.contains("file1.txt") && r.contains("pattern in file1"))
        );
        assert!(
            results
                .iter()
                .any(|r| r.contains("file2.txt") && r.contains("no pattern"))
        );
        assert!(
            results
                .iter()
                .any(|r| r.contains("file2.txt") && r.contains("pattern in file2"))
        );
    }

    #[test]
    fn test_grep_search_no_matches() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "line 1\nline 2").unwrap();

        let results = grep_search("nonexistent", &file_path.to_string_lossy()).unwrap();
        assert_eq!(results.len(), 0);
    }
}
