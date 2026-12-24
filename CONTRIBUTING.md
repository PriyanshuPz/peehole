# Contributing

Bug fixes, documentation improvements and useful feature proposals are welcome. For larger changes, open an issue first so we can agree on the scope.

Fork the repository, create a branch, and follow the [development guide](docs/DEVELOPMENT.md). Keep changes focused and avoid unrelated formatting or refactoring. Add tests for changed logic where practical.

Before opening a pull request, run:

```powershell
cargo fmt --all -- --check
cargo check --locked --all-targets --target x86_64-pc-windows-msvc
cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo test --locked --target x86_64-pc-windows-msvc
```

For UI changes, include screenshots and describe manual testing. For native Windows changes, describe the Windows version and interactions tested. Never commit personal workspace data, credentials, signing keys or generated distribution files.

By contributing, you agree that your contribution is distributed under the repository's applicable license. Check LICENSE before submitting.
