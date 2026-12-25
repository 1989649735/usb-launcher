//! 界面线性图标（16x16 网格）与 Windows 真实 Shell 文件图标提取。

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, vec2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UiIcon {
    Start,
    Search,
    Home,
    Desktop,
    Drive,
    Usb,
    Folder,
    Settings,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ChevronRight,
    Refresh,
    Minimize,
    Maximize,
    Restore,
    Close,
    Power,
    Theme,
    Info,
    App,
}

/// 按 16x16 网格绘制单色线性图标。
pub fn draw_ui_icon(painter: &Painter, origin: Pos2, size: f32, icon: UiIcon, color: Color32) {
    let s = size / 16.0;
    let p = |x: f32, y: f32| Pos2::new(origin.x + x * s, origin.y + y * s);
    let stroke = Stroke::new(1.35 * s, color);
    let line = |pts: &[(f32, f32)]| Shape::line(pts.iter().map(|&(x, y)| p(x, y)).collect(), stroke);
    let rect = |a: (f32, f32), b: (f32, f32), r: f32| {
        Shape::rect_stroke(
            Rect::from_min_max(p(a.0, a.1), p(b.0, b.1)),
            CornerRadius::same((r * s) as u8),
            stroke,
            egui::StrokeKind::Inside,
        )
    };
    match icon {
        UiIcon::Start => {
            let cells = [(2.0, 2.0), (8.7, 2.0), (2.0, 8.7), (8.7, 8.7)];
            for (x, y) in cells {
                painter.add(Shape::rect_filled(
                    Rect::from_min_max(p(x, y), p(x + 5.3, y + 5.3)),
                    CornerRadius::same((0.9 * s) as u8),
                    color,
                ));
            }
        }
        UiIcon::Search => {
            painter.add(Shape::circle_stroke(p(6.8, 6.8), 4.3 * s, stroke));
            painter.add(line(&[(10.0, 10.0), (13.5, 13.5)]));
        }
        UiIcon::Home => {
            painter.add(line(&[(2.5, 7.5), (8.0, 2.5), (13.5, 7.5)]));
            painter.add(line(&[(4.0, 6.5), (4.0, 13.5), (12.0, 13.5), (12.0, 6.5)]));
            painter.add(line(&[(6.5, 13.5), (6.5, 9.5), (9.5, 9.5), (9.5, 13.5)]));
        }
        UiIcon::Desktop => {
            painter.add(rect((1.5, 2.5), (14.5, 11.5), 1.2));
            painter.add(line(&[(8.0, 11.5), (8.0, 13.5), (5.0, 13.5)]));
            painter.add(line(&[(10.0, 13.5), (11.5, 13.5)]));
        }
        UiIcon::Drive => {
            painter.add(rect((1.5, 4.5), (14.5, 11.5), 1.2));
            painter.add(line(&[(11.0, 8.0), (12.5, 8.0)]));
        }
        UiIcon::Usb => {
            painter.add(rect((5.0, 4.0), (11.0, 12.5), 1.0));
            painter.add(line(&[(8.0, 1.5), (8.0, 4.0)]));
            painter.add(line(&[(8.0, 12.5), (8.0, 14.5)]));
            painter.add(line(&[(3.0, 8.0), (5.0, 8.0)]));
            painter.add(line(&[(11.0, 8.0), (13.0, 8.0), (13.0, 10.5)]));
        }
        UiIcon::Folder => {
            painter.add(line(&[(1.8, 4.0), (6.0, 4.0), (7.4, 5.6), (14.2, 5.6)]));
            painter.add(line(&[(1.8, 4.0), (1.8, 12.8), (14.2, 12.8), (14.2, 5.6)]));
        }
        UiIcon::Settings => {
            painter.add(Shape::circle_stroke(p(8.0, 8.0), 2.2 * s, stroke));
            painter.add(Shape::circle_stroke(p(8.0, 8.0), 5.4 * s, stroke));
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let x1 = 8.0 + 5.8 * a.cos();
                let y1 = 8.0 + 5.8 * a.sin();
                let x2 = 8.0 + 7.3 * a.cos();
                let y2 = 8.0 + 7.3 * a.sin();
                painter.add(line(&[(x1, y1), (x2, y2)]));
            }
        }
        UiIcon::ArrowLeft => {
            painter.add(line(&[(13.0, 8.0), (3.0, 8.0)]));
            painter.add(line(&[(7.5, 3.5), (3.0, 8.0), (7.5, 12.5)]));
        }
        UiIcon::ArrowRight => {
            painter.add(line(&[(3.0, 8.0), (13.0, 8.0)]));
            painter.add(line(&[(8.5, 3.5), (13.0, 8.0), (8.5, 12.5)]));
        }
        UiIcon::ArrowUp => {
            painter.add(line(&[(8.0, 13.0), (8.0, 3.0)]));
            painter.add(line(&[(3.5, 7.5), (8.0, 3.0), (12.5, 7.5)]));
        }
        UiIcon::ChevronRight => {
            painter.add(line(&[(6.0, 3.5), (10.5, 8.0), (6.0, 12.5)]));
        }
        UiIcon::Refresh => {
            painter.add(line(&[
                (13.0, 8.0), (12.7, 5.9), (11.4, 4.3), (9.5, 3.3),
                (7.4, 3.2), (5.4, 3.9), (4.0, 5.4), (3.2, 7.4),
                (3.3, 9.5), (4.1, 11.3), (5.6, 12.7), (7.6, 13.2),
                (9.7, 13.0), (11.5, 12.0), (12.6, 10.4),
            ]));
            painter.add(line(&[(13.0, 2.8), (13.0, 5.6), (10.2, 5.6)]));
        }
        UiIcon::Minimize => {
            painter.add(line(&[(3.0, 10.5), (13.0, 10.5)]));
        }
        UiIcon::Maximize => {
            painter.add(rect((3.0, 3.0), (13.0, 13.0), 0.8));
        }
        UiIcon::Restore => {
            painter.add(rect((3.0, 5.0), (11.5, 13.0), 0.8));
            painter.add(line(&[(5.0, 5.0), (5.0, 3.0), (13.0, 3.0), (13.0, 11.0), (11.5, 11.0)]));
        }
        UiIcon::Close => {
            painter.add(line(&[(3.5, 3.5), (12.5, 12.5)]));
            painter.add(line(&[(12.5, 3.5), (3.5, 12.5)]));
        }
        UiIcon::Power => {
            painter.add(line(&[
                (10.5, 2.8), (12.3, 3.9), (13.2, 5.8), (13.2, 8.2),
                (12.3, 10.1), (10.5, 11.2), (8.5, 11.5), (6.5, 11.0),
            ]));
            painter.add(line(&[(5.2, 10.2), (4.1, 8.5), (3.9, 6.5), (4.6, 4.6)]));
            painter.add(line(&[(8.0, 1.8), (8.0, 7.8)]));
        }
        UiIcon::Theme => {
            painter.add(Shape::circle_stroke(p(8.0, 8.0), 5.3 * s, stroke));
            painter.add(Shape::circle_filled(p(8.0, 8.0), 2.7 * s, color));
        }
        UiIcon::Info => {
            painter.add(Shape::circle_stroke(p(8.0, 8.0), 5.5 * s, stroke));
            painter.add(line(&[(8.0, 7.2), (8.0, 11.5)]));
            painter.add(line(&[(8.0, 4.7), (8.0, 5.0)]));
        }
        UiIcon::App => {
            painter.add(Shape::rect_filled(
                Rect::from_min_max(p(3.0, 3.0), p(7.2, 7.2)),
                CornerRadius::same((1.0 * s) as u8),
                color,
            ));
            painter.add(Shape::rect_filled(
                Rect::from_min_max(p(8.8, 3.0), p(13.0, 7.2)),
                CornerRadius::same((1.0 * s) as u8),
                color,
            ));
            painter.add(Shape::rect_filled(
                Rect::from_min_max(p(3.0, 8.8), p(7.2, 13.0)),
                CornerRadius::same((1.0 * s) as u8),
                color,
            ));
            painter.add(Shape::rect_filled(
                Rect::from_min_max(p(8.8, 8.8), p(13.0, 13.0)),
                CornerRadius::same((1.0 * s) as u8),
                color,
            ));
        }
    }
}

