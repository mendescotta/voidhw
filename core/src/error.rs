// SPDX-License-Identifier: GPL-3.0-or-later
use alloc::string::String;
use core::fmt;

#[derive(Debug)]
pub enum Error {
    Name {
        profile: String,
        name: String,
    },
    Path {
        profile: String,
        path: String,
    },
    Toml {
        file: String,
        source: toml::de::Error,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name { profile, name } => {
                write!(f, "profile {profile}: invalid package or service '{name}'")
            }
            Self::Path { profile, path } => {
                write!(
                    f,
                    "profile {profile}: '{path}' is not a plain absolute path"
                )
            }
            Self::Toml { file, source } => write!(f, "{file}: {source}"),
        }
    }
}

impl core::error::Error for Error {}
