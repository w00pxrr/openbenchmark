use chrono::Local;
use open;

use crate::benchmarks::{run_cpu_benchmark, run_gpu_benchmark};
use crate::logging::{log_benchmark_result, BenchmarkResult};
use crate::system::collect_system_info;

pub fn run_benchmark(bench_type: Option<String>) -> Result<(), String> {
    println!("\n{}", "🚀 OpenBenchmark v0.1.0".bold());
    println!("{}", "=".repeat(50));
    
    // Collect system info first
    let system_info = collect_system_info();
    println!("\n{}", system_info);
    
    let bench_type = bench_type.unwrap_or_else(|| "all".to_string());
    
    let (cpu_score, gpu_score) = match bench_type.as_str() {
        "cpu" => {
            let score = run_cpu_benchmark();
            (Some(score), None)
        }
        "gpu" => {
            let score = run_gpu_benchmark();
            (None, Some(score))
        }
        "all" | _ => {
            let cpu = run_cpu_benchmark();
            let gpu = run_gpu_benchmark();
            (Some(cpu), Some(gpu))
        }
    };
    
    let total_score = match (cpu_score, gpu_score) {
        (Some(c), Some(g)) => Some((c + g) / 2.0),
        (Some(c), None) => Some(c),
        (None, Some(g)) => Some(g),
        _ => None,
    };
    
    // Print total score
    if let Some(score) = total_score {
        println!("\n{}", "=".repeat(50));
        let score_str = format!("📈 Total Score: {:.2}", score);
        println!("{}", score_str.bold().green());
        println!("{}", "=".repeat(50));
    }
    
    // Log results
    let result = BenchmarkResult {
        timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        system_info,
        cpu_score,
        gpu_score,
        total_score,
    };
    
    match log_benchmark_result(&result) {
        Ok(path) => {
            println!("\n{} Results logged to: {}", "📁".cyan(), path);
            
            // Auto-open the result file in default text editor
            println!("\n{} Opening results in text editor...", "📂".yellow());
            if let Err(e) = open::that(&path) {
                println!("{} Could not open file: {}", "⚠️".red(), e);
            } else {
                println!("{} Results opened successfully!", "✅".green());
            }
        }
        Err(e) => {
            println!("\n{} Failed to log results: {}", "⚠️".red(), e);
        }
    }
    
    Ok(())
}

trait Bold {
    fn bold(&self) -> String;
}

impl Bold for str {
    fn bold(&self) -> String {
        format!("\u{1b}[1m{}\u{1b}[0m", self)
    }
}

trait Green {
    fn green(&self) -> String;
}

impl Green for str {
    fn green(&self) -> String {
        format!("\u{1b}[32m{}\u{1b}[0m", self)
    }
}

trait Red {
    fn red(&self) -> String;
}

impl Red for str {
    fn red(&self) -> String {
        format!("\u{1b}[31m{}\u{1b}[0m", self)
    }
}

trait Yellow {
    fn yellow(&self) -> String;
}

impl Yellow for str {
    fn yellow(&self) -> String {
        format!("\u{1b}[33m{}\u{1b}[0m", self)
    }
}

trait Cyan {
    fn cyan(&self) -> String;
}

impl Cyan for str {
    fn cyan(&self) -> String {
        format!("\u{1b}[36m{}\u{1b}[0m", self)
    }
}
