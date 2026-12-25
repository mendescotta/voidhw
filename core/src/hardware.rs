// SPDX-License-Identifier: GPL-3.0-or-later
use crate::cpu::Cpu;
use crate::device::{PciDevice, UsbDevice};
use crate::hypervisor::Hypervisor;
use alloc::vec::Vec;

const AMD: u16 = 0x1002;
const INTEL: u16 = 0x8086;
pub(crate) const NVIDIA: u16 = 0x10de;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chassis {
    Notebook,
    Desktop,
    Unknown,
}

impl Chassis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Notebook => "notebook",
            Self::Desktop => "desktop",
            Self::Unknown => "unknown",
        }
    }

    /// The numbers are SMBIOS chassis types.
    pub fn from_smbios(number: u32) -> Self {
        match number {
            8..=11 | 14 | 30..=32 => Self::Notebook,
            3..=7 | 13 | 15..=17 | 23 | 24 | 35 | 36 => Self::Desktop,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug)]
pub struct Hardware {
    pub pci: Vec<PciDevice>,
    pub usb: Vec<UsbDevice>,
    pub chassis: Chassis,
    pub cpu: Cpu,
    pub hypervisor: Option<Hypervisor>,
}

impl Hardware {
    /// An integrated GPU together with an NVIDIA one.
    pub fn has_hybrid_graphics(&self) -> bool {
        let has = |vendor| {
            let mut gpus = self.pci.iter().filter(|device| device.is_gpu());
            gpus.any(|gpu| gpu.vendor == vendor)
        };
        has(NVIDIA) && (has(INTEL) || has(AMD))
    }
}
