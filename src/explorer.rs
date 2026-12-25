//! 「此电脑」窗口：只呈现 U 盘与 U 盘内文件（只读浏览）。

use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};

use egui::{pos2, vec2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke};

use crate::fs_util::{self, Drive, Entry};
use crate::icons::{self, UiIcon};
use crate::theme::Theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Name,
    Modified,
    Kind,
    Size,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Location {
    ThisPc,
    Folder(PathBuf),
}

pub struct Explorer {
    pub location: Location,
    pub history: Vec<Location>,
    pub history_idx: usize,
    pub entries: Vec<Entry>,
    pub filtered: Vec<Entry>,
    pub selected: Option<PathBuf>,
    pub query: String,
    pub sort: SortBy,
    pub status: String,
    pub scan_seq: u64,
    pub scan_rx: Option<Receiver<(u64, io::Result<Vec<Entry>>)>>,
    #[cfg(windows)]
    pub shell_icons: icons::ShellIcons,
}

impl Explorer {
    pub fn new() -> Self {
        let mut s = Self {
            location: Location::ThisPc,
            history: vec![Location::ThisPc],
            history_idx: 0,
            entries: Vec::new(),
            filtered: Vec::new(),
            selected: None,
            query: String::new(),
            sort: SortBy::Name,
            status: "仅显示可移动存储（U 盘） · 只读浏览".to_string(),
            scan_seq: 0,
            scan_rx: None,
            #[cfg(windows)]
            shell_icons: icons::ShellIcons::new(),
        };
        s.request_scan();
        s
    }

    /// 同步 U 盘列表；若当前所在 U 盘被拔出则安全退回「此电脑」。
    pub fn sync_drives(&mut self, drives: &[Drive]) -> Option<String> {
        let mut notice = None;
        if let Location::Folder(ref path) = self.location {
            let still = drives.iter().any(|d| path.starts_with(&d.path));
            if !still {
                notice = Some("U 盘已拔出，已返回「此电脑」".to_string());
                self.location = Location::ThisPc;
                self.history.truncate(self.history_idx + 1);
                self.history.push(Location::ThisPc);
                self.history_idx = self.history.len() - 1;
                self.entries.clear();
                self.filtered.clear();
                self.selected = None;
                self.query.clear();
                self.request_scan();
            }
        }
        notice
    }

    pub fn request_scan(&mut self) {
        self.scan_seq += 1;
        let seq = self.scan_seq;
        self.scan_rx = None;
        match &self.location {
            Location::ThisPc => {
                self.status = "仅显示可移动存储（U 盘） · 只读浏览".to_string();
                self.entries.clear();
                self.filtered.clear();
            }
            Location::Folder(path) => {
                let path = path.clone();
                let (tx, rx) = mpsc::channel();
                self.scan_rx = Some(rx);
                self.status = "正在读取…".to_string();
                std::thread::spawn(move || {
                    let res = fs_util::read_dir(&path);
                    let _ = tx.send((seq, res));
                });
            }
        }
    }

    pub fn poll_scan(&mut self) {
        let mut latest: Option<(u64, io::Result<Vec<Entry>>)> = None;
        if let Some(rx) = &self.scan_rx {
            while let Ok(msg) = rx.try_recv() {
                latest = Some(msg);
            }
        }
        if let Some((seq, res)) = latest {
            if seq == self.scan_seq {
                self.scan_rx = None;
                match res {
                    Ok(entries) => {
                        let total: u64 = entries.iter().filter(|e| !e.is_dir).map(|e| e.size).sum();
                        self.status = format!(
                            "{} 个项目 · 文件合计 {} · 只读浏览",
                            entries.len(),
                            fs_util::format_size(total)
                        );
                        self.entries = entries;
                        self.refresh_filter();
                    }
                    Err(err) => {
                        self.status = format!("读取失败：{}", err);
                        self.entries.clear();
                        self.filtered.clear();
                    }
                }
            }
        }
    }