/// 非 Windows 或图标提取失败时绘制矢量文件/文件夹图标。
pub fn draw_file_icon(
    painter: &Painter,
    origin: Pos2,
    size: f32,
    is_dir: bool,
    kind: &str,
    dark: bool,
) {
    let s = size / 16.0;
    let p = |x: f32, y: f32| Pos2::new(origin.x + x * s, origin.y + y * s);
    let base = if is_dir {
        if dark {
            Color32::from_rgb(0xe5, 0xb5, 0x4c)
        } else {
            Color32::from_rgb(0xe3, 0xa8, 0x3c)
        }
    } else {
        match kind {
            "exe" | "msi" | "bat" | "cmd" => Color32::from_rgb(0x4c, 0x9a, 0x5b),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" => Color32::from_rgb(0x3b, 0x82, 0xc4),
            "pdf" => Color32::from_rgb(0xc4, 0x3b, 0x3b),
            "zip" | "7z" | "rar" | "tar" => Color32::from_rgb(0x8b, 0x6b, 0xc4),
            "mp4" | "mkv" | "mp3" | "wav" => Color32::from_rgb(0xc2, 0x6a, 0x3b),
            _ => Color32::from_rgb(0x9a, 0xa2, 0xac),
        }
    };
    let edge = base.gamma_multiply(0.72);
    if is_dir {
        painter.add(Shape::rect_filled(
            Rect::from_min_max(p(1.0, 3.0), p(15.0, 13.0)),
            CornerRadius::same((1.2 * s) as u8),
            base.gamma_multiply(0.82),
        ));
        painter.add(Shape::rect_filled(
            Rect::from_min_max(p(1.0, 5.0), p(15.0, 13.5)),
            CornerRadius::same((1.2 * s) as u8),
            base,
        ));
        painter.add(Shape::rect_stroke(
            Rect::from_min_max(p(1.0, 5.0), p(15.0, 13.5)),
            CornerRadius::same((1.2 * s) as u8),
            Stroke::new(0.8 * s, edge),
            egui::StrokeKind::Inside,
        ));
    } else {
        let pts = vec![p(3.0, 1.5), p(10.0, 1.5), p(13.0, 4.5), p(13.0, 14.5), p(3.0, 14.5)];
        painter.add(Shape::convex_polygon(
            pts,
            Color32::from_rgb(0xfc, 0xfc, 0xfd),
            Stroke::new(0.8 * s, edge),
        ));
        painter.add(Shape::convex_polygon(
            vec![p(10.0, 1.5), p(10.0, 4.5), p(13.0, 4.5)],
            base.gamma_multiply(0.6),
            Stroke::new(0.6 * s, edge),
        ));
        painter.add(Shape::rect_filled(
            Rect::from_min_max(p(4.5, 7.0), p(11.5, 8.2)),
            CornerRadius::same(1),
            base,
        ));
        painter.add(Shape::rect_filled(
            Rect::from_min_max(p(4.5, 9.6), p(10.0, 10.8)),
            CornerRadius::same(1),
            base.gamma_multiply(0.6),
        ));
    }
}

