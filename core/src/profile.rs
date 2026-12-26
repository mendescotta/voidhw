// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

const EMBEDDED: [(&str, &str); 5] = [
    ("gpu.toml", include_str!("../../data/profiles/gpu.toml")),
    (
        "nvidia.toml",
        include_str!("../../data/profiles/nvidia.toml"),
    ),
    (
        "network.toml",
        include_str!("../../data/profiles/network.toml"),
    ),
    (
        "system.toml",
        include_str!("../../data/profiles/system.toml"),
    ),
    ("vm.toml", include_str!("../../data/profiles/vm.toml")),
];

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct FileSpec {
    pub path: String,
    pub content: String,
}

/// Every field that is set must hold; a list holds if any of its items does.
/// Ids are four hex digits, and "vendor:product" for USB.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Match {
    /// PCI base class and subclass.
    pub class: Vec<String>,
    pub vendor: Vec<String>,
    pub device: Vec<String>,
    pub usb: Vec<String>,
    /// "current", "580", "470" or "390".
    pub nvidia_branch: Option<String>,
    /// NVIDIA GPUs that no driver in Void supports.
    pub nvidia_unsupported: bool,
    pub cpu_vendor: Vec<String>,
    /// "notebook" or "desktop".
    pub chassis: Vec<String>,
    pub hybrid_graphics: Option<bool>,
    /// The names in `Hypervisor::as_str`.
    pub vm: Vec<String>,
    pub bare_metal: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub desc: String,
    /// The highest one that matches a device wins.
    pub priority: i32,
    #[serde(rename = "match")]
    pub matches: Match,
    pub packages: Vec<String>,
    /// Extra repositories: "nonfree".
    pub repos: Vec<String>,
    /// Names of runit or dinit services.
    pub services: Vec<String>,
    pub files: Vec<FileSpec>,
    /// Advice for the user.
    pub notes: Vec<String>,
}

#[derive(Deserialize)]
struct ProfileFile {
    #[serde(default)]
    profile: Vec<Profile>,
}

/// `file` is named in errors.
pub fn parse(file: &str, text: &str) -> Result<Vec<Profile>, Error> {
    let parsed: ProfileFile = toml::from_str(text).map_err(|source| Error::Toml {
        file: file.into(),
        source,
    })?;
    for profile in &parsed.profile {
        check(profile)?;
    }
    Ok(parsed.profile)
}

pub fn embedded() -> Result<Vec<Profile>, Error> {
    let mut profiles = Vec::new();
    for (file, text) in EMBEDDED {
        profiles.extend(parse(file, text)?);
    }
    Ok(profiles)
}

/// Adds profiles; one with a known id replaces the old one.
pub fn merge(profiles: &mut Vec<Profile>, new: Vec<Profile>) {
    for profile in new {
        profiles.retain(|old| old.id != profile.id);
        profiles.push(profile);
    }
}

/// These values become paths and arguments of a command that runs as root.
fn check(profile: &Profile) -> Result<(), Error> {
    let mut names = profile.packages.iter().chain(&profile.services);
    if let Some(name) = names.find(|name| !is_name(name)) {
        return Err(Error::Name {
            profile: profile.id.clone(),
            name: name.clone(),
        });
    }
    if let Some(file) = profile.files.iter().find(|file| !is_plain_path(&file.path)) {
        return Err(Error::Path {
            profile: profile.id.clone(),
            path: file.path.clone(),
        });
    }
    Ok(())
}

fn is_name(name: &str) -> bool {
    let is_allowed = |c: char| c.is_ascii_alphanumeric() || "+-._".contains(c);
    name.starts_with(|c: char| c.is_ascii_alphanumeric()) && name.chars().all(is_allowed)
}

fn is_plain_path(path: &str) -> bool {
    let is_part = |part: &str| !matches!(part, "" | "." | "..") && !part.contains('\0');
    path.strip_prefix('/')
        .is_some_and(|rest| rest.split('/').all(is_part))
}
