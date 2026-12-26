//! The numbers of the "Máy này" card (SRS-FR-250 to SRS-FR-252), read only when the window asks.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;
use sysinfo::{DiskRefreshKind, Disks, System};

pub const HOT_CPU_C: i32 = 85;
pub const FULL_PERCENT: u64 = 90;
const WHOLE_PERCENT: f32 = 100.0;
/// macOS sensor labels; a temperature no label matches stays unknown.
const CPU_LABELS: &[&str] = &["CPU", "PMU tdie", "Tdie"];
const SSD_LABELS: &[&str] = &["NAND", "SSD"];

/// What the machine gave, before it becomes the card's reading.
#[derive(Debug, Default)]
pub struct Raw {
    pub host: Option<String>,
    /// `None` on the first read: the load is the busy share since the previous one.
    pub cpu_percent: Option<f32>,
    pub memory_total: u64,
    pub memory_available: u64,
    pub disks: Vec<RawDisk>,
    /// Each sensor's label and °C.
    pub temperatures: Vec<(String, f32)>,
}

#[derive(Debug)]
pub struct RawDisk {
    pub mount: PathBuf,
    pub total: u64,
    pub available: u64,
}

/// Where the system is installed: `C:\` with drive `C` on Windows, `/` on macOS.
#[derive(Debug, Clone)]
pub struct SystemDisk {
    pub mount: PathBuf,
    pub drive: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reading {
    pub host: Option<String>,
    /// The Windows system drive letter, kept when the disk itself cannot be read.
    pub drive: Option<String>,
    pub cpu: Cpu,
    pub memory: Option<Share>,
    pub disk: Option<Share>,
    pub ssd_temp_c: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cpu {
    pub percent: Option<u8>,
    pub temp_c: Option<i32>,
    pub hot: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Share {
    pub used_bytes: u64,
    pub total_bytes: u64,
    pub warn: bool,
}


impl Share {
    /// `None` when the total is unknown.
    fn of(total: u64, available: u64) -> Option<Share> {
        if total == 0 {
            return None;
        }
        let used = total.saturating_sub(available);
        Some(Share { used_bytes: used, total_bytes: total, warn: used as u128 * 100 >= total as u128 * FULL_PERCENT as u128 })
    }
}

/// Mount points compared without case or a trailing separator, as Windows drive roots differ in both.
fn same_mount(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| p.to_string_lossy().trim_end_matches(['\\', '/']).to_lowercase();
    norm(a) == norm(b)
}

fn hottest(temperatures: &[(String, f32)], labels: &[&str]) -> Option<i32> {
    temperatures
        .iter()
        .filter(|(label, c)| c.is_finite() && labels.iter().any(|l| label.contains(l)))
        .map(|(_, c)| c.round() as i32)
        .max()
}

pub fn summarize(raw: &Raw, system: &SystemDisk) -> Reading {
    let temp_c = hottest(&raw.temperatures, CPU_LABELS);
    let percent = raw.cpu_percent.filter(|p| p.is_finite()).map(|p| p.clamp(0.0, WHOLE_PERCENT).round() as u8);
    let disk = raw.disks.iter().find(|d| same_mount(&d.mount, &system.mount)).and_then(|d| Share::of(d.total, d.available));
    Reading {
        host: raw.host.clone().filter(|h| !h.is_empty()),
        drive: system.drive.clone(),
        cpu: Cpu { percent, temp_c, hot: temp_c.is_some_and(|c| c >= HOT_CPU_C) },
        memory: Share::of(raw.memory_total, raw.memory_available),
        disk,
        ssd_temp_c: hottest(&raw.temperatures, SSD_LABELS),
    }
}

#[cfg(windows)]
pub fn system_disk() -> SystemDisk {
    let drive = std::env::var("SystemDrive").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| "C:".to_string());
    let letter = drive.trim_end_matches(':').to_string();
    SystemDisk { mount: PathBuf::from(format!("{letter}:\\")), drive: Some(letter) }
}

#[cfg(not(windows))]
pub fn system_disk() -> SystemDisk {
    SystemDisk { mount: PathBuf::from("/"), drive: None }
}

/// Windows temperatures need administrator rights (A-20), so they are never read there.
#[cfg(windows)]
fn temperatures() -> Vec<(String, f32)> {
    Vec::new()
}

#[cfg(not(windows))]
fn temperatures() -> Vec<(String, f32)> {
    sysinfo::Components::new_with_refreshed_list()
        .map(|list| list.iter().filter_map(|c| Some((c.label().to_string(), c.temperature()?))).collect())
        .unwrap_or_default()
}

/// The previous CPU sample, so a read gives the load since the one before.
struct CpuSample {
    system: System,
    at: Instant,
    load: Option<f32>,
}

#[derive(Default)]
pub struct MachineMetrics {
    cpu: Mutex<Option<CpuSample>>,
}

impl MachineMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    /// Blocking: call it off the main thread.
    pub fn read(&self) -> Reading {
        self.read_at(Instant::now())
    }

    pub fn read_at(&self, now: Instant) -> Reading {
        summarize(&self.raw(now), &system_disk())
    }

    fn raw(&self, now: Instant) -> Raw {
        let mut raw = Raw { host: System::host_name().ok(), temperatures: temperatures(), ..Raw::default() };
        {
            let mut guard = self.cpu.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            if guard.is_none() {
                *guard = System::new().ok().map(|mut system| {
                    system.refresh_cpu_usage();
                    CpuSample { system, at: now, load: None }
                });
            } else if let Some(sample) = guard.as_mut().filter(|s| now.saturating_duration_since(s.at) >= sysinfo::MINIMUM_CPU_UPDATE_INTERVAL) {
                // A sooner read would measure noise, so it keeps the last load.
                sample.system.refresh_cpu_usage();
                sample.at = now;
                sample.load = Some(sample.system.global_cpu_usage());
            }
            if let Some(sample) = guard.as_mut() {
                sample.system.refresh_memory();
                raw.cpu_percent = sample.load;
                raw.memory_total = sample.system.total_memory();
                raw.memory_available = sample.system.available_memory();
            }
        }
        if let Ok(disks) = Disks::new_with_refreshed_list_specifics(DiskRefreshKind::nothing().with_storage()) {
            raw.disks = disks.iter().map(|d| RawDisk { mount: d.mount_point().to_path_buf(), total: d.total_space(), available: d.available_space() }).collect();
        }
        raw
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::Duration;

    const GIB: u64 = 1 << 30;

    fn windows_c() -> SystemDisk {
        SystemDisk { mount: PathBuf::from("C:\\"), drive: Some("C".to_string()) }
    }

    fn disk(mount: &str, total: u64, available: u64) -> RawDisk {
        RawDisk { mount: PathBuf::from(mount), total, available }
    }

    fn raw() -> Raw {
        Raw {
            host: Some("box".to_string()),
            cpu_percent: Some(23.4),
            memory_total: 16 * GIB,
            memory_available: 5 * GIB,
            disks: vec![disk("D:\\", 100 * GIB, 90 * GIB), disk("C:\\", 476 * GIB, 146 * GIB)],
            temperatures: Vec::new(),
        }
    }

    #[test]
    fn memory_and_the_system_disk_count_used_as_total_minus_available() {
        let reading = summarize(&raw(), &windows_c());
        assert_eq!(reading.memory, Some(Share { used_bytes: 11 * GIB, total_bytes: 16 * GIB, warn: false }));
        assert_eq!(reading.disk, Some(Share { used_bytes: 330 * GIB, total_bytes: 476 * GIB, warn: false }));
        assert_eq!(reading.drive.as_deref(), Some("C"));
    }

    #[test]
    fn the_system_disk_is_matched_without_case_or_trailing_separator() {
        let mut raw = raw();
        raw.disks = vec![disk("c:", 10 * GIB, 5 * GIB)];
        assert_eq!(summarize(&raw, &windows_c()).disk.map(|d| d.total_bytes), Some(10 * GIB));
    }

    #[test]
    fn a_missing_system_disk_or_memory_is_unknown_and_the_rest_still_shows() {
        let mut raw = raw();
        raw.disks = vec![disk("D:\\", 100 * GIB, 90 * GIB)];
        let reading = summarize(&raw, &windows_c());
        assert_eq!(reading.disk, None);
        assert!(reading.memory.is_some());
        raw.memory_total = 0;
        assert_eq!(summarize(&raw, &windows_c()).memory, None);
    }

    #[test]
    fn the_load_is_a_whole_percent_and_unknown_on_the_first_read() {
        assert_eq!(summarize(&raw(), &windows_c()).cpu.percent, Some(23));
        let mut first = raw();
        first.cpu_percent = None;
        assert_eq!(summarize(&first, &windows_c()).cpu.percent, None);
        first.cpu_percent = Some(f32::NAN);
        assert_eq!(summarize(&first, &windows_c()).cpu.percent, None);
    }

    #[test]
    fn memory_and_disk_warn_from_ninety_percent() {
        let mut raw = raw();
        raw.memory_total = 100 * GIB;
        raw.memory_available = 10 * GIB;
        raw.disks = vec![disk("C:\\", 100 * GIB, 11 * GIB)];
        let reading = summarize(&raw, &windows_c());
        assert!(reading.memory.unwrap().warn, "90% warns");
        assert!(!reading.disk.unwrap().warn, "89% does not");
        raw.memory_available = 11 * GIB;
        assert!(!summarize(&raw, &windows_c()).memory.unwrap().warn);
    }

    #[test]
    fn no_sensor_leaves_both_temperatures_unknown() {
        let reading = summarize(&raw(), &windows_c());
        assert_eq!((reading.cpu.temp_c, reading.ssd_temp_c, reading.cpu.hot), (None, None, false));
    }

    #[test]
    fn temperatures_come_from_the_hottest_matching_sensor() {
        let mut raw = raw();
        raw.temperatures = vec![("PMU tdie1".into(), 61.2), ("PMU tdie2".into(), 63.7), ("NAND CH0 temp".into(), 41.0), ("Battery".into(), 30.0)];
        let reading = summarize(&raw, &windows_c());
        assert_eq!((reading.cpu.temp_c, reading.ssd_temp_c), (Some(64), Some(41)));
        assert!(!reading.cpu.hot);
    }

    #[test]
    fn the_cpu_is_hot_from_eighty_five_degrees() {
        let mut raw = raw();
        raw.temperatures = vec![("CPU Proximity".into(), 85.0)];
        assert!(summarize(&raw, &windows_c()).cpu.hot);
        raw.temperatures = vec![("CPU Proximity".into(), 84.4)];
        assert!(!summarize(&raw, &windows_c()).cpu.hot);
    }

    #[test]
    fn the_reading_is_sent_in_camel_case() {
        let reading = summarize(&raw(), &windows_c());
        assert_eq!(
            serde_json::to_value(&reading).unwrap(),
            json!({
                "host": "box",
                "drive": "C",
                "cpu": { "percent": 23, "tempC": null, "hot": false },
                "memory": { "usedBytes": 11 * GIB, "totalBytes": 16 * GIB, "warn": false },
                "disk": { "usedBytes": 330 * GIB, "totalBytes": 476 * GIB, "warn": false },
                "ssdTempC": null
            })
        );
    }

    #[test]
    fn a_read_sooner_than_the_minimum_interval_keeps_the_last_load() {
        let metrics = MachineMetrics::new();
        let start = Instant::now();
        assert_eq!(metrics.read_at(start).cpu.percent, None);
        assert_eq!(metrics.read_at(start + Duration::from_millis(20)).cpu.percent, None, "too soon after the first read");
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        let load = metrics.read_at(start + sysinfo::MINIMUM_CPU_UPDATE_INTERVAL).cpu.percent;
        assert!(load.is_some());
        assert_eq!(metrics.read_at(start + sysinfo::MINIMUM_CPU_UPDATE_INTERVAL + Duration::from_millis(20)).cpu.percent, load);
    }

    #[test]
    fn the_drive_letter_stays_when_the_disk_is_unknown() {
        let mut raw = raw();
        raw.disks.clear();
        let reading = summarize(&raw, &windows_c());
        assert_eq!((reading.disk, reading.drive.as_deref()), (None, Some("C")));
    }

    #[test]
    fn this_machine_gives_a_load_from_the_second_read() {
        let metrics = MachineMetrics::new();
        let first = metrics.read();
        assert_eq!(first.cpu.percent, None);
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        let second = metrics.read();
        assert!(second.cpu.percent.is_some_and(|p| p <= 100), "{second:?}");
        assert!(second.memory.is_some_and(|m| m.total_bytes > 0));
        assert!(second.disk.is_some(), "the system disk is found");
        if cfg!(windows) {
            assert_eq!((second.cpu.temp_c, second.ssd_temp_c), (None, None));
        }
    }
}
