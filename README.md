# peehole

a small floating workspace for your files on windows, written in rust using gpui.

the idea is pretty simple. whenever i work with multiple files, i end up opening multiple explorer windows, switching between folders and finding the same files again and again. kaafi annoying tbh.

peehole is a small window where you can just drop your files from anywhere, keep them for a while and access them whenever needed.

it doesn't copy or move your files when you drop them. it just keeps a reference to their original location.

## features

- borderless floating window
- drag and drop files and folders
- pin the window to keep it always on top
- acrylic background
- local and lightweight

## things i want to add

- global hotkey to show/hide the window
- drag files out to other applications
- file previews and thumbnails
- persistent workspace
- system tray integration
- customisation and settings

## built with

- rust
- gpui
- win32 api

## running locally

make sure you have rust and the required windows build tools installed.

```sh
cargo run
```

## status

still in early development. a lot of things are missing and some things might break.

for now, i'm building it for windows only. the goal is to make a small utility that i would actually use every day, baaki dekhte hain.

a little experiment by P8labs.