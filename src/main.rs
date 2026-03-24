use clap::Parser;
use std::process;

mod benchmarks;
mod commands;
mod logging;
mod system;

use commands::run_info::run_info;
use commands::run_benchmark::run_benchmark;
use commands::Command;

#[derive(Parser)]
#[command(name = "openbenchmark")]
#[command(version = "0.1.0")]
#[command(about = "CLI PC Benchmarking Software", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    
    let cli = Cli::parse();

    match cli.command {
        Some(Command::Info) => {
            if let Err(e) = run_info() {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
        Some(Command::Bench { bench_type }) => {
            if let Err(e) = run_benchmark(bench_type) {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
        Some(Command::Run) => {
            if let Err(e) = run_benchmark(Some("all".to_string())) {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
        None => {
            if let Err(e) = run_benchmark(Some("all".to_string())) {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
    }
}
