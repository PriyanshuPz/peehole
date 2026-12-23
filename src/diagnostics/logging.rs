use std::{fs, path::PathBuf};

use directories::ProjectDirs;

use tracing_appender::{
    non_blocking::WorkerGuard,
    rolling::{RollingFileAppender, Rotation},
};

use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

pub fn logs_directory() -> std::io::Result<PathBuf> {
    let dirs = ProjectDirs::from("in", "P8labs", "Peehole")
        .ok_or_else(|| std::io::Error::other("Application data directory unavailable"))?;

    let directory = dirs.data_local_dir().join("logs");

    fs::create_dir_all(&directory)?;

    Ok(directory)
}

use std::sync::atomic::{AtomicBool, Ordering};

static LOGGING_ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn is_logging_active() -> bool {
    LOGGING_ACTIVE.load(Ordering::Relaxed)
}

pub fn init_logging() -> anyhow::Result<WorkerGuard> {
    let directory = logs_directory()?;

    let appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("peehole")
        .filename_suffix("log")
        .max_log_files(7)
        .build(directory)?;

    let (writer, guard) = tracing_appender::non_blocking(appender);

    let default_filter = if cfg!(debug_assertions) {
        "warn,peehole=debug"
    } else {
        "warn,peehole=info"
    };

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));

    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(writer)
        .with_ansi(false)
        .with_target(true)
        .with_thread_names(true)
        .with_level(true);

    let console_layer = if cfg!(debug_assertions) {
        Some(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_level(true),
        )
    } else {
        None
    };

    tracing_subscriber::registry()
        .with(filter)
        .with(file_layer)
        .with(console_layer)
        .try_init()?;

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        architecture = std::env::consts::ARCH,
        platform = std::env::consts::OS,
        debug = cfg!(debug_assertions),
        "PeeHole started"
    );

    LOGGING_ACTIVE.store(true, Ordering::Relaxed);

    Ok(guard)
}
