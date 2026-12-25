// SPDX-License-Identifier: GPL-3.0-or-later
//! The first processor in /proc/cpuinfo; the others are alike.
use alloc::string::{String, ToString};

const HYPERVISOR: &str = "hypervisor";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cpu {
    /// GenuineIntel, AuthenticAMD, ... or "".
    pub vendor: String,
    pub is_virtual: bool,
}

pub fn parse(cpuinfo: &str) -> Cpu {
    let mut cpu = Cpu::default();
    for (key, value) in fields(cpuinfo) {
        match key {
            "vendor_id" => cpu.vendor = value.to_string(),
            "flags" => cpu.is_virtual = value.split_whitespace().any(|flag| flag == HYPERVISOR),
            _ => {}
        }
    }
    cpu
}

/// The part of the file that detection needs, without anything identifying.
pub fn summary(cpuinfo: &str) -> String {
    let mut text = String::new();
    for line in first_processor(cpuinfo) {
        if line.starts_with("vendor_id") || line.starts_with("model name") {
            text.push_str(line);
            text.push('\n');
        }
    }
    if parse(cpuinfo).is_virtual {
        text.push_str("flags\t\t: hypervisor\n");
    }
    text
}

fn fields(cpuinfo: &str) -> impl Iterator<Item = (&str, &str)> {
    first_processor(cpuinfo)
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim(), value.trim()))
}

fn first_processor(cpuinfo: &str) -> impl Iterator<Item = &str> {
    cpuinfo.lines().take_while(|line| !line.trim().is_empty())
}
