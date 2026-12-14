//! 托盘程序：右下角图标 + 右键菜单（锁定 / 解锁 / 状态 / 开机自启 / 打开配置 / 退出）。

use crate::config::{self, Config};
use crate::core::{self, KeyboardStatus, LockOutcome};
use crate::win32::*;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicIsize, Ordering};

const IDM_LOCK: u32 = 1001;
const IDM_UNLOCK: u32 = 1002;
const IDM_STATUS: u32 = 1003;
const IDM_AUTOSTART: u32 = 1004;
const IDM_CONFIG: u32 = 1005;
const IDM_EXIT: u32 = 1006;
const TIMER_AUTO_UNLOCK: usize = 1;
const HOTKEY_ID: i32 = 1;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static HWND_RAW: AtomicIsize = AtomicIsize::new(0);

pub fn run() -> i32 {
    unsafe {
        // 单实例：已有托盘在运行则直接退出。
        let mutex_name = to_wide("lockkeyrust-Tray-SingleInstance");
        let mutex = CreateMutexW(std::ptr::null_mut(), 0, mutex_name.as_ptr());
        if !mutex.is_null() && last_error() == ERROR_ALREADY_EXISTS {
            return 0;
        }

        let hinst = GetModuleHandleW(std::ptr::null());
        let class_name = to_wide("LockkeyrustTrayWnd");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: load_system_icon(IDI_SHIELD),
            hCursor: LoadCursorW(std::ptr::null_mut(), 32512usize as *const u16),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: load_system_icon(IDI_SHIELD),
        };
        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            to_wide("lockkeyrust").as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null_mut(),
        );
        if hwnd.is_null() {
            return 1;
        }
        HWND_RAW.store(hwnd as isize, Ordering::SeqCst);

        add_icon(hwnd, false);

        // 启动时若上次是锁定态，自动重新移除内置键盘（重启后设备会重新枚举）。
        let mut cfg = config::load();
        if cfg.locked {
            let _ = core::lock(&mut cfg, true);
        }
        register_hotkey(hwnd, &cfg.global_hotkey);
        refresh_ui(hwnd, &cfg);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        0
    }
}

extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TRAYICON => {
                let mouse = (lparam & 0xFFFF) as u32;
                if mouse == WM_LBUTTONUP {
                    toggle(hwnd);
                } else if mouse == WM_RBUTTONUP {
                    show_menu(hwnd);
                }
                0
            }
            WM_COMMAND => {
                let id = (wparam & 0xFFFF) as u32;
                handle_command(hwnd, id);
                0
            }
            WM_HOTKEY => {
                if wparam as i32 == HOTKEY_ID {
                    toggle(hwnd);
                }
                0
            }
            WM_TIMER => {
                if (wparam & 0xFFFF) as usize == TIMER_AUTO_UNLOCK {
                    let mut cfg = config::load();
                    let _ = core::unlock(&mut cfg);
                    refresh_ui(hwnd, &cfg);
                }
                0
            }
            WM_DESTROY => {
                UnregisterHotKey(hwnd, HOTKEY_ID);
                remove_icon(hwnd);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn toggle(hwnd: HWND) {
    let cfg = config::load();
    if matches!(core::get_status(&cfg), KeyboardStatus::Locked) {
        do_unlock(hwnd);
    } else {
        do_lock(hwnd, false);
    }
}

/// 解析形如 "Ctrl+Alt+K" 的热键字符串；无法解析时返回 None（不注册）。
fn parse_hotkey(spec: &str) -> Option<(u32, u32)> {
    let mut mods = MOD_NOREPEAT;
    let mut vk: Option<u32> = None;
    for raw in spec.split('+') {
        let part = raw.trim();
        if part.is_empty() {
            continue;
        }
        let low = part.to_ascii_lowercase();
        match low.as_str() {
            "ctrl" | "control" => mods |= MOD_CONTROL,
            "alt" => mods |= MOD_ALT,
            "shift" => mods |= MOD_SHIFT,
            "win" | "meta" | "super" => mods |= MOD_WIN,
            _ => {
                // 主键：字母 / 数字 / F1-F12
                let bytes = part.as_bytes();
                if bytes.len() == 1 {
                    let c = bytes[0].to_ascii_uppercase();
                    if c.is_ascii_alphanumeric() {
                        vk = Some(c as u32);
                    }
                } else if low.starts_with('f') {
                    if let Ok(n) = low[1..].parse::<u32>() {
                        if (1..=12).contains(&n) {
                            vk = Some(0x70 + n - 1);
                        }
                    }
                }
            }
        }
    }
    vk.map(|k| (mods, k))
}

/// 注册全局热键；失败时静默（不阻塞托盘运行）。
fn register_hotkey(hwnd: HWND, spec: &str) {
    if let Some((mods, vk)) = parse_hotkey(spec) {
        unsafe {
            RegisterHotKey(hwnd, HOTKEY_ID, mods, vk);
        }
    }
}

fn do_lock(hwnd: HWND, skip_external_check: bool) {
    let mut cfg = config::load();
    match core::lock(&mut cfg, skip_external_check) {
        Ok(result) => {
            match result.outcome {
                LockOutcome::Removed | LockOutcome::AlreadyLocked => {
                    refresh_ui(hwnd, &cfg);
                    balloon(hwnd, "lockkeyrust", "内置键盘已锁定，外接键盘和触摸板不受影响。", 1);
                }
                LockOutcome::RebootRequired => {
                    refresh_ui(hwnd, &cfg);
                    let text = format!(
                        "已处理内置键盘，但仍有节点需要重启后生效。\n\n仍存在的内置节点：{}",
                        result
                            .still_present_internal
                            .iter()
                            .map(|d| d.description.clone())
                            .collect::<Vec<_>>()
                            .join("；")
                    );
                    message_box(hwnd, &text, MB_OK | MB_ICONWARNING);
                }
            }
        }
        Err(e) if e.contains("外接键盘") => {
            let ask = format!("{}\n\n是否仍要强制锁定？（无外接键盘时，锁定后只能用鼠标/触摸板解锁）", e);
            if message_box(hwnd, &ask, MB_YESNO | MB_ICONQUESTION) == IDYES {
                do_lock(hwnd, true);
            }
        }
        Err(e) => {
            message_box(hwnd, &format!("锁定失败：{}", e), MB_OK | MB_ICONWARNING);
        }
    }
}

fn do_unlock(hwnd: HWND) {
    let mut cfg = config::load();
    match core::unlock(&mut cfg) {
        Ok(()) => {
            refresh_ui(hwnd, &cfg);
            balloon(hwnd, "lockkeyrust", "已恢复内置键盘，请稍候让系统重新识别设备。", 1);
        }
        Err(e) => {
            message_box(hwnd, &format!("解锁失败：{}", e), MB_OK | MB_ICONWARNING);
        }
    }
}

fn show_status(hwnd: HWND) {
    let cfg = config::load();
    let text = match core::get_status(&cfg) {
        KeyboardStatus::Locked => "内置键盘当前已锁定（设备已移除），外接键盘不受影响。",
        KeyboardStatus::Unlocked => "内置键盘当前已启用。",
        KeyboardStatus::Unknown => "无法确定内置键盘状态，可能未识别到内置键盘。",
    };
    message_box(hwnd, text, MB_OK | MB_ICONINFORMATION);
}

fn handle_command(hwnd: HWND, id: u32) {
    match id {
        IDM_LOCK => do_lock(hwnd, false),
        IDM_UNLOCK => do_unlock(hwnd),
        IDM_STATUS => show_status(hwnd),
        IDM_AUTOSTART => {
            if autostart_installed() {
                if let Err(e) = uninstall_autostart() {
                    message_box(hwnd, &format!("关闭开机自启失败：{}", e), MB_OK | MB_ICONWARNING);
                } else {
                    balloon(hwnd, "lockkeyrust", "已关闭开机自动启动。", 1);
                }
            } else if let Err(e) = install_autostart() {
                message_box(hwnd, &format!("开启开机自启失败：{}", e), MB_OK | MB_ICONWARNING);
            } else {
                balloon(hwnd, "lockkeyrust", "已开启开机自动启动（计划任务，最高权限）。", 1);
            }
        }
        IDM_CONFIG => open_config(hwnd),
        IDM_EXIT => request_exit(hwnd),
        _ => {}
    }
}

/// 退出前检查：若内置键盘仍处于锁定态，提醒用户可能无法打字，需明确确认。
fn request_exit(hwnd: HWND) {
    let cfg = config::load();
    if matches!(core::get_status(&cfg), KeyboardStatus::Locked) {
        let ask = "内置键盘当前处于锁定状态。\n\n现在退出将不再自动恢复内置键盘，\
                   重启后也不会自动重新锁定。\n\n是否先解锁并退出？\n\n\
                   「是」= 解锁并退出　「否」= 保持锁定并退出　「取消」= 不退出";
        match message_box(hwnd, ask, MB_YESNOCANCEL | MB_ICONQUESTION) {
            IDYES => {
                do_unlock(hwnd);
                unsafe {
                    DestroyWindow(hwnd);
                }
            }
            IDNO => unsafe {
                DestroyWindow(hwnd);
            },
            _ => {}
        }
    } else {
        unsafe {
            DestroyWindow(hwnd);
        }
    }
}

fn show_menu(hwnd: HWND) {
    unsafe {
        let cfg = config::load();
        let locked = matches!(core::get_status(&cfg), KeyboardStatus::Locked);
        let autostart = autostart_installed();

        let menu = CreatePopupMenu();
        append(menu, IDM_LOCK, "锁定内置键盘", !locked, false);
        append(menu, IDM_UNLOCK, "解锁内置键盘", locked, false);
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        append(menu, IDM_STATUS, "查看状态", true, false);
        append(menu, IDM_AUTOSTART, "开机自动启动", true, autostart);
        append(menu, IDM_CONFIG, "打开配置文件", true, false);
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        append(menu, IDM_EXIT, "退出", true, false);

        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        );
        DestroyMenu(menu);
        PostMessageW(hwnd, 0, 0, 0);
        if cmd != 0 {
            handle_command(hwnd, cmd as u32);
        }
    }
}

