<div align="center">

<img src="assets/icon.ico" width="100" alt="peehole" />

# peehole

a small floating workspace for your files and text on windows.

![Release](https://img.shields.io/github/v/release/PriyanshuPz/peehole?style=flat-square)
![Downloads](https://img.shields.io/github/downloads/PriyanshuPz/peehole/total?style=flat-square)
![Build](https://img.shields.io/github/actions/workflow/status/PriyanshuPz/peehole/release.yml?style=flat-square)
![Windows](https://img.shields.io/badge/platform-windows-blue?style=flat-square)
![Rust](https://img.shields.io/badge/built_with-rust-orange?style=flat-square)

[Download Peehole](https://github.com/PriyanshuPz/peehole/releases/latest)

</div>

## what is peehole?

the idea is pretty simple. whenever i work with multiple files, i end up opening multiple explorer windows, switching between folders and finding the same files again and again. kaafi annoying tbh.

so i made peehole, a small floating window where i can just drop my files, folders or some text and access them whenever i need.

you can pin the window on top of other apps, drag files in and out, preview images and open it using a global hotkey. closing the window doesn't really close the app, it just goes back to the system tray.

it doesn't copy or move your files when you drop them. it just keeps a reference to their original location. everything stays local on your machine.

## download

you can get the latest version from the [releases page](https://github.com/PriyanshuPz/peehole/releases/latest).

there is a windows installer, a portable zip and also a standalone exe if you just want to try it out.

for now it only supports windows x64. also the app is not signed yet so windows might show you a warning.

## running locally

peehole is written in rust using gpui and a bit of win32 api for windows specific stuff.

make sure you have rust and the required windows build tools installed.

```sh
cargo run
```

if you want to build a release executable:

```sh
cargo build --release
```

i have also added a packaging script which builds the exe, zip and installer together. you will need inno setup installed for this.

```powershell
.\scripts\package.ps1
```

everything will be inside the `dist` folder.

## what's next?

there are still a few things i want to work on like better media previews, persistent workspace and maybe multiple shelves. not really sure how far i want to take this project yet.

i don't want it to become another file manager with a ton of features. just a small utility that makes working with files a bit less annoying.


## Documentation

- [Installation](docs/INSTALLATION.md)
- [Keyboard shortcuts](docs/SHORTCUTS.md)
- [Troubleshooting](docs/TROUBLESHOOTING.md)
- [Development](docs/DEVELOPMENT.md)
- [Releasing](docs/RELEASING.md)
- [Contributing](CONTRIBUTING.md)
- [Support](SUPPORT.md)
- [Security](SECURITY.md)
- [Changelog](CHANGELOG.md)

## status

still in early development. some things might break and there are probably bugs that i haven't noticed yet.

if you find something broken or have an idea, feel free to open an issue.

for now i'm building it for windows only. the goal is to make something that i would actually use everyday, baaki dekhte hain.

a little experiment by [PriyanshuPz](https://github.com/PriyanshuPz).



## License

See the repository's LICENSE file for the applicable terms.