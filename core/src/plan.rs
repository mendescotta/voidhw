// SPDX-License-Identifier: GPL-3.0-or-later
use crate::hardware::Hardware;
use crate::matching;
use crate::nvidia::Branches;
use crate::profile::{FileSpec, Match, Profile};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::Serialize;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct DeviceMatch {
    pub address: String,
    pub id: String,
    pub class: String,
    pub profile: Option<String>,
}

/// Installers read this as JSON, so the names and their order are fixed.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub chassis: String,
    pub cpu_vendor: String,
    pub hybrid_graphics: bool,
    pub hypervisor: Option<String>,
    pub devices: Vec<DeviceMatch>,
    pub profiles: Vec<String>,
    pub repos: Vec<String>,
    pub packages: Vec<String>,
    pub services: Vec<String>,
    pub files: Vec<FileSpec>,
    pub notes: Vec<String>,
}

pub fn build(hardware: &Hardware, profiles: &[Profile], branches: &Branches) -> Plan {
    let mut plan = Plan {
        chassis: hardware.chassis.as_str().to_string(),
        cpu_vendor: hardware.cpu.vendor.clone(),
        hybrid_graphics: hardware.has_hybrid_graphics(),
        hypervisor: hardware.hypervisor.map(|found| found.as_str().to_string()),
        ..Plan::default()
    };
    for device in &hardware.pci {
        let is_wanted = |m: &Match| matching::is_for_pci(m, device, hardware, branches);
        let profile = best(profiles, is_wanted);
        if profile.is_some() || device.is_gpu() {
            plan.devices.push(DeviceMatch {
                address: device.address.clone(),
                id: device.id(),
                class: device.class_code(),
                profile: profile.map(|profile| profile.id.clone()),
            });
        }
        plan.add(profile);
    }
    for device in &hardware.usb {
        let profile = best(profiles, |m| matching::is_for_usb(m, device, hardware));
        if let Some(profile) = profile {
            plan.devices.push(DeviceMatch {
                address: device.address.clone(),
                id: device.id(),
                class: "usb".into(),
                profile: Some(profile.id.clone()),
            });
        }
        plan.add(profile);
    }
    for profile in profiles {
        if matching::is_for_machine(&profile.matches, hardware) {
            plan.add(Some(profile));
        }
    }
    plan
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.packages.is_empty() && self.files.is_empty() && self.services.is_empty()
    }

    fn add(&mut self, profile: Option<&Profile>) {
        let Some(profile) = profile else { return };
        push_new(&mut self.profiles, core::slice::from_ref(&profile.id));
        push_new(&mut self.repos, &profile.repos);
        push_new(&mut self.packages, &profile.packages);
        push_new(&mut self.services, &profile.services);
        push_new(&mut self.files, &profile.files);
        push_new(&mut self.notes, &profile.notes);
    }
}

/// The matching profile with the highest priority, the first one on a tie.
fn best(profiles: &[Profile], is_wanted: impl Fn(&Match) -> bool) -> Option<&Profile> {
    let wanted = profiles
        .iter()
        .filter(|profile| is_wanted(&profile.matches));
    // max_by_key returns the last of equals.
    wanted.rev().max_by_key(|profile| profile.priority)
}

fn push_new<T: PartialEq + Clone>(list: &mut Vec<T>, items: &[T]) {
    for item in items {
        if !list.contains(item) {
            list.push(item.clone());
        }
    }
}
