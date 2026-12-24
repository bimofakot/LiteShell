//! Stub non-Windows: hanya untuk `cargo check` di Linux. Tidak melakukan apa-apa.

pub mod appbar {
    #[derive(Debug, Clone, Copy)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }
    pub fn set_tool_window(_hwnd: isize) {}
    pub fn register_top(_hwnd: isize, _height: i32) -> Option<Rect> {
        None
    }
    pub fn unregister() {}
}

pub mod hotkey {
    pub fn spawn_quit_hotkey(_on_hotkey: fn()) {}
}

pub mod shell {
    pub fn open(_target: &str) -> bool {
        false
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
