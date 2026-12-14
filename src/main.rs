//! 命令行入口（控制台程序，保留用于诊断与脚本调用）。

use lockkeyrust::{cli, win32};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let is_admin = unsafe { win32::IsUserAnAdmin() } != 0;
    let code = cli::run(&args, is_admin);
    std::process::exit(code);
}
