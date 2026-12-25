//! 类 Windows 磁贴桌面：分组应用磁贴，单击启动；无任务栏、无开始菜单。

use egui::{pos2, vec2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke};

use crate::explorer::Explorer;
use crate::fs_util::{self, Drive};
use crate::icons::{self, UiIcon};
use crate::theme::{Theme, ThemeMode};

const TITLEBAR_H: f32 = 34.0;
const CLOSE_HOVER: Color32 = Color32::from_rgb(0xc4, 0x2b, 0x1c);
const MARGIN_X: f32 = 48.0;
const MARGIN_Y: f32 = 32.0;
const GAP: f32 = 12.0;
const UNIT: f32 = 112.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WindowKind {
    Explorer,
    Settings,
}

impl WindowKind {
    fn title(self) -> &'static str {
        match self {
            WindowKind::Explorer => "此电脑",
            WindowKind::Settings => "设置",
        }
    }
    fn icon(self) -> UiIcon {
        match self {
            WindowKind::Explorer => UiIcon::Drive,
            WindowKind::Settings => UiIcon::Settings,
        }
    }
}

#[derive(Clone, Copy)]
pub struct DesktopWindow {
    pub kind: WindowKind,
    pub rect: Rect,
    pub restore_rect: Rect,
    pub maximized: bool,
}

pub struct DesktopOutput {
    pub request_exit: bool,
    pub theme_mode_changed: Option<ThemeMode>,
}

/// 桌面应用分组；PortableApp 为后续「U 盘便携应用磁贴」预留入口。
#[derive(Clone, Debug)]
pub enum TileAction {
    None,
    OpenThisPc,
    OpenDrive(String),
    OpenSettings,
    ToggleTheme,
    Rescan,
    Exit,
    #[allow(dead_code)]
    PortableApp(std::path::PathBuf),
}

struct Tile {
    label: String,
    sub: String,
    icon: UiIcon,
    span: usize,
    accent: bool,
    action: TileAction,
}

pub struct Desktop {
    pub windows: Vec<DesktopWindow>,
    pub order: Vec<WindowKind>,
    pub theme_mode: ThemeMode,
    pub pending_theme_mode: Option<ThemeMode>,
}

impl Desktop {
    pub fn new() -> Self {
        Self {
            windows: Vec::new(),
            order: Vec::new(),
            theme_mode: ThemeMode::FollowSystem,
            pending_theme_mode: None,
        }
    }

    fn find(&self, kind: WindowKind) -> Option<&DesktopWindow> {
        self.windows.iter().find(|w| w.kind == kind)
    }

    fn find_mut(&mut self, kind: WindowKind) -> Option<&mut DesktopWindow> {
        self.windows.iter_mut().find(|w| w.kind == kind)
    }

    fn bring_to_front(&mut self, kind: WindowKind) {
        self.order.retain(|k| *k != kind);
        self.order.push(kind);
    }

    pub fn open_window(&mut self, kind: WindowKind, desk: Rect) {
        if let Some(w) = self.find_mut(kind) {
            if w.maximized {
                w.maximized = false;
                w.rect = w.restore_rect;
            }
        } else {
            let w = 1040.0_f32.min((desk.width() - 96.0).max(680.0));
            let h = 620.0_f32.min((desk.height() - 96.0).max(420.0));
            let rect = Rect::from_min_size(
                pos2(
                    desk.min.x + ((desk.width() - w) / 2.0).max(24.0),
                    desk.min.y + ((desk.height() - h) / 2.0).max(24.0),
                ),
                vec2(w, h),
            );
            self.windows.push(DesktopWindow {
                kind,
                rect,
                restore_rect: rect,
                maximized: false,
            });
        }
        self.bring_to_front(kind);
    }

