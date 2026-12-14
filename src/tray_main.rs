//! 托盘入口：无命令行参数时启动；非管理员时自动以管理员身份重启。

#![windows_subsystem = "windows"]

use lockkeyrust::win32::*;
use lockkeyrust::tray;

fn main() {
    let is_admin = unsafe { IsUserAnAdmin() } != 0;
    if !is_admin {
        if elevate() {
            return;
        }
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                to_wide("需要管理员权限才能锁定内置键盘。").as_ptr(),
                to_wide("lockkeyrust").as_ptr(),
                MB_OK | MB_ICONWARNING,
            );
        }
        std::process::exit(4);
    }
    std::process::exit(tray::run());
}

/// 以 runas 方式重新启动自身；成功发起则返回 true。
fn elevate() -> bool {
    unsafe {
        let exe = match std::env::current_exe() {
            Ok(p) => p,
            Err(_) => return false,
        };
        let file = to_wide(&exe.to_string_lossy());
        let verb = to_wide("runas");
        let r = ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
        (r as isize) > 32
    }
}
