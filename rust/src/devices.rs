//! 键盘设备枚举与总线/内置判定。
//!
//! 判定思路：
//! - 内置键盘可能挂在内部 USB 端口上（位置路径含 `ITEK` 等主板内嵌标记），
//!   PnP 禁用可能被固件拒绝，但 `pnputil /remove-device` 可立即移除、`/scan-devices` 可恢复。
//! - 位置路径需向上追溯父设备：HID 键盘子节点自身往往没有位置路径，标记在其 USB 父设备上。
//! - 外接键盘（USB / 蓝牙）不能误判为内置。

use crate::win32::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BusType {
    Unknown,
    Acpi,
    Usb,
    Bluetooth,
    Virtual,
}

#[derive(Clone, Debug)]
pub struct KeyboardDevice {
    pub instance_id: String,
    pub description: String,
    pub hardware_ids: Vec<String>,
    pub location_info: Option<String>,
    pub location_paths: Vec<String>,
    pub is_enabled: bool,
    pub is_present: bool,
    pub is_removable: bool,
    pub bus_type: BusType,
    pub parent_device_id: Option<String>,
    /// CM_Get_DevNode_Status 报告的 problem 码（0 表示无问题），用于诊断。
    pub problem: u32,
}

impl KeyboardDevice {
    /// 是否在内部端口上（位置路径含 ITEK 等主板内嵌控制器标记）。
    pub fn is_internal_port(&self) -> bool {
        self.location_paths
            .iter()
            .any(|p| p.contains("ITEK") || p.contains("ITE Device"))
    }
}

struct DevInfoSet(HDEVINFO);
impl Drop for DevInfoSet {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                SetupDiDestroyDeviceInfoList(self.0);
            }
        }
    }
}

/// 枚举所有在场的键盘类设备。
pub fn enumerate_keyboards() -> Result<Vec<KeyboardDevice>, String> {
    let mut result = Vec::new();
    unsafe {
        let set = SetupDiGetClassDevsW(&KEYBOARD_CLASS_GUID, std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT);
        if set.is_null() || set == (-1isize as HDEVINFO) {
            return Err(format!("SetupDiGetClassDevs 失败，错误码 {}", last_error()));
        }
        let set = DevInfoSet(set);

        let mut index: u32 = 0;
        loop {
            let mut data = SP_DEVINFO_DATA {
                cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32,
                ..Default::default()
            };
            if SetupDiEnumDeviceInfo(set.0, index, &mut data) == 0 {
                let err = last_error();
                if err == ERROR_NO_MORE_ITEMS {
                    break;
                }
                return Err(format!("SetupDiEnumDeviceInfo 失败，错误码 {}", err));
            }

            if let Some(device) = read_device(set.0, &data) {
                result.push(device);
            }
            index += 1;
        }
    }
    Ok(result)
}

fn read_device(set: HDEVINFO, data: &SP_DEVINFO_DATA) -> Option<KeyboardDevice> {
    let instance_id = get_instance_id(set, data)?;
    let description = get_string_property(set, data, SPDRP_FRIENDLYNAME)
        .or_else(|| get_string_property(set, data, SPDRP_DEVICEDESC))
        .unwrap_or_else(|| instance_id.clone());
    let hardware_ids = get_multi_string_property(set, data, SPDRP_HARDWAREID);
    let location_info = get_string_property(set, data, SPDRP_LOCATION_INFORMATION);
    let (is_enabled, is_present, problem) = get_status(data.DevInst);
    let (bus_type, parent_id) = resolve_bus_type(data.DevInst, &instance_id);
    let mut location_paths = get_location_paths(data.DevInst);
    // HID 键盘子节点自身通常没有位置路径，ITEK 等内部标记在其父设备上；
    // 向上追溯一层，把父设备的位置路径并入，用于内置端口判定。
    if location_paths.is_empty() {
        if let Some(parent) = parent_id.as_deref() {
            if let Some(parent_inst) = locate_dev_node(parent) {
                location_paths = get_location_paths(parent_inst);
            }
        }
    }

    let is_removable = matches!(bus_type, BusType::Usb | BusType::Bluetooth)
        || location_info
            .as_deref()
            .map(|l| {
                l.contains("USB") || l.contains("Bluetooth") || l.contains("BTHENUM")
            })
            .unwrap_or(false);

    Some(KeyboardDevice {
        instance_id,
        description,
        hardware_ids,
        location_info,
        location_paths,
        is_enabled,
        is_present,
        is_removable,
        bus_type,
        parent_device_id: parent_id,
        problem,
    })
}

fn get_instance_id(set: HDEVINFO, data: &SP_DEVINFO_DATA) -> Option<String> {
    unsafe {
        let mut required: u32 = 0;
        SetupDiGetDeviceInstanceIdW(set, data, std::ptr::null_mut(), 0, &mut required);
        if required == 0 {
            return None;
        }
        let mut buf = vec![0u16; required as usize + 1];
        if SetupDiGetDeviceInstanceIdW(set, data, buf.as_mut_ptr(), buf.len() as u32, &mut required) == 0 {
            return None;
        }
        Some(from_wide(&buf))
    }
}

