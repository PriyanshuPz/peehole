use std::{
    backtrace::Backtrace,
    fs::{self, OpenOptions},
    io::Write,
    panic,
    path::PathBuf,
};

use chrono::Utc;
use directories::ProjectDirs;

pub fn crashes_directory() -> std::io::Result<PathBuf> {
    let dirs = ProjectDirs::from("in", "P8labs", "Peehole")
        .ok_or_else(|| std::io::Error::other("Application data directory unavailable"))?;

    let directory = dirs.data_local_dir().join("crashes");

    fs::create_dir_all(&directory)?;

    Ok(directory)
}

pub fn init_panic_hook() {
    let directory = crashes_directory().ok();

    let previous_hook = panic::take_hook();

    panic::set_hook(Box::new(move |info| {
        let timestamp = Utc::now();

        let location = info
            .location()
            .map(|location| {
                format!(
                    "{}:{}:{}",
                    location.file(),
                    location.line(),
                    location.column()
                )
            })
            .unwrap_or_else(|| "Unknown".into());

        let backtrace = Backtrace::force_capture();

        let report = format!(
            "PeeHole crash report\n\
             Version: {}\n\
             Timestamp: {}\n\
             Architecture: {}\n\
             Platform: {}\n\
             Location: {}\n\
             \n\
             Backtrace:\n{}\n",
            env!("CARGO_PKG_VERSION"),
            timestamp.to_rfc3339(),
            std::env::consts::ARCH,
            std::env::consts::OS,
            location,
            backtrace,
        );

        if let Some(directory) = &directory {
            let filename = format!(
                "crash-{}-{}.txt",
                timestamp.format("%Y%m%d-%H%M%S"),
                uuid::Uuid::new_v4()
            );

            let path = directory.join(filename);

            if let Ok(mut file) = OpenOptions::new().write(true).create_new(true).open(path) {
                let _ = file.write_all(report.as_bytes());
                let _ = file.sync_all();
            }
        }

        if cfg!(debug_assertions) {
            previous_hook(info);
        }
    }));
}
