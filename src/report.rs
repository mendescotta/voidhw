// SPDX-License-Identifier: GPL-3.0-or-later
use voidhw_core::hardware::Hardware;
use voidhw_core::plan::Plan;

pub(crate) const APPLY_HINT: &str =
    "Run with --apply to make these changes (add --dry-run to preview).";

pub fn text(hardware: &Hardware, plan: &Plan) -> String {
    let mut lines = machine(plan);
    lines.push("\nDevices:".into());
    lines.extend(devices(hardware, plan));
    if plan.is_empty() {
        lines.push("\nNothing to install.".into());
    } else {
        lines.extend(changes(plan));
    }
    lines.join("\n") + "\n"
}

fn machine(plan: &Plan) -> Vec<String> {
    let cpu = match plan.cpu_vendor.as_str() {
        "" => "unknown",
        vendor => vendor,
    };
    let mut lines = vec![format!("Machine: {} (CPU {cpu})", plan.chassis)];
    if let Some(hypervisor) = &plan.hypervisor {
        lines.push(format!("Virtual machine: {hypervisor}"));
    }
    if plan.hybrid_graphics {
        lines.push("Graphics: hybrid (integrated + NVIDIA)".into());
    }
    lines
}

fn devices(hardware: &Hardware, plan: &Plan) -> Vec<String> {
    if plan.devices.is_empty() {
        return vec!["  (none needing a profile)".into()];
    }
    let is_gpu = |address: &str| {
        let mut gpus = hardware.pci.iter().filter(|device| device.is_gpu());
        gpus.any(|gpu| gpu.address == address)
    };
    let describe = |device: &voidhw_core::plan::DeviceMatch| {
        let kind = if is_gpu(&device.address) { "GPU " } else { "" };
        let profile = device.profile.as_deref().unwrap_or("no profile");
        format!("  {} {kind}{} -> {profile}", device.address, device.id)
    };
    plan.devices.iter().map(describe).collect()
}

fn changes(plan: &Plan) -> Vec<String> {
    let mut lines = Vec::new();
    if !plan.repos.is_empty() {
        lines.push(format!("\nRepositories: {}", plan.repos.join(", ")));
    }
    if !plan.packages.is_empty() {
        lines.push(format!("Packages:     {}", plan.packages.join(" ")));
    }
    for file in &plan.files {
        lines.push(format!("File:         {}", file.path));
    }
    if !plan.services.is_empty() {
        lines.push(format!("Services:     {}", plan.services.join(" ")));
    }
    for note in &plan.notes {
        lines.push(format!("Note:         {note}"));
    }
    lines
}
