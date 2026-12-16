#[cfg(all(windows, not(test)))]
mod native {
    use super::*;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ptr::null_mut;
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
        minimized: bool,
        zoom: bool,
        in_tray: bool,
    }
    impl Window {
        pub fn new(cc: &winit::window::Window) -> Self {
            let RawWindowHandle::Win32(handle) = cc.window_handle().unwrap().as_raw() else {
                unreachable!()
            };
            let hwnd = handle.hwnd.get();
            let hwnd = hwnd as HWND;
            unsafe {
                let dark = 1i32;
                let color = 0x00201c1au32;
                DwmSetWindowAttribute(hwnd, 20, (&dark as *const i32).cast(), 4);
                DwmSetWindowAttribute(hwnd, 35, (&color as *const u32).cast(), 4);
            }
            Self {
                hwnd,
                minimized: false,
                zoom: false,
                in_tray: false,
            }
        }
        pub fn hide_to_tray(&mut self) {
            self.in_tray = true;
            unsafe { ShowWindow(self.hwnd, SW_HIDE) };
        }
        pub fn open_from_tray(&mut self) {
            self.in_tray = false;
            self.minimized = false;
            unsafe {
                let command = if IsIconic(self.hwnd) != 0 {
                    SW_RESTORE
                } else {
                    SW_SHOW
                };
                ShowWindow(self.hwnd, command);
                SetForegroundWindow(self.hwnd);
            }
        }
        pub fn show(&mut self, c: &Config) {
            unsafe {
                let h = self.hwnd;
                if IsIconic(h) != 0 {
                    self.minimized = true;
                    ShowWindow(h, SW_RESTORE);
                }
                self.zoom = IsZoomed(h) != 0;
                if c.big {
                    ShowWindow(h, SW_MAXIMIZE);
                } else if self.in_tray {
                    ShowWindow(h, SW_SHOW);
                }
                SetWindowPos(h, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
                SetForegroundWindow(h);
                if c.sound {
                    MessageBeep(MB_ICONINFORMATION);
                }
            }
        }
        pub fn hide(&mut self) {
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
                let was_minimized = std::mem::take(&mut self.minimized);
                if self.in_tray {
                    ShowWindow(self.hwnd, SW_HIDE);
                } else if was_minimized {
                    ShowWindow(self.hwnd, SW_MINIMIZE);
                }
            }
        }
    }
}
use crate::model::*;
#[cfg(all(windows, not(test)))]
pub use native::*;
#[cfg(any(not(windows), test))]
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
        pub fn new(_: &winit::window::Window) -> Self {
            Self
        }

        pub fn show(&mut self, _: &Config) {}
        pub fn hide(&mut self) {}
    }
}
#[cfg(any(not(windows), test))]
pub use preview::*;
