// SPDX-License-Identifier: GPL-3.0-or-later
use alloc::format;
use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PciDevice {
    pub address: String,
    pub vendor: u16,
    pub device: u16,
    /// Base class, subclass and interface: 0x030000 is a VGA controller.
    pub class: u32,
}

impl PciDevice {
    /// Base class and subclass, the form used in profiles.
    pub fn class_code(&self) -> String {
        format!("{:04x}", self.class >> 8)
    }

    pub fn vendor_hex(&self) -> String {
        format!("{:04x}", self.vendor)
    }

    pub fn device_hex(&self) -> String {
        format!("{:04x}", self.device)
    }

    pub fn id(&self) -> String {
        format!("{:04x}:{:04x}", self.vendor, self.device)
    }

    /// VGA, 3D and other display controllers.
    pub fn is_gpu(&self) -> bool {
        matches!(self.class >> 8, 0x0300 | 0x0302 | 0x0380)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbDevice {
    pub address: String,
    pub vendor: u16,
    pub product: u16,
}

impl UsbDevice {
    pub fn id(&self) -> String {
        format!("{:04x}:{:04x}", self.vendor, self.product)
    }
}

/// A sysfs number, with or without "0x".
pub fn parse_hex(text: &str) -> Option<u32> {
    let text = text.trim();
    let digits = text.strip_prefix("0x").unwrap_or(text);
    u32::from_str_radix(digits, 16).ok()
}
