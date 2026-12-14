//! 最小化 Win32 FFI 声明，避免引入重量级第三方依赖。
#![allow(non_snake_case, non_camel_case_types, dead_code, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HICON = *mut c_void;
pub type HMENU = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HDEVINFO = *mut c_void;
pub type HKEY = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type UINT = u32;
pub type BOOL = i32;

pub type WNDPROC = extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DEVPROPKEY {
    pub fmtid: GUID,
    pub pid: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Default)]
pub struct SP_DEVINFO_DATA {
    pub cbSize: u32,
    pub ClassGuid: GUID,
    pub DevInst: u32,
    pub Reserved: usize,
}

#[repr(C)]
pub struct SP_CLASSINSTALL_HEADER {
    pub cbSize: u32,
    pub InstallFunction: u32,
}

#[repr(C)]
pub struct SP_PROPCHANGE_PARAMS {
    pub ClassInstallHeader: SP_CLASSINSTALL_HEADER,
    pub StateChange: u32,
    pub Scope: u32,
    pub HwProfile: u32,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: Option<WNDPROC>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
    pub lPrivate: u32,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: GUID,
    pub hBalloonIcon: HICON,
}

// ---- 常量 ----
pub const DIGCF_PRESENT: u32 = 0x2;
pub const SPDRP_DEVICEDESC: u32 = 0x0;
pub const SPDRP_HARDWAREID: u32 = 0x1;
pub const SPDRP_FRIENDLYNAME: u32 = 0xC;
pub const SPDRP_LOCATION_INFORMATION: u32 = 0xD;

pub const DIF_PROPERTYCHANGE: u32 = 0x12;
pub const DICS_ENABLE: u32 = 0x1;
pub const DICS_DISABLE: u32 = 0x2;
pub const DICS_FLAG_GLOBAL: u32 = 0x1;

pub const ERROR_NO_MORE_ITEMS: u32 = 259;
pub const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
pub const ERROR_ALREADY_EXISTS: u32 = 183;

pub const GWLP_USERDATA: i32 = -21;

pub const WM_DESTROY: u32 = 0x2;
pub const WM_COMMAND: u32 = 0x111;
pub const WM_TIMER: u32 = 0x113;
pub const WM_HOTKEY: u32 = 0x312;
pub const WM_LBUTTONUP: u32 = 0x202;
pub const WM_RBUTTONUP: u32 = 0x205;
pub const WM_APP: u32 = 0x8000;
pub const WM_TRAYICON: u32 = WM_APP + 1;

pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 0x1;
pub const NIF_ICON: u32 = 0x2;
pub const NIF_TIP: u32 = 0x4;
pub const NIF_INFO: u32 = 0x10;

pub const MF_STRING: u32 = 0x0;
pub const MF_GRAYED: u32 = 0x1;
pub const MF_CHECKED: u32 = 0x8;
pub const MF_SEPARATOR: u32 = 0x800;
pub const MF_POPUP: u32 = 0x10;

pub const TPM_RIGHTBUTTON: u32 = 0x2;
pub const TPM_RETURNCMD: u32 = 0x100;
pub const TPM_LEFTALIGN: u32 = 0x0;
pub const TPM_BOTTOMALIGN: u32 = 0x20;

pub const MB_OK: u32 = 0x0;
pub const MB_YESNO: u32 = 0x4;
pub const MB_YESNOCANCEL: u32 = 0x3;
pub const MB_ICONINFORMATION: u32 = 0x40;
pub const MB_ICONWARNING: u32 = 0x30;
pub const MB_ICONQUESTION: u32 = 0x20;
pub const IDYES: i32 = 6;
pub const IDNO: i32 = 7;
pub const IDCANCEL: i32 = 2;

pub const IDI_APPLICATION: u32 = 32512;
pub const IDI_SHIELD: u32 = 32513;

pub const SW_SHOWNORMAL: i32 = 1;

// 全局热键修饰键
pub const MOD_ALT: u32 = 0x1;
pub const MOD_CONTROL: u32 = 0x2;
pub const MOD_SHIFT: u32 = 0x4;
pub const MOD_WIN: u32 = 0x8;
pub const MOD_NOREPEAT: u32 = 0x4000;

pub const CR_SUCCESS: u32 = 0x0;
pub const CR_NO_SUCH_DEVNODE: u32 = 0xD;
pub const CM_LOCATE_DEVNODE_NORMAL: u32 = 0x0;

pub const KEYBOARD_CLASS_GUID: GUID = GUID {
    data1: 0x4D36E96B,
    data2: 0xE325,
    data3: 0x11CE,
    data4: [0xBF, 0xC1, 0x08, 0x00, 0x2B, 0xE1, 0x03, 0x18],
};

// DEVPKEY_Device_LocationPaths = {a45c254e-df1c-4efd-8020-67d146a850e0}, 37
pub const DEVPKEY_DEVICE_LOCATION_PATHS: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID {
        data1: 0xA45C254E,
        data2: 0xDF1C,
        data3: 0x4EFD,
        data4: [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0],
    },
    pid: 37,
};

