// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::Error;
use crate::files;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use voidhw_core::device::{self, PciDevice, UsbDevice};
use voidhw_core::hardware::{Chassis, Hardware};
use voidhw_core::{cpu, hypervisor};

pub(crate) const CPUINFO: &str = "proc/cpuinfo";
pub(crate) const DMI: &str = "sys/class/dmi/id";
pub(crate) const CHASSIS: &str = "chassis_type";
pub(crate) const DMI_NAMES: [&str; 3] = ["sys_vendor", "product_name", "bios_vendor"];

/// Reads sysfs and procfs under `root`. What cannot be read counts as absent.
pub fn hardware(root: &Path) -> Result<Hardware, Error> {
    let pci: Vec<_> = devices(root, "pci")?
        .iter()
        .filter_map(|path| pci(path))
        .collect();
    let usb: Vec<_> = devices(root, "usb")?
        .iter()
        .filter_map(|path| usb(path))
        .collect();
    let cpu = cpu::parse(&files::read_if_possible(&root.join(CPUINFO)).unwrap_or_default());

    let dmi = |name| files::read_if_possible(&root.join(DMI).join(name));
    let chassis = dmi(CHASSIS).and_then(|text| text.trim().parse().ok());
    let names: Vec<String> = DMI_NAMES.into_iter().filter_map(dmi).collect();
    let hypervisor = hypervisor::detect(&names, &pci, cpu.is_virtual);
    Ok(Hardware {
        pci,
        usb,
        chassis: chassis.map_or(Chassis::Unknown, Chassis::from_smbios),
        cpu,
        hypervisor,
    })
}

/// The device folders of a bus. A machine without that bus has none.
pub(crate) fn devices(root: &Path, bus: &str) -> Result<Vec<PathBuf>, Error> {
    match files::list(&root.join("sys/bus").join(bus).join("devices")) {
        Err(Error::File { source, .. }) if source.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        result => result,
    }
}

fn pci(path: &Path) -> Option<PciDevice> {
    Some(PciDevice {
        address: name(path)?,
        vendor: id(&path.join("vendor"))?,
        device: id(&path.join("device"))?,
        class: number(&path.join("class"))?,
    })
}

fn usb(path: &Path) -> Option<UsbDevice> {
    Some(UsbDevice {
        address: name(path)?,
        vendor: id(&path.join("idVendor"))?,
        product: id(&path.join("idProduct"))?,
    })
}

fn name(path: &Path) -> Option<String> {
    Some(path.file_name()?.to_string_lossy().into_owned())
}

fn id(path: &Path) -> Option<u16> {
    u16::try_from(number(path)?).ok()
}

fn number(path: &Path) -> Option<u32> {
    device::parse_hex(&files::read_if_possible(path)?)
}
