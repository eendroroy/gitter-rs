//! Writes a file in one step, so that nobody is left with half of it.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Writes a new file next to the one at `path`, and then puts it in its place. If that fails, the
/// old one is unchanged. Its permissions stay, and if it is a symbolic link, that stays too.
pub fn replace_file(path: &Path, content: &[u8]) -> io::Result<()> {
    let old = match fs::metadata(path) {
        Ok(old) if old.is_file() => {
            // Replacing works for a file that must not be changed, too.
            OpenOptions::new().write(true).open(path)?;
            Some(old)
        }
        // Such as `/dev/stdout`, or a directory, which is an error.
        Ok(_) => return fs::write(path, content),
        // There is nothing to lose, and a link may lead to a file that does not exist yet.
        Err(e) if e.kind() == ErrorKind::NotFound && path.is_symlink() => {
            return fs::write(path, content);
        }
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let path = if path.is_symlink() { path.canonicalize()? } else { path.to_path_buf() };

    let new = name_for_new(&path);
    // Not through a link that somebody else put there.
    let file = OpenOptions::new().write(true).create_new(true).open(&new)?;
    let result = fill(file, old, content).and_then(|()| fs::rename(&new, &path));
    if result.is_err() {
        let _ = fs::remove_file(&new);
    }
    result
}

/// In the same directory, as a file cannot be renamed to another disk.
fn name_for_new(path: &Path) -> PathBuf {
    let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}-{time}.new", std::process::id()));
    path.with_file_name(name)
}

fn fill(mut file: File, old: Option<fs::Metadata>, content: &[u8]) -> io::Result<()> {
    // Before the content, which others may not be allowed to read.
    if let Some(old) = old {
        file.set_permissions(old.permissions())?;
    }
    file.write_all(content)?;
    match file.sync_all() {
        // Some network drives cannot do this.
        Err(e) if matches!(e.kind(), ErrorKind::Unsupported | ErrorKind::InvalidInput) => Ok(()),
        result => result,
    }
}