#[link(name = "setupapi")]
extern "system" {
    pub fn SetupDiGetClassDevsW(ClassGuid: *const GUID, Enumerator: *const u16, hwndParent: HWND, Flags: u32) -> HDEVINFO;
    pub fn SetupDiEnumDeviceInfo(DeviceInfoSet: HDEVINFO, MemberIndex: u32, DeviceInfoData: *mut SP_DEVINFO_DATA) -> BOOL;
    pub fn SetupDiDestroyDeviceInfoList(DeviceInfoSet: HDEVINFO) -> BOOL;
    pub fn SetupDiGetDeviceInstanceIdW(DeviceInfoSet: HDEVINFO, DeviceInfoData: *const SP_DEVINFO_DATA, DeviceInstanceId: *mut u16, DeviceInstanceIdSize: u32, RequiredSize: *mut u32) -> BOOL;
    pub fn SetupDiGetDeviceRegistryPropertyW(DeviceInfoSet: HDEVINFO, DeviceInfoData: *const SP_DEVINFO_DATA, Property: u32, PropertyRegDataType: *mut u32, PropertyBuffer: *mut u8, PropertyBufferSize: u32, RequiredSize: *mut u32) -> BOOL;
    pub fn SetupDiSetClassInstallParamsW(DeviceInfoSet: HDEVINFO, DeviceInfoData: *const SP_DEVINFO_DATA, ClassInstallParams: *mut SP_PROPCHANGE_PARAMS, ClassInstallParamsSize: u32) -> BOOL;
    pub fn SetupDiCallClassInstaller(InstallFunction: u32, DeviceInfoSet: HDEVINFO, DeviceInfoData: *const SP_DEVINFO_DATA) -> BOOL;
}

// cfgmgr32 的导入库在 GNU 工具链中未随附，改为运行时从 cfgmgr32.dll 动态解析，
// 避免链接期依赖。所有包装函数在加载失败时返回非 0 错误码，调用方按 CR_SUCCESS 判断。
macro_rules! dyn_fn {
    ($ty:ty, $name:literal) => {{
        static SLOT: std::sync::OnceLock<Option<$ty>> = std::sync::OnceLock::new();
        *SLOT.get_or_init(|| unsafe {
            static MOD: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
            let m = *MOD.get_or_init(|| LoadLibraryW(to_wide("cfgmgr32.dll").as_ptr()) as usize);
            if m == 0 {
                return None;
            }
            let p = GetProcAddress(m as HINSTANCE, concat!($name, "\0").as_ptr());
            if p.is_null() {
                None
            } else {
                Some(std::mem::transmute_copy::<*mut c_void, $ty>(&p))
            }
        })
    }};
}

pub unsafe fn CM_Locate_DevNodeW(pdnDevInst: *mut u32, pDeviceID: *const u16, ulFlags: u32) -> u32 {
    let f = dyn_fn!(unsafe extern "system" fn(*mut u32, *const u16, u32) -> u32, "CM_Locate_DevNodeW");
    match f {
        Some(f) => f(pdnDevInst, pDeviceID, ulFlags),
        None => 0xFFFF_FFFF,
    }
}

pub unsafe fn CM_Get_Parent(pdnDevInst: *mut u32, dnDevInst: u32, ulFlags: u32) -> u32 {
    let f = dyn_fn!(unsafe extern "system" fn(*mut u32, u32, u32) -> u32, "CM_Get_Parent");
    match f {
        Some(f) => f(pdnDevInst, dnDevInst, ulFlags),
        None => 0xFFFF_FFFF,
    }
}

pub unsafe fn CM_Get_Device_ID_Size(pulLen: *mut u32, dnDevInst: u32, ulFlags: u32) -> u32 {
    let f = dyn_fn!(unsafe extern "system" fn(*mut u32, u32, u32) -> u32, "CM_Get_Device_ID_Size");
    match f {
        Some(f) => f(pulLen, dnDevInst, ulFlags),
        None => 0xFFFF_FFFF,
    }
}

pub unsafe fn CM_Get_Device_IDW(dnDevInst: u32, Buffer: *mut u16, BufferLen: u32, ulFlags: u32) -> u32 {
    let f = dyn_fn!(unsafe extern "system" fn(u32, *mut u16, u32, u32) -> u32, "CM_Get_Device_IDW");
    match f {
        Some(f) => f(dnDevInst, Buffer, BufferLen, ulFlags),
        None => 0xFFFF_FFFF,
    }
}

pub unsafe fn CM_Get_DevNode_Status(pulStatus: *mut u32, pulProblemNumber: *mut u32, dnDevInst: u32, ulFlags: u32) -> u32 {
    let f = dyn_fn!(
        unsafe extern "system" fn(*mut u32, *mut u32, u32, u32) -> u32,
        "CM_Get_DevNode_Status"
    );
    match f {
        Some(f) => f(pulStatus, pulProblemNumber, dnDevInst, ulFlags),
        None => 0xFFFF_FFFF,
    }
}

