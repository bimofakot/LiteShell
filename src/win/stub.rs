//! Stub non-Windows: hanya untuk `cargo check` di Linux. Tidak melakukan apa-apa.

pub mod appbar {
    #[derive(Debug, Clone, Copy)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }
    pub fn register_top(_hwnd: isize, _height: i32) -> Option<Rect> {
        None
    }
    pub fn unregister() {}
}

pub mod window {
    pub fn set_tool_window(_hwnd: isize, _no_activate: bool) {}
    pub fn screen_size() -> (i32, i32) {
        (1920, 1080)
    }
    pub fn is_foreground(_hwnd: isize) -> bool {
        false
    }
    pub fn bring_to_front(_hwnd: isize) {}
}

pub mod hotkey {
    #[allow(dead_code)]
    #[derive(Debug, Clone, Copy)]
    pub enum Action {
        Quit,
        ToggleLauncher,
    }
    pub fn spawn(_on_action: impl Fn(Action) + Send + 'static) {}
}

pub mod shell {
    pub fn open(_target: &str) -> bool {
        false
    }
    pub fn spawn_self_hidden(_arg: &str) -> Option<std::process::Child> {
        None
    }
    pub fn run_hidden(_program: &str, _args: &[&str]) -> Option<(bool, String)> {
        None
    }
}

pub mod power {
    pub fn lock() {}
    pub fn sleep() {}
    pub fn restart() {}
    pub fn shut_down() {}
}

pub mod shortcuts {
    pub fn scan_apps() -> Vec<crate::appcache::AppRaw> {
        Vec::new()
    }
    pub fn pin_icons(_pins: &[crate::config::Pin]) -> Vec<crate::appcache::AppRaw> {
        Vec::new()
    }
}

pub mod sysinfo {
    pub struct CpuSampler;
    impl CpuSampler {
        pub fn new() -> Self {
            CpuSampler
        }
        pub fn sample(&mut self) -> Option<f32> {
            None
        }
    }
    pub fn ram_gb() -> Option<(f64, f64)> {
        None
    }
    pub fn local_clock() -> Clock {
        Clock::default()
    }
    pub fn user_name() -> String {
        String::new()
    }
    #[derive(Default, Clone, Copy)]
    pub struct Clock {
        pub day_of_week: u16,
        pub day: u16,
        pub month: u16,
        pub hour: u16,
        pub minute: u16,
    }
}

#[allow(dead_code)]
pub mod windows_watch {
    #[derive(Debug, Clone)]
    pub struct AppWindow {
        pub hwnd: isize,
        pub title: String,
        pub exe: String,
    }
    pub fn list_windows() -> Vec<AppWindow> {
        Vec::new()
    }
    pub fn foreground() -> isize {
        0
    }
    pub fn activate(_hwnd: isize) {}
    pub fn start(_on_event: impl Fn() + 'static) -> usize {
        0
    }
    pub fn stop() {}
    pub fn run_diagnostic(_seconds: u64) {}
}
