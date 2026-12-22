//! Lightweight, on-demand desktop glass widgets overlay & Win32 system metrics sampler.
//!
//! Zero extra crates are required: CPU, RAM, and uptime metrics are read directly from
//! `kernel32.dll`, and the frameless transparent `wry` overlay window is only allocated when
//! [`WidgetSettings::enabled`] is `true` (destroying it releases 100% of overlay browser RAM).

use std::sync::atomic::{AtomicUsize, Ordering};

use frame_desktop_host::enumerate_monitors;
use frame_scene::WidgetSettings;
use raw_window_handle::{
    HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
};
use serde::Serialize;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_BOTTOM, LWA_ALPHA, RegisterClassW,
    SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SetLayeredWindowAttributes, SetWindowPos,
    UnregisterClassW, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::PCWSTR;
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::{Rect, Theme, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

#[repr(C)]
struct WidgetDwmMargins {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmExtendFrameIntoClientArea(hwnd: HWND, margins: *const WidgetDwmMargins) -> i32;
}

use crate::protocol::{PreviewRegistry, serve_ui_request};

static NEXT_WIDGET_CLASS_ID: AtomicUsize = AtomicUsize::new(1);

/// Lightweight system resource snapshot pushed to both the main UI and desktop widget overlay.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMetrics {
    /// Total CPU utilization percentage (`0.0..=100.0`).
    pub cpu_percent: f32,
    /// Used physical RAM in GiB.
    pub ram_used_gb: f32,
    /// Total physical RAM in GiB.
    pub ram_total_gb: f32,
    /// Used physical RAM percentage (`0..=100`).
    pub ram_percent: u32,
    /// System uptime in whole seconds.
    pub uptime_secs: u64,
    /// Battery percentage (`0..=100`, or `255` when no battery / unknown).
    pub battery_percent: u8,
    /// True when connected to AC power.
    pub on_ac_power: bool,
    /// True when battery is actively charging.
    pub battery_charging: bool,
    /// True when a physical system battery is present.
    pub has_battery: bool,
    /// C: drive free space in GiB.
    pub disk_free_gb: f32,
    /// C: drive total space in GiB.
    pub disk_total_gb: f32,
    /// C: drive used percentage (`0..=100`).
    pub disk_used_percent: u32,
}

#[repr(C)]
struct SystemPowerStatus {
    ac_line_status: u8,
    battery_flag: u8,
    battery_life_percent: u8,
    system_status_flag: u8,
    battery_life_time: u32,
    battery_full_life_time: u32,
}