unsafe fn append(menu: HMENU, id: u32, text: &str, enabled: bool, checked: bool) {
    let mut flags = MF_STRING;
    if !enabled {
        flags |= MF_GRAYED;
    }
    if checked {
        flags |= MF_CHECKED;
    }
    let wide = to_wide(text);
    AppendMenuW(menu, flags, id as usize, wide.as_ptr());
}

fn refresh_ui(hwnd: HWND, cfg: &Config) {
    let status = core::get_status(cfg);
    let (icon, tip) = match status {
        KeyboardStatus::Locked => (IDI_SHIELD, "lockkeyrust：内置键盘已锁定（右键可解锁）"),
        KeyboardStatus::Unlocked => (IDI_APPLICATION, "lockkeyrust：内置键盘已启用（右键可锁定）"),
        KeyboardStatus::Unknown => (IDI_APPLICATION, "lockkeyrust：未知状态"),
    };
    modify_icon(hwnd, icon, tip);

    // 自动解锁定时器：仅在锁定时启动；persistentLock 或超时为 0 时不启动。
    unsafe {
        if matches!(status, KeyboardStatus::Locked)
            && !cfg.persistent_lock
            && cfg.auto_unlock_timeout_minutes > 0
        {
            let ms = cfg.auto_unlock_timeout_minutes.saturating_mul(60_000);
            SetTimer(hwnd, TIMER_AUTO_UNLOCK, ms, std::ptr::null());
        } else {
            KillTimer(hwnd, TIMER_AUTO_UNLOCK);
        }
    }
}

