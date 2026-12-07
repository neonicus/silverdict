//! Minimal Win32 system-tray integration.
//!
//! The `tray-icon` crate fails to register on this machine, so this talks to
//! the shell directly: a message-only window receives the icon callbacks, and
//! the WndProc shows a small popup menu (Open / Quit). Requests are handed back
//! to the app through `take_action`, which the UI polls each frame.

#![cfg(target_os = "windows")]

use std::sync::atomic::{AtomicU8, AtomicIsize, AtomicU32, Ordering};

pub const ACTION_NONE: u8 = 0;
pub const ACTION_OPEN: u8 = 1;
pub const ACTION_QUIT: u8 = 2;

static PENDING: AtomicU8 = AtomicU8::new(ACTION_NONE);
static MENU: AtomicIsize = AtomicIsize::new(0);
static HICON: AtomicIsize = AtomicIsize::new(0);
static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static APP_HWND: AtomicIsize = AtomicIsize::new(0);

const WM_APP: u32 = 0x8000;
const TRAY_CALLBACK: u32 = WM_APP + 1;
const WM_NULL: u32 = 0x0000;
const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_COMMAND: u32 = 0x0111;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_CONTEXTMENU: u32 = 0x007B;

const NIM_ADD: u32 = 0x0000;
const NIM_DELETE: u32 = 0x0002;
const NIF_MESSAGE: u32 = 0x0001;
const NIF_ICON: u32 = 0x0002;
const NIF_TIP: u32 = 0x0004;

const MF_STRING: u32 = 0x0000;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_RETURNCMD: u32 = 0x0100;
const TPM_NONOTIFY: u32 = 0x0080;

const ID_OPEN: usize = 1001;
const ID_QUIT: usize = 1002;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
struct NotifyIconDataW {
    cb_size: u32,
    hwnd: isize,
    uid: u32,
    flags: u32,
    callback_message: u32,
    hicon: isize,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    version: u32,
    info_title: [u16; 64],
    info_flags: u32,
    guid_item: Guid,
    balloon_icon: isize,
}

#[repr(C)]
struct WndClassW {
    style: u32,
    wnd_proc: Option<unsafe extern "system" fn(isize, u32, usize, isize) -> isize>,
    cls_extra: i32,
    wnd_extra: i32,
    instance: isize,
    icon: isize,
    cursor: isize,
    background: isize,
    menu_name: *const u16,
    class_name: *const u16,
}

extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: isize,
        menu: isize,
        instance: isize,
        param: isize,
    ) -> isize;
    fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn RegisterWindowMessageW(name: *const u16) -> u32;
    fn Shell_NotifyIconW(message: u32, data: *const NotifyIconDataW) -> i32;
    fn CreatePopupMenu() -> isize;
    fn AppendMenuW(menu: isize, flags: u32, id: usize, text: *const u16) -> i32;
    fn DestroyMenu(menu: isize) -> i32;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn TrackPopupMenu(
        menu: isize,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: isize,
        rect: *const core::ffi::c_void,
    ) -> i32;
    fn LoadImageW(
        instance: isize,
        name: *const u16,
        kind: u32,
        cx: i32,
        cy: i32,
        load: u32,
    ) -> isize;
    fn LoadIconW(instance: isize, name: *const u16) -> isize;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Registers the application's main window so the tray can restore it even
/// when eframe has stopped calling `update()` (a hidden window is not ticked).
pub fn set_app_window(hwnd: isize) {
    APP_HWND.store(hwnd, Ordering::SeqCst);
}

/// Shows and focuses the app window directly through Win32.
unsafe fn restore_app_window() {
    extern "system" {
        fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: isize) -> i32;
    }
    const SW_SHOWNORMAL: i32 = 1;
    let hwnd = APP_HWND.load(Ordering::SeqCst);
    if hwnd == 0 {
        return;
    }
    ShowWindow(hwnd, SW_SHOWNORMAL);
    SetForegroundWindow(hwnd);
}

/// Reads (and clears) a pending tray action. Call once per frame.
pub fn take_action() -> u8 {
    PENDING.swap(ACTION_NONE, Ordering::SeqCst)
}

