// SPDX-License-Identifier: GPL-3.0-or-later
//! Decides which packages, files and services a machine needs.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod cpu;
pub mod device;
pub mod error;
pub mod hardware;
pub mod hypervisor;
mod matching;
pub mod nvidia;
pub mod plan;
pub mod profile;

pub use error::Error;