#[repr(C)]
struct MemoryStatusEx {
    length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FileTime {
    low: u32,
    high: u32,
}

impl FileTime {
    fn as_u64(self) -> u64 {
        (u64::from(self.high) << 32) | u64::from(self.low)
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
    fn GetTickCount64() -> u64;
    fn GetSystemTimes(
        idle_time: *mut FileTime,
        kernel_time: *mut FileTime,
        user_time: *mut FileTime,
    ) -> i32;
    fn GetSystemPowerStatus(status: *mut SystemPowerStatus) -> i32;
    fn GetDiskFreeSpaceExW(
        directory: *const u16,
        free_bytes_avail: *mut u64,
        total_bytes: *mut u64,
        total_free_bytes: *mut u64,
    ) -> i32;
}

/// Stateful sampler computing delta CPU percentage plus live RAM and uptime via `kernel32.dll`.
#[derive(Default)]
pub struct MetricsSampler {
    prev_idle: u64,
    prev_total: u64,
}

impl MetricsSampler {
    /// Samples current CPU %, RAM usage, and system uptime.
    pub fn sample(&mut self) -> SystemMetrics {
        let mut mem = MemoryStatusEx {
            length: std::mem::size_of::<MemoryStatusEx>() as u32,
            memory_load: 0,
            total_phys: 0,
            avail_phys: 0,
            total_page_file: 0,
            avail_page_file: 0,
            total_virtual: 0,
            avail_virtual: 0,
            avail_extended_virtual: 0,
        };
        // SAFETY: `mem` is a valid stack struct with `length` initialized to its exact byte size.
        let mem_ok = unsafe { GlobalMemoryStatusEx(&mut mem) } != 0;
        let total_gb = if mem_ok {
            mem.total_phys as f32 / (1024.0 * 1024.0 * 1024.0)
        } else {
            0.0
        };
        let used_gb = if mem_ok {
            mem.total_phys.saturating_sub(mem.avail_phys) as f32 / (1024.0 * 1024.0 * 1024.0)
        } else {
            0.0
        };
        let ram_pct = if mem_ok { mem.memory_load } else { 0 };

        let mut idle = FileTime::default();
        let mut kernel = FileTime::default();
        let mut user = FileTime::default();
        // SAFETY: All three output pointers reference valid stack `FileTime` values.
        let cpu_ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0;
        let cpu_percent = if cpu_ok {
            let idle_u = idle.as_u64();
            let total_u = kernel.as_u64().saturating_add(user.as_u64());
            let d_idle = idle_u.saturating_sub(self.prev_idle);
            let d_total = total_u.saturating_sub(self.prev_total);
            let pct = if self.prev_total > 0 && d_total > 0 {
                let busy = d_total.saturating_sub(d_idle);
                ((busy as f32 / d_total as f32) * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            };
            self.prev_idle = idle_u;
            self.prev_total = total_u;
            pct
        } else {
            0.0
        };

        // SAFETY: `GetTickCount64` takes no parameters and has no preconditions.
        let uptime_secs = unsafe { GetTickCount64() } / 1000;

        let mut pwr = SystemPowerStatus {
            ac_line_status: 255,
            battery_flag: 128,
            battery_life_percent: 255,
            system_status_flag: 0,
            battery_life_time: u32::MAX,
            battery_full_life_time: u32::MAX,
        };
        // SAFETY: `pwr` is a valid stack `SystemPowerStatus` output buffer.
        let pwr_ok = unsafe { GetSystemPowerStatus(&mut pwr) } != 0;
        let has_battery = pwr_ok && (pwr.battery_flag & 128) == 0 && pwr.battery_life_percent <= 100;
        let on_ac_power = pwr_ok && pwr.ac_line_status == 1;
        let battery_charging = pwr_ok && (pwr.battery_flag & 8) != 0;
        let battery_percent = if has_battery {
            pwr.battery_life_percent
        } else {
            255
        };

        let drive_w: [u16; 4] = [b'C' as u16, b':' as u16, b'\\' as u16, 0];
        let mut free_avail: u64 = 0;
        let mut disk_total: u64 = 0;
        let mut disk_free: u64 = 0;
        // SAFETY: `drive_w` is NUL-terminated UTF-16 and all three output pointers are valid.
        let disk_ok = unsafe {
            GetDiskFreeSpaceExW(
                drive_w.as_ptr(),
                &mut free_avail,
                &mut disk_total,
                &mut disk_free,
            )
        } != 0;
        let (disk_free_gb, disk_total_gb, disk_used_percent) = if disk_ok && disk_total > 0 {
            let total = disk_total as f32 / (1024.0 * 1024.0 * 1024.0);
            let free = free_avail as f32 / (1024.0 * 1024.0 * 1024.0);
            let used_pct =
                ((disk_total.saturating_sub(free_avail) as f64 / disk_total as f64) * 100.0)
                    .round()
                    .clamp(0.0, 100.0) as u32;
            (
                (free * 10.0).round() / 10.0,
                (total * 10.0).round() / 10.0,
                used_pct,
            )
        } else {
            (0.0, 0.0, 0)
        };

        SystemMetrics {
            cpu_percent,
            ram_used_gb: (used_gb * 10.0).round() / 10.0,
            ram_total_gb: (total_gb * 10.0).round() / 10.0,
            ram_percent: ram_pct,
            uptime_secs,
            battery_percent,
            on_ac_power,
            battery_charging,
            has_battery,
            disk_free_gb,
            disk_total_gb,
            disk_used_percent,
        }
    }
}

struct WidgetHwndHandle(HWND);

impl HasWindowHandle for WidgetHwndHandle {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = std::num::NonZeroIsize::new(self.0.0 as isize).ok_or(HandleError::Unavailable)?;
        let h = Win32WindowHandle::new(raw);
        // SAFETY: `self.0` stays alive for the lifetime of the overlay hosting the WebView.
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(h)) })
    }
}