fn get_string_property(set: HDEVINFO, data: &SP_DEVINFO_DATA, prop: u32) -> Option<String> {
    unsafe {
        let mut required: u32 = 0;
        let mut reg_type: u32 = 0;
        SetupDiGetDeviceRegistryPropertyW(set, data, prop, &mut reg_type, std::ptr::null_mut(), 0, &mut required);
        let err = last_error();
        if required == 0 {
            return None;
        }
        if err != ERROR_INSUFFICIENT_BUFFER && err != 0 {
            return None;
        }
        let mut buf = vec![0u8; required as usize];
        if SetupDiGetDeviceRegistryPropertyW(set, data, prop, &mut reg_type, buf.as_mut_ptr(), buf.len() as u32, &mut required) == 0 {
            return None;
        }
        let wide: Vec<u16> = buf
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let s = from_wide(&wide);
        if s.trim().is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

fn get_multi_string_property(set: HDEVINFO, data: &SP_DEVINFO_DATA, prop: u32) -> Vec<String> {
    unsafe {
        let mut required: u32 = 0;
        let mut reg_type: u32 = 0;
        SetupDiGetDeviceRegistryPropertyW(set, data, prop, &mut reg_type, std::ptr::null_mut(), 0, &mut required);
        if required == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u8; required as usize];
        if SetupDiGetDeviceRegistryPropertyW(set, data, prop, &mut reg_type, buf.as_mut_ptr(), buf.len() as u32, &mut required) == 0 {
            return Vec::new();
        }
        let wide: Vec<u16> = buf
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        from_wide_multi(&wide)
    }
}

fn get_status(dev_inst: u32) -> (bool, bool, u32) {
    unsafe {
        let mut status: u32 = 0;
        let mut problem: u32 = 0;
        let rc = CM_Get_DevNode_Status(&mut status, &mut problem, dev_inst, 0);
        if rc != CR_SUCCESS {
            // 无法取状态时按“启用且在场”处理，避免误判为已锁定。
            return (true, true, u32::MAX);
        }
        let dn_disabled = 0x20u32;
        let dn_removed = 0x80u32;
        // 注意：problem 码是十进制。CM_PROB_DISABLED = 22，CM_PROB_DISABLED_SERVICE = 24。
        let cm_prob_disabled = 22u32;
        // 设备服务被禁用（如 i8042prt Start=4）时不产生任何输入，按“未启用”处理。
        let cm_prob_disabled_service = 24u32;
        let is_enabled = (status & dn_disabled) == 0
            && problem != cm_prob_disabled
            && problem != cm_prob_disabled_service;
        let is_present = (status & dn_removed) == 0;
        (is_enabled, is_present, problem)
    }
}

fn get_location_paths(dev_inst: u32) -> Vec<String> {
    unsafe {
        let mut size: u32 = 0;
        let mut prop_type: u32 = 0;
        let rc = CM_Get_DevNode_PropertyW(
            dev_inst,
            &DEVPKEY_DEVICE_LOCATION_PATHS,
            &mut prop_type,
            std::ptr::null_mut(),
            &mut size,
            0,
        );
        // CR_BUFFER_SMALL = 0x1A
        if rc != 0x1A && rc != CR_SUCCESS {
            return Vec::new();
        }
        if size == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u8; size as usize];
        let rc = CM_Get_DevNode_PropertyW(
            dev_inst,
            &DEVPKEY_DEVICE_LOCATION_PATHS,
            &mut prop_type,
            buf.as_mut_ptr(),
            &mut size,
            0,
        );
        if rc != CR_SUCCESS {
            return Vec::new();
        }
        let wide: Vec<u16> = buf
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        from_wide_multi(&wide)
    }
}

fn get_device_id(dev_inst: u32) -> Option<String> {
    unsafe {
        let mut len: u32 = 0;
        if CM_Get_Device_ID_Size(&mut len, dev_inst, 0) != CR_SUCCESS || len == 0 {
            return None;
        }
        let mut buf = vec![0u16; len as usize + 1];
        if CM_Get_Device_IDW(dev_inst, buf.as_mut_ptr(), buf.len() as u32, 0) != CR_SUCCESS {
            return None;
        }
        Some(from_wide(&buf))
    }
}