    pub fn navigate(&mut self, loc: Location) {
        self.history.truncate(self.history_idx + 1);
        self.history.push(loc.clone());
        self.history_idx = self.history.len() - 1;
        self.set_location(loc);
    }

    fn set_location(&mut self, loc: Location) {
        self.location = loc;
        self.selected = None;
        self.query.clear();
        self.request_scan();
    }

    pub fn go_back(&mut self) {
        if self.history_idx > 0 {
            self.history_idx -= 1;
            let loc = self.history[self.history_idx].clone();
            self.set_location(loc);
        }
    }

    pub fn go_forward(&mut self) {
        if self.history_idx + 1 < self.history.len() {
            self.history_idx += 1;
            let loc = self.history[self.history_idx].clone();
            self.set_location(loc);
        }
    }

    pub fn go_up(&mut self) {
        match &self.location {
            Location::ThisPc => {}
            Location::Folder(path) => {
                if let Some(parent) = path.parent() {
                    let p = parent.to_path_buf();
                    if p.as_os_str().is_empty() || p == PathBuf::from("/") {
                        self.navigate(Location::ThisPc);
                    } else {
                        self.navigate(Location::Folder(p));
                    }
                } else {
                    self.navigate(Location::ThisPc);
                }
            }
        }
    }

    pub fn refresh_filter(&mut self) {
        let q = self.query.trim().to_lowercase();
        let mut list: Vec<Entry> = self
            .entries
            .iter()
            .filter(|e| q.is_empty() || e.name.to_lowercase().contains(&q))
            .cloned()
            .collect();
        list.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| match self.sort {
                    SortBy::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    SortBy::Modified => a.modified.cmp(&b.modified),
                    SortBy::Kind => a.kind.cmp(&b.kind),
                    SortBy::Size => a.size.cmp(&b.size),
                })
                .then_with(|| a.name.cmp(&b.name))
        });
        self.filtered = list;
    }

    fn open_selected(&mut self) {
        if let Some(path) = self.selected.clone() {
            if path.is_dir() {
                self.navigate(Location::Folder(path));
            } else {
                fs_util::open_path(&path);
            }
        }
    }

    /// 在窗口内容区绘制 Win11 风格「此电脑」。
    pub fn draw(&mut self, ui: &mut egui::Ui, t: &Theme, drives: &[Drive]) {
        let area = ui.available_rect_before_wrap();
        ui.painter()
            .rect_filled(area, CornerRadius::ZERO, t.surface());

        self.draw_command_bar(ui, t, drives);

        ui.painter()
            .line_segment([pos2(area.min.x, ui.cursor().min.y), pos2(area.max.x, ui.cursor().min.y)],
                Stroke::new(1.0, t.border()));

        let body_top = ui.cursor().min.y;
        let body_h = (area.max.y - 28.0 - body_top).max(80.0);
        let body_rect = Rect::from_min_max(
            pos2(area.min.x, body_top),
            pos2(area.max.x, body_top + body_h),
        );

        ui.allocate_ui_at_rect(body_rect, |ui| {
            ui.horizontal(|ui| {
                let nav_w = if area.width() > 620.0 { 188.0 } else { 0.0 };
                if nav_w > 0.0 {
                    ui.allocate_ui_with_layout(
                        vec2(nav_w, body_rect.height()),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.painter().rect_filled(
                                ui.available_rect_before_wrap(),
                                CornerRadius::ZERO,
                                t.chrome(),
                            );
                            self.draw_nav(ui, t, drives);
                        },
                    );
                    ui.painter().line_segment(
                        [
                            pos2(ui.cursor().min.x, body_rect.min.y),
                            pos2(ui.cursor().min.x, body_rect.max.y),
                        ],
                        Stroke::new(1.0, t.border()),
                    );
                }
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), body_rect.height()),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| match &self.location {
                        Location::ThisPc if drives.is_empty() => self.draw_no_usb(ui, t),
                        Location::ThisPc => self.draw_drives(ui, t, drives),
                        Location::Folder(_) => self.draw_file_list(ui, t),
                    },
                );
            });
        });

        let status_rect = Rect::from_min_max(
            pos2(area.min.x, area.max.y - 28.0),
            pos2(area.max.x, area.max.y),
        );
        ui.allocate_ui_at_rect(status_rect, |ui| {
            ui.painter()
                .rect_filled(status_rect, CornerRadius::ZERO, t.chrome());
            ui.painter().line_segment(
                [status_rect.min, pos2(status_rect.max.x, status_rect.min.y)],
                Stroke::new(1.0, t.border()),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.label(
                    RichText::new(&self.status)
                        .font(FontId::proportional(11.0))
                        .color(t.text_muted()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("USB 只读模式")
                            .font(FontId::proportional(11.0))
                            .color(t.text_subtle()),
                    );
                });
            });
        });
    }

    fn draw_command_bar(&mut self, ui: &mut egui::Ui, t: &Theme, drives: &[Drive]) {
        let mut nav: Option<Location> = None;
        ui.add_space(5.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            if command_button(ui, UiIcon::ArrowLeft, "返回", t).clicked() {
                self.go_back();
            }
            if command_button(ui, UiIcon::ArrowRight, "前进", t).clicked() {
                self.go_forward();
            }
            if command_button(ui, UiIcon::ArrowUp, "上一级", t).clicked() {
                self.go_up();
            }
            if command_button(ui, UiIcon::Refresh, "刷新", t).clicked() {
                self.request_scan();
            }
            ui.add_space(6.0);

            let crumbs = self.breadcrumbs(drives);
            let avail = ui.available_width();
            let search_w = 180.0_f32.min(avail * 0.32);
            let crumb_w = (avail - search_w - 16.0).max(120.0);
            ui.allocate_ui_with_layout(
                vec2(crumb_w, 30.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.add_space(4.0);
                    let fill = t.chrome();
                    let stroke = Stroke::new(1.0, t.border());
                    for (i, (label, loc)) in crumbs.iter().enumerate() {
                        if i > 0 {
                            icons::draw_ui_icon(
                                ui.painter(),
                                ui.cursor().min + vec2(2.0, 7.0),
                                12.0,
                                UiIcon::ChevronRight,
                                t.text_subtle(),
                            );
                            ui.add_space(16.0);
                        }
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .font(FontId::proportional(12.0))
                                .color(if i + 1 == crumbs.len() { t.text() } else { t.text_muted() }),
                        )
                        .fill(fill)
                        .stroke(stroke)
                        .rounding(CornerRadius::same(5));
                        if ui.add(btn).clicked() {
                            nav = Some(loc.clone());
                        }
                    }
                },
            );

            ui.add_space(8.0);
            let search = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .desired_width(search_w)
                    .hint_text("搜索当前文件夹")
                    .font(FontId::proportional(12.0))
                    .text_color(t.text()),
            );
            if search.changed() {
                self.refresh_filter();
            }
        });
        ui.add_space(5.0);
        if let Some(loc) = nav {
            self.navigate(loc);
        }
    }

    fn breadcrumbs(&self, drives: &[Drive]) -> Vec<(String, Location)> {
        let mut out = vec![("此电脑".to_string(), Location::ThisPc)];
        if let Location::Folder(ref path) = self.location {
            if let Some(drive) = drives.iter().find(|d| path.starts_with(&d.path)) {
                out.push((drive.display_name(), Location::Folder(drive.path.clone())));
                let rest = path.strip_prefix(&drive.path).ok();
                if let Some(rest) = rest {
                    let mut cur = drive.path.clone();
                    for comp in rest.components() {
                        cur.push(comp.as_os_str());
                        let name = comp.as_os_str().to_string_lossy().into_owned();
                        out.push((name, Location::Folder(cur.clone())));
                    }
                }
            } else {
                out.push((path.to_string_lossy().into_owned(), Location::Folder(path.clone())));
            }
        }
        out
    }

    fn draw_nav(&mut self, ui: &mut egui::Ui, t: &Theme, drives: &[Drive]) {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(
                RichText::new("此电脑")
                    .font(FontId::proportional(11.0))
                    .color(t.text_subtle())
                    .strong(),
            );
        });
        ui.add_space(4.0);
        let active_this_pc = matches!(self.location, Location::ThisPc);
        if nav_item(ui, UiIcon::Drive, "此电脑", t, active_this_pc).clicked() {
            if !active_this_pc {
                self.navigate(Location::ThisPc);
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(
                RichText::new("设备和驱动器")
                    .font(FontId::proportional(11.0))
                    .color(t.text_subtle())
                    .strong(),
            );
        });
        ui.add_space(4.0);
        for drive in drives {
            let active = match &self.location {
                Location::Folder(p) => p.starts_with(&drive.path),
                Location::ThisPc => false,
            };
            if nav_item(ui, UiIcon::Usb, &drive.display_name(), t, active).clicked() {
                self.navigate(Location::Folder(drive.path.clone()));
            }
        }
    }

    fn draw_no_usb(&mut self, ui: &mut egui::Ui, t: &Theme) {
        let r = ui.available_rect_before_wrap();
        let center = r.center();
        let p = ui.painter();
        icons::draw_ui_icon(
            p,
            pos2(center.x - 22.0, center.y - 92.0),
            44.0,
            UiIcon::Usb,
            t.text_subtle(),
        );
        p.text(
            pos2(center.x, center.y - 26.0),
            egui::Align2::CENTER_CENTER,
            "没有 U 盘",
            FontId::proportional(20.0),
            t.text(),
        );
        p.text(
            pos2(center.x, center.y + 6.0),
            egui::Align2::CENTER_CENTER,
            "未检测到可移动磁盘，请插入 U 盘",
            FontId::proportional(12.0),
            t.text_muted(),
        );
        p.text(
            pos2(center.x, center.y + 28.0),
            egui::Align2::CENTER_CENTER,
            "插入后将自动识别并显示，全程只读浏览",
            FontId::proportional(11.0),
            t.text_subtle(),
        );
        let btn_rect = egui::Rect::from_min_size(pos2(center.x - 52.0, center.y + 54.0), vec2(104.0, 30.0));
        let resp = ui.allocate_rect(btn_rect, Sense::click());
        let fill = if resp.hovered() { t.hover() } else { t.chrome() };
        ui.painter().rect_filled(btn_rect, CornerRadius::same(6), fill);
        ui.painter().rect_stroke(btn_rect, CornerRadius::same(6), Stroke::new(1.0, t.border_strong()), egui::StrokeKind::Inside);
        ui.painter().text(
            btn_rect.center(),
            egui::Align2::CENTER_CENTER,
            "重新检测",
            FontId::proportional(12.0),
            t.text(),
        );
        if resp.clicked() {
            self.status = "已重新检测：未发现 U 盘".to_string();
        }
    }

    fn draw_drives(&mut self, ui: &mut egui::Ui, t: &Theme, drives: &[Drive]) {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.label(
                RichText::new("设备和驱动器")
                    .font(FontId::proportional(14.0))
                    .color(t.text())
                    .strong(),
            );
        });
        ui.add_space(8.0);
        let area = ui.available_rect_before_wrap();
        let cols = ((area.width() - 24.0) / 232.0).floor().max(1.0) as usize;
        let card_w = 216.0_f32;
        let card_h = 116.0_f32;
        let gap = 14.0;
        let mut enter: Option<PathBuf> = None;

        egui::ScrollArea::vertical()
            .max_height(area.height().max(80.0))
            .show(ui, |ui| {
                ui.add_space(4.0);
                for (idx, drive) in drives.iter().enumerate() {
                    let row = idx / cols;
                    let col = idx % cols;
                    let x = area.min.x + 16.0 + col as f32 * (card_w + gap);
                    let y = area.min.y + 4.0 + row as f32 * (card_h + gap);
                    let rect = Rect::from_min_size(pos2(x, y), vec2(card_w, card_h));
                    let resp = ui.allocate_rect(rect, Sense::click());
                    let fill = if resp.hovered() { t.hover() } else { t.chrome() };
                    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
                    ui.painter().rect_stroke(
                        rect,
                        CornerRadius::same(8),
                        Stroke::new(1.0, if resp.hovered() { t.border_strong() } else { t.border() }),
                        egui::StrokeKind::Inside,
                    );
                    icons::draw_ui_icon(
                        ui.painter(),
                        pos2(rect.min.x + 16.0, rect.min.y + 16.0),
                        28.0,
                        UiIcon::Usb,
                        t.accent(),
                    );
                    ui.painter().text(
                        pos2(rect.min.x + 54.0, rect.min.y + 30.0),
                        egui::Align2::LEFT_CENTER,
                        drive.display_name(),
                        FontId::proportional(13.0),
                        t.text(),
                    );
                    let used_text = match (drive.capacity, drive.free) {
                        (Some(cap), Some(free)) => {
                            let ratio = if cap > 0 {
                                ((cap.saturating_sub(free)) as f32 / cap as f32).clamp(0.0, 1.0)
                            } else {
                                0.0
                            };
                            let bar = Rect::from_min_size(
                                pos2(rect.min.x + 16.0, rect.min.y + 66.0),
                                vec2(card_w - 32.0, 6.0),
                            );
                            ui.painter().rect_filled(bar, CornerRadius::same(3), t.border_strong());
                            let used_w = (bar.width() * ratio).max(2.0);
                            ui.painter().rect_filled(
                                Rect::from_min_size(bar.min, vec2(used_w, bar.height())),
                                CornerRadius::same(3),
                                t.accent(),
                            );
                            format!(
                                "{} 已用，共 {}",
                                fs_util::format_size(cap.saturating_sub(free)),
                                fs_util::format_size(cap)
                            )
                        }
                        _ => "容量信息不可用".to_string(),
                    };
                    ui.painter().text(
                        pos2(rect.min.x + 16.0, rect.min.y + 90.0),
                        egui::Align2::LEFT_CENTER,
                        used_text,
                        FontId::proportional(11.0),
                        t.text_muted(),
                    );
                    if resp.double_clicked() {
                        enter = Some(drive.path.clone());
                    }
                }
                ui.add_space((drives.len() / cols) as f32 * (card_h + gap));
            });
        if let Some(path) = enter {
            self.navigate(Location::Folder(path));
        }
    }

    fn draw_file_list(&mut self, ui: &mut egui::Ui, t: &Theme) {
        let area = ui.available_rect_before_wrap();
        let cols = [area.width() * 0.44, area.width() * 0.22, area.width() * 0.16, area.width() * 0.18];
        let x0 = area.min.x + 6.0;
        let header_y = area.min.y;
        let headers = ["名称", "修改日期", "类型", "大小"];
        let sorts = [SortBy::Name, SortBy::Modified, SortBy::Kind, SortBy::Size];
        let mut x = x0;
        for (i, title) in headers.iter().enumerate() {
            let arrow = if self.sort == sorts[i] { " ↑" } else { "" };
            let r = draw_cell(
                ui, x, header_y, cols[i], 26.0,
                &format!("{}{}", title, arrow), t.text_subtle(), 11.0, Sense::click(),
            );
            if r.clicked() {
                self.sort = sorts[i];
                self.refresh_filter();
            }
            x += cols[i];
        }
        ui.painter().line_segment(
            [pos2(area.min.x, header_y + 26.0), pos2(area.max.x, header_y + 26.0)],
            Stroke::new(1.0, t.border()),
        );
        ui.add_space(26.0);

        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.open_selected();
        }

        let row_height = 30.0;
        let avail = ui.available_height();
        egui::ScrollArea::vertical()
            .max_height(avail.max(60.0))
            .show_rows(ui, row_height, self.filtered.len(), |ui, range| {
                for idx in range {
                    let e = self.filtered[idx].clone();
                    let is_sel = self.selected.as_deref() == Some(e.path.as_path());
                    let (rect, row_resp) = ui.allocate_exact_size(
                        vec2(ui.available_width(), row_height),
                        Sense::click(),
                    );
                    if is_sel {
                        ui.painter().rect_filled(rect, CornerRadius::same(4), t.selected());
                    } else if row_resp.hovered() {
                        ui.painter().rect_filled(rect, CornerRadius::same(4), t.hover());
                    }
                    let cx = rect.min.x + 6.0;
                    let cy = rect.min.y;
                    let icon_pos = pos2(cx + 4.0, cy + (row_height - 16.0) / 2.0);
                    #[cfg(windows)]
                    {
                        let key = if e.is_dir {
                            "dir".to_string()
                        } else {
                            format!("ext:{}", e.kind)
                        };
                        if let Some(tex) = self.shell_icons.get(ui.ctx(), &key, e.is_dir, &e.kind) {
                            ui.painter().image(
                                tex.id(),
                                Rect::from_min_size(icon_pos, vec2(16.0, 16.0)),
                                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        } else {
                            icons::draw_file_icon(ui.painter(), icon_pos, 16.0, e.is_dir, &e.kind, t.dark);
                        }
                    }
                    #[cfg(not(windows))]
                    {
                        icons::draw_file_icon(ui.painter(), icon_pos, 16.0, e.is_dir, &e.kind, t.dark);
                    }
                    draw_cell(ui, cx + 26.0, cy, cols[0] - 26.0, row_height, &e.name, t.text(), 12.5, Sense::hover());
                    let mut x = cx + cols[0];
                    draw_cell(ui, x, cy, cols[1], row_height, &fs_util::format_time(e.modified), t.text_muted(), 11.5, Sense::hover());
                    x += cols[1];
                    draw_cell(ui, x, cy, cols[2], row_height, &e.kind, t.text_muted(), 11.5, Sense::hover());
                    x += cols[2];
                    let size_text = if e.is_dir { String::new() } else { fs_util::format_size(e.size) };
                    draw_cell(ui, x, cy, cols[3], row_height, &size_text, t.text_muted(), 11.5, Sense::hover());
                    if row_resp.clicked() {
                        self.selected = Some(e.path.clone());
                    }
                    if row_resp.double_clicked() {
                        self.selected = Some(e.path.clone());
                        self.open_selected();
                    }
                }
            });
    }
}

