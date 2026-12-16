use std::{fs, io,  path::Path};

#[cfg(target_os = "windows")]
#[path = "../../simincmod/disk_space_win.rs"]
mod windows;
#[cfg(target_os = "windows")]
use crate::disk_util::windows::drive_space;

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
