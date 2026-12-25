use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// 仅表示可移动磁盘（U 盘）；不再枚举本机固定盘符。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drive {
    pub path: PathBuf,
    pub label: String,
    pub capacity: Option<u64>,
    pub free: Option<u64>,
}

impl Drive {
    pub fn display_name(&self) -> String {
        let letter = self
            .path
            .to_string_lossy()
            .trim_end_matches('\\')
            .trim_end_matches('/')
            .to_string();
        if self.label.is_empty() || self.label == letter {
            format!("U 盘 ({})", letter)
        } else {
            format!("{} ({})", self.label, letter)
        }
    }

    pub fn letter(&self) -> String {
        self.path
            .to_string_lossy()
            .trim_end_matches('\\')
            .trim_end_matches('/')
            .to_string()
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub kind: String,
}

pub fn kind_of(path: &Path, is_dir: bool) -> String {
    if is_dir {
        return "文件夹".to_string();
    }
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) if !ext.is_empty() => ext.to_lowercase(),
        _ => "文件".to_string(),
    }
}

/// Windows：带隐藏或系统属性的条目（含 System Volume Information、$RECYCLE.BIN 等）不显示。
#[cfg(windows)]
fn is_hidden(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
    meta.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0
}

#[cfg(not(windows))]
fn is_hidden(_meta: &fs::Metadata) -> bool {
    false
}

#[cfg(not(windows))]
fn is_hidden_name(name: &std::ffi::OsStr) -> bool {
    name.to_string_lossy().starts_with('.')
}

#[cfg(windows)]
fn is_hidden_name(_name: &std::ffi::OsStr) -> bool {
    false
}

/// 只读扫描目录，不跟随符号链接，不向 U 盘写入任何数据。
pub fn read_dir(path: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(path)? {
        let item = match item {
            Ok(i) => i,
            Err(_) => continue,
        };
        let meta = match item.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        // 隐藏文件夹/文件不显示：Windows 跳过隐藏与系统属性，Unix 跳过点开头
        if is_hidden(&meta) || is_hidden_name(&item.file_name()) {
            continue;
        }
        let p = item.path();
        let is_dir = meta.is_dir();
        entries.push(Entry {
            name: item.file_name().to_string_lossy().into_owned(),
            path: p.clone(),
            is_dir,
            size: if is_dir { 0 } else { meta.len() },
            modified: meta.modified().ok(),
            kind: kind_of(&p, is_dir),
        });
    }
    Ok(entries)
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1024.0 && i + 1 < UNITS.len() {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{} {}", bytes, UNITS[i])
    } else {
        format!("{:.1} {}", v, UNITS[i])
    }
}

pub fn format_time(t: Option<SystemTime>) -> String {
    let Ok(d) = t.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).ok_or(()) else {
        return String::new();
    };
    let secs = d.as_secs() as i64;
    let days = secs.div_euclid(86400);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let sod = secs.rem_euclid(86400);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        y,
        m,
        d,
        sod / 3600,
        (sod % 3600) / 60
    )
}

/// 只枚举已就绪的可移动磁盘（U 盘），按盘符排序。
#[cfg(windows)]
pub fn list_usb_drives() -> Vec<Drive> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    };
    use windows::Win32::System::WindowsProgramming::DRIVE_REMOVABLE;

    let mut drives = Vec::new();
    let mask = unsafe { GetLogicalDrives() };
    for i in 2..26u32 {
        // 跳过 A:/B: 传统软盘驱动器
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root = format!("{}:\\", letter);
        let root_w: Vec<u16> = root.encode_utf16().chain(Some(0)).collect();
        let root_pcwstr = PCWSTR(root_w.as_ptr());
        if unsafe { GetDriveTypeW(root_pcwstr) } != DRIVE_REMOVABLE {
            continue;
        }

        let mut label_buf = [0u16; 256];
        let mut serial = 0u32;
        let mut max_len = 0u32;
        let mut flags = 0u32;
        let mut fs_buf = [0u16; 256];
        let ok = unsafe {
            GetVolumeInformationW(
                root_pcwstr,
                Some(&mut label_buf),
                Some(&mut serial),
                Some(&mut max_len),
                Some(&mut flags),
                Some(&mut fs_buf),
            )
        };
        // 无介质或无法读取卷信息的驱动器不显示
        if ok.is_err() {
            continue;
        }
        let end = label_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(label_buf.len());
        let label = OsString::from_wide(&label_buf[..end])
            .to_string_lossy()
            .into_owned();

        let mut available = 0u64;
        let mut total = 0u64;
        let mut free_total = 0u64;
        let size_ok = unsafe {
            GetDiskFreeSpaceExW(
                root_pcwstr,
                Some(&mut available as *mut u64),
                Some(&mut total as *mut u64),
                Some(&mut free_total as *mut u64),
            )
        }
        .is_ok();

        drives.push(Drive {
            path: PathBuf::from(root),
            label,
            capacity: size_ok.then_some(total),
            free: size_ok.then_some(free_total),
        });
    }
    drives
}

/// 非 Windows 仅用于开发验证；只返回可移动挂载点，不返回系统盘。
#[cfg(not(windows))]
pub fn list_usb_drives() -> Vec<Drive> {
    let mut roots = Vec::new();
    for base in ["/media", "/mnt", "/run/media"] {
        if let Ok(dirs) = fs::read_dir(base) {
            for d in dirs.flatten() {
                let p = d.path();
                if !p.is_dir() {
                    continue;
                }
                if base == "/run/media" {
                    if let Ok(sub) = fs::read_dir(&p) {
                        for s in sub.flatten() {
                            if s.path().is_dir() {
                                roots.push(s.path());
                            }
                        }
                    }
                } else {
                    roots.push(p);
                }
            }
        }
    }
    roots.sort();
    roots
        .into_iter()
        .map(|p| {
            let label = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.display().to_string());
            Drive {
                path: p,
                label,
                capacity: None,
                free: None,
            }
        })
        .collect()
}

#[cfg(windows)]
pub fn open_path(path: &Path) {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let file: Vec<u16> = path.to_string_lossy().encode_utf16().chain(Some(0)).collect();
    let verb: Vec<u16> = "open\0".encode_utf16().collect();
    unsafe {
        let _ = ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}

#[cfg(not(windows))]
pub fn open_path(path: &Path) {
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}
