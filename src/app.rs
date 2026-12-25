use std::time::{Duration, Instant};

use crate::desktop::Desktop;
use crate::explorer::Explorer;
use crate::fs_util;
use crate::theme::{Theme, ThemeMode};

pub struct UsbSystemApp {
    theme: Theme,
    drives: Vec<fs_util::Drive>,
    last_drive_check: Instant,
    last_theme_check: Instant,
    desktop: Desktop,
    explorer: Explorer,
}

impl UsbSystemApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        let theme = Theme::detect(ThemeMode::FollowSystem);
        theme.apply(&cc.egui_ctx);

        let drives = fs_util::list_usb_drives();
        let explorer = Explorer::new();
        let desktop = Desktop::new();
        Self {
            theme,
            drives,
            last_drive_check: Instant::now(),
            last_theme_check: Instant::now(),
            desktop,
            explorer,
        }
    }

    fn poll_drives(&mut self) {
        if self.last_drive_check.elapsed() < Duration::from_millis(800) {
            return;
        }
        self.last_drive_check = Instant::now();
        let fresh = fs_util::list_usb_drives();
        if fresh == self.drives {
            return;
        }
        let added: Vec<String> = fresh
            .iter()
            .filter(|d| !self.drives.contains(d))
            .map(|d| d.display_name())
            .collect();
        let removed: Vec<String> = self
            .drives
            .iter()
            .filter(|d| !fresh.contains(d))
            .map(|d| d.display_name())
            .collect();
        self.drives = fresh;
        if let Some(msg) = self.explorer.sync_drives(&self.drives) {
            self.explorer.status = msg;
        } else if !added.is_empty() {
            self.explorer.status = format!("已检测到 U 盘：{} · 只读浏览", added.join("、"));
        } else if !removed.is_empty() {
            self.explorer.status = format!("U 盘已拔出：{}", removed.join("、"));
        }
    }

    fn poll_theme(&mut self, ctx: &egui::Context) {
        if let Some(mode) = self.desktop.pending_theme_mode.take() {
            self.theme = Theme::detect(mode);
            self.theme.apply(ctx);
            return;
        }
        if self.theme.mode == ThemeMode::FollowSystem
            && self.last_theme_check.elapsed() >= Duration::from_secs(1)
        {
            self.last_theme_check = Instant::now();
            let fresh = Theme::detect(ThemeMode::FollowSystem);
            if fresh.dark != self.theme.dark {
                self.theme = fresh;
                self.theme.apply(ctx);
            }
        }
    }
}

impl eframe::App for UsbSystemApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_theme(ctx);
        self.poll_drives();
        self.explorer.poll_scan();

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(self.theme.surface()))
            .show(ctx, |ui| {
                let out = self
                    .desktop
                    .draw(ui, &self.theme, &self.drives, &mut self.explorer);
                if out.request_exit {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
    }
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    #[cfg(windows)]
    let candidates: &[&str] = &[
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyhbd.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
    ];
    #[cfg(not(windows))]
    let candidates: &[&str] = &[
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(
                "cjk".to_owned(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "cjk".to_owned());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push("cjk".to_owned());
            ctx.set_fonts(fonts);
            break;
        }
    }
}
