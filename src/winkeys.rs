//! Shift is the peek key, so it gets pressed a lot. On Windows, pressing
//! Shift 5 times opens the Sticky Keys prompt, and holding right Shift for
//! 8 seconds opens the Filter Keys prompt; either one steals the window in
//! the middle of a run. This turns off those two shortcuts while the app
//! runs and puts them back when it closes: the method Microsoft documents
//! for games ("Disabling Shortcut Keys in Games").
//!
//! Only the shortcut is changed, and only when the feature itself is off:
//! someone who uses Sticky Keys or Filter Keys keeps them exactly as they
//! were. The change isn't saved to the user's profile, so even if the app
//! crashes the shortcuts come back at the next sign-in.

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::mem::size_of;
    use windows_sys::Win32::UI::Accessibility::{FILTERKEYS, SKF_HOTKEYACTIVE, SKF_STICKYKEYSON, STICKYKEYS};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, FKF_FILTERKEYSON, FKF_HOTKEYACTIVE, SPI_GETFILTERKEYS, SPI_GETSTICKYKEYS,
        SPI_SETFILTERKEYS, SPI_SETSTICKYKEYS,
    };

    pub struct Guard {
        sticky: Option<STICKYKEYS>,
        filter: Option<FILTERKEYS>,
    }

    fn get<T: Default>(action: u32, cb: impl FnOnce(&mut T)) -> Option<T> {
        let mut v = T::default();
        cb(&mut v);
        // SAFETY: `v` is a properly sized, initialised struct of the type the
        // action expects, with cbSize set by `cb`.
        let ok = unsafe { SystemParametersInfoW(action, size_of::<T>() as u32, &mut v as *mut T as *mut c_void, 0) };
        (ok != 0).then_some(v)
    }

    fn set<T>(action: u32, v: &mut T) {
        // SAFETY: as in `get`; flags 0 = don't write the user's profile.
        unsafe {
            SystemParametersInfoW(action, size_of::<T>() as u32, v as *mut T as *mut c_void, 0);
        }
    }

    impl Guard {
        pub fn new() -> Guard {
            let sticky = get::<STICKYKEYS>(SPI_GETSTICKYKEYS, |s| s.cbSize = size_of::<STICKYKEYS>() as u32);
            let filter = get::<FILTERKEYS>(SPI_GETFILTERKEYS, |f| f.cbSize = size_of::<FILTERKEYS>() as u32);
            let mut g = Guard { sticky: None, filter: None };
            if let Some(s) = sticky {
                if s.dwFlags & SKF_STICKYKEYSON == 0 && s.dwFlags & SKF_HOTKEYACTIVE != 0 {
                    let mut off = s;
                    off.dwFlags &= !SKF_HOTKEYACTIVE;
                    set(SPI_SETSTICKYKEYS, &mut off);
                    g.sticky = Some(s);
                }
            }
            if let Some(f) = filter {
                if f.dwFlags & FKF_FILTERKEYSON == 0 && f.dwFlags & FKF_HOTKEYACTIVE != 0 {
                    let mut off = f;
                    off.dwFlags &= !FKF_HOTKEYACTIVE;
                    set(SPI_SETFILTERKEYS, &mut off);
                    g.filter = Some(f);
                }
            }
            g
        }
    }

    impl Drop for Guard {
        fn drop(&mut self) {
            // Put back only the shortcut bit, on top of the current settings:
            // anything changed while the app ran (say, Sticky Keys turned on
            // in Settings) must not be undone by restoring the old snapshot.
            if let Some(s) = self.sticky.take() {
                let mut now = get::<STICKYKEYS>(SPI_GETSTICKYKEYS, |c| c.cbSize = size_of::<STICKYKEYS>() as u32).unwrap_or(s);
                now.dwFlags |= SKF_HOTKEYACTIVE;
                set(SPI_SETSTICKYKEYS, &mut now);
            }
            if let Some(f) = self.filter.take() {
                let mut now = get::<FILTERKEYS>(SPI_GETFILTERKEYS, |c| c.cbSize = size_of::<FILTERKEYS>() as u32).unwrap_or(f);
                now.dwFlags |= FKF_HOTKEYACTIVE;
                set(SPI_SETFILTERKEYS, &mut now);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub struct Guard;
    impl Guard {
        pub fn new() -> Guard {
            Guard
        }
    }
}

pub use imp::Guard;
