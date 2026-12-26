// SPDX-License-Identifier: GPL-3.0-or-later
use crate::device::PciDevice;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hypervisor {
    Vmware,
    Virtualbox,
    Qemu,
    Hyperv,
    Xen,
    Parallels,
    Other,
}

impl Hypervisor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Vmware => "vmware",
            Self::Virtualbox => "virtualbox",
            Self::Qemu => "qemu",
            Self::Hyperv => "hyperv",
            Self::Xen => "xen",
            Self::Parallels => "parallels",
            Self::Other => "other",
        }
    }
}

/// Looks at the firmware strings, then the virtual devices, then the CPU flag.
pub fn detect(dmi: &[String], pci: &[PciDevice], is_cpu_virtual: bool) -> Option<Hypervisor> {
    from_dmi(dmi)
        .or_else(|| pci.iter().find_map(|device| from_vendor(device.vendor)))
        .or(is_cpu_virtual.then_some(Hypervisor::Other))
}

fn from_dmi(dmi: &[String]) -> Option<Hypervisor> {
    let dmi: Vec<String> = dmi.iter().map(|text| text.to_ascii_lowercase()).collect();
    let has = |part: &str| dmi.iter().any(|text| text.contains(part));
    // Short names must be whole words: "Xenon" is a maker of real machines.
    let has_word = |word: &str| {
        let mut words = dmi
            .iter()
            .flat_map(|text| text.split(|c: char| !c.is_ascii_alphanumeric()));
        words.any(|found| found == word)
    };
    if has("vmware") {
        Some(Hypervisor::Vmware)
    } else if has("virtualbox") || has("innotek") {
        Some(Hypervisor::Virtualbox)
    } else if has("qemu") || has_word("kvm") || has_word("bochs") {
        Some(Hypervisor::Qemu)
    } else if has("parallels") {
        Some(Hypervisor::Parallels)
    } else if has_word("xen") {
        Some(Hypervisor::Xen)
    } else if has("microsoft") && has("virtual machine") {
        Some(Hypervisor::Hyperv)
    } else {
        None
    }
}

fn from_vendor(vendor: u16) -> Option<Hypervisor> {
    match vendor {
        0x15ad => Some(Hypervisor::Vmware),
        0x80ee => Some(Hypervisor::Virtualbox),
        0x1af4 | 0x1b36 | 0x1234 => Some(Hypervisor::Qemu),
        0x1414 => Some(Hypervisor::Hyperv),
        _ => None,
    }
}
