use std::{fs, io, os::windows::ffi::OsStrExt, path::Path};

#[link(name = "Kernel32")]
unsafe extern "system" {
    unsafe fn GetDiskFreeSpaceExW(
        lpDirectoryName: *const u16,
        lpFreeBytesAvailableToCaller: *mut u64,
        lpTotalNumberOfBytes: *mut u64,
        lpTotalNumberOfFreeBytes: *mut u64,
    ) -> i32;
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
#[cfg(target_os = "windows")]
pub fn drive_space(path: &Path) -> io::Result<(u64, u64, u64)> {
    let mut wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut available = 0u64;
    let mut total = 0u64;
    let mut free = 0u64;

    let result =
        unsafe { GetDiskFreeSpaceExW(wide.as_mut_ptr(), &mut available, &mut total, &mut free) };

    if result == 0 {
        return Err(io::Error::last_os_error());
    }

    Ok((total, free, total - free))
}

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

fn human(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

    let mut size = bytes as f64;
    let mut unit = 0;

    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }

    format!("{:.2} {}", size, UNITS[unit])
}
