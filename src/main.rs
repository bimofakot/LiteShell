//! Tahap 0: jendela uji Slint untuk mengukur RAM tiap renderer.

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = Hello::new()?;
    ui.on_quit_requested(|| {
        let _ = slint::quit_event_loop();
    });
    ui.run()
}
