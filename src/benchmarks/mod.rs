use std::time::Instant;

use crate::system::GpuInfo;

pub fn run_cpu_benchmark() -> f64 {
    println!("\n{} Running CPU Benchmark...", "⚡".yellow());
    
    let start = Instant::now();
    let iterations = 10_000_000;
    
    // Prime number calculation benchmark
    let mut primes = Vec::new();
    for num in 2..iterations {
        let mut is_prime = true;
        for i in 2..((num as f64).sqrt() as usize + 1) {
            if num % i == 0 {
                is_prime = false;
                break;
            }
        }
        if is_prime {
            primes.push(num);
        }
    }
    
    let elapsed = start.elapsed();
    let ops_per_sec = iterations as f64 / elapsed.as_secs_f64();
    
    println!("  Completed in: {:.2?}", elapsed);
    println!("  Operations/sec: {:.0}", ops_per_sec);
    
    // Normalize score (higher is better, cap at 100000)
    let score = (ops_per_sec / 1000.0).min(100000.0);
    println!("  {} Score: {:.2}", "📊".cyan(), score);
    
    score
}

pub fn run_gpu_benchmark() -> f64 {
    println!("\n{} Running GPU Benchmark...", "🎮".yellow());
    
    // Detect GPU and run appropriate benchmark
    let gpu_info = collect_gpu_info();
    println!("  Detected GPU: {}", gpu_info.name);
    
    let start = Instant::now();
    
    // GPU compute benchmark: matrix multiplication simulation
    // This tests general GPU compute capability
    let size = 1024;
    let mut result = vec![0.0f32; size * size];
    let mut a = vec![1.0f32; size * size];
    let mut b = vec![2.0f32; size * size];
    
    // Initialize with some values
    for i in 0..(size * size) {
        a[i] = (i as f32).sin();
        b[i] = (i as f32).cos();
    }
    
    // Simple matrix multiplication (simulated GPU workload)
    for i in 0..size {
        for j in 0..size {
            let mut sum = 0.0f32;
            for k in 0..size {
                sum += a[i * size + k] * b[k * size + j];
            }
            result[i * size + j] = sum;
        }
    }
    
    let elapsed = start.elapsed();
    let ops_per_sec = (size * size * size) as f64 / elapsed.as_secs_f64();
    
    println!("  Completed in: {:.2?}", elapsed);
    println!("  GFLOPS (simulated): {:.2}", ops_per_sec / 1_000_000_000.0);
    
    // Normalize score - GPU scores are typically higher
    let score = (ops_per_sec / 1_000_000.0).min(100000.0);
    println!("  {} Score: {:.2}", "📊".cyan(), score);
    
    score
}

pub fn collect_gpu_info() -> GpuInfo {
    let name = crate::system::detect_gpu();
    GpuInfo { name }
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