/// On-demand transparent desktop glass widget overlay window.
pub struct WidgetOverlay {
    hwnd: HWND,
    hinstance: HINSTANCE,
    class_name_wide: Vec<u16>,
    _webview: WebView,
    click_through: bool,
    position: String,
    scale_percent: u32,
    layout: String,
}

impl WidgetOverlay {
    /// Creates and shows the frameless transparent widget overlay anchored on the primary monitor.
    pub fn open(
        settings: &WidgetSettings,
        previews: PreviewRegistry,
    ) -> Result<Self, String> {
        // SAFETY: Standard module handle query for registering the widget overlay window class.
        let hmodule = unsafe { GetModuleHandleW(None) }
            .map_err(|e| format!("GetModuleHandleW(widgets) failed: {e}"))?;
        let hinstance = HINSTANCE(hmodule.0);

        let class_id = NEXT_WIDGET_CLASS_ID.fetch_add(1, Ordering::Relaxed);
        let class_name_wide: Vec<u16> = format!("AuraWallWidgetOverlay_{class_id}\0")
            .encode_utf16()
            .collect();
        let title_wide: Vec<u16> = "AuraWall Widgets\0".encode_utf16().collect();

        let wc = WNDCLASSW {
            lpfnWndProc: Some(widget_wnd_proc),
            hInstance: hinstance,
            lpszClassName: PCWSTR::from_raw(class_name_wide.as_ptr()),
            ..Default::default()
        };
        // SAFETY: `wc` holds a valid window procedure and NUL-terminated UTF-16 class name.
        if unsafe { RegisterClassW(&wc) } == 0 {
            return Err("RegisterClassW(widgets) failed".to_string());
        }

        let (x, y, w, h) = compute_overlay_rect(
            &settings.position,
            settings.scale_percent,
            &settings.layout,
        );
        let mut ex_style = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED;
        if settings.click_through {
            ex_style |= WS_EX_TRANSPARENT;
        }

        // SAFETY: Creates a frameless non-activating tool window anchored on the desktop layer.
        let hwnd = unsafe {
            CreateWindowExW(
                ex_style,
                PCWSTR::from_raw(class_name_wide.as_ptr()),
                PCWSTR::from_raw(title_wide.as_ptr()),
                WS_POPUP,
                x,
                y,
                w,
                h,
                None,
                None,
                Some(hinstance),
                None,
            )
        }
        .map_err(|e| format!("CreateWindowExW(widgets) failed: {e}"))?;

        // SAFETY: Initialize layered window alpha to 255 (otherwise WS_EX_LAYERED defaults to 0 /
        // invisible) and extend DWM glass across the client area for crisp WebView2 transparency.
        let margins = WidgetDwmMargins {
            left: -1,
            right: -1,
            top: -1,
            bottom: -1,
        };
        unsafe {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
            let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
        }

        let data_dir = std::env::var_os("LOCALAPPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("AuraWall")
            .join("webview-widgets");
        let _ = std::fs::create_dir_all(&data_dir);
        let mut web_context = WebContext::new(Some(data_dir));

        let bounds = Rect {
            position: PhysicalPosition::new(0, 0).into(),
            size: PhysicalSize::new(w.max(1) as u32, h.max(1) as u32).into(),
        };

        let webview = WebViewBuilder::new_with_web_context(&mut web_context)
            .with_bounds(bounds)
            .with_transparent(true)
            .with_background_color((0, 0, 0, 0))
            .with_devtools(false)
            .with_default_context_menus(false)
            .with_browser_accelerator_keys(false)
            .with_theme(Theme::Dark)
            .with_https_scheme(true)
            .with_additional_browser_args(
                "--renderer-process-limit=1 --js-flags=--max-old-space-size=64,--optimize-for-size --disable-extensions --disable-sync",
            )
            .with_custom_protocol("frameui".to_string(), move |_id, req| {
                serve_ui_request(&previews, "en", &req)
            })
            .with_url("https://frameui.localhost/widgets.html")
            .build_as_child(&WidgetHwndHandle(hwnd))
            .map_err(|e| format!("WebView2 widgets build failed: {e}"))?;

        // SAFETY: Anchor the overlay at desktop bottom without stealing focus.
        unsafe {
            let _ = SetWindowPos(hwnd, Some(HWND_BOTTOM), x, y, w, h, SWP_NOACTIVATE);
            let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }

        Ok(Self {
            hwnd,
            hinstance,
            class_name_wide,
            _webview: webview,
            click_through: settings.click_through,
            position: settings.position.clone(),
            scale_percent: settings.scale_percent,
            layout: settings.layout.clone(),
        })
    }

    /// Returns whether the overlay needs to be recreated due to window-style changes.
    #[must_use]
    pub fn needs_recreate(&self, settings: &WidgetSettings) -> bool {
        self.click_through != settings.click_through
    }

    /// Updates position and size if the anchor or scale changed.
    pub fn reposition(&mut self, settings: &WidgetSettings) {
        if self.position == settings.position
            && self.scale_percent == settings.scale_percent
            && self.layout == settings.layout
        {
            return;
        }
        self.position = settings.position.clone();
        self.scale_percent = settings.scale_percent;
        self.layout = settings.layout.clone();
        let (x, y, w, h) = compute_overlay_rect(
            &settings.position,
            settings.scale_percent,
            &settings.layout,
        );
        // SAFETY: `self.hwnd` is exclusively owned by this live overlay instance.
        unsafe {
            let _ = SetWindowPos(self.hwnd, Some(HWND_BOTTOM), x, y, w, h, SWP_NOACTIVATE);
        }
        let _ = self._webview.set_bounds(Rect {
            position: PhysicalPosition::new(0, 0).into(),
            size: PhysicalSize::new(w.max(1) as u32, h.max(1) as u32).into(),
        });
    }

    /// Pushes updated widget settings and live system metrics to the overlay WebView.
    pub fn push_update(
        &self,
        settings: &WidgetSettings,
        metrics: &SystemMetrics,
        accent_hex: &str,
    ) {
        let cfg_json = serde_json::to_string(settings).unwrap_or_else(|_| "{}".to_string());
        let met_json = serde_json::to_string(metrics).unwrap_or_else(|_| "{}".to_string());
        let acc_json = serde_json::to_string(accent_hex).unwrap_or_else(|_| "\"#38bdf8\"".to_string());
        let script = format!(
            "window.__awUpdateWidgets && window.__awUpdateWidgets({cfg_json}, {met_json}, {acc_json});"
        );
        let _ = self._webview.evaluate_script(&script);
    }
}

impl Drop for WidgetOverlay {
    fn drop(&mut self) {
        // SAFETY: Hide, destroy window, and unregister class on exclusive drop.
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::ShowWindow(self.hwnd, SW_HIDE);
            let _ = DestroyWindow(self.hwnd);
            let _ = UnregisterClassW(
                PCWSTR::from_raw(self.class_name_wide.as_ptr()),
                Some(self.hinstance),
            );
        }
    }
}

