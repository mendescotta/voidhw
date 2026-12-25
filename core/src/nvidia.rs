// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

const FILE: &str = "nvidia-branches.toml";
const TABLE: &str = include_str!("../../data/nvidia-branches.toml");
const NEWEST_FIRST: [&str; 4] = ["current", "580", "470", "390"];

/// Which GPUs each driver branch in Void supports.
pub struct Branches(BTreeMap<String, Vec<String>>);

impl Branches {
    pub fn embedded() -> Result<Self, Error> {
        toml::from_str(TABLE)
            .map(Self)
            .map_err(|source| Error::Toml {
                file: FILE.into(),
                source,
            })
    }

    /// The newest branch for a device id, such as "2191".
    pub fn find(&self, device: &str) -> Option<&'static str> {
        let supports = |branch: &str| {
            let devices = self.0.get(branch);
            devices.is_some_and(|ids| ids.iter().any(|id| id.eq_ignore_ascii_case(device)))
        };
        NEWEST_FIRST.into_iter().find(|branch| supports(branch))
    }
}
