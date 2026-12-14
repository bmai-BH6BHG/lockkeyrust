//! 配置读写。配置位于 `%APPDATA%\lockkeyrust\config.json`，字段使用 camelCase。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const DEFAULT_HARDWARE_ID_PREFIXES: &[&str] = &[
    "ACPI\\PNP0303",
    "ACPI\\VEN_",
    "HID\\VID_06CB",
    "HID\\VID_17EF",
    "HID\\VID_04F3",
    // 部分品牌内置键盘控制器（可按需增删）
    "USB\\VID_048D&PID_C982",
    "HID\\VID_048D&PID_C982",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub internal_device_instance_ids: Vec<String>,
    pub internal_hardware_id_prefixes: Vec<String>,
    pub require_external_keyboard: bool,
    pub auto_unlock_timeout_minutes: u32,
    pub global_hotkey: String,
    pub persistent_lock: bool,
    /// 是否处于锁定状态（重启后由托盘据此自动重新锁定）。
    pub locked: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            internal_device_instance_ids: Vec::new(),
            internal_hardware_id_prefixes: DEFAULT_HARDWARE_ID_PREFIXES
                .iter()
                .map(|s| s.to_string())
                .collect(),
            require_external_keyboard: true,
            auto_unlock_timeout_minutes: 10,
            global_hotkey: "Ctrl+Alt+K".to_string(),
            persistent_lock: false,
            locked: false,
        }
    }
}

pub fn config_path() -> PathBuf {
    let base = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("lockkeyrust").join("config.json")
}

pub fn load() -> Config {
    let path = config_path();
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let mut cfg: Config = serde_json::from_str(&text).unwrap_or_default();
            // 旧配置文件可能缺少新增的内置前缀（如 048D ITE 控制器），
            // 合并默认前缀，避免升级后判定失效。
            for p in DEFAULT_HARDWARE_ID_PREFIXES {
                if !cfg
                    .internal_hardware_id_prefixes
                    .iter()
                    .any(|x| x.eq_ignore_ascii_case(p))
                {
                    cfg.internal_hardware_id_prefixes.push((*p).to_string());
                }
            }
            cfg
        }
        Err(_) => Config::default(),
    }
}

pub fn save(config: &Config) -> Result<(), String> {
    let path = config_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("写入配置失败：{}", e))
}
