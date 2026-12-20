#![cfg(windows)]
#![windows_subsystem = "windows"]

use std::fs::OpenOptions;
use std::io::Write;
use std::mem;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use winapi::shared::minwindef::{HINSTANCE, HKL, LPARAM, LRESULT, UINT, WPARAM};
use winapi::shared::windef::{HICON, HWND, POINT};
use winapi::um::errhandlingapi::GetLastError;
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::shellapi::{
    NIM_ADD, NIM_DELETE, NIM_MODIFY, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use winapi::um::winuser::*;
use winapi::um::synchapi::Sleep;

const APP_NAME: &[u16] = &[
    b'C' as u16, b'a' as u16, b'p' as u16, b's' as u16, b'L' as u16,
    b'o' as u16, b'c' as u16, b'k' as u16, b'L' as u16, b'a' as u16,
    b'y' as u16, b'o' as u16, b'u' as u16, b't' as u16, 0,
];

const CLASS_NAME: &[u16] = &[
    b'C' as u16, b'a' as u16, b'p' as u16, b's' as u16, b'L' as u16,
    b'o' as u16, b'c' as u16, b'k' as u16, b'L' as u16, b'a' as u16,
    b'y' as u16, b'o' as u16, b'u' as u16, b't' as u16, b'C' as u16,
    b'l' as u16, b'a' as u16, b's' as u16, b's' as u16, 0,
];

const TRAY_ICON_ID: UINT = 1;
const WM_TRAYICON: UINT = WM_USER + 1;
const IDM_EXIT: usize = 1000;
const APP_ICON_ID: usize = 1;
// Hook schedules layout switching by posting this to our own window; doing the
// actual switching in the message loop lets us use heavier calls (Win+Space
// injection) without ever blocking inside the hook callback.
const WM_APP_TOGGLE: UINT = WM_APP + 1;

// Keyboard layouts: English (US) and Russian
const LAYOUT_EN_ID: u16 = 0x0409;
const LAYOUT_RU_ID: u16 = 0x0419;

static LAYOUT_EN: AtomicPtr<winapi::ctypes::c_void> = AtomicPtr::new(null_mut());
static LAYOUT_RU: AtomicPtr<winapi::ctypes::c_void> = AtomicPtr::new(null_mut());
static H_ICON_SMALL: AtomicPtr<winapi::ctypes::c_void> = AtomicPtr::new(null_mut());
static H_ICON_LARGE: AtomicPtr<winapi::ctypes::c_void> = AtomicPtr::new(null_mut());
// True when the icons come from our own resources (and must be destroyed).
static ICONS_OWNED: AtomicBool = AtomicBool::new(false);
static H_MAIN_WINDOW: AtomicPtr<winapi::ctypes::c_void> = AtomicPtr::new(null_mut());
// Caps Lock press state: 0 = up, 1 = consumed by us (layout switch),
// 2 = passed to the system (Shift+Caps Lock, regular caps toggle).
static CAPS_STATE: AtomicU8 = AtomicU8::new(0);

fn log(msg: &str) {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let path = dir.join("CapsLockLayout.log");
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
                let ts = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let _ = writeln!(file, "[{}] {}", ts, msg);
            }
        }
    }
}

/// Language ID of an HKL: the low word IS the language identifier.
fn layout_lang_id(hkl: HKL) -> u16 {
    hkl as usize as u16
}

fn is_russian(hkl: HKL) -> bool {
    layout_lang_id(hkl) == LAYOUT_RU_ID
}

fn get_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), 64) };
    if n <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..n as usize])
}

fn current_layout_of_window(hwnd: HWND) -> HKL {
    unsafe {
        let tid = GetWindowThreadProcessId(hwnd, null_mut());
        if tid == 0 {
            return null_mut();
        }
        GetKeyboardLayout(tid)
    }
}

