#![windows_subsystem = "windows"]

use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::ffi::c_void;
use std::fs;
use std::mem::size_of;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::ptr::{null_mut};
use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT,
    POINT, RECT, TRUE, WPARAM,COLORREF,
};
use windows::Win32::Graphics::Dwm::{
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BeginPaint, CLIP_DEFAULT_PRECIS,
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, CreateFontW, CreatePen,
    CreateSolidBrush, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER, DT_LEFT,
    DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, Ellipse, EndPaint, FF_SWISS,
    FW_BOLD, FW_NORMAL, FillRect, FrameRect, GetDC, GetDeviceCaps, HBRUSH, HFONT,
    InvalidateRect, LOGPIXELSX, LineTo, MoveToEx, OPAQUE, OUT_DEFAULT_PRECIS, PAINTSTRUCT,
    PS_SOLID, ReleaseDC, RoundRect, SelectObject, SetBkColor, SetBkMode, SetTextColor,
    TRANSPARENT,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize, IPersistFile,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODA_DRAWENTIRE, ODA_SELECT, ODS_SELECTED};
use windows::Win32::UI::Shell::{
    IShellLinkW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    ShellLink, Shell_NotifyIconW,
};
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, SetFocus, VK_ESCAPE, VK_LEFT, VK_RIGHT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_OWNERDRAW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, ES_AUTOHSCROLL, ES_CENTER, GA_ROOT,
    GetAncestor, GetCursorPos, GetMessageW, GetSystemMetrics, GetWindowTextW,
    HICON, HMENU, ICONINFO, IDC_ARROW, IDC_HAND, InsertMenuItemW, IsWindowVisible, KillTimer,
    LoadCursorW, MENUITEMINFOW, MFT_SEPARATOR, MFS_CHECKED, MFS_DEFAULT, MFS_UNCHECKED, MIIM_FTYPE,
    MIIM_ID, MIIM_STATE, MIIM_STRING, PBT_APMRESUMEAUTOMATIC, PostMessageW, PostQuitMessage,
    RegisterClassExW, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA, SW_HIDE, SW_SHOW,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SendMessageW, SetCursor,
    SetForegroundWindow, SetTimer, SetWindowTextW, ShowWindow, SystemParametersInfoW,
    TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage,
    WM_TIMER, WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_CLOSE, WM_COMMAND, WM_CREATE,
    WM_CTLCOLOREDIT, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DRAWITEM, WM_ERASEBKGND, WM_KEYDOWN,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NULL, WM_PAINT,
    WM_POWERBROADCAST, WM_RBUTTONUP, WM_SETCURSOR, WM_SETFONT, WM_USER, WNDCLASSEXW, WS_CHILD,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_TABSTOP, WS_VISIBLE,WM_RBUTTONDOWN,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CLI_PATH: &str = r"C:\Program Files\LGTV Companion\LGTVcli.exe";
const MUTEX_NAME: &str = "LG42C6Brightness_SingleInstance_Mutex";
const SHORTCUT_NAME: &str = "LG42C6Brightness.lnk";

const WM_APP_TRAY: u32 = WM_USER + 1;
const WM_APP_SLIDER: u32 = WM_APP + 1;

const TIMER_DEBOUNCE: usize = 1;
const TIMER_BOOT_SYNC: usize = 2;
const TIMER_SCHEDULE: usize = 3;
const TIMER_WAKE_SYNC: usize = 4;

// Tray Menu IDs
const MENU_ADJUST: u32 = 1001;
const MENU_BLACKOUT: u32 = 1002;
const MENU_AUTO: u32 = 1003;
const MENU_STARTUP: u32 = 1004;
const MENU_PRESET_50: u32 = 1010;
const MENU_PRESET_60: u32 = 1011;
const MENU_PRESET_80: u32 = 1012;
const MENU_PRESET_100: u32 = 1013;
const MENU_EXIT: u32 = 1099;
const MENU_BACKDROP: u32 = 1005;

// Child Control IDs
const ID_SLIDER: isize = 2001;
const ID_PRESET_50: isize = 2002;
const ID_PRESET_60: isize = 2003;
const ID_PRESET_80: isize = 2004;
const ID_PRESET_100: isize = 2005;
const ID_BLACKOUT_BTN: isize = 2006;
const ID_AUTO_CHK: isize = 2007;
const ID_DAY_TIME: isize = 2008;
const ID_DAY_BRI: isize = 2009;
const ID_NIGHT_TIME: isize = 2010;
const ID_NIGHT_BRI: isize = 2011;
const ID_APPLY_BTN: isize = 2012;

mod backdrop;

static BACKDROP_ENABLED: std::sync::OnceLock<std::sync::Arc<std::sync::atomic::AtomicBool>> =
    std::sync::OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Period {
    Day,
    Night,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct AppState {
    brightness: i32,
    auto_schedule: bool,
    day_start: String,
    day_brightness: i32,
    night_start: String,
    night_brightness: i32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            brightness: 50,
            auto_schedule: true,
            day_start: "06:00".to_string(),
            day_brightness: 80,
            night_start: "18:00".to_string(),
            night_brightness: 50,
        }
    }
}

struct Runtime {
    state: AppState,
    manual_override_period: Option<Period>,
    pending_slider_val: i32,
    dpi: u32,
    flyout_hwnd: HWND,
    blackout_hwnd: HWND,
    tray_icon: HICON,
    last_hide_tick: u64,
    blackout_start_pos: Option<(i32, i32)>,

    // Child controls
    value_label: HWND,
    slider_ctrl: HWND,
    auto_chk: HWND,
    day_time_edit: HWND,
    day_bri_edit: HWND,
    night_time_edit: HWND,
    night_bri_edit: HWND,
    status_label: HWND,
    status_text: String,

    // GDI resources
    brush_bg: HBRUSH,
    brush_ctrl: HBRUSH,
    font_value: HFONT,
    font_bold: HFONT,
    font_small: HFONT,
    font_small_bold: HFONT,
}

thread_local! {
    static RT: RefCell<Option<Runtime>> = const { RefCell::new(None) };
    static SLIDER_VAL: RefCell<i32> = const { RefCell::new(50) };
    static SLIDER_DRAGGING: RefCell<bool> = const { RefCell::new(false) };
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn copy_wide_fixed(dst: &mut [u16], s: &str) {
    dst.fill(0);
    for (i, unit) in s.encode_utf16().take(dst.len().saturating_sub(1)).enumerate() {
        dst[i] = unit;
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

fn scale(px: i32, dpi: u32) -> i32 {
    (px * dpi as i32 + 48) / 96
}

fn state_file_path() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let drive = std::env::var("HOMEDRIVE").unwrap_or_else(|_| "C:".to_string());
            let path = std::env::var("HOMEPATH").unwrap_or_else(|_| "\\".to_string());
            PathBuf::from(format!("{drive}{path}"))
        });
    home.join(".lg_brightness_state.json")
}

fn load_state() -> AppState {
    let path = state_file_path();
    if let Ok(raw) = fs::read_to_string(path)
        && let Ok(mut parsed) = serde_json::from_str::<AppState>(&raw)
    {
        parsed.brightness = parsed.brightness.clamp(0, 100);
        parsed.day_brightness = parsed.day_brightness.clamp(0, 100);
        parsed.night_brightness = parsed.night_brightness.clamp(0, 100);
        return parsed;
    }
    AppState::default()
}

