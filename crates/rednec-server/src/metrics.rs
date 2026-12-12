//! Safe host system utilization metrics (CPU, GPU, RAM) for the Solver Status panel.

use std::fs;
use std::process::Command;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

/// Snapshot of host CPU, GPU, and RAM utilization percentages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub cpu_percent: f64,
    pub gpu_percent: f64,
    pub gpu_available: bool,
    pub gpu_name: String,
    pub ram_percent: f64,
    pub ram_used_mb: f64,
    pub ram_total_mb: f64,
}

#[derive(Debug, Clone, Copy, Default)]
struct CpuSample {
    total: u64,
    idle: u64,
}

/// Stateful monitor tracking CPU tick deltas and caching GPU availability.
pub struct SystemMonitor {
    prev_cpu: Mutex<Option<CpuSample>>,
    nvidia_smi_checked: Mutex<Option<bool>>,
}

impl Default for SystemMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemMonitor {
    pub fn new() -> Self {
        let initial = read_proc_stat_cpu();
        Self {
            prev_cpu: Mutex::new(initial),
            nvidia_smi_checked: Mutex::new(None),
        }
    }

    /// Collects current CPU, GPU, and RAM utilization.
    pub fn sample(&self) -> SystemMetrics {
        let cpu_percent = self.sample_cpu_percent();
        let (ram_percent, ram_used_mb, ram_total_mb) = read_proc_meminfo();
        let (gpu_available, gpu_percent, gpu_name) = self.sample_gpu();

        SystemMetrics {
            cpu_percent,
            gpu_percent,
            gpu_available,
            gpu_name,
            ram_percent,
            ram_used_mb,
            ram_total_mb,
        }
    }

    fn sample_cpu_percent(&self) -> f64 {
        let Some(curr) = read_proc_stat_cpu() else {
            return 0.0;
        };
        let mut prev_guard = self.prev_cpu.lock().unwrap();
        let pct = if let Some(prev) = *prev_guard {
            let dt = curr.total.saturating_sub(prev.total);
            let di = curr.idle.saturating_sub(prev.idle);
            if dt > 0 {
                (((dt.saturating_sub(di)) as f64) / (dt as f64) * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            }
        } else {
            0.0
        };
        *prev_guard = Some(curr);
        pct
    }

    fn sample_gpu(&self) -> (bool, f64, String) {
        // 1. Check Linux DRM sysfs (AMD/Intel GPUs) without spawning a process
        if let Ok(entries) = fs::read_dir("/sys/class/drm") {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let s = name.to_string_lossy();
                if !s.starts_with("card") || s.contains('-') {
                    continue;
                }
                let busy_path = entry.path().join("device/gpu_busy_percent");
                if let Ok(text) = fs::read_to_string(&busy_path) {
                    if let Ok(val) = text.trim().parse::<f64>() {
                        return (true, val.clamp(0.0, 100.0), format!("DRM {s}"));
                    }
                }
            }
        }

        // 2. Check NVIDIA via nvidia-smi (cache availability so we don't retry if missing)
        let mut checked = self.nvidia_smi_checked.lock().unwrap();
        if *checked == Some(false) {
            return (false, 0.0, "CPU Fallback".to_string());
        }
        let output = Command::new("nvidia-smi")
            .args([
                "--query-gpu=utilization.gpu,name",
                "--format=csv,noheader,nounits",
            ])
            .output();
        match output {
            Ok(out) if out.status.success() => {
                *checked = Some(true);
                let stdout = String::from_utf8_lossy(&out.stdout);
                if let Some(line) = stdout.lines().next() {
                    let mut parts = line.splitn(2, ',');
                    let util = parts
                        .next()
                        .and_then(|s| s.trim().parse::<f64>().ok())
                        .unwrap_or(0.0)
                        .clamp(0.0, 100.0);
                    let name = parts
                        .next()
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "NVIDIA GPU".to_string());
                    return (true, util, name);
                }
            }
            _ => {
                *checked = Some(false);
            }
        }

        (false, 0.0, "CPU Fallback".to_string())
    }
}

fn read_proc_stat_cpu() -> Option<CpuSample> {
    let text = fs::read_to_string("/proc/stat").ok()?;
    let first_line = text.lines().next()?;
    let mut parts = first_line.split_whitespace();
    if parts.next()? != "cpu" {
        return None;
    }
    let vals: Vec<u64> = parts.filter_map(|s| s.parse::<u64>().ok()).collect();
    if vals.len() < 4 {
        return None;
    }
    let idle = vals[3].saturating_add(vals.get(4).copied().unwrap_or(0));
    let total: u64 = vals.iter().copied().sum();
    Some(CpuSample { total, idle })
}

fn read_proc_meminfo() -> (f64, f64, f64) {
    let Ok(text) = fs::read_to_string("/proc/meminfo") else {
        return (0.0, 0.0, 0.0);
    };
    let mut total_kb = 0u64;
    let mut avail_kb = None;
    let mut free_kb = 0u64;
    let mut buffers_kb = 0u64;
    let mut cached_kb = 0u64;

    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(key) = parts.next() else { continue };
        let Some(val) = parts.next().and_then(|s| s.parse::<u64>().ok()) else {
            continue;
        };
        match key {
            "MemTotal:" => total_kb = val,
            "MemAvailable:" => avail_kb = Some(val),
            "MemFree:" => free_kb = val,
            "Buffers:" => buffers_kb = val,
            "Cached:" => cached_kb = val,
            _ => {}
        }
    }

    if total_kb == 0 {
        return (0.0, 0.0, 0.0);
    }
    let avail = avail_kb.unwrap_or(free_kb + buffers_kb + cached_kb);
    let used_kb = total_kb.saturating_sub(avail);
    let pct = ((used_kb as f64) / (total_kb as f64) * 100.0).clamp(0.0, 100.0);
    (pct, (used_kb as f64) / 1024.0, (total_kb as f64) / 1024.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_monitor_returns_bounded_percentages() {
        let mon = SystemMonitor::new();
        let m = mon.sample();
        assert!((0.0..=100.0).contains(&m.cpu_percent));
        assert!((0.0..=100.0).contains(&m.gpu_percent));
        assert!((0.0..=100.0).contains(&m.ram_percent));
        assert!(m.ram_total_mb >= 0.0);
        assert!(!m.gpu_name.is_empty());
    }
}