/// Shell/desktop windows refuse to honor WM_INPUTLANGCHANGEREQUEST (verified by
/// probing the desktop and Explorer). For those the only working switch is the
/// system-wide Win+Space cycle (with these two layouts it is an exact toggle).
fn is_shell_window(fg: HWND, focus: HWND) -> bool {
    const SHELL_CLASSES: [&str; 9] = [
        "Progman",       // desktop (Program Manager)
        "WorkerW",       // desktop icons host / wallpaper window
        "SysListView32", // desktop "FolderView" list
        "CabinetWClass", // Explorer windows
        "ExploreWClass", // older Explorer
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "Shell_UIHostWindow",
        "CoreOverlay",
    ];
    let fg_class = get_class_name(fg);
    let focus_class = if focus != fg { get_class_name(focus) } else { fg_class.clone() };
    SHELL_CLASSES.iter().any(|c| *c == fg_class || *c == focus_class)
}

/// Emits the system Win+Space key combination (switches the global input
/// language like the language bar / keyboard shortcut does).
fn press_win_space() {
    unsafe {
        // VK_LWIN=0x5B, VK_SPACE=0x20, SCAN SPACE=0x39, KEYEVENTF_KEYUP=0x0002
        keybd_event(0x5Bu8, 0u8, 0u32, 0usize);
        keybd_event(0x20u8, 0x39u8, 0u32, 0usize);
        keybd_event(0x20u8, 0x39u8, 0x0002u32, 0usize);
        keybd_event(0x5Bu8, 0u8, 0x0002u32, 0usize);
    }
}

/// Switches the layout for the foreground window. Runs in our message loop,
/// never inside the keyboard hook, so Win+Space injection is safe here.
fn toggle_layout() {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return;
        }

        let mut gti: GUITHREADINFO = mem::zeroed();
        gti.cbSize = mem::size_of::<GUITHREADINFO>() as UINT;
        let gok = GetGUIThreadInfo(0, &mut gti);
        let focus = if gok != 0 && !gti.hwndFocus.is_null() {
            gti.hwndFocus
        } else {
            hwnd
        };

        let tid = GetWindowThreadProcessId(focus, null_mut());
        let current = if tid != 0 {
            GetKeyboardLayout(tid)
        } else {
            null_mut()
        };
        let target = if current.is_null() || is_russian(current) {
            LAYOUT_EN.load(Ordering::SeqCst)
        } else {
            LAYOUT_RU.load(Ordering::SeqCst)
        };

        if target.is_null() {
            return;
        }

        if is_shell_window(hwnd, focus) {
            // Win+Space cycles the system input language. With the two layouts
            // installed it lands on the opposite one; re-check and press again
            // in case more layouts were added.
            for _ in 0..3 {
                press_win_space();
                Sleep(160);
                if tid != 0 && (GetKeyboardLayout(tid) as usize as u16) == (target as usize as u16) {
                    break;
                }
            }
        } else {
            PostMessageW(focus, WM_INPUTLANGCHANGEREQUEST, 0, target as LPARAM);
        }
    }
}

fn foreground_layout_name() -> &'static str {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return "unknown";
        }
        if is_russian(current_layout_of_window(hwnd)) {
            "Russian (RU)"
        } else {
            "English (US)"
        }
    }
}