fn save_state(state: &AppState) {
    let path = state_file_path();
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, json);
    }
}

fn startup_shortcut_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|appdata| {
        PathBuf::from(appdata)
            .join(r"Microsoft\Windows\Start Menu\Programs\Startup")
            .join(SHORTCUT_NAME)
    })
}

fn is_startup_enabled() -> bool {
    startup_shortcut_path().is_some_and(|p| p.exists())
}

fn toggle_startup() -> Result<bool, String> {
    let shortcut = startup_shortcut_path().ok_or_else(|| "APPDATA not set".to_string())?;
    if shortcut.exists() {
        fs::remove_file(&shortcut).map_err(|e| e.to_string())?;
        return Ok(false);
    }

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let work_dir = exe
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    let exe_w = to_wide(&exe.to_string_lossy());
    let dir_w = to_wide(&work_dir.to_string_lossy());
    let lnk_w = to_wide(&shortcut.to_string_lossy());

    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let init_ok = hr.is_ok();
        let res = (|| -> windows::core::Result<()> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(PCWSTR(exe_w.as_ptr()))?;
            link.SetWorkingDirectory(PCWSTR(dir_w.as_ptr()))?;
            let persist: IPersistFile = link.cast()?;
            persist.Save(PCWSTR(lnk_w.as_ptr()), true)?;
            Ok(())
        })();
        if init_ok {
            CoUninitialize();
        }
        res.map_err(|e| e.message())?;
    }
    Ok(true)
}

fn parse_minutes(hhmm: &str, fallback: i32) -> i32 {
    let parts: Vec<&str> = hhmm.trim().split(':').collect();
    if parts.len() == 2
        && let (Ok(h), Ok(m)) = (parts[0].parse::<i32>(), parts[1].parse::<i32>())
        && (0..=23).contains(&h)
        && (0..=59).contains(&m)
    {
        return h * 60 + m;
    }
    fallback
}

fn get_current_period(state: &AppState) -> Period {
    let st = unsafe { GetLocalTime() };
    let now_mins = st.wHour as i32 * 60 + st.wMinute as i32;
    let day_mins = parse_minutes(&state.day_start, 6 * 60);
    let night_mins = parse_minutes(&state.night_start, 18 * 60);

    if day_mins < night_mins {
        if day_mins <= now_mins && now_mins < night_mins {
            Period::Day
        } else {
            Period::Night
        }
    } else if night_mins <= now_mins && now_mins < day_mins {
        Period::Night
    } else {
        Period::Day
    }
}

fn create_badge_icon(val: i32) -> HICON {
    const SIZE: i32 = 64;
    let mut pixels = vec![0u32; (SIZE * SIZE) as usize];

    // 1. Render anti-aliased rounded rectangle (#181818 fill, #4a90e2 3px border)
    let min_c = 2.5_f32;
    let max_c = 61.5_f32;
    let radius = 13.5_f32;
    let half = (max_c - min_c) * 0.5;
    let center = (min_c + max_c) * 0.5;

    for y in 0..SIZE {
        for x in 0..SIZE {
            let px = x as f32 + 0.5 - center;
            let py = y as f32 + 0.5 - center;
            let qx = px.abs() - (half - radius);
            let qy = py.abs() - (half - radius);
            let out_dist = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt()
                + qx.max(qy).min(0.0)
                - radius;

            // Outer edge coverage
            let alpha_outer = (0.5 - out_dist).clamp(0.0, 1.0);
            if alpha_outer <= 0.0 {
                continue;
            }
            // Border thickness ~3px inward
            let border_t = ((out_dist + 3.0) * 1.0).clamp(0.0, 1.0);
            let r = (0x18 as f32 * (1.0 - border_t) + 0x4a as f32 * border_t) * alpha_outer;
            let g = (0x18 as f32 * (1.0 - border_t) + 0x90 as f32 * border_t) * alpha_outer;
            let b = (0x18 as f32 * (1.0 - border_t) + 0xe2 as f32 * border_t) * alpha_outer;
            let a = (255.0 * alpha_outer) as u32;

            let bgra =
                (a << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
            pixels[(y * SIZE + x) as usize] = bgra;
        }
    }

    // 2. Render white text onto black DIB via GDI to extract grayscale coverage mask
    unsafe {
        let hdc_screen = GetDC(None);
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        let bmi_text = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE,
                biHeight: -SIZE, // top-down
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut text_bits: *mut c_void = null_mut();
        if let Ok(hbmp_text) = CreateDIBSection(
            hdc_mem,
            &bmi_text,
            DIB_RGB_COLORS,
            &mut text_bits,
            None,
            0,
        ) {
            let old_bmp = SelectObject(hdc_mem, hbmp_text);
            let black_brush = CreateSolidBrush(rgb(0, 0, 0));
            let full_rc = RECT {
                left: 0,
                top: 0,
                right: SIZE,
                bottom: SIZE,
            };
            FillRect(hdc_mem, &full_rc, black_brush);
            let _ = DeleteObject(black_brush);

            let text = val.to_string();
            let font_size = if text.len() >= 3 { -32 } else { -38 };
            let font_name = to_wide("Segoe UI");
            let font = CreateFontW(
                font_size,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                ANTIALIASED_QUALITY.0 as u32,
                (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
                PCWSTR(font_name.as_ptr()),
            );
            let old_font = SelectObject(hdc_mem, font);
            SetBkMode(hdc_mem, TRANSPARENT);
            SetTextColor(hdc_mem, rgb(255, 255, 255));
            let mut text_w = to_wide(&text);
            let mut rc = full_rc;
            DrawTextW(
                hdc_mem,
                &mut text_w,
                &mut rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );

            let text_slice =
                std::slice::from_raw_parts(text_bits as *const u32, (SIZE * SIZE) as usize);
            for (dst, &src) in pixels.iter_mut().zip(text_slice.iter()) {
                let cov = ((src >> 8) & 0xFF) as f32 / 255.0;
                if cov > 0.0 {
                    let da = ((*dst >> 24) & 0xFF) as f32;
                    let dr = ((*dst >> 16) & 0xFF) as f32;
                    let dg = ((*dst >> 8) & 0xFF) as f32;
                    let db = (*dst & 0xFF) as f32;
                    let nr = (dr * (1.0 - cov) + 255.0 * cov).min(255.0) as u32;
                    let ng = (dg * (1.0 - cov) + 255.0 * cov).min(255.0) as u32;
                    let nb = (db * (1.0 - cov) + 255.0 * cov).min(255.0) as u32;
                    let na = da.max(255.0 * cov).min(255.0) as u32;
                    *dst = (na << 24) | (nr << 16) | (ng << 8) | nb;
                }
            }

            SelectObject(hdc_mem, old_font);
            let _ = DeleteObject(font);
            SelectObject(hdc_mem, old_bmp);
            let _ = DeleteObject(hbmp_text);
        }

        // 3. Create final color DIB + monochrome mask -> HICON
        let mut color_bits: *mut c_void = null_mut();
        let hbm_color = CreateDIBSection(
            hdc_mem,
            &bmi_text,
            DIB_RGB_COLORS,
            &mut color_bits,
            None,
            0,
        )
        .unwrap_or_default();

        if !color_bits.is_null() {
            std::ptr::copy_nonoverlapping(
                pixels.as_ptr(),
                color_bits as *mut u32,
                pixels.len(),
            );
        }

        let hbm_mask = CreateBitmap(SIZE, SIZE, 1, 1, None);
        let ii = ICONINFO {
            fIcon: TRUE,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let icon = CreateIconIndirect(&ii).unwrap_or_default();

        let _ = DeleteObject(hbm_mask);
        let _ = DeleteObject(hbm_color);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(None, hdc_screen);
        icon
    }
}

fn update_tray(rt: &mut Runtime, add: bool) {
    let new_icon = create_badge_icon(rt.state.brightness);
    let old_icon = rt.tray_icon;
    rt.tray_icon = new_icon;

    let mut nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: rt.flyout_hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_APP_TRAY,
        hIcon: rt.tray_icon,
        ..Default::default()
    };
    copy_wide_fixed(
        &mut nid.szTip,
        &format!("LG 42C6 Brightness: {}%", rt.state.brightness),
    );

    unsafe {
        let _ = Shell_NotifyIconW(if add { NIM_ADD } else { NIM_MODIFY }, &nid);
        if !old_icon.is_invalid() && old_icon != rt.tray_icon {
            let _ = DestroyIcon(old_icon);
        }
    }
}

fn set_status_text(rt: &mut Runtime, text: &str) {
    rt.status_text = text.to_string();
    let w = to_wide(text);
    unsafe {
        let _ = SetWindowTextW(rt.status_label, PCWSTR(w.as_ptr()));
    }
}

fn sync_ui_brightness(rt: &Runtime, val: i32) {
    let label_w = to_wide(&format!("{val}%"));
    SLIDER_VAL.with(|s| *s.borrow_mut() = val);
    unsafe {
        let _ = SetWindowTextW(rt.value_label, PCWSTR(label_w.as_ptr()));
        let _ = InvalidateRect(rt.slider_ctrl, None, false);
    }
}

fn send_brightness(val: i32, is_auto: bool) {
    let val = val.clamp(0, 100);
    let spawn_res = Command::new(CLI_PATH)
        .args(["-backlight", &val.to_string()])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    RT.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            rt.state.brightness = val;
            save_state(&rt.state);
            update_tray(rt, false);

            if !is_auto {
                rt.manual_override_period = Some(get_current_period(&rt.state));
            }

            match spawn_res {
                Ok(_) => {
                    let mode_tag = if is_auto { "Auto" } else { "Manual" };
                    set_status_text(rt, &format!("OLED Pixel Brightness: {val}% ({mode_tag})"));
                }
                Err(_) => {
                    set_status_text(rt, "Error: LGTVcli.exe not found!");
                }
            }
        }
    });
}

