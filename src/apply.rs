// SPDX-License-Identifier: GPL-3.0-or-later
//! The only module that changes the system.
use crate::error::Error;
use crate::files;
use crate::init::Init;
use crate::options::{Changes, Options};
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use voidhw_core::plan::Plan;
use voidhw_core::profile::FileSpec;

const NONFREE: &str = "nonfree";
const NONFREE_PACKAGE: &str = "void-repo-nonfree";

struct Target<'a> {
    root: &'a Path,
    is_dry_run: bool,
    steps: Vec<String>,
}

/// Returns what was done, or in a preview what would be.
pub fn apply(plan: &Plan, options: &Options) -> Result<Vec<String>, Error> {
    let mut target = Target {
        root: &options.root,
        is_dry_run: options.changes != Changes::Make,
        steps: Vec::new(),
    };
    if plan.repos.iter().any(|repo| repo == NONFREE) {
        target.add_nonfree()?;
    }
    target.install(&plan.packages)?;
    for file in &plan.files {
        target.write(file)?;
    }
    if !plan.services.is_empty() {
        let init = options.init.or_else(|| Init::detect(&options.root));
        target.enable(&plan.services, init)?;
    }
    Ok(target.steps)
}

impl Target<'_> {
    fn add_nonfree(&mut self) -> Result<(), Error> {
        if !self.is_dry_run && self.is_installed(NONFREE_PACKAGE) {
            return Ok(());
        }
        self.run_install(&[NONFREE_PACKAGE])
    }

    fn install(&mut self, packages: &[String]) -> Result<(), Error> {
        let mut missing = Vec::new();
        for package in packages {
            if !self.is_dry_run && self.is_installed(package) {
                let step = format!("skip: {package} is already installed");
                self.steps.push(step);
            } else {
                missing.push(package.as_str());
            }
        }
        if missing.is_empty() {
            return Ok(());
        }
        self.run_install(&missing)
    }

    fn run_install(&mut self, packages: &[&str]) -> Result<(), Error> {
        let mut command = Command::new("xbps-install");
        command.arg("-Sy");
        if self.root != Path::new("/") {
            command.arg("-r").arg(self.root);
        }
        command.args(packages);
        let description = describe(&command);
        self.steps.push(format!("run: {description}"));
        if self.is_dry_run {
            return Ok(());
        }
        match command.status() {
            Ok(status) if status.success() => Ok(()),
            Ok(status) => Err(Error::Status {
                command: description,
                status,
            }),
            Err(source) => Err(Error::Run {
                command: description,
                source,
            }),
        }
    }

    /// If the query fails, the installation is tried and reports why.
    fn is_installed(&self, package: &str) -> bool {
        Command::new("xbps-query")
            .arg("-r")
            .arg(self.root)
            .args(["-p", "state", package])
            .output()
            .is_ok_and(|output| output.status.success() && output.stdout == b"installed\n")
    }

    fn write(&mut self, file: &FileSpec) -> Result<(), Error> {
        let path = self.path(&file.path);
        self.steps.push(format!("write: {}", path.display()));
        if self.is_dry_run {
            return Ok(());
        }
        files::write(&path, &file.content)
    }

    fn enable(&mut self, services: &[String], init: Option<Init>) -> Result<(), Error> {
        let Some(init) = init else {
            self.steps.push(format!(
                "skip: cannot tell the init system under {}, not enabling: {}",
                self.root.display(),
                services.join(" ")
            ));
            return Ok(());
        };
        for service in services {
            self.enable_service(service, init)?;
        }
        Ok(())
    }

    fn enable_service(&mut self, service: &str, init: Init) -> Result<(), Error> {
        let definition = init.definition(service);
        let link = self.path(&init.link(service));
        let step = format!("enable: {} -> {definition}", link.display());
        if self.is_dry_run {
            // The package that brings the service may not be installed yet.
            self.steps.push(step);
            return Ok(());
        }
        let path = self.path(&definition);
        if !path.try_exists().map_err(|error| files::at(&path, error))? {
            let init = init.name();
            let step = format!("skip: {service} has no {init} service ({definition})");
            self.steps.push(step);
            return Ok(());
        }
        self.steps.push(step);
        files::create_parent(&link)?;
        match symlink(&definition, &link) {
            Err(error) if error.kind() != ErrorKind::AlreadyExists => Err(files::at(&link, error)),
            _ => Ok(()),
        }
    }

    fn path(&self, absolute: &str) -> PathBuf {
        self.root.join(absolute.trim_start_matches('/'))
    }
}

fn describe(command: &Command) -> String {
    let words = std::iter::once(command.get_program()).chain(command.get_args());
    let words: Vec<_> = words.map(|word| word.to_string_lossy()).collect();
    words.join(" ")
}
