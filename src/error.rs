// SPDX-License-Identifier: GPL-3.0-or-later
use crate::options;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::{fmt, io};

#[derive(Debug)]
pub enum Error {
    Core(voidhw_core::Error),
    File { path: PathBuf, source: io::Error },
    Json(serde_json::Error),
    NotRoot,
    Options(options::Error),
    Output(io::Error),
    Run { command: String, source: io::Error },
    Status { command: String, status: ExitStatus },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(error) => write!(f, "{error}"),
            Self::File { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Json(error) => write!(f, "{error}"),
            Self::NotRoot => write!(f, "--apply needs root (use --dry-run to preview)"),
            Self::Options(error) => write!(f, "{error}"),
            Self::Output(error) => write!(f, "cannot write the output: {error}"),
            Self::Run { command, source } => write!(f, "{command}: {source}"),
            Self::Status { command, status } => write!(f, "{command} failed ({status})"),
        }
    }
}

impl std::error::Error for Error {}

impl From<voidhw_core::Error> for Error {
    fn from(error: voidhw_core::Error) -> Self {
        Self::Core(error)
    }
}

impl From<options::Error> for Error {
    fn from(error: options::Error) -> Self {
        Self::Options(error)
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// Only for what is printed; file errors carry their path.
impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Output(error)
    }
}