fn compute_overlay_rect(position: &str, scale_percent: u32, layout: &str) -> (i32, i32, i32, i32) {
    let scale = (scale_percent.clamp(75, 140) as f32) / 100.0;
    let is_bento = layout == "bento";
    let base_w = if is_bento { 560.0 } else { 350.0 };
    let base_h = if is_bento { 700.0 } else { 760.0 };
    let margin = 24;
    let monitors = enumerate_monitors().unwrap_or_default();
    let mon = monitors
        .iter()
        .find(|m| m.is_primary)
        .or_else(|| monitors.first());
    let (left, top, mw, mh) = mon.map_or((0, 0, 1920, 1080), |m| {
        (
            m.bounds.left,
            m.bounds.top,
            m.bounds.width() as i32,
            m.bounds.height() as i32,
        )
    });
    let w = (base_w * scale).round().min((mw - 48) as f32) as i32;
    let h = (base_h * scale).round().min((mh - 88) as f32) as i32;
    let x = match position {
        "top-left" | "bottom-left" => left + margin,
        "center" => left + (mw - w) / 2,
        _ => left + mw - w - margin,
    };
    let y = match position {
        "bottom-left" | "bottom-right" => top + mh - h - margin - 48,
        "center" => top + (mh - h) / 2,
        _ => top + margin,
    };
    (x, y, w, h)
}

unsafe extern "system" fn widget_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: Standard Win32 default message forwarding for a passive overlay window.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
