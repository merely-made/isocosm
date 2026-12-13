// Copyright 2026 Mark Alan Boykin
// SPDX-License-Identifier: MPL-2.0

use std::{
    fs::File,
    io::{self, Write},
    path::Path,
};

/// Publish complete save bytes by replacing the destination from its own directory.
pub fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    replace_with(
        path,
        bytes,
        |_, file, bytes| file.write_all(bytes),
        |_| Ok(()),
    )
}

/// Whether the old save is still safely authoritative if publication fails.
#[derive(Debug)]
pub enum PublicationError {
    NotPublished(io::Error),
    Uncertain(io::Error),
}

/// Replace a local save and confirm publication before reporting success.
/// After an uncertain result, reopen and verify the named save before trying
/// another write. Retrying against the previous in-memory state is unsafe.
pub fn replace_durable(path: &Path, bytes: &[u8]) -> Result<(), PublicationError> {
    let pending = stage(parent(path), bytes, |_, file, bytes| file.write_all(bytes))
        .map_err(PublicationError::NotPublished)?;
    publish_durable(pending, path)
}

fn replace_with<W, R>(path: &Path, bytes: &[u8], write: W, ready: R) -> io::Result<()>
where
    W: FnOnce(&Path, &mut File, &[u8]) -> io::Result<()>,
    R: FnOnce(&Path) -> io::Result<()>,
{
    let pending = stage(parent(path), bytes, write)?;
    ready(pending.as_ref())?;
    pending.persist(path).map_err(|error| error.error)
}

fn parent(path: &Path) -> &Path {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

fn stage<W>(parent: &Path, bytes: &[u8], write: W) -> io::Result<tempfile::TempPath>
where
    W: FnOnce(&Path, &mut File, &[u8]) -> io::Result<()>,
{
    let mut stage = tempfile::Builder::new()
        .prefix(".cosmograph-save-")
        .suffix(".pending")
        .tempfile_in(parent)?;
    let stage_path = stage.path().to_path_buf();
    write(&stage_path, stage.as_file_mut(), bytes)?;
    stage.as_file_mut().flush()?;
    stage.as_file().sync_all()?;
    // into_temp_path closes the complete, synchronized file before publication.
    Ok(stage.into_temp_path())
}

#[cfg(any(unix, windows))]
fn replacement_failure(pending: &Path, error: io::Error) -> PublicationError {
    // Same-directory replacement does not copy the staged file. If a backend
    // reports failure after moving it, the old in-memory cut is not authoritative.
    if pending.try_exists().is_ok_and(|exists| exists) {
        PublicationError::NotPublished(error)
    } else {
        PublicationError::Uncertain(error)
    }
}

#[cfg(unix)]
fn publish_durable(pending: tempfile::TempPath, path: &Path) -> Result<(), PublicationError> {
    let dir = File::open(parent(path)).map_err(PublicationError::NotPublished)?;
    pending
        .persist(path)
        .map_err(|error| replacement_failure(error.path.as_ref(), error.error))?;
    #[cfg(not(target_vendor = "apple"))]
    dir.sync_all().map_err(PublicationError::Uncertain)?;
    #[cfg(target_vendor = "apple")]
    {
        // On Apple, std's sync_all uses F_FULLFSYNC. First sync the directory
        // entry with fsync, then issue the full device flush on the new file.
        rustix::fs::fsync(&dir).map_err(|error| PublicationError::Uncertain(error.into()))?;
        File::options().write(true).open(path)
            .and_then(|file| file.sync_all())
            .map_err(PublicationError::Uncertain)?;
    }
    Ok(())
}

#[cfg(windows)]
fn publish_durable(pending: tempfile::TempPath, path: &Path) -> Result<(), PublicationError> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };

    let dir = parent(path)
        .canonicalize()
        .map_err(PublicationError::NotPublished)?;
    let absolute_name = |path: &Path| -> io::Result<Vec<u16>> {
        let name = path.file_name().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "save path has no file name")
        })?;
        let absolute = dir.join(name);
        let mut wide: Vec<u16> = absolute.as_os_str().encode_wide().collect();
        if wide.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "save path contains NUL",
            ));
        }
        wide.push(0);
        Ok(wide)
    };
    let source = absolute_name(pending.as_ref()).map_err(PublicationError::NotPublished)?;
    let destination = absolute_name(path).map_err(PublicationError::NotPublished)?;
    // SAFETY: both paths are NUL-terminated UTF-16 buffers kept live over this
    // synchronous call. The paths share one directory; copy fallback is disabled.
    let moved = unsafe {
        MoveFileExW(
            source.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if moved == 0 {
        return Err(replacement_failure(
            pending.as_ref(),
            io::Error::last_os_error(),
        ));
    }
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn publish_durable(_: tempfile::TempPath, _: &Path) -> Result<(), PublicationError> {
    Err(PublicationError::NotPublished(io::Error::new(
        io::ErrorKind::Unsupported,
        "durable save publication is unavailable on this platform",
    )))
}

// Exercise failures at the actual staging phases without replacing filesystem policy.
#[cfg(test)]
pub fn with_failures<W, R>(path: &Path, bytes: &[u8], write: W, ready: R) -> io::Result<()>
where
    W: FnOnce(&Path, &mut File, &[u8]) -> io::Result<()>,
    R: FnOnce(&Path) -> io::Result<()>,
{
    replace_with(path, bytes, write, ready)
}
