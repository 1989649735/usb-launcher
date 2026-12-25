//! Windows 11 Fluent 风格主题：遵循系统明暗设置，界面只使用语义色。

use egui::{Color32, CornerRadius, Rgba, Stroke, Style, Visuals};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    FollowSystem,
    Light,
    Dark,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub desktop_top: Color32,
    pub desktop_bottom: Color32,
    pub surface: Color32,
    pub chrome: Color32,
    pub flyout: Color32,
    pub ink: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub on_accent: Color32,
    pub dark: bool,
}

const LIGHT: Palette = Palette {
    desktop_top: hex(0x2f6fb5),
    desktop_bottom: hex(0x8ec1f0),
    surface: hex(0xffffff),
    chrome: hex(0xf3f3f3),
    flyout: hex(0xf9f9f9),
    ink: hex(0x1a1a1a),
    accent: hex(0x0067c0),
    accent_hover: hex(0x005a9e),
    on_accent: hex(0xffffff),
    dark: false,
};

const DARK: Palette = Palette {
    desktop_top: hex(0x0b1a2b),
    desktop_bottom: hex(0x162638),
    surface: hex(0x202020),
    chrome: hex(0x272727),
    flyout: hex(0x2b2b2b),
    ink: hex(0xf3f3f3),
    accent: hex(0x60cdff),
    accent_hover: hex(0x82d9ff),
    on_accent: hex(0x102435),
    dark: true,
};

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb(
        ((v >> 16) & 0xff) as u8,
        ((v >> 8) & 0xff) as u8,
        (v & 0xff) as u8,
    )
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub mode: ThemeMode,
    pub dark: bool,
    pub p: Palette,
}

impl Theme {
    pub fn detect(mode: ThemeMode) -> Self {
        let dark = match mode {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::FollowSystem => system_uses_dark(),
        };
        Self {
            mode,
            dark,
            p: if dark { DARK } else { LIGHT },
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut style = Style::default();
        style.visuals = Visuals {
            dark_mode: self.dark,
            panel_fill: self.p.surface,
            window_fill: self.p.surface,
            extreme_bg_color: self.p.chrome,
            code_bg_color: self.p.chrome,
            override_text_color: Some(self.text()),
            selection: egui::style::Selection {
                bg_fill: self.selected(),
                stroke: Stroke::new(0.0, Color32::TRANSPARENT),
            },
            widgets: egui::style::Widgets {
                noninteractive: widget_visual(
                    self.p.chrome,
                    self.text(),
                    self.border(),
                    CornerRadius::same(6),
                ),
                inactive: widget_visual(
                    self.p.surface,
                    self.text(),
                    self.border(),
                    CornerRadius::same(6),
                ),
                hovered: widget_visual(
                    self.hover(),
                    self.text(),
                    self.border_strong(),
                    CornerRadius::same(6),
                ),
                active: widget_visual(
                    self.selected(),
                    self.text(),
                    self.border_strong(),
                    CornerRadius::same(6),
                ),
                ..Default::default()
            },
            ..Default::default()
        };
        style.visuals.window_corner_radius = CornerRadius::same(8);
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.window_margin = egui::Margin::same(0);
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::proportional(13.0),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::proportional(13.0),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::proportional(11.0),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::proportional(18.0),
        );
        ctx.set_style(style);
    }

    /// 使用未预乘 alpha 生成语义色，避免半透明色被错误提亮。
    fn ink_alpha(&self, alpha: f32) -> Color32 {
        let c = Rgba::from(self.p.ink);
        Color32::from_rgba_unmultiplied(
            (c.r() * 255.0) as u8,
            (c.g() * 255.0) as u8,
            (c.b() * 255.0) as u8,
            (alpha.clamp(0.0, 1.0) * 255.0) as u8,
        )
    }

    pub fn text(&self) -> Color32 {
        self.p.ink
    }
    pub fn text_muted(&self) -> Color32 {
        self.ink_alpha(0.62)
    }
    pub fn text_subtle(&self) -> Color32 {
        self.ink_alpha(0.45)
    }
    pub fn border(&self) -> Color32 {
        self.ink_alpha(if self.dark { 0.10 } else { 0.09 })
    }
    pub fn border_strong(&self) -> Color32 {
        self.ink_alpha(if self.dark { 0.18 } else { 0.16 })
    }
    pub fn hover(&self) -> Color32 {
        self.ink_alpha(if self.dark { 0.08 } else { 0.05 })
    }
    pub fn selected(&self) -> Color32 {
        let c = Rgba::from(self.p.accent);
        Color32::from_rgba_unmultiplied(
            (c.r() * 255.0) as u8,
            (c.g() * 255.0) as u8,
            (c.b() * 255.0) as u8,
            if self.dark { 58 } else { 32 },
        )
    }
    pub fn accent_soft(&self) -> Color32 {
        let c = Rgba::from(self.p.accent);
        Color32::from_rgba_unmultiplied(
            (c.r() * 255.0) as u8,
            (c.g() * 255.0) as u8,
            (c.b() * 255.0) as u8,
            if self.dark { 42 } else { 22 },
        )
    }
    pub fn accent(&self) -> Color32 {
        self.p.accent
    }
    pub fn accent_hover(&self) -> Color32 {
        self.p.accent_hover
    }
    pub fn on_accent(&self) -> Color32 {
        self.p.on_accent
    }
    pub fn surface(&self) -> Color32 {
        self.p.surface
    }
    pub fn chrome(&self) -> Color32 {
        self.p.chrome
    }
    pub fn flyout(&self) -> Color32 {
        self.p.flyout
    }
    pub fn shadow(&self) -> Color32 {
        Color32::from_rgba_unmultiplied(0, 0, 0, if self.dark { 130 } else { 48 })
    }
}

fn widget_visual(
    bg_fill: Color32,
    text_color: Color32,
    stroke_color: Color32,
    radius: CornerRadius,
) -> egui::style::WidgetVisuals {
    egui::style::WidgetVisuals {
        bg_fill,
        weak_bg_fill: Color32::TRANSPARENT,
        bg_stroke: egui::Stroke::new(1.0, stroke_color),
        corner_radius: radius,
        fg_stroke: egui::Stroke::new(1.0, text_color),
        expansion: 0.0,
    }
}

#[cfg(windows)]
fn system_uses_dark() -> bool {
    use winreg::enums::*;
    use winreg::RegKey;
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|key| key.get_value::<u32, _>("AppsUseLightTheme"))
        .map(|v| v == 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn system_uses_dark() -> bool {
    std::env::var("GTK_THEME")
        .map(|v| v.to_lowercase().contains("dark"))
        .unwrap_or(false)
}
