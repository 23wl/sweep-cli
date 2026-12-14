use std::{
    fs::{self, Metadata},
    io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn category(name: &str) -> Option<&'static str> {
    if name.starts_with('.') || name.is_empty() || Path::new(name).file_name()? != name {
        return None;
    }
    #[cfg(windows)]
    if name.contains(':') || name.ends_with([' ', '.']) {
        return None;
    }
    let ext = Path::new(name)
        .extension()
        .unwrap_or_default()
        .to_str()?
        .to_ascii_lowercase();
    Some(match ext.as_str() {
        "tmp" | "crdownload" | "part" | "partial" | "download" => return None,
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "svg" | "webp" | "heic" | "avif" | "tif"
        | "tiff" | "ico" | "raw" => "Images",
        "txt" | "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods"
        | "odp" | "md" | "csv" | "rtf" | "epub" => "Documents",
        "zip" | "7z" | "rar" | "tgz" | "tar" | "gz" | "bz2" | "xz" | "zst" => "Archives",
        "exe" | "msi" | "msix" | "deb" | "rpm" | "dmg" | "pkg" | "apk" | "appimage" => "Installers",
        "rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "go" | "java" | "kt" | "cpp" | "cs" | "c"
        | "h" | "hpp" | "html" | "css" | "sh" | "ps1" | "rb" | "php" | "sql" | "json" | "toml"
        | "yaml" | "yml" | "xml" => "Code",
        "mp4" | "mov" | "mkv" | "avi" | "webm" | "mp3" | "ogg" | "flac" | "wav" | "aac" | "m4a"
        | "wmv" | "m4v" => "Media",
        _ => "Other",
    })
}

pub fn metadata(path: &Path) -> io::Result<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(m) => Ok(Some(m)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(windows)]
pub fn hidden_or_link(m: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    // Hidden, system, or reparse point (including junctions).
    m.file_attributes() & (0x2 | 0x4 | 0x400) != 0
}
#[cfg(not(windows))]
pub fn hidden_or_link(m: &Metadata) -> bool {
    m.is_symlink()
}

pub fn check_dir(path: &Path, create: bool) -> io::Result<()> {
    if let Some(m) = metadata(path)? {
        if !m.is_dir() || hidden_or_link(&m) {
            return Err(io::Error::other(format!("unsafe directory {path:?}")));
        }
    } else if create {
        fs::create_dir(path)?;
    }
    Ok(())
}

pub fn numbered(name: &str, n: u32) -> String {
    if n == 0 {
        return name.into();
    }
    match name.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}_{n}.{ext}"),
        None => format!("{name}_{n}"),
    }
}

pub fn timestamp(time: SystemTime) -> i128 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i128,
        Err(e) => -(e.duration().as_nanos() as i128),
    }
}

pub fn month(nanos: i128) -> io::Result<String> {
    // Count whole Gregorian years since January 1, year 1. Binary search
    // bounds the work even for timestamps far outside the supported range.
    let start = |year: i128| {
        let y = year - 1;
        365 * y + y / 4 - y / 100 + y / 400
    };
    let day = nanos.div_euclid(86_400_000_000_000) + start(1970);
    if !(0..start(10000)).contains(&day) {
        return Err(io::Error::other("year outside 0001..9999"));
    }
    let (mut year, mut end) = (1, 10000);
    while end - year > 1 {
        let mid = (end + year) / 2;
        if start(mid) <= day {
            year = mid;
        } else {
            end = mid;
        }
    }
    let feb = start(year + 1) - start(year) - 337;
    let mut remaining = day - start(year);
    for (i, len) in [31, feb, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        .into_iter()
        .enumerate()
    {
        if remaining < len {
            return Ok(format!("{year:04}-{:02}", i + 1));
        }
        remaining -= len;
    }
    unreachable!()
}