fn classify_device_id(id: &str) -> BusType {
    let upper = id.to_ascii_uppercase();
    if upper.starts_with("ACPI\\") {
        BusType::Acpi
    } else if upper.starts_with("USB\\") || upper.starts_with("USBSTOR\\") {
        BusType::Usb
    } else if upper.starts_with("BTHENUM\\") || upper.starts_with("BTHLE\\") || upper.starts_with("BTHHFENUM\\") {
        BusType::Bluetooth
    } else if upper.starts_with("ROOT\\")
        || upper.starts_with("SWD\\")
        || upper.contains("HIDBUS")
        || upper.starts_with("TERMINPUT_BUS\\")
        || upper.starts_with("VHF\\")
    {
        BusType::Virtual
    } else {
        BusType::Unknown
    }
}

/// 向上追溯父设备链判定总线归属。
fn resolve_bus_type(dev_inst: u32, instance_id: &str) -> (BusType, Option<String>) {
    unsafe {
        let mut current = dev_inst;
        let mut direct_parent: Option<String> = None;
        for depth in 0..16 {
            let mut parent: u32 = 0;
            if CM_Get_Parent(&mut parent, current, 0) != CR_SUCCESS {
                break;
            }
            let parent_id = match get_device_id(parent) {
                Some(id) => id,
                None => break,
            };
            if depth == 0 {
                direct_parent = Some(parent_id.clone());
            }
            let bus = classify_device_id(&parent_id);
            if bus != BusType::Unknown {
                return (bus, direct_parent);
            }
            current = parent;
        }
        (classify_device_id(instance_id), direct_parent)
    }
}

/// 直接按实例 ID 定位设备节点，判断是否当前在场。
pub fn is_device_present(instance_id: &str) -> bool {
    unsafe {
        let wide = to_wide(instance_id);
        let mut dev_inst: u32 = 0;
        if CM_Locate_DevNodeW(&mut dev_inst, wide.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS {
            return false;
        }
        let mut status: u32 = 0;
        let mut problem: u32 = 0;
        if CM_Get_DevNode_Status(&mut status, &mut problem, dev_inst, 0) != CR_SUCCESS {
            return false;
        }
        let dn_removed = 0x80u32;
        (status & dn_removed) == 0
    }
}

/// 按实例 ID 取得 devnode 句柄（用于读取父设备属性）。
fn locate_dev_node(instance_id: &str) -> Option<u32> {
    unsafe {
        let wide = to_wide(instance_id);
        let mut dev_inst: u32 = 0;
        if CM_Locate_DevNodeW(&mut dev_inst, wide.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) != CR_SUCCESS {
            return None;
        }
        Some(dev_inst)
    }
}

/// 兼容旧接口：SetupAPI 禁用（部分设备被固件拒绝，返回错误信息）。
pub fn pnp_set_enabled(instance_id: &str, enable: bool) -> Result<(), String> {
    unsafe {
        let set = SetupDiGetClassDevsW(&KEYBOARD_CLASS_GUID, std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT);
        if set.is_null() || set == (-1isize as HDEVINFO) {
            return Err(format!("SetupDiGetClassDevs 失败，错误码 {}", last_error()));
        }
        let set = DevInfoSet(set);

        let mut index: u32 = 0;
        loop {
            let mut data = SP_DEVINFO_DATA {
                cbSize: std::mem::size_of::<SP_DEVINFO_DATA>() as u32,
                ..Default::default()
            };
            if SetupDiEnumDeviceInfo(set.0, index, &mut data) == 0 {
                let err = last_error();
                if err == ERROR_NO_MORE_ITEMS {
                    break;
                }
                return Err(format!("SetupDiEnumDeviceInfo 失败，错误码 {}", err));
            }
            if let Some(id) = get_instance_id(set.0, &data) {
                if id.eq_ignore_ascii_case(instance_id) {
                    return apply_prop_change(set.0, &data, enable);
                }
            }
            index += 1;
        }
        Err(format!("未找到键盘设备 '{}'", instance_id))
    }
}

fn apply_prop_change(set: HDEVINFO, data: &SP_DEVINFO_DATA, enable: bool) -> Result<(), String> {
    unsafe {
        let mut params = SP_PROPCHANGE_PARAMS {
            ClassInstallHeader: SP_CLASSINSTALL_HEADER {
                cbSize: std::mem::size_of::<SP_CLASSINSTALL_HEADER>() as u32,
                InstallFunction: DIF_PROPERTYCHANGE,
            },
            StateChange: if enable { DICS_ENABLE } else { DICS_DISABLE },
            Scope: DICS_FLAG_GLOBAL,
            HwProfile: 0,
        };
        if SetupDiSetClassInstallParamsW(
            set,
            data,
            &mut params,
            std::mem::size_of::<SP_PROPCHANGE_PARAMS>() as u32,
        ) == 0
        {
            return Err(format!("SetupDiSetClassInstallParams 失败，错误码 {}", last_error()));
        }
        if SetupDiCallClassInstaller(DIF_PROPERTYCHANGE, set, data) == 0 {
            let err = last_error();
            return Err(format!("SetupDiCallClassInstaller 失败，错误码 0x{:08X}", err));
        }
        Ok(())
    }
}