pub unsafe fn CM_Get_DevNode_PropertyW(
    dnDevInst: u32,
    PropertyKey: *const DEVPROPKEY,
    PropertyType: *mut u32,
    PropertyBuffer: *mut u8,
    PropertyBufferSize: *mut u32,
    ulFlags: u32,
) -> u32 {
    let f = dyn_fn!(
        unsafe extern "system" fn(u32, *const DEVPROPKEY, *mut u32, *mut u8, *mut u32, u32) -> u32,
        "CM_Get_DevNode_PropertyW"
    );
    match f {
        Some(f) => f(dnDevInst, PropertyKey, PropertyType, PropertyBuffer, PropertyBufferSize, ulFlags),
        None => 0xFFFF_FFFF,
    }
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const u16) -> HINSTANCE;
    pub fn GetLastError() -> u32;
    pub fn CreateMutexW(lpMutexAttributes: *mut c_void, bInitialOwner: BOOL, lpName: *const u16) -> *mut c_void;
    pub fn CloseHandle(hObject: *mut c_void) -> BOOL;
    pub fn GetCurrentProcessId() -> u32;
    pub fn GetModuleFileNameW(hModule: HINSTANCE, lpFilename: *mut u16, nSize: u32) -> u32;
    pub fn MultiByteToWideChar(CodePage: u32, dwFlags: u32, lpMultiByteStr: *const u8, cbMultiByte: i32, lpWideCharStr: *mut u16, cchWideChar: i32) -> i32;
    pub fn LoadLibraryW(lpLibFileName: *const u16) -> HINSTANCE;
    pub fn GetProcAddress(hModule: HINSTANCE, lpProcName: *const u8) -> *mut c_void;
}

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassExW(lpWndClass: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(dwExStyle: u32, lpClassName: *const u16, lpWindowName: *const u16, dwStyle: u32, X: i32, Y: i32, nWidth: i32, nHeight: i32, hWndParent: HWND, hMenu: HMENU, hInstance: HINSTANCE, lpParam: *mut c_void) -> HWND;
    pub fn DefWindowProcW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> LRESULT;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const u16) -> HICON;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const u16) -> HCURSOR;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(hMenu: HMENU, uFlags: u32, uIDNewItem: usize, lpNewItem: *const u16) -> BOOL;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn TrackPopupMenu(hMenu: HMENU, uFlags: u32, x: i32, y: i32, nReserved: i32, hWnd: HWND, prcRect: *const c_void) -> i32;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn PostMessageW(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM) -> BOOL;
    pub fn GetMessageW(lpMsg: *mut MSG, hWnd: HWND, wMsgFilterMin: u32, wMsgFilterMax: u32) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn MessageBoxW(hWnd: HWND, lpText: *const u16, lpCaption: *const u16, uType: u32) -> i32;
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: u32, lpTimerFunc: *const c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, uIDEvent: usize) -> BOOL;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn RegisterHotKey(hWnd: HWND, id: i32, fsModifiers: u32, vk: u32) -> BOOL;
    pub fn UnregisterHotKey(hWnd: HWND, id: i32) -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(dwMessage: u32, lpData: *const NOTIFYICONDATAW) -> BOOL;
    pub fn ShellExecuteW(hwnd: HWND, lpOperation: *const u16, lpFile: *const u16, lpParameters: *const u16, lpDirectory: *const u16, nShowCmd: i32) -> HINSTANCE;
    pub fn IsUserAnAdmin() -> BOOL;
}

// ---- 辅助函数 ----

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn from_wide_multi(buf: &[u16]) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0usize;
    for (i, &c) in buf.iter().enumerate() {
        if c == 0 {
            if i > start {
                out.push(String::from_utf16_lossy(&buf[start..i]));
            }
            start = i + 1;
        }
    }
    if start < buf.len() {
        let s = String::from_utf16_lossy(&buf[start..]);
        if !s.is_empty() {
            out.push(s);
        }
    }
    out
}

pub fn last_error() -> u32 {
    unsafe { GetLastError() }
}

/// 按系统 OEM 码页（中文为 GBK）解码命令行工具输出，避免中文乱码导致关键字判断失效。
pub fn decode_oem(bytes: &[u8]) -> String {
    unsafe {
        // CP_OEMCP = 1
        let len = MultiByteToWideChar(1, 0, bytes.as_ptr(), bytes.len() as i32, std::ptr::null_mut(), 0);
        if len <= 0 {
            return String::from_utf8_lossy(bytes).to_string();
        }
        let mut buf = vec![0u16; len as usize];
        let written = MultiByteToWideChar(1, 0, bytes.as_ptr(), bytes.len() as i32, buf.as_mut_ptr(), len);
        if written <= 0 {
            return String::from_utf8_lossy(bytes).to_string();
        }
        buf.truncate(written as usize);
        String::from_utf16_lossy(&buf)
    }
}
