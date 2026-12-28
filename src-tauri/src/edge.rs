
use windows_sys::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IsZoomed, RemovePropW, SetPropW, NCCALCSIZE_PARAMS, WM_NCCALCSIZE, WM_SIZE,
};

const HOOK_ID: usize = 0x5041_4e44;

pub fn watch(window: &tauri::WebviewWindow) {
    if let Ok(hwnd) = window.hwnd() {
        let hwnd = hwnd.0 as isize; // a plain number, so it can be sent to the main thread
        let _ = window.run_on_main_thread(move || unsafe {
            if SetWindowSubclass(hwnd as HWND, Some(hook), HOOK_ID, 0) == 0 {
                eprintln!("Pandora: could not hook the reader window");
            }
        });
    }
}

unsafe extern "system" fn hook(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, _id: usize, _data: usize) -> LRESULT {
    unsafe {
        if msg == WM_NCCALCSIZE && IsZoomed(hwnd) != 0 {
            // Set before the window's new size lands, which is when Windows checks for fullscreen.
            SetPropW(hwnd, windows_sys::w!("NonRudeHWND"), 1 as HANDLE);
        }
        let result = DefSubclassProc(hwnd, msg, wparam, lparam);
        match msg {
            WM_NCCALCSIZE if IsZoomed(hwnd) != 0 => close_gap(wparam, lparam),
            // A window that is not maximized, F11 fullscreen included, is left to Windows to judge.
            WM_SIZE if IsZoomed(hwnd) == 0 => {
                RemovePropW(hwnd, windows_sys::w!("NonRudeHWND"));
            }
            _ => {}
        }
        result
    }
}

unsafe fn close_gap(wparam: WPARAM, lparam: LPARAM) {
    unsafe {
        let rect: &mut RECT = if wparam == 0 {
            &mut *(lparam as *mut RECT)
        } else {
            &mut (*(lparam as *mut NCCALCSIZE_PARAMS)).rgrc[0]
        };
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromRect(rect, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return;
        }
        let screen = info.rcMonitor;
        if screen.bottom - rect.bottom == 1 {
            rect.bottom = screen.bottom;
        }
        if rect.top - screen.top == 1 {
            rect.top = screen.top;
        }
        if rect.left - screen.left == 1 {
            rect.left = screen.left;
        }
        if screen.right - rect.right == 1 {
            rect.right = screen.right;
        }
    }
}
