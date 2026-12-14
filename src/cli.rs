//! 命令行调试入口（保留用于诊断；正式使用以托盘为主）。

use crate::config;
use crate::core::{self, KeyboardStatus, LockOutcome};
use crate::devices::{self, BusType};

pub fn run(args: &[String], is_admin: bool) -> i32 {
    if args.is_empty() {
        print_help();
        return 1;
    }
    match args[0].to_ascii_lowercase().as_str() {
        "lock" => {
            let force = args.iter().any(|a| a.eq_ignore_ascii_case("--force"));
            lock(is_admin, force)
        }
        "unlock" => unlock(is_admin),
        "status" => status(),
        "debug" => debug(),
        "help" | "--help" | "-h" => {
            print_help();
            0
        }
        other => {
            println!("未知命令：{}", other);
            print_help();
            1
        }
    }
}

fn print_help() {
    println!("lockkeyrust 内置键盘锁定工具");
    println!();
    println!("用法：lockkeyrust <命令> [选项]");
    println!();
    println!("命令：");
    println!("  lock [--force]   锁定内置键盘（--force 跳过外接键盘检查）");
    println!("  unlock           解锁内键（恢复内置键盘）");
    println!("  status           查看当前锁定状态");
    println!("  debug            输出所有键盘设备与判定详情");
    println!("  help             显示本帮助");
    println!();
    println!("退出码：0 成功；2 缺少外接键盘；4 需要管理员；5 设备操作失败；7 需要重启。");
}

fn lock(is_admin: bool, force: bool) -> i32 {
    if !is_admin {
        println!("需要管理员权限：请右键以管理员身份运行，或在托盘中操作。");
        return 4;
    }
    let mut cfg = config::load();
    match core::lock(&mut cfg, force) {
        Ok(result) => {
            for line in &result.details {
                println!("  · {}", line);
            }
            match result.outcome {
                LockOutcome::Removed => {
                    println!("已锁定内置键盘，外接键盘与触摸板不受影响。");
                    0
                }
                LockOutcome::AlreadyLocked => {
                    println!("内置键盘已处于锁定状态（无在场内置节点）。");
                    0
                }
                LockOutcome::RebootRequired => {
                    println!("部分内置节点需要重启后才能完全失效：");
                    for d in &result.still_present_internal {
                        println!("  - {}（{}）", d.description, d.instance_id);
                    }
                    7
                }
            }
        }
        Err(e) if e.contains("外接键盘") => {
            println!("{}", e);
            println!("如确认无外接键盘仍要锁定，请加 --force。");
            2
        }
        Err(e) => {
            println!("锁定失败：{}", e);
            5
        }
    }
}

fn unlock(is_admin: bool) -> i32 {
    if !is_admin {
        println!("需要管理员权限：请右键以管理员身份运行，或在托盘中操作。");
        return 4;
    }
    let mut cfg = config::load();
    match core::unlock(&mut cfg) {
        Ok(()) => {
            println!("已恢复内置键盘，请稍候让系统重新识别设备。");
            0
        }
        Err(e) => {
            println!("解锁失败：{}", e);
            5
        }
    }
}

fn status() -> i32 {
    let cfg = config::load();
    let live = core::get_status(&cfg);
    println!("配置记录 locked = {}", cfg.locked);
    println!(
        "实时状态 = {}",
        match live {
            KeyboardStatus::Locked => "已锁定（内置键盘不在场或已禁用）",
            KeyboardStatus::Unlocked => "已启用",
            KeyboardStatus::Unknown => "未知（可能未识别到内置键盘）",
        }
    );
    match live {
        KeyboardStatus::Locked => 0,
        KeyboardStatus::Unlocked => 1,
        KeyboardStatus::Unknown => 3,
    }
}

fn debug() -> i32 {
    let cfg = config::load();
    println!("配置文件：{}", config::config_path().display());
    println!();
    match devices::enumerate_keyboards() {
        Ok(list) if list.is_empty() => {
            println!("未枚举到任何键盘类设备。");
            3
        }
        Ok(list) => {
            println!("共 {} 个键盘类设备：", list.len());
            for d in &list {
                let internal = core::could_be_internal(d, &cfg);
                println!();
                println!("实例 ID   ：{}", d.instance_id);
                println!("描述      ：{}", d.description);
                println!(
                    "总线      ：{}；启用={}；在场={}；可移除={}；problem={}",
                    bus_name(d.bus_type),
                    d.is_enabled,
                    d.is_present,
                    d.is_removable,
                    if d.problem == u32::MAX {
                        "读取失败".to_string()
                    } else {
                        d.problem.to_string()
                    }
                );
                println!("判定      ：{}", if internal { "内置" } else { "外接/其他" });
                if !d.hardware_ids.is_empty() {
                    println!("硬件 ID   ：{}", d.hardware_ids.join(" | "));
                }
                if let Some(loc) = &d.location_info {
                    println!("位置信息  ：{}", loc);
                }
                if !d.location_paths.is_empty() {
                    println!("位置路径  ：{}", d.location_paths.join(" | "));
                }
                if let Some(p) = &d.parent_device_id {
                    println!("直接父设备：{}", p);
                }
            }
            println!();
            println!(
                "外接可用键盘：{}",
                if core::has_usable_external(&list, &cfg) {
                    "有"
                } else {
                    "无"
                }
            );
            0
        }
        Err(e) => {
            println!("枚举键盘失败：{}", e);
            5
        }
    }
}

fn bus_name(b: BusType) -> &'static str {
    match b {
        BusType::Acpi => "ACPI",
        BusType::Usb => "USB",
        BusType::Bluetooth => "蓝牙",
        BusType::Virtual => "虚拟",
        BusType::Unknown => "未知",
    }
}
