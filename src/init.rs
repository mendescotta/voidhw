// SPDX-License-Identifier: GPL-3.0-or-later
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Init {
    Runit,
    Dinit,
}

impl Init {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "runit" => Some(Self::Runit),
            "dinit" => Some(Self::Dinit),
            _ => None,
        }
    }

    pub fn detect(root: &Path) -> Option<Self> {
        if root.join("etc/dinit.d").is_dir() {
            Some(Self::Dinit)
        } else if root.join("etc/runit").is_dir() {
            Some(Self::Runit)
        } else {
            None
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Runit => "runit",
            Self::Dinit => "dinit",
        }
    }

    pub(crate) fn definition(self, service: &str) -> String {
        match self {
            Self::Runit => format!("/etc/sv/{service}"),
            Self::Dinit => format!("/etc/dinit.d/{service}"),
        }
    }

    /// The link that enables a service.
    pub(crate) fn link(self, service: &str) -> String {
        match self {
            Self::Runit => format!("/etc/runit/runsvdir/default/{service}"),
            Self::Dinit => format!("/etc/dinit.d/boot.d/{service}"),
        }
    }
}
