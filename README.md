# Slant

A keyboard-driven wallpaper picker for Windows 10 and 11, built in Rust with Direct3D 11 and DirectComposition.

Press `Ctrl + Alt + W`, glide through a strip of slanted cards while the whole screen previews each wallpaper, and press `Enter` to keep one.

![The Slant picker: a strip of slanted wallpaper cards over a full-screen preview](docs/screenshot.jpg)

Slant is based on [Wallpick](https://github.com/tareeqhh/Wallpick) by Tarique (MIT).

## Controls

| Input | Action |
| --- | --- |
| `Ctrl + Alt + W` | Open or close the picker |
| Arrow keys, mouse wheel or touchpad | Browse; hold an arrow to glide |
| `Home` / `End` | Jump to the first or last wallpaper |
| Type / `Backspace` | Filter by file name |
| `Enter`, or click the focused card | Set the wallpaper |
| `Esc` | Clear the filter, then close without changing anything |

## Install

You need [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```powershell
git clone https://github.com/Aayush-0109/Slant.git
cd Slant
cargo build --release
Copy-Item .\target\release\slant.exe .\slant.exe
powershell -ExecutionPolicy Bypass -File .\scripts\setup.ps1
```

Setup asks for your wallpaper folder and whether to start with Windows. `scripts\uninstall.ps1` stops Slant and removes it from startup.

## Wallpapers

Slant reads `%USERPROFILE%\Pictures\Wallpapers` unless you choose another folder. It supports JPG, PNG, WebP, BMP and GIF (as a still image). New files appear the next time you open the picker.

## Settings

Edit `config.ini` next to `slant.exe`. Changes apply the next time you open the picker.

| Setting | Meaning |
| --- | --- |
| `wallpaper_dir` | Folder to read wallpapers from |
| `card_width`, `card_height`, `card_gap` | Card size and spacing |
| `sync_lock_screen` | `true` also sets the lock screen (default `false`) |
| `duration_ms`, `outline_color` | Only used by the `--apply` transition below |

## Command line

| Command | Action |
| --- | --- |
| `slant.exe --hotkey` | Wait in the background for the shortcut |
| `slant.exe --picker` | Open the picker once |
| `slant.exe --warm-thumbs` | Build thumbnails ahead of time |
| `slant.exe --apply <path>` | Set a wallpaper with Wallpick's animated desktop transition |
| `slant.exe --lockscreen <path>` | Set the lock screen only |

## License

MIT. See [LICENSE](LICENSE).
