use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

use crate::system::SystemInfo;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub timestamp: String,
    pub system_info: SystemInfo,
    pub cpu_score: Option<f64>,
    pub gpu_score: Option<f64>,
    pub total_score: Option<f64>,
}

pub fn get_log_directory() -> Option<PathBuf> {
    dirs::home_dir().map(|p| p.join(".openbenchmark").join("benchmarks"))
}

pub fn ensure_log_directory() -> Result<PathBuf, String> {
    let dir = get_log_directory().ok_or("Could not determine home directory")?;
    
    if !dir.exists() {
        fs::create_dir_all(&dir).map_err(|e| format!("Failed to create log directory: {}", e))?;
    }
    
    Ok(dir)
}

pub fn log_benchmark_result(result: &BenchmarkResult) -> Result<String, String> {
    let dir = ensure_log_directory()?;
    
    let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let filename = format!("benchmark_{}.json", timestamp);
    let filepath = dir.join(&filename);
    
    let json = serde_json::to_string_pretty(result)
        .map_err(|e| format!("Failed to serialize result: {}", e))?;
    
    let mut file = File::create(&filepath)
        .map_err(|e| format!("Failed to create log file: {}", e))?;
    
    file.write_all(json.as_bytes())
        .map_err(|e| format!("Failed to write log file: {}", e))?;
    
    Ok(filepath.to_string_lossy().to_string())
}