extern "system" fn window_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_DESTROY => unsafe {
            let mut nid: NOTIFYICONDATAW = mem::zeroed();
            nid.cbSize = mem::size_of::<NOTIFYICONDATAW>() as UINT;
            nid.hWnd = hwnd;
            nid.uID = TRAY_ICON_ID;
            Shell_NotifyIconW(NIM_DELETE, &mut nid);

            if ICONS_OWNED.swap(false, Ordering::SeqCst) {
                let small = H_ICON_SMALL.swap(null_mut(), Ordering::SeqCst);
                if !small.is_null() {
                    DestroyIcon(small as HICON);
                }
                let large = H_ICON_LARGE.swap(null_mut(), Ordering::SeqCst);
                if !large.is_null() {
                    DestroyIcon(large as HICON);
                }
            }

            PostQuitMessage(0);
            0
        },
        WM_TRAYICON => unsafe {
            match lparam as UINT {
                WM_LBUTTONUP => {
                    let text = format!("Current: {}", foreground_layout_name());
                    let mut info: [u16; 256] = [0; 256];
                    let len = text.encode_utf16().take(254).collect::<Vec<_>>();
                    info[..len.len()].copy_from_slice(&len);

                    let mut nid: NOTIFYICONDATAW = mem::zeroed();
                    nid.cbSize = mem::size_of::<NOTIFYICONDATAW>() as UINT;
                    nid.hWnd = hwnd;
                    nid.uID = TRAY_ICON_ID;
                    nid.uFlags = NIF_INFO;
                    nid.szInfo = info;
                    Shell_NotifyIconW(NIM_MODIFY, &mut nid);
                }
                WM_RBUTTONUP => {
                    let menu = CreatePopupMenu();
                    if !menu.is_null() {
                        let exit_str: Vec<u16> = "Exit\0".encode_utf16().collect();
                        AppendMenuW(menu, MF_STRING, IDM_EXIT, exit_str.as_ptr());

                        let mut pt: POINT = mem::zeroed();
                        GetCursorPos(&mut pt);
                        SetForegroundWindow(hwnd);
                        TrackPopupMenuEx(
                            menu,
                            TPM_RIGHTALIGN | TPM_BOTTOMALIGN,
                            pt.x,
                            pt.y,
                            hwnd,
                            null_mut(),
                        );
                        // Required, otherwise the menu keeps grabbing input.
                        PostMessageW(hwnd, WM_NULL, 0, 0);
                        DestroyMenu(menu);
                    }
                }
                WM_LBUTTONDBLCLK => toggle_layout(),
                _ => {}
            }
            0
        },
        WM_COMMAND => unsafe {
            match wparam as usize {
                IDM_EXIT => {
                    PostQuitMessage(0);
                    0
                }
                _ => DefWindowProcW(hwnd, msg, wparam, lparam),
            }
        },
        WM_APP_TOGGLE => {
            // Real work happens here (message loop), never in the hook.
            toggle_layout();
            0
        },
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn register_window_class(h_instance: HINSTANCE, icon_small: HICON, icon_large: HICON) -> bool {
    let wnd_class = WNDCLASSEXW {
        cbSize: mem::size_of::<WNDCLASSEXW>() as UINT,
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: h_instance,
        hIcon: icon_large,
        hCursor: unsafe { LoadCursorW(null_mut(), IDC_ARROW) },
        hbrBackground: null_mut(),
        lpszMenuName: null(),
        lpszClassName: CLASS_NAME.as_ptr(),
        hIconSm: icon_small,
    };

    let atom = unsafe { RegisterClassExW(&wnd_class) };
    atom != 0
}