fn apply_schedule(force: bool) {
    let target_to_send = RT.with(|cell| {
        let mut guard = cell.borrow_mut();
        let rt = guard.as_mut()?;
        if !rt.state.auto_schedule {
            return None;
        }
        let period = get_current_period(&rt.state);
        if !force && rt.manual_override_period == Some(period) {
            return None;
        }
        rt.manual_override_period = None;
        let target = match period {
            Period::Day => rt.state.day_brightness,
            Period::Night => rt.state.night_brightness,
        }
        .clamp(0, 100);

        if force || rt.state.brightness != target {
            sync_ui_brightness(rt, target);
            Some(target)
        } else {
            None
        }
    });

    if let Some(target) = target_to_send {
        send_brightness(target, true);
    }
}

fn set_preset(val: i32) {
    let val = val.clamp(0, 100);
    RT.with(|cell| {
        if let Some(rt) = cell.borrow().as_ref() {
            sync_ui_brightness(rt, val);
        }
    });
    send_brightness(val, false);
}

fn step_brightness(delta: i32) {
    let cur = SLIDER_VAL.with(|s| *s.borrow());
    set_preset((cur + delta).clamp(0, 100));
}

fn read_edit_text(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

fn save_schedule_settings() {
    let should_apply = RT.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(rt) = guard.as_mut() else {
            return false;
        };

        let day_t = read_edit_text(rt.day_time_edit).trim().to_string();
        rt.state.day_start = if day_t.is_empty() {
            "06:00".to_string()
        } else {
            day_t
        };

        let night_t = read_edit_text(rt.night_time_edit).trim().to_string();
        rt.state.night_start = if night_t.is_empty() {
            "18:00".to_string()
        } else {
            night_t
        };

        match read_edit_text(rt.day_bri_edit).trim().parse::<i32>() {
            Ok(v) => rt.state.day_brightness = v.clamp(0, 100),
            Err(_) => {
                rt.state.day_brightness = 80;
                let w = to_wide("80");
                unsafe {
                    let _ = SetWindowTextW(rt.day_bri_edit, PCWSTR(w.as_ptr()));
                }
            }
        }

        match read_edit_text(rt.night_bri_edit).trim().parse::<i32>() {
            Ok(v) => rt.state.night_brightness = v.clamp(0, 100),
            Err(_) => {
                rt.state.night_brightness = 50;
                let w = to_wide("50");
                unsafe {
                    let _ = SetWindowTextW(rt.night_bri_edit, PCWSTR(w.as_ptr()));
                }
            }
        }

        save_state(&rt.state);
        if !rt.state.auto_schedule {
            set_status_text(rt, "Auto schedule disabled");
            false
        } else {
            true
        }
    });

    if should_apply {
        apply_schedule(true);
    }
}

fn toggle_auto_from_tray() {
    let should_apply = RT.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(rt) = guard.as_mut() else {
            return false;
        };
        let new_val = !rt.state.auto_schedule;
        rt.state.auto_schedule = new_val;
        save_state(&rt.state);
        unsafe {
            let _ = InvalidateRect(rt.auto_chk, None, false);
        }
        if !new_val {
            set_status_text(rt, "Auto schedule disabled");
            false
        } else {
            true
        }
    });
    if should_apply {
        apply_schedule(true);
    }
}

fn show_flyout() {
    RT.with(|cell| {
        let guard = cell.borrow();
        let Some(rt) = guard.as_ref() else { return };
        let dpi = rt.dpi;
        let win_w = scale(340, dpi);
        let win_h = scale(320, dpi);
        let mut wa = RECT::default();
        unsafe {
            let _ = SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some(&mut wa as *mut RECT as *mut c_void),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            );
            let x = wa.right - win_w - scale(20, dpi);
            let y = wa.bottom - win_h - scale(14, dpi);
            let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(
                rt.flyout_hwnd,
                x,
                y,
                win_w,
                win_h,
                true,
            );
            let _ = ShowWindow(rt.flyout_hwnd, SW_SHOW);
            let _ = SetForegroundWindow(rt.flyout_hwnd);
            let _ = SetFocus(rt.flyout_hwnd);
        }
    });
}