    fn close_window(&mut self, kind: WindowKind) {
        self.windows.retain(|w| w.kind != kind);
        self.order.retain(|k| *k != kind);
    }

    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        t: &Theme,
        drives: &[Drive],
        explorer: &mut Explorer,
    ) -> DesktopOutput {
        let mut output = DesktopOutput {
            request_exit: false,
            theme_mode_changed: None,
        };
        let desk = ui.available_rect_before_wrap();

        self.draw_wallpaper(ui, t, desk);
        let action = self.draw_tile_groups(ui, t, desk, drives);
        match action {
            TileAction::None | TileAction::PortableApp(_) => {}
            TileAction::OpenThisPc => self.open_window(WindowKind::Explorer, desk),
            TileAction::OpenSettings => self.open_window(WindowKind::Settings, desk),
            TileAction::OpenDrive(letter) => {
                if let Some(drive) = drives.iter().find(|d| d.letter() == letter) {
                    explorer.navigate(crate::explorer::Location::Folder(drive.path.clone()));
                    self.open_window(WindowKind::Explorer, desk);
                }
            }
            TileAction::ToggleTheme => {
                let next = if t.dark { ThemeMode::Light } else { ThemeMode::Dark };
                self.theme_mode = next;
                self.pending_theme_mode = Some(next);
            }
            TileAction::Rescan => {
                explorer.status = "已重新检测可移动存储".to_string();
            }
            TileAction::Exit => output.request_exit = true,
        }

        let order = self.order.clone();
        for kind in order {
            let Some(win) = self.find(kind).copied() else { continue };
            let mut rect = if win.maximized {
                desk.shrink(4.0)
            } else {
                clamp_window(win.rect, desk)
            };
            let mut maximize_toggle = false;
            let mut close = false;
            let mut bring_front = false;

            ui.painter()
                .rect_filled(rect.expand(8.0), CornerRadius::same(12), t.shadow());
            ui.painter()
                .rect_filled(rect, CornerRadius::same(8), t.surface());
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(8),
                Stroke::new(1.0, t.border_strong()),
                egui::StrokeKind::Inside,
            );

            let title_rect = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + TITLEBAR_H));
            ui.painter().rect_filled(
                Rect::from_min_max(
                    pos2(rect.min.x + 1.0, rect.min.y + 1.0),
                    pos2(rect.max.x - 1.0, title_rect.max.y),
                ),
                CornerRadius::same(8),
                t.chrome(),
            );
            ui.painter().line_segment(
                [pos2(rect.min.x, title_rect.max.y), pos2(rect.max.x, title_rect.max.y)],
                Stroke::new(1.0, t.border()),
            );
            icons::draw_ui_icon(
                ui.painter(),
                title_rect.min + vec2(12.0, 9.0),
                16.0,
                kind.icon(),
                t.accent(),
            );
            ui.painter().text(
                title_rect.min + vec2(36.0, TITLEBAR_H / 2.0),
                egui::Align2::LEFT_CENTER,
                kind.title(),
                FontId::proportional(12.5),
                t.text(),
            );

            let btn_w = 44.0;
            let close_rect = Rect::from_min_max(
                pos2(rect.max.x - btn_w, title_rect.min.y + 1.0),
                pos2(rect.max.x - 1.0, title_rect.max.y),
            );
            let max_rect = Rect::from_min_max(
                pos2(close_rect.min.x - btn_w + 2.0, title_rect.min.y + 1.0),
                pos2(close_rect.min.x + 2.0, title_rect.max.y),
            );
            let drag_rect = Rect::from_min_max(title_rect.min, pos2(max_rect.min.x, title_rect.max.y));
            let drag_resp = ui.allocate_rect(drag_rect, Sense::click_and_drag());
            if drag_resp.clicked() {
                bring_front = true;
            }
            if drag_resp.dragged() && !win.maximized {
                rect = rect.translate(drag_resp.drag_delta());
            }
            if win_button(
                ui,
                max_rect,
                if win.maximized { UiIcon::Restore } else { UiIcon::Maximize },
                t,
                false,
            )
            .clicked()
            {
                maximize_toggle = true;
            }
            if win_button(ui, close_rect, UiIcon::Close, t, true).clicked() {
                close = true;
            }
            if !win.maximized {
                let grip = Rect::from_min_size(rect.max - vec2(18.0, 18.0), vec2(18.0, 18.0));
                let grip_resp = ui.allocate_rect(grip, Sense::drag());
                if grip_resp.dragged() {
                    let d = grip_resp.drag_delta();
                    rect.max.x = (rect.max.x + d.x).min(desk.max.x - 4.0).max(rect.min.x + 460.0);
                    rect.max.y = (rect.max.y + d.y).min(desk.max.y - 4.0).max(rect.min.y + 320.0);
                }
            }

            let content_rect = Rect::from_min_max(
                pos2(rect.min.x + 1.0, title_rect.max.y),
                pos2(rect.max.x - 1.0, rect.max.y - 1.0),
            );
            ui.allocate_ui_at_rect(content_rect, |ui| match kind {
                WindowKind::Explorer => explorer.draw(ui, t, drives),
                WindowKind::Settings => {
                    output.theme_mode_changed = self.draw_settings(ui, t);
                }
            });

            if let Some(w) = self.find_mut(kind) {
                w.rect = rect;
                if maximize_toggle {
                    if w.maximized {
                        w.maximized = false;
                        w.rect = w.restore_rect;
                    } else {
                        w.restore_rect = rect;
                        w.maximized = true;
                    }
                }
                if close {
                    self.close_window(kind);
                } else if bring_front {
                    self.bring_to_front(kind);
                }
            }
        }
        output
    }

    fn draw_wallpaper(&self, ui: &mut egui::Ui, t: &Theme, desk: Rect) {
        let p = ui.painter();
        let steps = 24;
        let h = desk.height() / steps as f32;
        for i in 0..steps {
            let f = i as f32 / (steps - 1) as f32;
            let col = lerp_color(t.p.desktop_top, t.p.desktop_bottom, f);
            p.rect_filled(
                Rect::from_min_size(pos2(desk.min.x, desk.min.y + i as f32 * h), vec2(desk.width(), h + 1.0)),
                CornerRadius::ZERO,
                col,
            );
        }
        let bloom = Color32::from_rgba_unmultiplied(
            if t.dark { 60 } else { 255 },
            if t.dark { 160 } else { 255 },
            255,
            if t.dark { 26 } else { 52 },
        );
        p.circle_filled(
            pos2(desk.max.x - desk.width() * 0.16, desk.max.y - desk.height() * 0.08),
            desk.height() * 0.62,
            bloom,
        );
    }

    fn draw_tile_groups(
        &self,
        ui: &mut egui::Ui,
        t: &Theme,
        desk: Rect,
        drives: &[Drive],
    ) -> TileAction {
        let mut action = TileAction::None;
        let step = UNIT + GAP;
        let cols = ((desk.width() - MARGIN_X * 2.0 + GAP) / step)
            .floor()
            .max(1.0) as usize;

        let groups: Vec<(&str, Vec<Tile>)> = vec![
            (
                "系统应用",
                vec![
                    Tile {
                        label: "此电脑".into(),
                        sub: "查看 U 盘与文件".into(),
                        icon: UiIcon::Drive,
                        span: 2,
                        accent: true,
                        action: TileAction::OpenThisPc,
                    },
                    Tile {
                        label: "设置".into(),
                        sub: "外观与关于".into(),
                        icon: UiIcon::Settings,
                        span: 1,
                        accent: false,
                        action: TileAction::OpenSettings,
                    },
                    Tile {
                        label: "外观".into(),
                        sub: if t.dark { "深色 → 浅色".into() } else { "浅色 → 深色".into() },
                        icon: UiIcon::Theme,
                        span: 1,
                        accent: false,
                        action: TileAction::ToggleTheme,
                    },
                    Tile {
                        label: "退出".into(),
                        sub: "关闭桌面系统".into(),
                        icon: UiIcon::Power,
                        span: 1,
                        accent: false,
                        action: TileAction::Exit,
                    },
                ],
            ),
            (
                "可移动存储",
                if drives.is_empty() {
                    vec![Tile {
                        label: "没有 U 盘".into(),
                        sub: "请插入 U 盘，将自动识别 · 单击重新检测".into(),
                        icon: UiIcon::Usb,
                        span: 2,
                        accent: false,
                        action: TileAction::Rescan,
                    }]
                } else {
                    drives
                        .iter()
                        .map(|d| {
                            let sub = match (d.capacity, d.free) {
                                (Some(cap), Some(free)) => format!(
                                    "{} 已用 / 共 {} · 单击打开",
                                    fs_util::format_size(cap.saturating_sub(free)),
                                    fs_util::format_size(cap)
                                ),
                                _ => "单击打开".into(),
                            };
                            Tile {
                                label: d.display_name(),
                                sub,
                                icon: UiIcon::Usb,
                                span: 2,
                                accent: true,
                                action: TileAction::OpenDrive(d.letter()),
                            }
                        })
                        .collect()
                },
            ),
        ];

        let mut y = desk.min.y + MARGIN_Y;
        for (group_name, tiles) in groups {
            let title_pos = pos2(desk.min.x + MARGIN_X + 2.0, y + 10.0);
            let shadow = Color32::from_rgba_unmultiplied(0, 0, 0, 130);
            ui.painter().text(
                title_pos + vec2(1.0, 1.0),
                egui::Align2::LEFT_CENTER,
                group_name,
                FontId::proportional(14.0),
                shadow,
            );
            ui.painter().text(
                title_pos,
                egui::Align2::LEFT_CENTER,
                group_name,
                FontId::proportional(14.0),
                Color32::WHITE,
            );
            y += 30.0;

            let mut col = 0usize;
            let mut row_top = y;
            let mut row_h = 0.0f32;
            for tile in &tiles {
                let span = tile.span.min(cols).max(1);
                if col + span > cols {
                    y = row_top + row_h + GAP;
                    col = 0;
                    row_top = y;
                    row_h = 0.0;
                }
                let w = span as f32 * UNIT + (span - 1) as f32 * GAP;
                let h = UNIT;
                let rect = Rect::from_min_size(
                    pos2(desk.min.x + MARGIN_X + col as f32 * step, row_top),
                    vec2(w, h),
                );
                let resp = ui.allocate_rect(rect, Sense::click());
                draw_tile(ui, t, rect, tile, resp.hovered());
                if resp.clicked() {
                    action = tile.action.clone();
                }
                col += span;
                row_h = row_h.max(h);
            }
            y = row_top + row_h + 34.0;
        }
        action
    }

    fn draw_settings(&mut self, ui: &mut egui::Ui, t: &Theme) -> Option<ThemeMode> {
        let mut changed = None;
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            ui.label(RichText::new("设置").font(FontId::proportional(18.0)).strong().color(t.text()));
        });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            ui.label(RichText::new("个性化 · 外观").font(FontId::proportional(12.0)).strong().color(t.text_muted()));
        });
        ui.add_space(8.0);
        let modes = [
            (ThemeMode::FollowSystem, "跟随系统"),
            (ThemeMode::Light, "浅色"),
            (ThemeMode::Dark, "深色"),
        ];
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            for (mode, label) in modes {
                let active = self.theme_mode == mode;
                let btn = egui::Button::new(
                    RichText::new(label)
                        .font(FontId::proportional(12.0))
                        .color(if active { t.on_accent() } else { t.text() }),
                )
                .fill(if active { t.accent() } else { t.chrome() })
                .stroke(Stroke::new(1.0, if active { t.accent() } else { t.border() }))
                .corner_radius(CornerRadius::same(6));
                if ui.add(btn).clicked() {
                    self.theme_mode = mode;
                    changed = Some(mode);
                }
            }
        });
        ui.add_space(22.0);
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            ui.label(RichText::new("关于").font(FontId::proportional(12.0)).strong().color(t.text_muted()));
        });
        ui.add_space(8.0);
        for line in [
            "U 盘场景桌面系统 · MVP 0.1.0",
            "仅显示可移动存储，自动检测 U 盘插拔",
            "文件浏览为只读模式，不会向 U 盘写入数据",
            "桌面磁贴单击启动，后续支持便携应用磁贴",
        ] {
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                ui.label(RichText::new(line).font(FontId::proportional(12.0)).color(t.text_muted()));
            });
        }
        changed
    }
}

