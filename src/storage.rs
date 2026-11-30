//! Storage boundary for platform-specific file access.
//!
//! The current organizer engine still uses native paths directly. New platform
//! integrations should target this contract instead of converting opaque Android
//! document URIs into fake filesystem paths.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

/// A stable reference understood by a particular storage backend.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum StorageRef {
    /// Native filesystem path, used by the existing Windows implementation.
    NativePath(PathBuf),
    /// Android Storage Access Framework document or tree URI.
    /// This value must only be interpreted by an Android SAF backend.
    DocumentUri(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageMetadata {
    pub name: String,
    pub is_dir: bool,
    pub is_file: bool,
    pub is_symlink: bool,
    pub size: u64,
    /// Seconds since the Unix epoch, when supplied by the provider.
    pub modified_unix_seconds: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageEntry {
    pub reference: StorageRef,
    pub metadata: StorageMetadata,
}

/// Operations required by the organizer. Implementations must never overwrite
/// an existing destination and must report unsupported provider operations.
pub trait StorageBackend {
    fn metadata(&self, item: &StorageRef) -> io::Result<StorageMetadata>;
    fn list_children(&self, directory: &StorageRef) -> io::Result<Vec<StorageEntry>>;
    fn open_read(&self, file: &StorageRef) -> io::Result<Box<dyn Read + Send>>;
    fn create_dir_all(&self, directory: &StorageRef) -> io::Result<()>;
    fn exists(&self, item: &StorageRef) -> io::Result<bool>;
    fn move_file(&self, source: &StorageRef, destination: &StorageRef) -> io::Result<()>;
    fn remove_file(&self, file: &StorageRef) -> io::Result<()>;
    fn remove_empty_dir(&self, directory: &StorageRef) -> io::Result<()>;
}

/// Native filesystem adapter. This is the compatibility backend for Windows
/// and other desktop platforms; it deliberately rejects SAF document URIs.
#[derive(Debug, Default, Clone, Copy)]
pub struct NativeFileSystem;

impl NativeFileSystem {
    fn path<'a>(&self, item: &'a StorageRef) -> io::Result<&'a std::path::Path> {
        match item {
            StorageRef::NativePath(path) => Ok(path.as_path()),
            StorageRef::DocumentUri(_) => Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "document URI requires an Android SAF storage backend",
            )),
        }
    }
}

impl StorageBackend for NativeFileSystem {
    fn metadata(&self, item: &StorageRef) -> io::Result<StorageMetadata> {
        let path = self.path(item)?;
        let metadata = fs::symlink_metadata(path)?;
        let name = path
            .file_name()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let modified_unix_seconds = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs());

        Ok(StorageMetadata {
            name,
            is_dir: metadata.is_dir(),
            is_file: metadata.is_file(),
            is_symlink: metadata.file_type().is_symlink(),
            size: metadata.len(),
            modified_unix_seconds,
        })
    }

    fn list_children(&self, directory: &StorageRef) -> io::Result<Vec<StorageEntry>> {
        let path = self.path(directory)?;
        let mut entries = Vec::new();
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let reference = StorageRef::NativePath(entry.path());
            let metadata = self.metadata(&reference)?;
            entries.push(StorageEntry { reference, metadata });
        }
        entries.sort_by(|left, right| {
            right.metadata.is_dir.cmp(&left.metadata.is_dir).then_with(|| {
                left.metadata.name.to_lowercase().cmp(&right.metadata.name.to_lowercase())
            })
        });
        Ok(entries)
    }

    fn open_read(&self, file: &StorageRef) -> io::Result<Box<dyn Read + Send>> {
        Ok(Box::new(fs::File::open(self.path(file)?)?))
    }

    fn create_dir_all(&self, directory: &StorageRef) -> io::Result<()> {
        fs::create_dir_all(self.path(directory)?)
    }

    fn exists(&self, item: &StorageRef) -> io::Result<bool> {
        match fs::symlink_metadata(self.path(item)?) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn move_file(&self, source: &StorageRef, destination: &StorageRef) -> io::Result<()> {
        crate::util::move_file(self.path(source)?, self.path(destination)?)
    }

    fn remove_file(&self, file: &StorageRef) -> io::Result<()> {
        fs::remove_file(self.path(file)?)
    }

    fn remove_empty_dir(&self, directory: &StorageRef) -> io::Result<()> {
        fs::remove_dir(self.path(directory)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_directory() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("tally-storage-test-{nonce}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn native_backend_lists_reads_and_moves_without_overwriting() {
        let root = temporary_directory();
        let source_path = root.join("report.txt");
        let destination_path = root.join("Documents").join("report.txt");
        fs::write(&source_path, b"storage contract").unwrap();

        let backend = NativeFileSystem;
        let root_ref = StorageRef::NativePath(root.clone());
        let source = StorageRef::NativePath(source_path.clone());
        let destination = StorageRef::NativePath(destination_path.clone());

        let children = backend.list_children(&root_ref).unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].metadata.name, "report.txt");

        let mut contents = Vec::new();
        backend.open_read(&source).unwrap().read_to_end(&mut contents).unwrap();
        assert_eq!(contents, b"storage contract");

        backend.create_dir_all(&StorageRef::NativePath(root.join("Documents"))).unwrap();
        backend.move_file(&source, &destination).unwrap();
        assert!(!backend.exists(&source).unwrap());
        assert!(backend.exists(&destination).unwrap());

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn native_backend_never_treats_document_uri_as_a_path() {
        let backend = NativeFileSystem;
        let uri = StorageRef::DocumentUri(
            "content://com.android.externalstorage.documents/tree/primary%3ADownload".into(),
        );
        let error = backend.metadata(&uri).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Unsupported);
    }
}