fn command_button(ui: &mut egui::Ui, icon: UiIcon, tip: &str, t: &Theme) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(5), t.hover());
    }
    icons::draw_ui_icon(ui.painter(), rect.min + vec2(6.0, 6.0), 16.0, icon, t.text());
    resp.on_hover_text(tip)
}

fn nav_item(ui: &mut egui::Ui, icon: UiIcon, label: &str, t: &Theme, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 8.0, 30.0), Sense::click());
    if active {
        ui.painter().rect_filled(rect, CornerRadius::same(5), t.selected());
        ui.painter().rect_filled(
            Rect::from_min_max(pos2(rect.min.x, rect.min.y + 5.0), pos2(rect.min.x + 3.0, rect.max.y - 5.0)),
            CornerRadius::same(2),
            t.accent(),
        );
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(5), t.hover());
    }
    icons::draw_ui_icon(
        ui.painter(),
        rect.min + vec2(10.0, 7.0),
        16.0,
        icon,
        if active { t.accent() } else { t.text_muted() },
    );
    ui.painter().text(
        pos2(rect.min.x + 34.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.0),
        t.text(),
    );
    resp
}

fn draw_cell(
    ui: &mut egui::Ui,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    text: &str,
    color: Color32,
    size: f32,
    sense: Sense,
) -> egui::Response {
    let rect = Rect::from_min_size(pos2(x, y), vec2(width, height));
    let resp = ui.allocate_rect(rect, sense);
    if !text.is_empty() {
        ui.painter().text(
            pos2(x + 4.0, y + height / 2.0),
            egui::Align2::LEFT_CENTER,
            text,
            FontId::proportional(size),
            color,
        );
    }
    resp
}
