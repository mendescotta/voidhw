// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

pub mod apply;
pub mod error;
pub mod files;
pub mod init;
pub mod options;
pub mod report;
pub mod scan;
pub mod snapshot;

pub use error::Error;

use options::{Action, Changes, Options};
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use voidhw_core::nvidia::Branches;
use voidhw_core::plan;
use voidhw_core::profile::{self, Profile};

/// Carries out a command line, writing what it has to say to `out`.
pub fn run(arguments: impl Iterator<Item = OsString>, out: &mut impl Write) -> Result<(), Error> {
    match options::parse(arguments)? {
        Action::Help => write!(out, "{}", options::USAGE)?,
        Action::Version => writeln!(out, "voidhw {}", env!("CARGO_PKG_VERSION"))?,
        Action::Snapshot { root, target } => {
            snapshot::write(&root, &target)?;
            let target = target.display();
            writeln!(out, "hardware description saved to {target}")?;
        }
        Action::Report(options) => report(&options, out)?,
    }
    Ok(())
}

fn report(options: &Options, out: &mut impl Write) -> Result<(), Error> {
    let source = options.hardware_from.as_ref().unwrap_or(&options.root);
    let hardware = scan::hardware(source)?;
    let profiles = load_profiles(options.profiles.as_deref())?;
    let plan = plan::build(&hardware, &profiles, &Branches::embedded()?);
    if options.is_json {
        writeln!(out, "{}", serde_json::to_string_pretty(&plan)?)?;
    } else {
        write!(out, "{}", report::text(&hardware, &plan))?;
        if options.changes == Changes::None && !plan.is_empty() {
            writeln!(out, "\n{}", report::APPLY_HINT)?;
        }
    }

    let title = match options.changes {
        Changes::None => return Ok(()),
        Changes::Preview => "Would do",
        Changes::Make if !is_root() => return Err(Error::NotRoot),
        Changes::Make => "Done",
    };
    let steps = apply::apply(&plan, options)?;
    if !options.is_json {
        writeln!(out, "\n{title}:")?;
        for step in steps {
            writeln!(out, "  {step}")?;
        }
    }
    Ok(())
}

/// The built-in profiles and those in `dir`, in the order of the file names.
fn load_profiles(dir: Option<&Path>) -> Result<Vec<Profile>, Error> {
    let mut profiles = profile::embedded()?;
    let Some(dir) = dir else {
        return Ok(profiles);
    };
    for path in files::list(dir)? {
        if path
            .extension()
            .is_some_and(|extension| extension == "toml")
        {
            let text = files::read(&path)?;
            let new = profile::parse(&path.to_string_lossy(), &text)?;
            profile::merge(&mut profiles, new);
        }
    }
    Ok(profiles)
}

fn is_root() -> bool {
    let status = files::read_if_possible(Path::new("/proc/self/status")).unwrap_or_default();
    let ids = status.lines().find_map(|line| line.strip_prefix("Uid:"));
    let effective = ids.and_then(|ids| ids.split_whitespace().nth(1));
    effective == Some("0")
}
