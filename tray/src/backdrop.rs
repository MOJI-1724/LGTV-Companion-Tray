use std::sync::{
    atomic::{AtomicBool, AtomicIsize, Ordering},
    Arc, OnceLock,
};
use windows::{
    core::w,
    Win32::{
        Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{
            CreateSolidBrush, GetMonitorInfoW, MonitorFromWindow, MONITORINFO,
            MONITOR_DEFAULTTOPRIMARY,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Accessibility::{SetWinEventHook, HWINEVENTHOOK},
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClassNameW,
                GetForegroundWindow, GetMessageW, GetWindowLongW, GetWindowPlacement,
                GetWindowRect, IsWindowVisible, RegisterClassW, SetWindowPos, ShowWindow,
                TranslateMessage, CW_USEDEFAULT, EVENT_OBJECT_LOCATIONCHANGE,
                EVENT_SYSTEM_FOREGROUND, GWL_EXSTYLE, MSG, OBJID_WINDOW, SWP_NOACTIVATE,
                SWP_SHOWWINDOW, SW_HIDE, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED,
                WINEVENT_OUTOFCONTEXT, WINDOWPLACEMENT, WNDCLASSW, WS_EX_NOACTIVATE,
                WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,IsWindow,GetShellWindow,
                SetForegroundWindow, WM_LBUTTONDOWN, WM_RBUTTONDOWN,
            },
        },
    },
};

static BACKDROP_HWND: OnceLock<isize> = OnceLock::new();
static ENABLED_FLAG: OnceLock<Arc<AtomicBool>> = OnceLock::new();
static LAST_TARGET_HWND: AtomicIsize = AtomicIsize::new(0);

pub fn spawn_backdrop(enabled: Arc<AtomicBool>) {
    let _ = ENABLED_FLAG.set(enabled);

    std::thread::spawn(|| unsafe {
        let hmodule = GetModuleHandleW(None).unwrap();
        let hinstance: HINSTANCE = hmodule.into();
        let class_name = w!("OledBlackBackdropClass");

        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            lpszClassName: class_name,
            hbrBackground: CreateSolidBrush(COLORREF(0x00000000)),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class_name,
            w!(""),
            WS_POPUP,
            0,
            0,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            HWND::default(),
            None,
            hinstance,
            None,
        )
        .unwrap();

        let _ = BACKDROP_HWND.set(hwnd.0 as isize);

        let _hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_OBJECT_LOCATIONCHANGE,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );

        let fg = GetForegroundWindow();
        // if !fg.0.is_null() {
            update_backdrop(hwnd, fg);
        // }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

pub fn refresh_backdrop() {
    if let Some(&raw) = BACKDROP_HWND.get() {
        let backdrop = HWND(raw as *mut _);
        LAST_TARGET_HWND.store(0, Ordering::Relaxed);
        unsafe {
            let fg = GetForegroundWindow();
            update_backdrop(backdrop, fg);
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => unsafe {
            hide_backdrop(hwnd);
            let shell = GetShellWindow();
            if !shell.0.is_null() {
                let _ = SetForegroundWindow(shell);
            }
            LRESULT(0)
        },
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}


unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _id_event_thread: u32,
    _dwms_event_time: u32,
) {
    if hwnd.0.is_null() {
        return;
    }
    if event == EVENT_OBJECT_LOCATIONCHANGE && id_object != OBJID_WINDOW.0 {
        return;
    }

    let Some(&raw) = BACKDROP_HWND.get() else { return };
    let backdrop = HWND(raw as *mut _);

    if hwnd == backdrop {
        return;
    }

    unsafe {
        let fg = GetForegroundWindow();
        if !fg.0.is_null() {
            update_backdrop(backdrop, fg);
        }
    }
}

unsafe fn hide_backdrop(backdrop: HWND) {
    unsafe {
        if IsWindowVisible(backdrop).as_bool() {
            let _ = ShowWindow(backdrop, SW_HIDE);
            LAST_TARGET_HWND.store(0, Ordering::Relaxed);
        }
    }
}

unsafe fn update_backdrop(backdrop: HWND, active: HWND) {
    let enabled = ENABLED_FLAG
        .get()
        .map(|f| f.load(Ordering::Relaxed))
        .unwrap_or(false);

    unsafe {
        if !enabled
            || active.0.is_null()
            || active == backdrop
            || !IsWindow(active).as_bool()
            || !IsWindowVisible(active).as_bool()
        {
            hide_backdrop(backdrop);
            return;
        }

        let mut class_buf = [0u16; 64];
        let len = GetClassNameW(active, &mut class_buf);
        let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);

        // Reveal desktop & icons on Win+D or taskbar click
        if matches!(class_name.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
            hide_backdrop(backdrop);
            return;
        }

        // Leave backdrop steady when your LG brightness flyout, Snipping Tool, or Start Menu opens
        let ex_style = GetWindowLongW(active, GWL_EXSTYLE) as u32;
        if (ex_style & WS_EX_TOPMOST.0) != 0 || (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
            return;
        }

        let mut wp = WINDOWPLACEMENT {
            length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        if GetWindowPlacement(active, &mut wp).is_err() {
            return;
        }

        if wp.showCmd == SW_SHOWMAXIMIZED.0 as u32 || wp.showCmd == SW_SHOWMINIMIZED.0 as u32 {
            hide_backdrop(backdrop);
            return;
        }

        let monitor = MonitorFromWindow(active, MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut mi).as_bool() {
            let r = mi.rcMonitor;

            // Hide backdrop behind borderless full-screen windows/games
            let mut win_rect = RECT::default();
            if GetWindowRect(active, &mut win_rect).is_ok() {
                let win_w = win_rect.right - win_rect.left;
                let win_h = win_rect.bottom - win_rect.top;
                let mon_w = r.right - r.left;
                let mon_h = r.bottom - r.top;
                if win_w >= mon_w && win_h >= mon_h {
                    hide_backdrop(backdrop);
                    return;
                }
            }

            // Skip redundant SetWindowPos if already anchored behind this window
            let target_raw = active.0 as isize;
            if IsWindowVisible(backdrop).as_bool()
                && LAST_TARGET_HWND.load(Ordering::Relaxed) == target_raw
            {
                return;
            }
            LAST_TARGET_HWND.store(target_raw, Ordering::Relaxed);

            let _ = SetWindowPos(
                backdrop,
                active,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }
}