fn load_system_icon(id: u32) -> HICON {
    unsafe { LoadIconW(std::ptr::null_mut(), id as usize as *const u16) }
}

fn new_nid(hwnd: HWND, flags: u32) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: flags,
        uCallbackMessage: WM_TRAYICON,
        hIcon: std::ptr::null_mut(),
        szTip: [0; 128],
        dwState: 0,
        dwStateMask: 0,
        szInfo: [0; 256],
        uVersion: 0,
        szInfoTitle: [0; 64],
        dwInfoFlags: 0,
        guidItem: GUID::default(),
        hBalloonIcon: std::ptr::null_mut(),
    }
}

fn add_icon(hwnd: HWND, locked: bool) {
    unsafe {
        let mut nid = new_nid(hwnd, NIF_MESSAGE | NIF_ICON | NIF_TIP);
        nid.hIcon = load_system_icon(if locked { IDI_SHIELD } else { IDI_APPLICATION });
        let tip = to_wide(if locked {
            "lockkeyrust：内置键盘已锁定"
        } else {
            "lockkeyrust：内置键盘已启用"
        });
        copy_into(&mut nid.szTip, &tip);
        Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

fn modify_icon(hwnd: HWND, icon: u32, tip: &str) {
    unsafe {
        let mut nid = new_nid(hwnd, NIF_ICON | NIF_TIP);
        nid.hIcon = load_system_icon(icon);
        copy_into(&mut nid.szTip, &to_wide(tip));
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

fn balloon(hwnd: HWND, title: &str, info: &str, flags: u32) {
    unsafe {
        let mut nid = new_nid(hwnd, NIF_INFO);
        copy_into(&mut nid.szInfo, &to_wide(info));
        copy_into(&mut nid.szInfoTitle, &to_wide(title));
        nid.dwInfoFlags = flags;
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

fn remove_icon(hwnd: HWND) {
    unsafe {
        let nid = new_nid(hwnd, 0);
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

fn copy_into(dst: &mut [u16], src: &[u16]) {
    let n = dst.len().saturating_sub(1);
    for (i, v) in src.iter().take(n).enumerate() {
        dst[i] = *v;
    }
}

fn message_box(hwnd: HWND, text: &str, flags: u32) -> i32 {
    unsafe {
        MessageBoxW(
            hwnd,
            to_wide(text).as_ptr(),
            to_wide("lockkeyrust").as_ptr(),
            flags,
        )
    }
}

fn open_config(hwnd: HWND) {
    let cfg = config::load();
    if !config::config_path().exists() {
        let _ = config::save(&cfg);
    }
    let path = config::config_path();
    let path_w = to_wide(&path.to_string_lossy());
    unsafe {
        let r = ShellExecuteW(
            hwnd,
            to_wide("open").as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
        if (r as isize) <= 32 {
            message_box(
                hwnd,
                &format!("打开配置文件失败：{}", path.display()),
                MB_OK | MB_ICONWARNING,
            );
        }
    }
}

fn autostart_installed() -> bool {
    Command::new("schtasks.exe")
        .args(["/Query", "/TN", "lockkeyrust"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn install_autostart() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let tr = format!("\"{}\"", exe.display());
    let output = Command::new("schtasks.exe")
        .args([
            "/Create",
            "/TN",
            "lockkeyrust",
            "/TR",
            &tr,
            "/SC",
            "ONLOGON",
            "/RL",
            "HIGHEST",
            "/F",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(decode_oem(&output.stderr).trim().to_string())
    }
}

fn uninstall_autostart() -> Result<(), String> {
    let output = Command::new("schtasks.exe")
        .args(["/Delete", "/TN", "lockkeyrust", "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(decode_oem(&output.stderr).trim().to_string())
    }
}
