// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use crate::{files, scan};
use std::path::Path;
use voidhw_core::cpu;

const PCI_FILES: [&str; 3] = ["vendor", "device", "class"];
const USB_FILES: [&str; 2] = ["idVendor", "idProduct"];

/// Copies what a scan reads, and nothing that identifies the machine.
pub fn write(root: &Path, target: &Path) -> Result<(), Error> {
    for (bus, names) in [("pci", &PCI_FILES[..]), ("usb", &USB_FILES)] {
        for device in scan::devices(root, bus)? {
            let name = device.file_name().unwrap_or_default();
            let copy = target.join("sys/bus").join(bus).join("devices").join(name);
            copy_files(&device, &copy, names)?;
        }
    }
    let (from, to) = (root.join(scan::DMI), target.join(scan::DMI));
    copy_files(&from, &to, &[scan::CHASSIS])?;
    copy_files(&from, &to, &scan::DMI_NAMES)?;
    if let Some(text) = files::read_if_possible(&root.join(scan::CPUINFO)) {
        files::write(&target.join(scan::CPUINFO), &cpu::summary(&text))?;
    }
    Ok(())
}

fn copy_files(from: &Path, to: &Path, names: &[&str]) -> Result<(), Error> {
    for name in names {
        if let Some(text) = files::read_if_possible(&from.join(name)) {
            files::write(&to.join(name), &text)?;
        }
    }
    Ok(())
}
