use crate::META_FILE;
use crate::meta::{META_VERSION, MetaFile};
use crate::replace::replace_file;
use crate::style::{reason, show_controls, tip};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub fn resolve(directory: &Path, file: &Option<PathBuf>) -> PathBuf {
    match file {
        Some(file) => file.clone(),
        None if directory == Path::new(".") => META_FILE.into(),
        None => directory.join(META_FILE),
    }
}

pub fn load(path: &Path) -> Result<MetaFile, String> {
    let content = fs::read_to_string(path).map_err(|e| match e.kind() {
        ErrorKind::NotFound => {
            let tip = tip("create one with `gitter meta init` or `gitter meta dump`");
            format!("no metafile at {}{tip}", path.display())
        }
        _ => format!("cannot read metafile {}: {}", path.display(), reason(&e)),
    })?;
    let data: MetaFile = toml::from_str(&content).map_err(|e| {
        format!("invalid metafile {}: {}", path.display(), show_controls(&mistake(&content, &e)))
    })?;
    if data.version > META_VERSION {
        return Err(format!(
            "metafile {} has version {}, but this gitter supports up to {}",
            path.display(),
            data.version,
            META_VERSION
        ));
    }
    for repo in &data.repos {
        repo.validate()
            .map_err(|e| format!("invalid metafile {}: {}", path.display(), e))?;
    }
    Ok(data)
}

/// The message of an error, which quotes the line: not if that could have a password.
fn mistake(content: &str, error: &toml::de::Error) -> String {
    let text = error.to_string();
    if !(text.contains("://") && text.contains('@')) {
        return text.trim_end().to_string();
    }
    let start = error.span().map_or(0, |span| span.start);
    let line = content.bytes().take(start).filter(|byte| *byte == b'\n').count() + 1;
    format!("line {line}: {}", error.message())
}

/// Loads the metafile, or starts an empty one when it does not exist yet.
pub fn load_or_default(path: &Path) -> Result<MetaFile, String> {
    if path.exists() { load(path) } else { Ok(MetaFile::default()) }
}

pub fn write(path: &Path, data: &MetaFile) -> Result<(), String> {
    let data = MetaFile {
        version: data.needed_version(),
        repos: data.repos.clone(),
    };
    let content = toml::to_string_pretty(&data).map_err(|e| e.to_string())?;
    replace_file(path, content.as_bytes())
        .map_err(|e| format!("cannot write metafile {}: {}", path.display(), reason(&e)))
}