fn hide_flyout() {
    RT.with(|cell| {
        if let Some(rt) = cell.borrow().as_ref() {
            unsafe {
                let _ = ShowWindow(rt.flyout_hwnd, SW_HIDE);
            }
        }
    });
}

fn toggle_flyout() {
    let (visible, recently_hidden) = RT.with(|cell| {
        let guard = cell.borrow();
        if let Some(rt) = guard.as_ref() {
            let vis = unsafe { IsWindowVisible(rt.flyout_hwnd).as_bool() };
            let now = unsafe { GetTickCount64() };
            (vis, now.saturating_sub(rt.last_hide_tick) < 250)
        } else {
            (false, false)
        }
    });

    if visible {
        hide_flyout();
    } else if !recently_hidden {
        show_flyout();
    }
}

fn start_blackout() {
    hide_flyout();
    RT.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(rt) = guard.as_mut() else { return };
        if !rt.blackout_hwnd.is_invalid() {
            return;
        }
        rt.blackout_start_pos = None;
        BLACKOUT_OPEN_MS.store(unsafe { GetTickCount64() }, std::sync::atomic::Ordering::Relaxed);
        unsafe {
            let hinst = HINSTANCE(GetModuleHandleW(None).unwrap_or_default().0);
            let cls = to_wide("LG42BlackoutClass");
            let title = to_wide("OLED Blackout");
            let w = GetSystemMetrics(SM_CXSCREEN);
            let h = GetSystemMetrics(SM_CYSCREEN);
            if let Ok(hwnd) = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                PCWSTR(cls.as_ptr()),
                PCWSTR(title.as_ptr()),
                WS_POPUP | WS_VISIBLE,
                0,
                0,
                w,
                h,
                None,
                None,
                hinst,
                None,
            ) {
                rt.blackout_hwnd = hwnd;
                let _ = SetForegroundWindow(hwnd);
                let _ = SetFocus(hwnd);
            }
        }
    });
}

