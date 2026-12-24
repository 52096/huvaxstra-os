use std::fs;
use std::process::Command;

#[derive(Clone, Debug, Default)]
pub struct CpuSample {
    pub total: u64,
    pub idle: u64,
}

#[derive(Clone, Debug)]
pub struct SystemSnapshot {
    pub hostname: String,
    pub os_name: String,
    pub kernel: String,
    pub uptime: String,
    pub load_avg: String,
    pub cpu_pct: f64,
    pub mem_used_mb: u64,
    pub mem_total_mb: u64,
    pub disk_used_gb: f64,
    pub disk_total_gb: f64,
    pub disk_pct: f64,
    pub clock: String,
}

#[derive(Clone, Debug, Default)]
pub struct HealthReport {
    pub os_pretty: String,
    pub os_version: String,
    pub ip_addrs: Vec<String>,
    pub podman_socket: String,
    pub containers: Vec<String>,
    pub boot_errors: Vec<String>,
}

pub fn read_cpu_sample() -> CpuSample {
    let Ok(content) = fs::read_to_string("/proc/stat") else {
        return CpuSample::default();
    };
    let Some(first) = content.lines().next() else {
        return CpuSample::default();
    };
    let nums: Vec<u64> = first
        .split_whitespace()
        .skip(1)
        .filter_map(|s| s.parse::<u64>().ok())
        .collect();
    if nums.len() < 4 {
        return CpuSample::default();
    }
    let idle = nums[3].saturating_add(*nums.get(4).unwrap_or(&0));
    let total: u64 = nums.iter().sum();
    CpuSample { total, idle }
}

pub fn cpu_percent(prev: &CpuSample, curr: &CpuSample) -> f64 {
    let d_total = curr.total.saturating_sub(prev.total);
    let d_idle = curr.idle.saturating_sub(prev.idle);
    if d_total == 0 {
        return 0.0;
    }
    let busy = d_total.saturating_sub(d_idle);
    ((busy as f64) / (d_total as f64) * 100.0).clamp(0.0, 100.0)
}

fn read_mem_mb() -> (u64, u64) {
    let Ok(content) = fs::read_to_string("/proc/meminfo") else {
        return (0, 0);
    };
    let mut total_kb: u64 = 0;
    let mut avail_kb: u64 = 0;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest
                .split_whitespace()
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest
                .split_whitespace()
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
        }
    }
    let used_kb = total_kb.saturating_sub(avail_kb);
    (used_kb / 1024, total_kb / 1024)
}

fn read_uptime() -> String {
    let Ok(content) = fs::read_to_string("/proc/uptime") else {
        return "unknown".to_string();
    };
    let secs = content
        .split_whitespace()
        .next()
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0) as u64;
    let days = secs / 86_400;
    let hrs = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hrs}h {mins}m")
    } else if hrs > 0 {
        format!("{hrs}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

fn read_load_avg() -> String {
    fs::read_to_string("/proc/loadavg")
        .ok()
        .map(|s| s.split_whitespace().take(3).collect::<Vec<_>>().join(" "))
        .unwrap_or_else(|| "0.00 0.00 0.00".to_string())
}

fn read_hostname() -> String {
    fs::read_to_string("/etc/hostname")
        .ok()
        .or_else(|| fs::read_to_string("/proc/sys/kernel/hostname").ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "huvax".to_string())
}

fn read_kernel() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "linux".to_string())
}

fn read_os_field(key: &str) -> Option<String> {
    let content = fs::read_to_string("/etc/os-release")
        .or_else(|_| fs::read_to_string("/usr/lib/os-release"))
        .ok()?;
    let prefix = format!("{key}=");
    for line in content.lines() {
        if let Some(val) = line.strip_prefix(&prefix) {
            return Some(val.trim().trim_matches('"').to_string());
        }
    }
    None
}

fn read_disk_usage() -> (f64, f64, f64) {
    let output = Command::new("df")
        .args(["-Pk", "/var"])
        .output()
        .or_else(|_| Command::new("df").args(["-Pk", "/"]).output());
    let Ok(out) = output else {
        return (0.0, 0.0, 0.0);
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let Some(line) = text.lines().nth(1) else {
        return (0.0, 0.0, 0.0);
    };
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 5 {
        return (0.0, 0.0, 0.0);
    }
    let total_kb: f64 = parts[1].parse().unwrap_or(0.0);
    let used_kb: f64 = parts[2].parse().unwrap_or(0.0);
    let total_gb = total_kb / (1024.0 * 1024.0);
    let used_gb = used_kb / (1024.0 * 1024.0);
    let pct = if total_kb > 0.0 {
        (used_kb / total_kb * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    (used_gb, total_gb, pct)
}

fn read_clock() -> String {
    Command::new("date")
        .arg("+%Y-%m-%d  %H:%M:%S")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "--:--:--".to_string())
}

pub fn collect_snapshot(cpu_pct: f64) -> SystemSnapshot {
    let (mem_used_mb, mem_total_mb) = read_mem_mb();
    let (disk_used_gb, disk_total_gb, disk_pct) = read_disk_usage();
    SystemSnapshot {
        hostname: read_hostname(),
        os_name: read_os_field("PRETTY_NAME").unwrap_or_else(|| "Huvax OS".to_string()),
        kernel: read_kernel(),
        uptime: read_uptime(),
        load_avg: read_load_avg(),
        cpu_pct,
        mem_used_mb,
        mem_total_mb,
        disk_used_gb,
        disk_total_gb,
        disk_pct,
        clock: read_clock(),
    }
}

pub fn collect_health() -> HealthReport {
    let os_pretty = read_os_field("PRETTY_NAME").unwrap_or_else(|| "Huvax OS".to_string());
    let os_version = read_os_field("VERSION_ID").unwrap_or_else(|| "unknown".to_string());

    let ip_addrs = Command::new("ip")
        .args(["-4", "-brief", "addr"])
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty() && !l.starts_with("lo "))
                .collect()
        })
        .unwrap_or_default();

    let podman_socket = Command::new("systemctl")
        .args(["is-active", "podman.socket"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string());

    let containers = Command::new("podman")
        .args(["ps", "-a", "--format", "{{.Names}}  [{{.Status}}]"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let boot_errors = Command::new("journalctl")
        .args(["-p", "err", "-b", "--no-pager", "-q", "-n", "12"])
        .output()
        .ok()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default();

    HealthReport {
        os_pretty,
        os_version,
        ip_addrs,
        podman_socket,
        containers,
        boot_errors,
    }
}
