// SPDX-License-Identifier: GPL-3.0-or-later
use crate::device::{PciDevice, UsbDevice};
use crate::hardware::{Hardware, NVIDIA};
use crate::nvidia::Branches;
use crate::profile::Match;
use alloc::string::String;

pub(crate) fn is_for_pci(
    wanted: &Match,
    device: &PciDevice,
    hardware: &Hardware,
    branches: &Branches,
) -> bool {
    names_pci_device(wanted)
        && wanted.usb.is_empty()
        && allows(&wanted.class, &device.class_code())
        && allows(&wanted.vendor, &device.vendor_hex())
        && allows(&wanted.device, &device.device_hex())
        && fits_nvidia(wanted, device, branches)
        && fits_machine(wanted, hardware)
}

pub(crate) fn is_for_usb(wanted: &Match, device: &UsbDevice, hardware: &Hardware) -> bool {
    !wanted.usb.is_empty() && allows(&wanted.usb, &device.id()) && fits_machine(wanted, hardware)
}

/// For profiles that name no device. One without any condition fits nothing.
pub(crate) fn is_for_machine(wanted: &Match, hardware: &Hardware) -> bool {
    !names_pci_device(wanted)
        && wanted.usb.is_empty()
        && names_machine(wanted)
        && fits_machine(wanted, hardware)
}

fn names_pci_device(wanted: &Match) -> bool {
    !wanted.class.is_empty()
        || !wanted.vendor.is_empty()
        || !wanted.device.is_empty()
        || wanted.nvidia_branch.is_some()
        || wanted.nvidia_unsupported
}

fn names_machine(wanted: &Match) -> bool {
    !wanted.cpu_vendor.is_empty()
        || !wanted.chassis.is_empty()
        || !wanted.vm.is_empty()
        || wanted.hybrid_graphics.is_some()
        || wanted.bare_metal.is_some()
}

fn fits_nvidia(wanted: &Match, device: &PciDevice, branches: &Branches) -> bool {
    if wanted.nvidia_branch.is_none() && !wanted.nvidia_unsupported {
        return true;
    }
    let branch = branches.find(&device.device_hex());
    device.vendor == NVIDIA
        && (wanted.nvidia_branch.is_none() || wanted.nvidia_branch.as_deref() == branch)
        && !(wanted.nvidia_unsupported && branch.is_some())
}

fn fits_machine(wanted: &Match, hardware: &Hardware) -> bool {
    let hypervisor = hardware.hypervisor.map_or("", |found| found.as_str());
    let is_hybrid = hardware.has_hybrid_graphics();
    let is_bare_metal = hardware.hypervisor.is_none();
    allows(&wanted.cpu_vendor, &hardware.cpu.vendor)
        && allows(&wanted.chassis, hardware.chassis.as_str())
        && allows(&wanted.vm, hypervisor)
        && wanted
            .hybrid_graphics
            .is_none_or(|value| value == is_hybrid)
        && wanted.bare_metal.is_none_or(|value| value == is_bare_metal)
}

/// An empty list sets no condition.
fn allows(list: &[String], value: &str) -> bool {
    list.is_empty() || list.iter().any(|item| item.eq_ignore_ascii_case(value))
}
