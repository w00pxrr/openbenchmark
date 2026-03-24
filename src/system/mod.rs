use serde::{Deserialize, Serialize};
use sysinfo::{Disks, System};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os: OsInfo,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub disk: Vec<DiskInfo>,
    pub gpu: GpuInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsInfo {
    pub name: String,
    pub version: String,
    pub kernel: String,
    pub hostname: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub name: String,
    pub core_count: usize,
    pub logical_cores: usize,
    pub frequency: u64,
    pub vendor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total: u64,
    pub available: u64,
    pub used: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub total_space: u64,
    pub available_space: u64,
    pub file_system: String,
}

impl fmt::Display for SystemInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", "=".repeat(50))?;
        writeln!(f, "{}", "🖥️  System Information".bold())?;
        writeln!(f, "{}", "=".repeat(50))?;
        
        writeln!(f, "\n{}", "📀 Operating System".bold())?;
        writeln!(f, "  Name:     {}", self.os.name)?;
        writeln!(f, "  Version:  {}", self.os.version)?;
        writeln!(f, "  Kernel:   {}", self.os.kernel)?;
        writeln!(f, "  Hostname: {}", self.os.hostname)?;
        
        writeln!(f, "\n{}", "🔲 CPU".bold())?;
        writeln!(f, "  Name:           {}", self.cpu.name)?;
        writeln!(f, "  Vendor:         {}", self.cpu.vendor)?;
        writeln!(f, "  Physical Cores: {}", self.cpu.core_count)?;
        writeln!(f, "  Logical Cores:  {}", self.cpu.logical_cores)?;
        writeln!(f, "  Frequency:      {} MHz", self.cpu.frequency)?;
        
        writeln!(f, "\n{}", "🎮 GPU".bold())?;
        writeln!(f, "  Name: {}", self.gpu.name)?;
        
        writeln!(f, "\n{}", "💾 Memory".bold())?;
        writeln!(f, "  Total:     {} GB", bytes_to_gb(self.memory.total))?;
        writeln!(f, "  Available: {} GB", bytes_to_gb(self.memory.available))?;
        writeln!(f, "  Used:      {} GB", bytes_to_gb(self.memory.used))?;
        
        writeln!(f, "\n{}", "💿 Disk".bold())?;
        for disk in &self.disk {
            writeln!(f, "  {} ({})", disk.name, disk.mount_point)?;
            writeln!(f, "    Total:     {} GB", bytes_to_gb(disk.total_space))?;
            writeln!(f, "    Available: {} GB", bytes_to_gb(disk.available_space))?;
            writeln!(f, "    Filesystem: {}", disk.file_system)?;
        }
        
        Ok(())
    }
}

pub fn collect_system_info() -> SystemInfo {
    let mut sys = System::new_all();
    sys.refresh_all();
    
    let os = OsInfo {
        name: System::name().unwrap_or_else(|| "Unknown".to_string()),
        version: System::os_version().unwrap_or_else(|| "Unknown".to_string()),
        kernel: System::kernel_version().unwrap_or_else(|| "Unknown".to_string()),
        hostname: System::host_name().unwrap_or_else(|| "Unknown".to_string()),
    };
    
    let cpus = sys.cpus();
    let cpu = CpuInfo {
        name: cpus.first().map(|c| c.brand().to_string()).unwrap_or_else(|| "Unknown".to_string()),
        vendor: cpus.first().map(|c| c.vendor_id().to_string()).unwrap_or_else(|| "Unknown".to_string()),
        core_count: sys.physical_core_count().unwrap_or(0),
        logical_cores: cpus.len(),
        frequency: cpus.first().map(|c| c.frequency()).unwrap_or(0),
    };
    
    let memory = MemoryInfo {
        total: sys.total_memory(),
        available: sys.available_memory(),
        used: sys.used_memory(),
    };
    
    let disks = Disks::new_with_refreshed_list();
    let disk: Vec<DiskInfo> = disks.iter().map(|d| {
        DiskInfo {
            name: d.name().to_string_lossy().to_string(),
            mount_point: d.mount_point().to_string_lossy().to_string(),
            total_space: d.total_space(),
            available_space: d.available_space(),
            file_system: d.file_system().to_string_lossy().to_string(),
        }
    }).collect();
    
    let gpu = GpuInfo { name: detect_gpu() };
    
    SystemInfo { os, cpu, memory, disk, gpu }
}

fn detect_gpu() -> String {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("system_profiler")
            .args(["SPDisplaysDataType", "-json"])
            .output()
        {
            if let Ok(json_str) = String::from_utf8(output.stdout) {
                if let Ok(data) = serde_json::from_str::<serde_json::Value>(&json_str) {
                    if let Some(arr) = data.get("SPDisplaysDataType").and_then(|v| v.as_array()) {
                        if let Some(gpu) = arr.first() {
                            let name = gpu.get("sppci_model").and_then(|v| v.as_str()).unwrap_or("Unknown GPU");
                            return name.to_string();
                        }
                    }
                }
            }
        }
        "Apple GPU".to_string()
    }
    
    #[cfg(target_os = "linux")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("nvidia-smi").args(["--query-gpu=name", "--format=csv,noheader"]).output() {
            if output.status.success() {
                if let Ok(name) = String::from_utf8(output.stdout) {
                    return name.trim().to_string();
                }
            }
        }
        "Unknown GPU".to_string()
    }
    
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("wmic")
            .args(["path", "win32_VideoController", "get", "name"])
            .output()
        {
            if let Ok(name) = String::from_utf8(output.stdout) {
                let gpu = name.lines().nth(1).unwrap_or("Unknown GPU").trim();
                if !gpu.is_empty() {
                    return gpu.to_string();
                }
            }
        }
        "Unknown GPU".to_string()
    }
    
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        "Unknown GPU".to_string()
    }
}

fn bytes_to_gb(bytes: u64) -> f64 {
    bytes as f64 / 1_073_741_824.0
}

trait Bold {
    fn bold(&self) -> String;
}

impl Bold for str {
    fn bold(&self) -> String {
        format!("\u{1b}[1m{}\u{1b}[0m", self)
    }
}
