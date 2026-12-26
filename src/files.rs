// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use std::fs::{self, File, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const MAX_BYTES: u64 = 1024 * 1024;
const DEFAULT_MODE: u32 = 0o644;

pub(crate) fn read(path: &Path) -> Result<String, Error> {
    let mut text = String::new();
    let file = File::open(path).map_err(|error| at(path, error))?;
    file.take(MAX_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|error| at(path, error))?;
    if u64::try_from(text.len()).is_ok_and(|len| len <= MAX_BYTES) {
        Ok(text)
    } else {
        Err(at(path, io::ErrorKind::FileTooLarge.into()))
    }
}

/// For sysfs and procfs, where any file may be missing or refuse to be read.
/// Longer files are cut.
pub(crate) fn read_if_possible(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    let file = File::open(path).ok()?;
    file.take(MAX_BYTES).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// The sorted paths in a folder.
pub(crate) fn list(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let entries = fs::read_dir(dir).map_err(|error| at(dir, error))?;
    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()
        .map_err(|error| at(dir, error))?;
    paths.sort();
    Ok(paths)
}

/// Replaces a file in one step, keeping its mode and creating its folder.
pub fn write(path: &Path, text: &str) -> Result<(), Error> {
    create_parent(path)?;
    let temporary = temporary_name(path);
    let result = write_new(&temporary, path, text).and_then(|()| fs::rename(&temporary, path));
    if let Err(error) = result {
        // It may not exist, and the first error is the one to report.
        let _ = fs::remove_file(&temporary);
        return Err(at(path, error));
    }
    Ok(())
}

pub(crate) fn create_parent(path: &Path) -> Result<(), Error> {
    let Some(dir) = path.parent() else {
        return Ok(());
    };
    fs::create_dir_all(dir).map_err(|error| at(dir, error))
}

pub(crate) fn at(path: &Path, source: io::Error) -> Error {
    let path = path.to_path_buf();
    Error::File { path, source }
}

fn write_new(temporary: &Path, path: &Path, text: &str) -> io::Result<()> {
    let mode = fs::metadata(path).map_or(DEFAULT_MODE, |m| m.permissions().mode() & 0o7777);
    let mut file = File::create(temporary)?;
    file.write_all(text.as_bytes())?;
    file.set_permissions(Permissions::from_mode(mode))?;
    file.sync_all()
}

fn temporary_name(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().display();
    path.with_file_name(format!(".{name}.voidhw.{}", std::process::id()))
}
