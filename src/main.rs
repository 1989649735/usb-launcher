#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod desktop;
mod explorer;
mod fs_util;
mod icons;
mod theme;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 600.0])
            .with_maximized(true)
            .with_title("U 盘桌面系统"),
        ..Default::default()
    };
    eframe::run_native(
        "U 盘桌面系统",
        options,
        Box::new(|cc| Ok(Box::new(app::UsbSystemApp::new(cc)))),
    )
}
