use std::env;
use winresource::{VersionInfo, WindowsResource};

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let version = env!("CARGO_PKG_VERSION");

    let major: u64 = env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap();
    let minor: u64 = env!("CARGO_PKG_VERSION_MINOR").parse().unwrap();
    let patch: u64 = env!("CARGO_PKG_VERSION_PATCH").parse().unwrap();

    assert!(major <= 65535 && minor <= 65535 && patch <= 65535);

    let numeric_version = (major << 48) | (minor << 32) | (patch << 16);

    let mut res = WindowsResource::new();

    res.set_icon("assets/icon.ico");

    res.set("ProductName", "PeeHole");
    res.set("FileDescription", env!("CARGO_PKG_DESCRIPTION"));
    res.set("CompanyName", "P8labs");
    res.set("LegalCopyright", "Copyright (C) 2026 P8labs");
    res.set("OriginalFilename", "PeeHole.exe");
    res.set("InternalName", "PeeHole");
    res.set("ProductVersion", version);
    res.set("FileVersion", &format!("{major}.{minor}.{patch}.0"));

    res.set_version_info(VersionInfo::PRODUCTVERSION, numeric_version);

    res.set_version_info(VersionInfo::FILEVERSION, numeric_version);

    res.compile().expect("Failed to compile Windows resources");
}