fn draw_tile(ui: &mut egui::Ui, t: &Theme, rect: Rect, tile: &Tile, hovered: bool) {
    let white = Color32::WHITE;
    let shadow = Color32::from_rgba_unmultiplied(0, 0, 0, 120);
    let base = if tile.accent {
        if hovered { t.accent_hover() } else { t.accent() }
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, if t.dark { 34 } else { 56 })
    };
    let fill = if hovered && !tile.accent {
        Color32::from_rgba_unmultiplied(255, 255, 255, if t.dark { 56 } else { 78 })
    } else {
        base
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, if hovered { 190 } else { 60 }),
        ),
        egui::StrokeKind::Inside,
    );

    let icon_sz = if tile.span >= 2 { 34.0 } else { 26.0 };
    let icon_pos = rect.min + vec2(16.0, 14.0);
    icons::draw_ui_icon(ui.painter(), icon_pos + vec2(1.0, 1.0), icon_sz, tile.icon, shadow);
    icons::draw_ui_icon(ui.painter(), icon_pos, icon_sz, tile.icon, white);

    let label_y = rect.min.y + if tile.span >= 2 { 68.0 } else { 56.0 };
    let label = wrap_label(&tile.label, if tile.span >= 2 { 18 } else { 10 });
    for (i, line) in label.iter().enumerate() {
        let pos = pos2(rect.min.x + 16.0, label_y + i as f32 * 16.0);
        ui.painter().text(pos + vec2(1.0, 1.0), egui::Align2::LEFT_CENTER, line, FontId::proportional(14.0), shadow);
        ui.painter().text(pos, egui::Align2::LEFT_CENTER, line, FontId::proportional(14.0), white);
    }
    let sub_lines = wrap_label(&tile.sub, if tile.span >= 2 { 28 } else { 14 });
    for (i, line) in sub_lines.iter().take(2).enumerate() {
        let pos = pos2(rect.min.x + 16.0, rect.max.y - 30.0 + i as f32 * 13.0);
        ui.painter().text(
            pos,
            egui::Align2::LEFT_CENTER,
            line,
            FontId::proportional(10.5),
            Color32::from_rgba_unmultiplied(255, 255, 255, 215),
        );
    }
    if tile.accent && tile.span >= 2 {
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(rect.min.x + 16.0, rect.max.y - 8.0), vec2(rect.width() - 32.0, 3.0)),
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(255, 255, 255, 160),
        );
    }
}

