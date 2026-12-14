//! 核心锁定/解锁逻辑。
//!
//! 实现方案（在联想笔记本内置 ITE 键盘上实测有效）：
//! - 内置键盘可能是内部 USB 上的 ITE 复合设备，PnP 禁用会被固件拒绝，ConfigFlags 会被系统重置。
//! - 锁定：`pnputil /remove-device <实例ID>`，立即切断输入；对其他可禁用节点回退到 PnP 禁用。
//! - 解锁：`pnputil /scan-devices`，被移除的设备重新枚举恢复。
//! - 持久：移除在重启后会恢复，因此托盘开机自启并在启动时按配置重新移除。

use crate::config::Config;
use crate::devices::{self, BusType, KeyboardDevice};
use std::process::Command;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LockOutcome {
    /// 已移除全部内置键盘节点，当前生效。
    Removed,
    /// 已处于锁定状态（无在场内置节点）。
    AlreadyLocked,
    /// 需要重启才能生效（兜底，本机不走此路径）。
    RebootRequired,
}

#[derive(Clone, Debug)]
pub struct LockResult {
    pub outcome: LockOutcome,
    pub removed_devices: Vec<KeyboardDevice>,
    pub still_present_internal: Vec<KeyboardDevice>,
    pub details: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyboardStatus {
    Unknown,
    Locked,
    Unlocked,
}

/// 判断设备是否可能是内置键盘。
pub fn could_be_internal(device: &KeyboardDevice, config: &Config) -> bool {
    // 1) 用户显式登记的实例 ID 优先。
    if config
        .internal_device_instance_ids
        .iter()
        .any(|id| id.eq_ignore_ascii_case(&device.instance_id))
    {
        return true;
    }

    // 2) 位于内部端口（位置路径含 ITEK）→ 内置。
    if device.is_internal_port() {
        return true;
    }

    // 3) 命中配置的硬件 ID 前缀 → 内置（含内置 ITE 控制器前缀）。
    if device.hardware_ids.iter().any(|hw| {
        config
            .internal_hardware_id_prefixes
            .iter()
            .any(|p| hw.to_ascii_uppercase().starts_with(&p.to_ascii_uppercase()))
    }) {
        return true;
    }

    // 4) 位置信息含 internal → 内置。
    if device
        .location_info
        .as_deref()
        .map(|l| l.to_ascii_lowercase().contains("internal"))
        .unwrap_or(false)
    {
        return true;
    }

    // 5) 纯 ACPI 键盘 → 内置（兜底；USB/蓝牙一律排除，避免误伤外接键盘）。
    matches!(device.bus_type, BusType::Acpi)
}

/// 选出所有在场的内置键盘候选，按“内部端口 > 显式登记 > 硬件前缀”排序。
pub fn internal_candidates(devices: &[KeyboardDevice], config: &Config) -> Vec<KeyboardDevice> {
    let mut list: Vec<KeyboardDevice> = devices
        .iter()
        .filter(|d| d.is_present && could_be_internal(d, config))
        .cloned()
        .collect();
    list.sort_by_key(|d| std::cmp::Reverse(score(d, config)));
    list
}

fn score(d: &KeyboardDevice, config: &Config) -> i32 {
    let mut s = 0;
    if d.is_internal_port() {
        s += 1_000_000;
    }
    if config
        .internal_device_instance_ids
        .iter()
        .any(|id| id.eq_ignore_ascii_case(&d.instance_id))
    {
        s += 500_000;
    }
    if d.hardware_ids.iter().any(|hw| {
        config
            .internal_hardware_id_prefixes
            .iter()
            .any(|p| hw.to_ascii_uppercase().starts_with(&p.to_ascii_uppercase()))
    }) {
        s += 250_000;
    }
    if matches!(d.bus_type, BusType::Acpi) {
        s += 5_000;
    }
    if !d.is_enabled {
        s += 100;
    }
    s
}

/// 是否存在可用的物理外接键盘（USB / 蓝牙，且不是内置候选）。
pub fn has_usable_external(devices: &[KeyboardDevice], config: &Config) -> bool {
    devices.iter().any(|d| {
        d.is_present
            && d.is_enabled
            && matches!(d.bus_type, BusType::Usb | BusType::Bluetooth)
            && !could_be_internal(d, config)
    })
}

pub fn get_status(config: &Config) -> KeyboardStatus {
    match devices::enumerate_keyboards() {
        Ok(devices) => {
            let internal: Vec<_> = devices
                .iter()
                .filter(|d| d.is_present && could_be_internal(d, config))
                .collect();
            if internal.is_empty() {
                if config.locked {
                    KeyboardStatus::Locked
                } else {
                    KeyboardStatus::Unknown
                }
            } else if internal.iter().any(|d| d.is_enabled) {
                KeyboardStatus::Unlocked
            } else {
                KeyboardStatus::Locked
            }
        }
        Err(_) => KeyboardStatus::Unknown,
    }
}

/// 锁定内置键盘：优先移除内部 USB 上的 ITE 复合设备；ACPI 节点尝试 PnP 禁用兜底。
pub fn lock(config: &mut Config, skip_external_check: bool) -> Result<LockResult, String> {
    let devices = devices::enumerate_keyboards()?;
    let candidates = internal_candidates(&devices, config);

    if candidates.is_empty() {
        // 已无在场内置节点：记录锁定态，供重启后自恢复。
        config.locked = true;
        let _ = crate::config::save(config);
        return Ok(LockResult {
            outcome: LockOutcome::AlreadyLocked,
            removed_devices: Vec::new(),
            still_present_internal: Vec::new(),
            details: vec!["未检测到在场的内置键盘节点，已标记为锁定状态。".to_string()],
        });
    }

    if !skip_external_check && config.require_external_keyboard && !has_usable_external(&devices, config) {
        return Err("未检测到外接键盘。连接外接键盘后再尝试锁定，以防止无法输入。".to_string());
    }

    let mut removed = Vec::new();
    let mut details = Vec::new();
    let mut pnp_failed: Vec<KeyboardDevice> = Vec::new();

    for dev in &candidates {
        if !dev.is_enabled {
            continue;
        }

        // 方案 A：内部 USB 复合设备优先用 remove-device（本机验证可靠）。
        if let Some(parent_usb) = usb_parent_of(dev) {
            match remove_device(&parent_usb) {
                Ok(()) => {
                    removed.push(dev.clone());
                    details.push(format!("已移除内置键盘控制器：{}", parent_usb));
                    continue;
                }
                Err(e) => details.push(format!("移除 {} 失败：{}", parent_usb, e)),
            }
        }

        // 方案 B：直接对键盘节点尝试 PnP 禁用（部分设备可行）。
        match devices::pnp_set_enabled(&dev.instance_id, false) {
            Ok(()) => {
                removed.push(dev.clone());
                details.push(format!("已禁用内置键盘节点：{}", dev.instance_id));
            }
            Err(e) => {
                details.push(format!("禁用 {} 失败：{}", dev.instance_id, e));
                pnp_failed.push(dev.clone());
            }
        }
    }

    // 重新枚举，确认真实结果（禁止假成功）。
    // PnP 禁用/移除是异步生效的，立即枚举可能仍看到旧状态，
    // 因此做短暂轮询（最多约 3 秒），只把“仍在场且仍启用”的内置节点视为未失效；
    // 服务已禁用的 ACPI 节点本就不产生输入，不应阻止判定为已锁定。
    let mut still: Vec<KeyboardDevice> = Vec::new();
    for _ in 0..15 {
        let after = devices::enumerate_keyboards()?;
        still = after
            .into_iter()
            .filter(|d| d.is_present && d.is_enabled && could_be_internal(d, config))
            .collect();
        if still.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }

    if still.is_empty() {
        config.locked = true;
        let _ = crate::config::save(config);
        Ok(LockResult {
            outcome: LockOutcome::Removed,
            removed_devices: removed,
            still_present_internal: Vec::new(),
            details,
        })
    } else {
        Ok(LockResult {
            outcome: LockOutcome::RebootRequired,
            removed_devices: removed,
            still_present_internal: still,
            details,
        })
    }
}

/// 解锁：恢复 PnP 状态并重新扫描设备。
pub fn unlock(config: &mut Config) -> Result<(), String> {
    // 先恢复可能被 PnP 禁用的节点（忽略失败）。
    if let Ok(devices) = devices::enumerate_keyboards() {
        for dev in devices.iter().filter(|d| could_be_internal(d, config) && !d.is_enabled) {
            let _ = devices::pnp_set_enabled(&dev.instance_id, true);
        }
    }

    // 重新扫描，让被移除的设备重新枚举出现。
    scan_devices()?;

    config.locked = false;
    let _ = crate::config::save(config);
    Ok(())
}

/// 从 HID 键盘节点的父链中找到对应的 USB 复合设备实例 ID。
fn usb_parent_of(dev: &KeyboardDevice) -> Option<String> {
    let parent = dev.parent_device_id.as_deref()?;
    if parent.to_ascii_uppercase().starts_with("USB\\") {
        // 父设备形如 USB\VID_xxxx&PID_xxxx&MI_00\...，复合设备需去掉 &MI_xx。
        Some(strip_mi(parent))
    } else {
        None
    }
}

fn strip_mi(id: &str) -> String {
    // USB\VID_048D&PID_C982&MI_00\7&... → USB\VID_048D&PID_C982\7&...
    let mut parts = id.splitn(2, '\\');
    let head = parts.next().unwrap_or(id);
    let tail = parts.next().unwrap_or("");
    let head_clean = head
        .split("&MI_")
        .next()
        .unwrap_or(head)
        .to_string();
    if tail.is_empty() {
        head_clean
    } else {
        format!("{}\\{}", head_clean, tail)
    }
}

fn remove_device(instance_id: &str) -> Result<(), String> {
    let output = Command::new("pnputil.exe")
        .args(["/remove-device", instance_id])
        .output()
        .map_err(|e| format!("无法调用 pnputil：{}", e))?;
    let text = decode_output(&output.stdout);
    let err = decode_output(&output.stderr);
    if output.status.success() && !text.contains("失败") && !text.contains("Failed") {
        Ok(())
    } else {
        Err(format!("{}{}", text.trim(), err.trim()))
    }
}

fn scan_devices() -> Result<(), String> {
    let output = Command::new("pnputil.exe")
        .arg("/scan-devices")
        .output()
        .map_err(|e| format!("无法调用 pnputil：{}", e))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(decode_output(&output.stderr).trim().to_string())
    }
}

fn decode_output(bytes: &[u8]) -> String {
    // pnputil 中文输出为 OEM 码页（GBK），用系统码页解码，保证“失败/成功”关键字判断准确。
    crate::win32::decode_oem(bytes)
}
