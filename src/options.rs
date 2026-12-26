// SPDX-License-Identifier: GPL-3.0-or-later
use crate::init::Init;
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;

pub const USAGE: &str = "\
voidhw - hardware-aware driver selection for Void Linux

Usage: voidhw [options]

Without options it only reports what this machine needs; nothing is changed.

  --apply            install the packages, write the config files and enable the services
  --dry-run          with --apply: print the steps instead of running them
  --json             print the plan as JSON
  --init dinit|runit force the init system for enabling services (default: detected under --root)
  --root DIR         the system to inspect and, with --apply, change (default /)
  --hardware-from DIR  read the hardware from DIR instead of --root; use it to configure an
                     install target (--root /mnt) for the machine that is running (--hardware-from /)
  --profiles DIR     extra profile files (*.toml); a profile with the same id replaces the built-in one
  --snapshot DIR     save the hardware description to DIR (for bug reports and tests) and exit
  -h, --help         show this help
  -V, --version      show the version
";

/// What to do about the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Changes {
    None,
    Preview,
    Make,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub changes: Changes,
    pub is_json: bool,
    pub root: PathBuf,
    pub hardware_from: Option<PathBuf>,
    pub init: Option<Init>,
    pub profiles: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Help,
    Version,
    Snapshot { root: PathBuf, target: PathBuf },
    Report(Options),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    DryRunAlone,
    Init(String),
    MissingValue(&'static str),
    Unknown(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DryRunAlone => write!(f, "--dry-run only makes sense with --apply"),
            Self::Init(name) => write!(f, "--init must be dinit or runit, not {name}"),
            Self::MissingValue(option) => write!(f, "{option} needs a value"),
            Self::Unknown(option) => write!(f, "unknown option {option}\n\n{USAGE}"),
        }
    }
}

impl std::error::Error for Error {}

pub fn parse(mut arguments: impl Iterator<Item = OsString>) -> Result<Action, Error> {
    let mut options = Options {
        changes: Changes::None,
        is_json: false,
        root: PathBuf::from("/"),
        hardware_from: None,
        init: None,
        profiles: None,
    };
    let (mut is_apply, mut is_dry_run, mut snapshot) = (false, false, None);
    while let Some(argument) = arguments.next() {
        let mut value = |option| arguments.next().ok_or(Error::MissingValue(option));
        match argument.to_string_lossy().as_ref() {
            "--apply" => is_apply = true,
            "--dry-run" => is_dry_run = true,
            "--json" => options.is_json = true,
            "--root" => options.root = value("--root")?.into(),
            "--hardware-from" => options.hardware_from = Some(value("--hardware-from")?.into()),
            "--init" => options.init = Some(parse_init(&value("--init")?.to_string_lossy())?),
            "--profiles" => options.profiles = Some(value("--profiles")?.into()),
            "--snapshot" => snapshot = Some(value("--snapshot")?.into()),
            "-h" | "--help" => return Ok(Action::Help),
            "-V" | "--version" => return Ok(Action::Version),
            unknown => return Err(Error::Unknown(unknown.into())),
        }
    }
    options.changes = match (is_apply, is_dry_run) {
        (false, false) => Changes::None,
        (false, true) => return Err(Error::DryRunAlone),
        (true, false) => Changes::Make,
        (true, true) => Changes::Preview,
    };
    let root = options.root.clone();
    Ok(match snapshot {
        Some(target) => Action::Snapshot { root, target },
        None => Action::Report(options),
    })
}

fn parse_init(name: &str) -> Result<Init, Error> {
    Init::from_name(name).ok_or_else(|| Error::Init(name.into()))
}