fn close_blackout() {
    let hwnd = RT.with(|cell| {
        let mut guard = cell.borrow_mut();
        if let Some(rt) = guard.as_mut() {
            let h = rt.blackout_hwnd;
            rt.blackout_hwnd = HWND::default();
            rt.blackout_start_pos = None;
            h
        } else {
            HWND::default()
        }
    });
    if !hwnd.is_invalid() {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

fn append_menu_item(hmenu: HMENU, pos: u32, id: u32, text: &str, checked: bool, default: bool) {
    let mut wide = to_wide(text);
    let mut state = if checked { MFS_CHECKED } else { MFS_UNCHECKED };
    if default {
        state |= MFS_DEFAULT;
    }
    let mii = MENUITEMINFOW {
        cbSize: size_of::<MENUITEMINFOW>() as u32,
        fMask: MIIM_ID | MIIM_STRING | MIIM_STATE,
        fState: state,
        wID: id,
        dwTypeData: windows::core::PWSTR(wide.as_mut_ptr()),
        ..Default::default()
    };
    unsafe {
        let _ = InsertMenuItemW(hmenu, pos, true, &mii);
    }
}

fn append_menu_sep(hmenu: HMENU, pos: u32) {
    let mii = MENUITEMINFOW {
        cbSize: size_of::<MENUITEMINFOW>() as u32,
        fMask: MIIM_FTYPE,
        fType: MFT_SEPARATOR,
        ..Default::default()
    };
    unsafe {
        let _ = InsertMenuItemW(hmenu, pos, true, &mii);
    }
}

fn show_tray_menu(hwnd: HWND) {
    let auto_checked = RT.with(|c| {
        c.try_borrow()
            .ok()
            .is_some_and(|g| g.as_ref().is_some_and(|r| r.state.auto_schedule))
    });
    let startup_checked = is_startup_enabled();
    let backdrop_checked = BACKDROP_ENABLED
        .get()
        .is_some_and(|f| f.load(std::sync::atomic::Ordering::Relaxed));

    unsafe {
        let Ok(hmenu) = CreatePopupMenu() else { return };
        append_menu_item(hmenu, 0, MENU_ADJUST, "Adjust Brightness", false, true);
        append_menu_item(hmenu, 1, MENU_BLACKOUT, "OLED Blackout Screen", false, false);
        append_menu_item(hmenu, 2, MENU_BACKDROP, "OLED Black Bars", backdrop_checked, false);
        append_menu_sep(hmenu, 3);
        append_menu_item(
            hmenu,
            4,
            MENU_AUTO,
            "Auto Time-Based Brightness",
            auto_checked,
            false,
        );
        append_menu_item(
            hmenu,
            5,
            MENU_STARTUP,
            "Run at Windows Startup",
            startup_checked,
            false,
        );
        append_menu_sep(hmenu, 6);
        append_menu_item(hmenu, 7, MENU_PRESET_50, "Preset: 50%", false, false);
        append_menu_item(hmenu, 8, MENU_PRESET_60, "Preset: 60%", false, false);
        append_menu_item(hmenu, 9, MENU_PRESET_80, "Preset: 80%", false, false);
        append_menu_item(hmenu, 10, MENU_PRESET_100, "Preset: 100%", false, false);
        append_menu_sep(hmenu, 11);
        append_menu_item(hmenu, 12, MENU_EXIT, "Exit", false, false);

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            hmenu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(hmenu);

        match cmd.0 as u32 {
            MENU_ADJUST => toggle_flyout(),
            MENU_BLACKOUT => start_blackout(),
            MENU_BACKDROP => {
                if let Some(flag) = BACKDROP_ENABLED.get() {
                    let next = !flag.load(std::sync::atomic::Ordering::Relaxed);
                    flag.store(next, std::sync::atomic::Ordering::Relaxed);
                    backdrop::refresh_backdrop();
                }
            }
            MENU_AUTO => toggle_auto_from_tray(),
            MENU_STARTUP => match toggle_startup() {
                Ok(on) => RT.with(|c| {
                    if let Some(rt) = c.borrow_mut().as_mut() {
                        set_status_text(
                            rt,
                            if on {
                                "Run at Windows Startup: On"
                            } else {
                                "Run at Windows Startup: Off"
                            },
                        );
                    }
                }),
                Err(e) => RT.with(|c| {
                    if let Some(rt) = c.borrow_mut().as_mut() {
                        set_status_text(rt, &format!("Startup error: {e}"));
                    }
                }),
            },
            MENU_PRESET_50 => set_preset(50),
            MENU_PRESET_60 => set_preset(60),
            MENU_PRESET_80 => set_preset(80),
            MENU_PRESET_100 => set_preset(100),
            MENU_EXIT => {
                let _ = DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

fn draw_owner_button(dis: &DRAWITEMSTRUCT, dpi: u32) {
    let id = dis.CtlID as isize;
    let pressed = (dis.itemState.0 & ODS_SELECTED.0) != 0;
    let hdc = dis.hDC;
    let rc = dis.rcItem;

    unsafe {
        if id == ID_AUTO_CHK {
            let bg = CreateSolidBrush(rgb(0x12, 0x12, 0x12));
            FillRect(hdc, &rc, bg);
            let _ = DeleteObject(bg);

            let checked = RT.with(|c| {
                c.try_borrow()
                    .ok()
                    .is_some_and(|g| g.as_ref().is_some_and(|r| r.state.auto_schedule))
            });
            let box_sz = scale(14, dpi);
            let box_top = rc.top + ((rc.bottom - rc.top) - box_sz) / 2;
            let box_rc = RECT {
                left: rc.left,
                top: box_top,
                right: rc.left + box_sz,
                bottom: box_top + box_sz,
            };

            let fill = if checked {
                CreateSolidBrush(rgb(0x29, 0x62, 0xff))
            } else {
                CreateSolidBrush(rgb(0x1f, 0x1f, 0x1f))
            };
            FillRect(hdc, &box_rc, fill);
            let _ = DeleteObject(fill);

            let border = CreateSolidBrush(if checked {
                rgb(0x29, 0x62, 0xff)
            } else {
                rgb(0x55, 0x55, 0x55)
            });
            FrameRect(hdc, &box_rc, border);
            let _ = DeleteObject(border);

            if checked {
                let pen = CreatePen(PS_SOLID, scale(2, dpi).max(1), rgb(255, 255, 255));
                let old_pen = SelectObject(hdc, pen);
                let _ = MoveToEx(
                    hdc,
                    box_rc.left + scale(3, dpi),
                    box_rc.top + scale(7, dpi),
                    None,
                );
                let _ = LineTo(
                    hdc,
                    box_rc.left + scale(6, dpi),
                    box_rc.top + scale(10, dpi),
                );
                let _ = LineTo(
                    hdc,
                    box_rc.left + scale(11, dpi),
                    box_rc.top + scale(4, dpi),
                );
                SelectObject(hdc, old_pen);
                let _ = DeleteObject(pen);
            }

            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, rgb(255, 255, 255));
            let mut text_rc = RECT {
                left: box_rc.right + scale(8, dpi),
                top: rc.top,
                right: rc.right,
                bottom: rc.bottom,
            };
            let mut w = to_wide("Auto Time-Based Brightness");
            DrawTextW(hdc, &mut w, &mut text_rc, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
            return;
        }

        let (bg_col, fg_col) = if id == ID_APPLY_BTN {
            if pressed {
                (rgb(0x1e, 0x4b, 0xd8), rgb(255, 255, 255))
            } else {
                (rgb(0x29, 0x62, 0xff), rgb(255, 255, 255))
            }
        } else if id == ID_BLACKOUT_BTN {
            if pressed {
                (rgb(0x33, 0x33, 0x33), rgb(255, 255, 255))
            } else {
                (rgb(0x1f, 0x1f, 0x1f), rgb(0xcc, 0xcc, 0xcc))
            }
        } else if pressed {
            (rgb(0x33, 0x33, 0x33), rgb(255, 255, 255))
        } else {
            (rgb(0x1f, 0x1f, 0x1f), rgb(0xe0, 0xe0, 0xe0))
        };

        let bg = CreateSolidBrush(bg_col);
        FillRect(hdc, &rc, bg);
        let _ = DeleteObject(bg);

        let label = match id {
            ID_PRESET_50 => "50%",
            ID_PRESET_60 => "60%",
            ID_PRESET_80 => "80%",
            ID_PRESET_100 => "100%",
            ID_BLACKOUT_BTN => "OLED Blackout Screen (Pure Black)",
            ID_APPLY_BTN => "Save & Apply Schedule",
            _ => "",
        };
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, fg_col);
        let mut w = to_wide(label);
        let mut trc = rc;
        DrawTextW(hdc, &mut w, &mut trc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
}

unsafe extern "system" fn slider_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT::default();
                let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
                let dpi = GetDeviceCaps(hdc, LOGPIXELSX) as u32;

                let bg = CreateSolidBrush(rgb(0x12, 0x12, 0x12));
                FillRect(hdc, &rc, bg);
                let _ = DeleteObject(bg);

                let pad = scale(10, dpi);
                let track_h = scale(6, dpi).max(4);
                let cy = (rc.top + rc.bottom) / 2;
                let left = rc.left + pad;
                let right = (rc.right - pad).max(left + 1);
                let val = SLIDER_VAL.with(|s| *s.borrow()).clamp(0, 100);
                let thumb_x = left + ((right - left) * val) / 100;

                // Track background
                let pen_none = CreatePen(PS_SOLID, 1, rgb(0x2a, 0x2a, 0x2a));
                let brush_track = CreateSolidBrush(rgb(0x2a, 0x2a, 0x2a));
                let old_pen = SelectObject(hdc, pen_none);
                let old_brush = SelectObject(hdc, brush_track);
                let _ = RoundRect(
                    hdc,
                    left,
                    cy - track_h / 2,
                    right,
                    cy + track_h / 2,
                    track_h,
                    track_h,
                );

                // Active fill
                let pen_act = CreatePen(PS_SOLID, 1, rgb(0x4a, 0x90, 0xe2));
                let brush_act = CreateSolidBrush(rgb(0x4a, 0x90, 0xe2));
                SelectObject(hdc, pen_act);
                SelectObject(hdc, brush_act);
                if thumb_x > left {
                    let _ = RoundRect(
                        hdc,
                        left,
                        cy - track_h / 2,
                        thumb_x.max(left + track_h),
                        cy + track_h / 2,
                        track_h,
                        track_h,
                    );
                }

                // Thumb
                let thumb_r = scale(8, dpi).max(6);
                let pen_thumb = CreatePen(PS_SOLID, 1, rgb(0x4a, 0x90, 0xe2));
                let brush_thumb = CreateSolidBrush(rgb(255, 255, 255));
                SelectObject(hdc, pen_thumb);
                SelectObject(hdc, brush_thumb);
                let _ = Ellipse(
                    hdc,
                    thumb_x - thumb_r,
                    cy - thumb_r,
                    thumb_x + thumb_r,
                    cy + thumb_r,
                );

                SelectObject(hdc, old_pen);
                SelectObject(hdc, old_brush);
                let _ = DeleteObject(pen_none);
                let _ = DeleteObject(brush_track);
                let _ = DeleteObject(pen_act);
                let _ = DeleteObject(brush_act);
                let _ = DeleteObject(pen_thumb);
                let _ = DeleteObject(brush_thumb);

                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_LBUTTONDOWN | WM_MOUSEMOVE => {
                let dragging = SLIDER_DRAGGING.with(|d| *d.borrow());
                if msg == WM_LBUTTONDOWN {
                    SLIDER_DRAGGING.with(|d| *d.borrow_mut() = true);
                    SetCapture(hwnd);
                } else if !dragging {
                    return LRESULT(0);
                }

                let mut rc = RECT::default();
                let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
                let hdc = GetDC(hwnd);
                let dpi = GetDeviceCaps(hdc, LOGPIXELSX) as u32;
                ReleaseDC(hwnd, hdc);

                let pad = scale(10, dpi);
                let left = rc.left + pad;
                let right = (rc.right - pad).max(left + 1);
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let new_val = (((x - left) * 100 + (right - left) / 2) / (right - left)).clamp(0, 100);

                let changed = SLIDER_VAL.with(|s| {
                    let mut v = s.borrow_mut();
                    if *v != new_val {
                        *v = new_val;
                        true
                    } else {
                        false
                    }
                });
                if changed {
                    let _ = InvalidateRect(hwnd, None, false);
                    let parent = GetAncestor(hwnd, GA_ROOT);
                    let _ = PostMessageW(parent, WM_APP_SLIDER, WPARAM(new_val as usize), LPARAM(0));
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                SLIDER_DRAGGING.with(|d| *d.borrow_mut() = false);
                let _ = ReleaseCapture();
                LRESULT(0)
            }
            WM_SETCURSOR => {
                if let Ok(cur) = LoadCursorW(None, IDC_HAND) {
                    SetCursor(cur);
                }
                LRESULT(1)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
static BLACKOUT_OPEN_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

unsafe extern "system" fn blackout_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_SETCURSOR => {
                SetCursor(None);
                LRESULT(1)
            }
            WM_ERASEBKGND => {
                let hdc = windows::Win32::Graphics::Gdi::HDC(wparam.0 as *mut c_void);
                let mut rc = RECT::default();
                let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
                let black = CreateSolidBrush(rgb(0, 0, 0));
                FillRect(hdc, &rc, black);
                let _ = DeleteObject(black);
                LRESULT(1)
            }
            WM_KEYDOWN | windows::Win32::UI::WindowsAndMessaging::WM_SYSKEYDOWN | WM_LBUTTONDOWN

            | WM_RBUTTONDOWN | windows::Win32::UI::WindowsAndMessaging::WM_MBUTTONDOWN => {
                let elapsed = GetTickCount64().saturating_sub(
                    BLACKOUT_OPEN_MS.load(std::sync::atomic::Ordering::Relaxed),
                );
                if elapsed >= 300 {
                    close_blackout();
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let elapsed = GetTickCount64().saturating_sub(
                    BLACKOUT_OPEN_MS.load(std::sync::atomic::Ordering::Relaxed),
                );
                if elapsed < 300 {
                    return LRESULT(0);
                }
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let should_close = RT.with(|cell| {
                    let mut guard = cell.borrow_mut();
                    let Some(rt) = guard.as_mut() else {
                        return false;
                    };
                    match rt.blackout_start_pos {
                        None => {
                            rt.blackout_start_pos = Some((pt.x, pt.y));
                            false
                        }
                        Some((sx, sy)) => (pt.x - sx).abs() > 12 || (pt.y - sy).abs() > 12,
                    }
                });
                if should_close {
                    close_blackout();
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn make_font(pt: i32, bold: bool, dpi: u32) -> HFONT {
    let height = -((pt * dpi as i32) / 72);
    let name = to_wide("Segoe UI");
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            if bold { FW_BOLD.0 } else { FW_NORMAL.0 } as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            ANTIALIASED_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
            PCWSTR(name.as_ptr()),
        )
    }
}

fn create_child(
    parent: HWND,
    hinst: HINSTANCE,
    class: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: isize,
    font: HFONT,
) -> HWND {
    let cls_w = to_wide(class);
    let txt_w = to_wide(text);
    unsafe {
        let hwnd = CreateWindowExW(
            Default::default(),
            PCWSTR(cls_w.as_ptr()),
            PCWSTR(txt_w.as_ptr()),
            windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(style),
            x,
            y,
            w,
            h,
            parent,
            HMENU(id as *mut c_void),
            hinst,
            None,
        )
        .unwrap_or_default();
        let _ = SendMessageW(hwnd, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
        hwnd
    }
}

unsafe extern "system" fn flyout_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                // Dark mode title/border & Win11 rounded corners
                let dark: u32 = 1;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE,
                    &dark as *const u32 as *const c_void,
                    size_of::<u32>() as u32,
                );
                let corner = DWMWCP_ROUND.0 as u32;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE,
                    &corner as *const u32 as *const c_void,
                    size_of::<u32>() as u32,
                );

                let hdc = GetDC(hwnd);
                let dpi = GetDeviceCaps(hdc, LOGPIXELSX).max(96) as u32;
                ReleaseDC(hwnd, hdc);

                let state = load_state();
                SLIDER_VAL.with(|s| *s.borrow_mut() = state.brightness);

                let brush_bg = CreateSolidBrush(rgb(0x12, 0x12, 0x12));
                let brush_ctrl = CreateSolidBrush(rgb(0x1f, 0x1f, 0x1f));
                let font_value = make_font(22, true, dpi);
                let font_bold = make_font(9, true, dpi);
                let font_small = make_font(8, false, dpi);
                let font_small_bold = make_font(8, true, dpi);

                let hinst = HINSTANCE(GetModuleHandleW(None).unwrap_or_default().0);
                let s = |v: i32| scale(v, dpi);

                let value_label = create_child(
                    hwnd,
                    hinst,
                    "STATIC",
                    &format!("{}%", state.brightness),
                    WS_CHILD.0 | WS_VISIBLE.0 | 0x1, // SS_CENTER
                    s(20),
                    s(10),
                    s(300),
                    s(38),
                    0,
                    font_value,
                );

                let slider_ctrl = create_child(
                    hwnd,
                    hinst,
                    "LG42Slider",
                    "",
                    WS_CHILD.0 | WS_VISIBLE.0,
                    s(24),
                    s(52),
                    s(292),
                    s(26),
                    ID_SLIDER,
                    font_small,
                );

                let presets = [
                    (ID_PRESET_50, "50%"),
                    (ID_PRESET_60, "60%"),
                    (ID_PRESET_80, "80%"),
                    (ID_PRESET_100, "100%"),
                ];
                let btn_w = s(64);
                let btn_gap = s(10);
                let start_x = s(27);
                for (idx, (id, label)) in presets.iter().enumerate() {
                    create_child(
                        hwnd,
                        hinst,
                        "BUTTON",
                        label,
                        WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_OWNERDRAW as u32,
                        start_x + idx as i32 * (btn_w + btn_gap),
                        s(86),
                        btn_w,
                        s(28),
                        *id,
                        font_bold,
                    );
                }

                create_child(
                    hwnd,
                    hinst,
                    "BUTTON",
                    "OLED Blackout Screen (Pure Black)",
                    WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_OWNERDRAW as u32,
                    s(24),
                    s(122),
                    s(292),
                    s(26),
                    ID_BLACKOUT_BTN,
                    font_small_bold,
                );

                let auto_chk = create_child(
                    hwnd,
                    hinst,
                    "BUTTON",
                    "Auto Time-Based Brightness",
                    WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_OWNERDRAW as u32,
                    s(24),
                    s(164),
                    s(292),
                    s(22),
                    ID_AUTO_CHK,
                    font_bold,
                );

                // Row 1: Day
                create_child(
                    hwnd,
                    hinst,
                    "STATIC",
                    "Day (24h):",
                    WS_CHILD.0 | WS_VISIBLE.0,
                    s(24),
                    s(194),
                    s(66),
                    s(20),
                    0,
                    font_small,
                );
                let day_time_edit = create_child(
                    hwnd,
                    hinst,
                    "EDIT",
                    &state.day_start,
                    WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | ES_CENTER as u32 | ES_AUTOHSCROLL as u32,
                    s(94),
                    s(192),
                    s(64),
                    s(21),
                    ID_DAY_TIME,
                    font_small,
                );
                create_child(
                    hwnd,
                    hinst,
                    "STATIC",
                    "Bri %:",
                    WS_CHILD.0 | WS_VISIBLE.0,
                    s(176),
                    s(194),
                    s(42),
                    s(20),
                    0,
                    font_small,
                );
                let day_bri_edit = create_child(
                    hwnd,
                    hinst,
                    "EDIT",
                    &state.day_brightness.to_string(),
                    WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | ES_CENTER as u32 | ES_AUTOHSCROLL as u32,
                    s(222),
                    s(192),
                    s(50),
                    s(21),
                    ID_DAY_BRI,
                    font_small,
                );

                // Row 2: Night
                create_child(
                    hwnd,
                    hinst,
                    "STATIC",
                    "Night (24h):",
                    WS_CHILD.0 | WS_VISIBLE.0,
                    s(24),
                    s(222),
                    s(66),
                    s(20),
                    0,
                    font_small,
                );
                let night_time_edit = create_child(
                    hwnd,
                    hinst,
                    "EDIT",
                    &state.night_start,
                    WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | ES_CENTER as u32 | ES_AUTOHSCROLL as u32,
                    s(94),
                    s(220),
                    s(64),
                    s(21),
                    ID_NIGHT_TIME,
                    font_small,
                );
                create_child(
                    hwnd,
                    hinst,
                    "STATIC",
                    "Bri %:",
                    WS_CHILD.0 | WS_VISIBLE.0,
                    s(176),
                    s(222),
                    s(42),
                    s(20),
                    0,
                    font_small,
                );
                let night_bri_edit = create_child(
                    hwnd,
                    hinst,
                    "EDIT",
                    &state.night_brightness.to_string(),
                    WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | ES_CENTER as u32 | ES_AUTOHSCROLL as u32,
                    s(222),
                    s(220),
                    s(50),
                    s(21),
                    ID_NIGHT_BRI,
                    font_small,
                );

                create_child(
                    hwnd,
                    hinst,
                    "BUTTON",
                    "Save & Apply Schedule",
                    WS_CHILD.0 | WS_VISIBLE.0 | WS_TABSTOP.0 | BS_OWNERDRAW as u32,
                    s(24),
                    s(252),
                    s(292),
                    s(28),
                    ID_APPLY_BTN,
                    font_small_bold,
                );

                let status_label = create_child(
                    hwnd,
                    hinst,
                    "STATIC",
                    "Ready",
                    WS_CHILD.0 | WS_VISIBLE.0 | 0x1, // SS_CENTER
                    s(10),
                    s(290),
                    s(320),
                    s(20),
                    0,
                    font_small,
                );

                let mut rt = Runtime {
                    state,
                    manual_override_period: None,
                    pending_slider_val: 50,
                    dpi,
                    flyout_hwnd: hwnd,
                    blackout_hwnd: HWND::default(),
                    tray_icon: HICON::default(),
                    last_hide_tick: 0,
                    blackout_start_pos: None,
                    value_label,
                    slider_ctrl,
                    auto_chk,
                    day_time_edit,
                    day_bri_edit,
                    night_time_edit,
                    night_bri_edit,
                    status_label,
                    status_text: "Ready".to_string(),
                    brush_bg,
                    brush_ctrl,
                    font_value,
                    font_bold,
                    font_small,
                    font_small_bold,
                };
                rt.pending_slider_val = rt.state.brightness;
                update_tray(&mut rt, true);

                RT.with(|cell| *cell.borrow_mut() = Some(rt));

                // 3s initial sync after launch, 30s periodic schedule loop
                SetTimer(hwnd, TIMER_BOOT_SYNC, 3000, None);
                SetTimer(hwnd, TIMER_SCHEDULE, 30_000, None);
                LRESULT(0)
            }
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT::default();
                let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);
                let dpi = RT.with(|c| {
                    c.try_borrow()
                        .ok()
                        .and_then(|g| g.as_ref().map(|r| r.dpi))
                        .unwrap_or(96)
                });
                let bg = CreateSolidBrush(rgb(0x12, 0x12, 0x12));
                FillRect(hdc, &rc, bg);
                let _ = DeleteObject(bg);

                // Separator line above schedule section
                let sep_rc = RECT {
                    left: scale(20, dpi),
                    top: scale(155, dpi),
                    right: rc.right - scale(20, dpi),
                    bottom: scale(156, dpi),
                };
                let sep_brush = CreateSolidBrush(rgb(0x2a, 0x2a, 0x2a));
                FillRect(hdc, &sep_rc, sep_brush);
                let _ = DeleteObject(sep_brush);

                // Subtle 1px outer border
                let border = CreateSolidBrush(rgb(0x2c, 0x2c, 0x2c));
                FrameRect(hdc, &rc, border);
                let _ = DeleteObject(border);

                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_CTLCOLORSTATIC => {
                let hdc = windows::Win32::Graphics::Gdi::HDC(wparam.0 as *mut c_void);
                let ctrl = HWND(lparam.0 as *mut c_void);
                SetBkMode(hdc, OPAQUE);
                SetBkColor(hdc, rgb(0x12, 0x12, 0x12));
                let (fg, brush) = RT.with(|c| {
                    let Ok(guard) = c.try_borrow() else {
                        return (rgb(255, 255, 255), HBRUSH::default());
                    };
                    let Some(rt) = guard.as_ref() else {
                        return (rgb(255, 255, 255), HBRUSH::default());
                    };
                    let color = if ctrl == rt.value_label {
                        rgb(255, 255, 255)
                    } else if ctrl == rt.status_label {
                        rgb(0x88, 0x88, 0x88)
                    } else {
                        rgb(0xaa, 0xaa, 0xaa)
                    };
                    (color, rt.brush_bg)
                });
                SetTextColor(hdc, fg);
                LRESULT(brush.0 as isize)
            }
            WM_CTLCOLOREDIT => {
                let hdc = windows::Win32::Graphics::Gdi::HDC(wparam.0 as *mut c_void);
                SetBkMode(hdc, OPAQUE);
                SetBkColor(hdc, rgb(0x1f, 0x1f, 0x1f));
                SetTextColor(hdc, rgb(255, 255, 255));
                let brush = RT.with(|c| {
                    c.try_borrow()
                        .ok()
                        .and_then(|g| g.as_ref().map(|rt| rt.brush_ctrl))
                        .unwrap_or_default()
                });
                LRESULT(brush.0 as isize)
            }
            WM_DRAWITEM => {
                let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
                if dis.itemAction == ODA_DRAWENTIRE || dis.itemAction == ODA_SELECT || true {
                    let dpi = RT.with(|c| {
                        c.try_borrow()
                            .ok()
                            .and_then(|g| g.as_ref().map(|r| r.dpi))
                            .unwrap_or(96)
                    });
                    draw_owner_button(dis, dpi);
                }
                LRESULT(1)
            }
            WM_APP_SLIDER => {
                let val = (wparam.0 as i32).clamp(0, 100);
                RT.with(|c| {
                    if let Some(rt) = c.borrow_mut().as_mut() {
                        rt.pending_slider_val = val;
                        let w = to_wide(&format!("{val}%"));
                        let _ = SetWindowTextW(rt.value_label, PCWSTR(w.as_ptr()));
                    }
                });
                SetTimer(hwnd, TIMER_DEBOUNCE, 150, None);
                LRESULT(0)
            }
            WM_COMMAND => {
                let id = (wparam.0 & 0xFFFF) as isize;
                match id {
                    ID_PRESET_50 => set_preset(50),
                    ID_PRESET_60 => set_preset(60),
                    ID_PRESET_80 => set_preset(80),
                    ID_PRESET_100 => set_preset(100),
                    ID_BLACKOUT_BTN => start_blackout(),
                    ID_AUTO_CHK => {
                        RT.with(|c| {
                            if let Some(rt) = c.borrow_mut().as_mut() {
                                rt.state.auto_schedule = !rt.state.auto_schedule;
                                let _ = InvalidateRect(rt.auto_chk, None, false);
                            }
                        });
                        save_schedule_settings();
                    }
                    ID_APPLY_BTN => save_schedule_settings(),
                    _ => {}
                }
                LRESULT(0)
            }
            WM_TIMER => {
                match wparam.0 {
                    TIMER_DEBOUNCE => {
                        let _ = KillTimer(hwnd, TIMER_DEBOUNCE);
                        let val = RT.with(|c| {
                            c.borrow().as_ref().map_or(50, |r| r.pending_slider_val)
                        });
                        send_brightness(val, false);
                    }
                    TIMER_BOOT_SYNC => {
                        let _ = KillTimer(hwnd, TIMER_BOOT_SYNC);
                        apply_schedule(true);
                    }
                    TIMER_SCHEDULE => {
                        apply_schedule(false);
                    }
                    TIMER_WAKE_SYNC => {
                        let _ = KillTimer(hwnd, TIMER_WAKE_SYNC);
                        apply_schedule(true);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_POWERBROADCAST => {
                if wparam.0 as u32 == PBT_APMRESUMEAUTOMATIC {
                    // Wait 4s after PC wake so Wi-Fi/LAN reconnects to TV
                    SetTimer(hwnd, TIMER_WAKE_SYNC, 4000, None);
                }
                LRESULT(1)
            }
            WM_ACTIVATE => {
                if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = ShowWindow(hwnd, SW_HIDE);
                LRESULT(0)
            }
            WM_APP_TRAY => {
                let event = (lparam.0 & 0xFFFF) as u32;
                match event {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => toggle_flyout(),
                    WM_RBUTTONUP | windows::Win32::UI::WindowsAndMessaging::WM_CONTEXTMENU => {
                        show_tray_menu(hwnd);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                RT.with(|cell| {
                    if let Some(rt) = cell.borrow_mut().take() {
                        let nid = NOTIFYICONDATAW {
                            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                            hWnd: hwnd,
                            uID: 1,
                            ..Default::default()
                        };
                        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                        if !rt.tray_icon.is_invalid() {
                            let _ = DestroyIcon(rt.tray_icon);
                        }
                        if !rt.blackout_hwnd.is_invalid() {
                            let _ = DestroyWindow(rt.blackout_hwnd);
                        }
                        let _ = DeleteObject(rt.brush_bg);
                        let _ = DeleteObject(rt.brush_ctrl);
                        let _ = DeleteObject(rt.font_value);
                        let _ = DeleteObject(rt.font_bold);
                        let _ = DeleteObject(rt.font_small);
                        let _ = DeleteObject(rt.font_small_bold);
                    }
                });
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn is_edit_control(hwnd: HWND) -> bool {
    RT.with(|c| {
        c.borrow().as_ref().is_some_and(|rt| {
            hwnd == rt.day_time_edit
                || hwnd == rt.day_bri_edit
                || hwnd == rt.night_time_edit
                || hwnd == rt.night_bri_edit
        })
    })
}
fn main() {
    std::panic::set_hook(Box::new(|info| {
        let log_path = std::env::var("USERPROFILE")
            .map(|p| std::path::PathBuf::from(p).join(".lg_brightness_crash.log"))
            .unwrap_or_else(|_| std::path::PathBuf::from("lg_brightness_crash.log"));

        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown location".to_string());

        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown panic payload".to_string()
        };

        let bt = std::backtrace::Backtrace::force_capture();
        let report = format!(
            "=== LG42C6 Brightness Crash ===\nLocation: {location}\nMessage:  {msg}\n\nBacktrace:\n{bt}\n"
        );
        let _ = std::fs::write(&log_path, report);
    }));

    let mutex_name = to_wide(MUTEX_NAME);
    let mutex: HANDLE = unsafe {
        match CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) {
            Ok(h) => h,
            Err(_) => return,
        }
    };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            let _ = CloseHandle(mutex);
        }
        return;
    }
    let backdrop_enabled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let _ = BACKDROP_ENABLED.set(backdrop_enabled.clone());
    backdrop::spawn_backdrop(backdrop_enabled);

    unsafe {
        let hinst = HINSTANCE(GetModuleHandleW(None).unwrap_or_default().0);
        let arrow = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
        let brush_dark = CreateSolidBrush(rgb(0x12, 0x12, 0x12));
        let brush_black = CreateSolidBrush(rgb(0, 0, 0));

        let slider_cls = to_wide("LG42Slider");
        RegisterClassExW(&WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(slider_proc),
            hInstance: hinst,
            hCursor: arrow,
            lpszClassName: PCWSTR(slider_cls.as_ptr()),
            ..Default::default()
        });

        let blackout_cls = to_wide("LG42BlackoutClass");
        RegisterClassExW(&WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(blackout_proc),
            hInstance: hinst,
            hbrBackground: brush_black,
            lpszClassName: PCWSTR(blackout_cls.as_ptr()),
            ..Default::default()
        });

        let flyout_cls = to_wide("LG42FlyoutClass");
        RegisterClassExW(&WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(flyout_proc),
            hInstance: hinst,
            hCursor: arrow,
            hbrBackground: brush_dark,
            lpszClassName: PCWSTR(flyout_cls.as_ptr()),
            ..Default::default()
        });

        let title = to_wide("LG 42C6 Brightness");
        let flyout_hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            PCWSTR(flyout_cls.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            340,
            320,
            None,
            None,
            hinst,
            None,
        )
        .unwrap_or_default();

        let mut msg = windows::Win32::UI::WindowsAndMessaging::MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_KEYDOWN
                && !flyout_hwnd.is_invalid()
                && IsWindowVisible(flyout_hwnd).as_bool()
                && GetAncestor(msg.hwnd, GA_ROOT) == flyout_hwnd
            {
                let vk = msg.wParam.0 as u16;
                if vk == VK_ESCAPE.0 {
                    hide_flyout();
                    continue;
                }
                if (vk == VK_LEFT.0 || vk == VK_RIGHT.0) && !is_edit_control(msg.hwnd) {
                    step_brightness(if vk == VK_LEFT.0 { -5 } else { 5 });
                    continue;
                }
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = DeleteObject(brush_dark);
        let _ = DeleteObject(brush_black);
        let _ = CloseHandle(mutex);
    }
}