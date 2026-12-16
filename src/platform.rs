#[cfg(windows)]
mod native {
    use super::*;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::{
        ptr::null_mut,
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc, Mutex,
        },
    };
    use windows_sys::Win32::{
        Foundation::*,
        Graphics::Dwm::DwmSetWindowAttribute,
        System::{Diagnostics::Debug::MessageBeep, Threading::CreateMutexW},
        UI::WindowsAndMessaging::*,
    };
    pub fn alert(s: &str) {
        unsafe {
            MessageBoxW(
                null_mut(),
                wide(s).as_ptr(),
                wide("MoveTime").as_ptr(),
                MB_ICONERROR,
            );
        }
    }
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }
    pub fn single() -> bool {
        // The OS releases this handle at process exit. Reuse the installer mutex.
        unsafe {
            let h = CreateMutexW(null_mut(), 0, wide("Local\\MoveTime-Desktop").as_ptr());
            !h.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
        }
    }
    pub struct Window {
        hwnd: HWND,
        alarm: Arc<Mutex<Option<(i64, Config)>>>,
        minimized: Arc<AtomicBool>,
        zoom: bool,
    }
    impl Window {
        pub fn new(cc: &eframe::CreationContext) -> Self {
            let RawWindowHandle::Win32(handle) = cc.window_handle().unwrap().as_raw() else {
                unreachable!()
            };
            let hwnd = handle.hwnd.get();
            let alarm = Arc::new(Mutex::new(None::<(i64, Config)>));
            let minimized = Arc::new(AtomicBool::new(false));
            let (timer, flag, ctx) = (alarm.clone(), minimized.clone(), cc.egui_ctx.clone());
            // A minimized viewport can stop receiving redraw callbacks.
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let mut timer = timer.lock().unwrap();
                if let Some((due, cfg)) = &*timer {
                    if now() >= *due && cfg.allowed(&local(now()).format("%H:%M").to_string()) {
                        *timer = None;
                        unsafe {
                            if IsIconic(hwnd as HWND) != 0 {
                                flag.store(true, Ordering::Release);
                                ShowWindowAsync(hwnd as HWND, SW_RESTORE);
                            }
                        }
                        ctx.request_repaint();
                    }
                }
            });
            let hwnd = hwnd as HWND;
            unsafe {
                let dark = 1i32;
                let color = 0x00201c1au32;
                DwmSetWindowAttribute(hwnd, 20, (&dark as *const i32).cast(), 4);
                DwmSetWindowAttribute(hwnd, 35, (&color as *const u32).cast(), 4);
            }
            Self {
                hwnd,
                alarm,
                minimized,
                zoom: false,
            }
        }
        pub fn arm(&self, state: &State, active: bool) {
            *self.alarm.lock().unwrap() = if !active && state.paused == 0 {
                Some((state.due, state.cfg.clone()))
            } else {
                None
            }
        }
        pub fn show(&mut self, c: &Config) {
            unsafe {
                let h = self.hwnd;
                if IsIconic(h) != 0 {
                    self.minimized.store(true, Ordering::Release);
                    ShowWindow(h, SW_RESTORE);
                }
                self.zoom = IsZoomed(h) != 0;
                if c.big {
                    ShowWindow(h, SW_MAXIMIZE);
                }
                SetWindowPos(h, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
                SetForegroundWindow(h);
                if c.sound {
                    MessageBeep(MB_ICONINFORMATION);
                }
            }
        }
        pub fn hide(&self) {
            unsafe {
                SetWindowPos(
                    self.hwnd,
                    HWND_NOTOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                if !self.zoom {
                    ShowWindow(self.hwnd, SW_RESTORE);
                }
                if self.minimized.swap(false, Ordering::AcqRel) {
                    ShowWindow(self.hwnd, SW_MINIMIZE);
                }
            }
        }
    }
}
use crate::model::*;
#[cfg(windows)]
pub use native::*;
#[cfg(not(windows))]
mod preview {
    use super::*;
    pub fn alert(s: &str) {
        eprintln!("{s}")
    }
    pub fn single() -> bool {
        true
    }
    pub struct Window;
    impl Window {
        pub fn new(_: &eframe::CreationContext) -> Self {
            Self
        }
        pub fn arm(&self, _: &State, _: bool) {}
        pub fn show(&mut self, _: &Config) {}
        pub fn hide(&self) {}
    }
}
#[cfg(not(windows))]
pub use preview::*;