fn clamp_window(r: Rect, desk: Rect) -> Rect {
    let size = vec2(
        r.width().clamp(520.0, desk.width() - 24.0),
        r.height().clamp(340.0, desk.height() - 24.0),
    );
    let min = pos2(
        r.min.x.clamp(desk.min.x + 4.0, desk.max.x - size.x - 4.0),
        r.min.y.clamp(desk.min.y + 4.0, desk.max.y - size.y - 4.0),
    );
    Rect::from_min_size(min, size)
}

fn win_button(ui: &mut egui::Ui, rect: Rect, icon: UiIcon, t: &Theme, is_close: bool) -> egui::Response {
    let resp = ui.allocate_rect(rect, Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::ZERO,
            if is_close { CLOSE_HOVER } else { t.hover() },
        );
    }
    icons::draw_ui_icon(
        ui.painter(),
        rect.center() - vec2(6.0, 6.0),
        12.0,
        icon,
        if resp.hovered() && is_close { Color32::WHITE } else { t.text() },
    );
    resp
}

fn lerp_color(a: Color32, b: Color32, f: f32) -> Color32 {
    let ar = (a.r() as f32 * (1.0 - f) + b.r() as f32 * f) as u8;
    let ag = (a.g() as f32 * (1.0 - f) + b.g() as f32 * f) as u8;
    let ab = (a.b() as f32 * (1.0 - f) + b.b() as f32 * f) as u8;
    Color32::from_rgb(ar, ag, ab)
}

fn wrap_label(s: &str, max_chars: usize) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        return vec![s.to_string()];
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in chars {
        if cur.chars().count() >= max_chars {
            out.push(cur);
            cur = String::new();
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out.truncate(2);
    out
}