#[cfg(windows)]
pub struct ShellIcons {
    cache: std::collections::HashMap<String, egui::TextureHandle>,
}

#[cfg(windows)]
impl ShellIcons {
    pub fn new() -> Self {
        Self {
            cache: std::collections::HashMap::new(),
        }
    }

    pub fn get(
        &mut self,
        ctx: &egui::Context,
        key: &str,
        is_dir: bool,
        ext: &str,
    ) -> Option<TextureHandle> {
        if let Some(tex) = self.cache.get(key) {
            return Some(tex.clone());
        }
        // 普通文件夹用非盘符的占位名；若用 "C:\\" 等盘符路径，Shell 会返回驱动器图标
        let path = if is_dir {
            "folder".to_string()
        } else if ext.is_empty() {
            "file".to_string()
        } else {
            format!("file.{}", ext)
        };
        let rgba = extract_shell_icon(&path, is_dir)?;
        let tex = ctx.load_texture(
            format!("shell-icon-{}", key),
            egui::ColorImage::from_rgba_unmultiplied([rgba.0 as usize, rgba.1 as usize], &rgba.2),
            egui::TextureOptions::LINEAR,
        );
        self.cache.insert(key.to_string(), tex.clone());
        Some(tex)
    }
}

#[cfg(windows)]
fn extract_shell_icon(path: &str, is_dir: bool) -> Option<(u32, u32, Vec<u8>)> {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDIBits, GetObjectW,
        SelectObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, HGDIOBJ, BI_RGB,
    };
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_DIRECTORY;
    use windows::Win32::UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGFI_USEFILEATTRIBUTES,
    };
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

    let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    let mut info = SHFILEINFOW::default();
    let flags = SHGFI_ICON | SHGFI_SMALLICON | SHGFI_USEFILEATTRIBUTES;
    let attr = if is_dir {
        FILE_ATTRIBUTE_DIRECTORY
    } else {
        windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0)
    };
    unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            attr,
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        );
    }
    let hicon = info.hIcon;
    if hicon.is_invalid() {
        return None;
    }

    let mut icon_info = ICONINFO::default();
    if unsafe { GetIconInfo(hicon, &mut icon_info) }.is_err() {
        let _ = unsafe { DestroyIcon(hicon) };
        return None;
    }
    let mut bmp = BITMAP::default();
    unsafe {
        GetObjectW(
            HGDIOBJ(icon_info.hbmColor.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut _ as *mut std::ffi::c_void),
        );
    }
    let w = bmp.bmWidth.max(1) as u32;
    let h = bmp.bmHeight.max(1) as u32;

    let dc = unsafe { CreateCompatibleDC(None) };
    let mut bi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
    let Ok(dib) = (unsafe { CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0) })
    else {
        unsafe {
            DeleteDC(dc);
            let _ = DestroyIcon(hicon);
        }
        return None;
    };
    if bits.is_null() {
        unsafe {
            DeleteObject(HGDIOBJ(dib.0));
            DeleteDC(dc);
            let _ = DestroyIcon(hicon);
        }
        return None;
    }
    let old = unsafe { SelectObject(dc, HGDIOBJ(dib.0)) };
    let ok = unsafe { GetDIBits(dc, icon_info.hbmColor, 0, h, Some(bits), &mut bi, DIB_RGB_COLORS) };
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    if ok != 0 {
        let src = unsafe { std::slice::from_raw_parts(bits as *const u8, rgba.len()) };
        for i in 0..(w * h) as usize {
            rgba[i * 4] = src[i * 4 + 2];
            rgba[i * 4 + 1] = src[i * 4 + 1];
            rgba[i * 4 + 2] = src[i * 4];
            rgba[i * 4 + 3] = src[i * 4 + 3];
        }
    }
    unsafe {
        SelectObject(dc, old);
        DeleteObject(HGDIOBJ(dib.0));
        DeleteDC(dc);
        if !icon_info.hbmColor.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(icon_info.hbmColor.0));
        }
        if !icon_info.hbmMask.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(icon_info.hbmMask.0));
        }
        let _ = DestroyIcon(hicon);
    }
    Some((w, h, rgba))
}
