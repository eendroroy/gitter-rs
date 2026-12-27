use git2::Repository;
use std::fs;
#[cfg(unix)]
use std::os::unix::prelude::MetadataExt;
use std::path::{Path, PathBuf};

#[cfg(unix)]
const BLOCK_SIZE: u64 = 512;

/// Bytes that the repository data takes up on disk.
pub fn get_repo_size(repository: &Repository) -> usize {
    let path: PathBuf = repository.path().into();

    if let Ok(metadata) = fs::metadata(&path)
        && !metadata.is_dir()
    {
        let file_size = {
            #[cfg(unix)]
            {
                // On Unix, use actual allocated blocks (counts sparse files accurately)
                (metadata.blocks() * BLOCK_SIZE) as usize
            }
            #[cfg(not(unix))]
            {
                // On Windows/other platforms, fallback to standard file length
                metadata.len() as usize
            }
        };

        let common_path: PathBuf = repository.commondir().into();
        return file_size + walk_dir_disk_size(&common_path);
    }

    walk_dir_disk_size(&path)
}

fn walk_dir_disk_size(path: &Path) -> usize {
    let mut total_size = 0;
    let mut pending = vec![path.to_path_buf()];

    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                pending.push(entry.path());
            } else if let Ok(metadata) = entry.metadata() {
                total_size += {
                    #[cfg(unix)]
                    {
                        (metadata.blocks() * BLOCK_SIZE) as usize
                    }
                    #[cfg(not(unix))]
                    {
                        metadata.len() as usize
                    }
                };
            }
        }
    }

    total_size
}

/// In the largest unit that fits, with at most one decimal: `512`, `120K`, `6.7M`.
pub fn humanize_size(bytes: usize) -> String {
    let mut value = bytes as f64;
    let mut unit = "";
    for next in ["K", "M", "G", "T"] {
        // What would be rounded to 1024 is one of the next unit.
        if (value * 10.0).round() < 10240.0 {
            break;
        }
        value /= 1024.0;
        unit = next;
    }
    format!("{}{unit}", (value * 10.0).round() / 10.0)
}

#[cfg(test)]
mod tests {
    use super::humanize_size;

    #[test]
    fn sizes_have_at_most_one_decimal() {
        const K: usize = 1024;
        for (bytes, expected) in [
            (0, "0"),
            (1, "1"),
            (1023, "1023"),
            (K, "1K"),
            (K + 512, "1.5K"),
            (120 * K, "120K"),
            // No decimal where it would be a zero.
            (2 * K + 20, "2K"),
            (7_041_024, "6.7M"),
            // Not `1024K` or `1024M`.
            (K * K - 1, "1M"),
            (1023 * K + 900, "1023.9K"),
            (K * K, "1M"),
            (K * K * K - 1, "1G"),
            (K * K * K, "1G"),
            (K * K * K * K, "1T"),
            (5000 * K * K * K * K, "5000T"),
        ] {
            assert_eq!(humanize_size(bytes), expected, "{bytes}");
        }
    }
}
