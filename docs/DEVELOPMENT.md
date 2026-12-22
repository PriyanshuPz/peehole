# Development

Use Windows x64, Rust stable with the MSVC toolchain, Visual Studio Build Tools with Desktop development with C++, a Windows SDK and Git. Inno Setup 6 is required for packaging.

```powershell
git clone https://github.com/priyanshupz/peehole.git
cd peehole
rustup target add x86_64-pc-windows-msvc
rustup component add rustfmt clippy
cargo run --locked --target x86_64-pc-windows-msvc
```

The application uses Rust, GPUI and native Windows APIs. Keep platform-specific operations separate from UI and workspace logic where possible. Keep GPUI dependency versions aligned.

Run the checks in [CONTRIBUTING.md](../CONTRIBUTING.md) before submitting changes. Test native drag and drop, tray behaviour, global shortcuts, search, persistence and overlays manually when relevant. CI does not replace interactive desktop testing.

Build a production executable with `cargo build --release --locked --target x86_64-pc-windows-msvc`. Package it using `./scripts/package.ps1 -SkipBuild` after a successful build, or run the script without the flag to build and package together.