unsafe extern "system" fn wnd_proc(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize {
    let taskbar = TASKBAR_CREATED.load(Ordering::SeqCst);
    if taskbar != 0 && msg == taskbar {
        // Explorer restarted: the icon is gone, add it again.
        add_icon(hwnd);
        return 0;
    }

    if msg == TRAY_CALLBACK {
        let event = (lparam as u32) & 0xFFFF;
        if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
            let menu = MENU.load(Ordering::SeqCst);
            if menu != 0 {
                let mut pt = Point { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                SetForegroundWindow(hwnd);
                let cmd = TrackPopupMenu(
                    menu,
                    TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
                    pt.x,
                    pt.y,
                    0,
                    hwnd,
                    std::ptr::null(),
                );
                // MSDN: post a null message so the menu closes correctly.
                PostMessageW(hwnd, WM_NULL, 0, 0);
                match cmd as usize {
                    ID_OPEN => {
                        restore_app_window();
                        PENDING.store(ACTION_OPEN, Ordering::SeqCst);
                    }
                    ID_QUIT => PENDING.store(ACTION_QUIT, Ordering::SeqCst),
                    _ => {}
                }
            }
            return 0;
        }
        if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
            // Must happen here: a hidden window gets no frames, so the UI
            // thread would never see the request.
            restore_app_window();
            PENDING.store(ACTION_OPEN, Ordering::SeqCst);
            return 0;
        }
        return 0;
    }

    if msg == WM_COMMAND {
        match wparam & 0xFFFF {
            id if id == ID_OPEN => PENDING.store(ACTION_OPEN, Ordering::SeqCst),
            id if id == ID_QUIT => PENDING.store(ACTION_QUIT, Ordering::SeqCst),
            _ => {}
        }
        return 0;
    }

    if msg == WM_CLOSE || msg == WM_DESTROY {
        return 0;
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn add_icon(hwnd: isize) -> i32 {
    let mut data = NotifyIconDataW {
        cb_size: std::mem::size_of::<NotifyIconDataW>() as u32,
        hwnd,
        uid: 1,
        flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        callback_message: TRAY_CALLBACK,
        hicon: HICON.load(Ordering::SeqCst),
        tip: [0; 128],
        state: 0,
        state_mask: 0,
        info: [0; 256],
        version: 0,
        info_title: [0; 64],
        info_flags: 0,
        guid_item: Guid { data1: 0, data2: 0, data3: 0, data4: [0; 8] },
        balloon_icon: 0,
    };
    for (slot, ch) in data.tip.iter_mut().zip("SilverDict".encode_utf16()) {
        *slot = ch;
    }
    Shell_NotifyIconW(NIM_ADD, &data)
}

pub fn init() -> bool {
    static INSTALLED: AtomicU8 = AtomicU8::new(0);
    match INSTALLED.load(Ordering::SeqCst) {
        1 => return true,
        2 => return false,
        _ => {}
    }

    // SAFETY: standard Win32 window creation/registration with owned buffers;
    // the class string is kept alive for the whole call.
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class_name = wide("SilverDictTrayWnd");

        let wc = WndClassW {
            style: 0,
            wnd_proc: Some(wnd_proc),
            cls_extra: 0,
            wnd_extra: 0,
            instance,
            icon: 0,
            cursor: 0,
            background: 0,
            menu_name: std::ptr::null(),
            class_name: class_name.as_ptr(),
        };
        let class_atom = RegisterClassW(&wc);
        if class_atom == 0 {
            INSTALLED.store(2, Ordering::SeqCst);
            return false;
        }

        // HWND_MESSAGE (-3): message-only window, never shown.
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            class_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            -3isize,
            0,
            instance,
            0,
        );
        if hwnd == 0 {
            INSTALLED.store(2, Ordering::SeqCst);
            return false;
        }
        TRAY_HWND.store(hwnd, Ordering::SeqCst);

        // Tray icons are drawn at the metric size, which grows with DPI
        // (16px at 100%, 20px at 125%, 24px at 150%). Ask for exactly that so
        // the shell never rescales the frame and the icon stays sharp.
        let size = tray_icon_size();
        let mut hicon = LoadImageW(instance, 1 as *const u16, 1 /*IMAGE_ICON*/, size, size, 0);
        if hicon == 0 {
            hicon = LoadImageW(instance, 1 as *const u16, 1, 16, 16, 0);
        }
        if hicon == 0 {
            hicon = LoadIconW(0, 32512 as *const u16); // IDI_APPLICATION
        }
        HICON.store(hicon, Ordering::SeqCst);

        let menu = CreatePopupMenu();
        let open = wide("Open SilverDict");
        let quit = wide("Quit");
        AppendMenuW(menu, MF_STRING, ID_OPEN, open.as_ptr());
        AppendMenuW(menu, MF_STRING, ID_QUIT, quit.as_ptr());
        MENU.store(menu, Ordering::SeqCst);

        TASKBAR_CREATED.store(
            RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            Ordering::SeqCst,
        );

        add_icon(hwnd);
        INSTALLED.store(1, Ordering::SeqCst);
        true
    }
}

/// Side of a tray icon in pixels at the current DPI (`SM_CXSMICON`).
fn tray_icon_size() -> i32 {
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }
    const SM_CXSMICON: i32 = 49;
    // SAFETY: plain metric query, no pointers.
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
    if size > 0 {
        size
    } else {
        16
    }
}

/// Removes the icon and frees the menu (call once on exit).
pub fn shutdown() {
    let hwnd = TRAY_HWND.load(Ordering::SeqCst);
    if hwnd != 0 {
        // SAFETY: the handle belongs to this module's message-only window.
        unsafe {
            let data = NotifyIconDataW {
                cb_size: std::mem::size_of::<NotifyIconDataW>() as u32,
                hwnd,
                uid: 1,
                flags: 0,
                callback_message: 0,
                hicon: 0,
                tip: [0; 128],
                state: 0,
                state_mask: 0,
                info: [0; 256],
                version: 0,
                info_title: [0; 64],
                info_flags: 0,
                guid_item: Guid { data1: 0, data2: 0, data3: 0, data4: [0; 8] },
                balloon_icon: 0,
            };
            Shell_NotifyIconW(NIM_DELETE, &data);
        }
        TRAY_HWND.store(0, Ordering::SeqCst);
    }
    let menu = MENU.swap(0, Ordering::SeqCst);
    if menu != 0 {
        // SAFETY: menu handle owned by us.
        unsafe {
            DestroyMenu(menu);
        }
    }
}