fn wide(id: &str) -> Vec<u16> {
    id.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Loads the icon embedded from `app.ico` at the sizes the shell asks for,
/// falling back to the generic application icon when the resource is missing.
fn load_app_icons(h_instance: HINSTANCE) -> (HICON, HICON, bool) {
    unsafe {
        let small_w = GetSystemMetrics(SM_CXSMICON);
        let small_h = GetSystemMetrics(SM_CYSMICON);
        let large_w = GetSystemMetrics(SM_CXICON);
        let large_h = GetSystemMetrics(SM_CYICON);

        let id = APP_ICON_ID as usize as *mut u16;
        let small = LoadImageW(h_instance, id, IMAGE_ICON, small_w, small_h, LR_DEFAULTCOLOR) as HICON;
        let large = LoadImageW(h_instance, id, IMAGE_ICON, large_w, large_h, LR_DEFAULTCOLOR) as HICON;

        if !small.is_null() && !large.is_null() {
            log(&format!(
                "App icon loaded ({}x{} tray, {}x{} window)",
                small_w, small_h, large_w, large_h
            ));
            (small, large, true)
        } else {
            let fallback = LoadIconW(null_mut(), IDI_APPLICATION);
            log("App icon resource missing, using IDI_APPLICATION");
            (fallback, fallback, false)
        }
    }
}

fn main() {
    log("CapsLockLayout starting");

    let h_instance = unsafe { GetModuleHandleW(null()) };

    let (icon_small, icon_large, icons_owned) = load_app_icons(h_instance);
    H_ICON_SMALL.store(icon_small as *mut winapi::ctypes::c_void, Ordering::SeqCst);
    H_ICON_LARGE.store(icon_large as *mut winapi::ctypes::c_void, Ordering::SeqCst);
    ICONS_OWNED.store(icons_owned, Ordering::SeqCst);

    if !register_window_class(h_instance, icon_small, icon_large) {
        log(&format!("Failed to register window class, error: {}", unsafe { GetLastError() }));
        return;
    }

    let hwnd = unsafe {
        CreateWindowExW(
            0,
            CLASS_NAME.as_ptr(),
            APP_NAME.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            0,
            0,
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        )
    };

    if hwnd.is_null() {
        log(&format!("Failed to create window, error: {}", unsafe { GetLastError() }));
        return;
    }
    H_MAIN_WINDOW.store(hwnd as *mut winapi::ctypes::c_void, Ordering::SeqCst);

    // Load layouts without activating them: KLF_ACTIVATE here would forcibly
    // switch the user's current layout twice on startup.
    let en = unsafe { LoadKeyboardLayoutW(wide(&format!("{:08X}", LAYOUT_EN_ID)).as_ptr(), 0) };
    let ru = unsafe { LoadKeyboardLayoutW(wide(&format!("{:08X}", LAYOUT_RU_ID)).as_ptr(), 0) };
    if en.is_null() || ru.is_null() {
        log(&format!(
            "Failed to load layouts (en={:?}, ru={:?}), error: {}",
            en,
            ru,
            unsafe { GetLastError() }
        ));
        return;
    }
    LAYOUT_EN.store(en as *mut winapi::ctypes::c_void, Ordering::SeqCst);
    LAYOUT_RU.store(ru as *mut winapi::ctypes::c_void, Ordering::SeqCst);

    let icon = icon_small;

    unsafe { ShowWindow(hwnd, SW_HIDE) };

    let mut nid: NOTIFYICONDATAW = unsafe { mem::zeroed() };
    nid.cbSize = mem::size_of::<NOTIFYICONDATAW>() as UINT;
    nid.hWnd = hwnd;
    nid.hIcon = icon;
    nid.uID = TRAY_ICON_ID;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAYICON;
    let tip: Vec<u16> = APP_NAME.iter().copied().take(127).collect();
    nid.szTip[..tip.len()].copy_from_slice(&tip);

    if unsafe { Shell_NotifyIconW(NIM_ADD, &mut nid) } == 0 {
        log(&format!("Failed to add tray icon, error: {}", unsafe { GetLastError() }));
    }

    let h_hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook_proc), h_instance, 0) };

    if h_hook.is_null() {
        log(&format!("Failed to install hook, error: {}", unsafe { GetLastError() }));
        return;
    }
    log("Keyboard hook installed");

    let mut msg: MSG = unsafe { mem::zeroed() };
    unsafe {
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(h_hook);
    }

    log("CapsLockLayout stopped");
}

extern "system" fn keyboard_hook_proc(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if n_code < 0 {
        return unsafe { CallNextHookEx(null_mut(), n_code, w_param, l_param) };
    }

    let p = unsafe { &*(l_param as *const KBDLLHOOKSTRUCT) };

    if p.vkCode == VK_CAPITAL as u32 {
        let shift = unsafe { GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000 } != 0;

        match w_param as UINT {
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                if shift {
                    // Shift+Caps Lock keeps the standard behaviour: pass it to
                    // the system, which toggles the caps state and the LED.
                    CAPS_STATE.store(2, Ordering::SeqCst);
                    return unsafe { CallNextHookEx(null_mut(), n_code, w_param, l_param) };
                }
                // Auto-repeat must not flip the layout back and forth.
                if CAPS_STATE.swap(1, Ordering::SeqCst) != 1 {
                    // Schedule the switch in our own message loop: the hook
                    // stays fast and non-blocking.
                    let hw = H_MAIN_WINDOW.load(Ordering::SeqCst) as HWND;
                    if !hw.is_null() {
                        unsafe { PostMessageW(hw, WM_APP_TOGGLE, 0, 0) };
                    }
                }
                return 1;
            }
            WM_KEYUP | WM_SYSKEYUP => {
                // Mirror the decision made on key down so a passed-through press
                // also gets its key up delivered.
                if CAPS_STATE.swap(0, Ordering::SeqCst) == 2 {
                    return unsafe { CallNextHookEx(null_mut(), n_code, w_param, l_param) };
                }
                return 1;
            }
            _ => {}
        }
    }

    unsafe { CallNextHookEx(null_mut(), n_code, w_param, l_param) }
}
