use crate::system::collect_system_info;

pub fn run_info() -> Result<(), String> {
    let info = collect_system_info();
    println!("{}", info);
    Ok(())
}
