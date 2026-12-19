use std::{fs, io, path::Path};

#[cfg(target_os = "windows")]
#[path = "../../simincmod/disk_space_win.rs"]
pub mod windows;
#[cfg(target_os = "windows")]
use crate::windows::drive_space;

#[cfg(any(unix, target_os = "redox"))]
use std::os::raw::{c_char, c_int};
#[cfg(target_os = "linux")]
#[repr(C)]
#[derive(Default)]
struct Statvfs {
    f_bsize: u64,
    f_frsize: u64,
    f_blocks: u64,
    f_bfree: u64,
    f_bavail: u64,
    f_files: u64,
    f_ffree: u64,
    f_favail: u64,
    f_fsid: u64,
    f_flag: u64,
    f_namemax: u64,
    __f_spare: [i32; 6],
}
#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Default)]
pub struct Statvfs {
        pub f_bsize: u64,
        pub f_frsize: u64,
        pub f_blocks: u32,
        pub f_bfree: u32,
        pub f_bavail: u32,
        pub f_files: u32,
        pub f_ffree: u32,
        pub f_favail: u32,
        pub f_fsid: u64,
        pub f_flag: u64,
        pub f_namemax: u64,
    }

#[cfg(any(unix, target_os = "redox"))]
unsafe extern "C" {
    fn statvfs(path: *const c_char, buf: *mut Statvfs) -> c_int;
}

#[cfg(any(unix, target_os = "redox"))]
use std::ffi::CString;
#[cfg(any(unix, target_os = "redox"))]
pub fn drive_space(path: &Path) -> io::Result<(u64, u64, u64)> {
    let path = CString::new(path.to_str().ok_or(io::Error::other("invalid path"))?)?;

    let mut stat = Statvfs::default();

    let rc = unsafe { statvfs(path.as_ptr(), &mut stat) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    
    #[allow(clippy::unnecessary_cast)]
    let total = stat.f_blocks as u64 * stat.f_frsize as u64;
    #[allow(clippy::unnecessary_cast)]
    let free = stat.f_bavail as u64 * stat.f_frsize as u64;

    Ok((total, free, total - free))
}

pub fn dir_size(path: &Path) -> io::Result<u64> {
    let mut total = 0;

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let metadata = entry.metadata()?;

        if metadata.is_file() {
            total += metadata.len();
        } else if metadata.is_dir() {
            total += dir_size(&entry.path())?;
        }
    }

    Ok(total)
}

#[cfg(test)]
fn main() -> io::Result<()> {
    let current_dir = std::env::current_dir()?;

    let files_size = dir_size(&current_dir)?;
    let (total, free, used) = drive_space(&current_dir)?;

    println!("Current directory : {}", current_dir.display());

    println!("Directory size    : {}", human(files_size));
    println!("Drive total space : {}", human(total));
    println!("Drive free space  : {}", human(free));
    println!("Drive used space  : {}", human(used));

    Ok(())
}

pub fn human(bytes: u64) -> String {
    const UNITS: [&str; 11] = ["B", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB", "RB", "QB"];

    let mut size = bytes as f64;
    let mut unit = 0;

    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }

    format!("{:.2} {}", size, UNITS[unit])
}

#[test]
fn test_big() {
    assert_eq!(human(42_284_267_635_382_525), "37.56 PB")
}
