use clap::Subcommand;

#[derive(Subcommand)]
pub enum Command {
    /// Display system information
    Info,
    /// Run benchmarks
    Bench {
        /// Type of benchmark: cpu, memory, disk, all
        #[arg(default_value = "all")]
        bench_type: Option<String>,
    },
    /// Run benchmarks and log results
    Run,
}

pub mod run_info;
pub mod run_benchmark;
