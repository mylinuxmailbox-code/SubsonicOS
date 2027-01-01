//! Sysfs / procfs ARM64 hardware detector and conservative Alpine package recommender.
//! Never guesses arbitrary driver binaries or downloads unverified scripts.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceClass {
    Cpu,
    Gpu,
    Network,
    Audio,
    Bluetooth,
    Storage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareDevice {
    pub class: DeviceClass,
    pub name: String,
    pub driver: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageProposal {
    pub device_name: String,
    pub package: String,
    pub repository: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HardwareReport {
    pub arch: String,
    pub cpu_model: String,
    pub devices: Vec<HardwareDevice>,
}

impl HardwareReport {
    pub fn scan_system() -> Self {
        Self::scan_roots(
            Path::new("/proc/cpuinfo"),
            Path::new("/sys/class/drm"),
            Path::new("/sys/class/net"),
            Path::new("/sys/class/sound"),
            Path::new("/sys/class/bluetooth"),
        )
    }

    pub fn scan_roots(
        cpuinfo: &Path,
        drm_root: &Path,
        net_root: &Path,
        sound_root: &Path,
        bt_root: &Path,
    ) -> Self {
        let mut devices = Vec::new();
        let cpu_model = fs::read_to_string(cpuinfo)
            .map(|s| parse_cpu_model(&s))
            .unwrap_or_else(|_| "unknown".to_string());

        if let Ok(entries) = fs::read_dir(drm_root) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with("card") && !name.contains('-') {
                    let driver = read_driver_basename(&e.path().join("device/driver"));
                    devices.push(HardwareDevice {
                        class: DeviceClass::Gpu,
                        name,
                        driver,
                    });
                }
            }
        }

        if let Ok(entries) = fs::read_dir(net_root) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name == "lo" {
                    continue;
                }
                let driver = read_driver_basename(&e.path().join("device/driver"));
                devices.push(HardwareDevice {
                    class: DeviceClass::Network,
                    name,
                    driver,
                });
            }
        }

        if let Ok(entries) = fs::read_dir(sound_root) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with("card") {
                    devices.push(HardwareDevice {
                        class: DeviceClass::Audio,
                        name,
                        driver: None,
                    });
                }
            }
        }

        if let Ok(entries) = fs::read_dir(bt_root) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.starts_with("hci") {
                    devices.push(HardwareDevice {
                        class: DeviceClass::Bluetooth,
                        name,
                        driver: None,
                    });
                }
            }
        }

        devices.sort_by(|a, b| a.name.cmp(&b.name));
        Self {
            arch: std::env::consts::ARCH.to_string(),
            cpu_model,
            devices,
        }
    }

    /// Map detected devices to trusted Alpine signed packages only when strictly justified.
    pub fn propose_packages(&self) -> Vec<PackageProposal> {
        let mut proposals = Vec::new();
        for dev in &self.devices {
            match (dev.class, dev.driver.as_deref()) {
                (DeviceClass::Gpu, Some("v3d")) | (DeviceClass::Gpu, Some("vc4")) => {
                    proposals.push(PackageProposal {
                        device_name: dev.name.clone(),
                        package: "linux-firmware-brcm".to_string(),
                        repository: "alpine/edge/main".to_string(),
                        reason: "Raspberry Pi VideoCore/V3D firmware".to_string(),
                    });
                }
                (DeviceClass::Bluetooth, _) => {
                    proposals.push(PackageProposal {
                        device_name: dev.name.clone(),
                        package: "bluez".to_string(),
                        repository: "alpine/edge/main".to_string(),
                        reason: "Userspace Bluetooth stack for detected adapter".to_string(),
                    });
                }
                _ => {}
            }
        }
        proposals
    }
}

fn parse_cpu_model(cpuinfo: &str) -> String {
    for key in ["model name", "Model", "Hardware", "CPU implementer"] {
        for line in cpuinfo.lines() {
            if let Some((k, v)) = line.split_once(':') {
                if k.trim() == key && !v.trim().is_empty() {
                    return v.trim().to_string();
                }
            }
        }
    }
    "ARM64 Processor".to_string()
}

fn read_driver_basename(link: &Path) -> Option<String> {
    fs::read_link(link)
        .ok()
        .and_then(|target| target.file_name().map(|n| n.to_string_lossy().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arm64_cpuinfo_and_proposes_only_matched_packages() {
        let report = HardwareReport {
            arch: "aarch64".to_string(),
            cpu_model: parse_cpu_model("CPU implementer\t: 0x41\n"),
            devices: vec![
                HardwareDevice {
                    class: DeviceClass::Gpu,
                    name: "card0".to_string(),
                    driver: Some("virtio_gpu".to_string()),
                },
                HardwareDevice {
                    class: DeviceClass::Gpu,
                    name: "card1".to_string(),
                    driver: Some("v3d".to_string()),
                },
                HardwareDevice {
                    class: DeviceClass::Bluetooth,
                    name: "hci0".to_string(),
                    driver: None,
                },
            ],
        };
        assert_eq!(report.cpu_model, "0x41");
        let props = report.propose_packages();
        assert_eq!(props.len(), 2);
        assert_eq!(props[0].package, "linux-firmware-brcm");
        assert_eq!(props[1].package, "bluez");
    }
}
