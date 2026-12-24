# Slant

A keyboard-driven wallpaper picker for Windows and KDE Plasma.

- **Windows 10 and 11:** Rust with Direct3D 11 and DirectComposition, in this folder.
- **KDE Plasma 6:** C++ with Qt Quick, in [`kde/`](kde).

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

## Install on Windows

For Linux, see [`kde/README.md`](kde/README.md).

You need [Rust](https://rustup.rs) and the Visual Studio C++ build tools.

```powershell
git clone https://github.com/Aayush-0109/Slant.git
cd Slant
cargo build --release
Copy-Item .\target\release\slant.exe .\slant.exe
powershell -ExecutionPolicy Bypass -File .\scripts\setup.ps1
```

Setup asks for your wallpaper folder and whether to start with Windows. `scripts\uninstall.ps1` stops Slant and removes it from startup.

## Performance

Measured on 24 December 2026 with 7 wallpapers and thumbnails already built. Values are medians of 8 runs on Windows and 13 on KDE.

| | Windows | KDE Plasma |
| --- | --- | --- |
| Program start to window shown | 65 ms | 131 ms |
| Close, including the fade | 251 ms | 253 ms |
| Private memory while open | 95 MB | 69 MB |
| CPU while open and still | 0% | 0% |
| Memory while closed | 1.5 MB | none, nothing runs |
| Program size | 1.5 MB | 0.5 MB, plus the system Qt |

The laptops differ, so this compares two setups, not two languages:

- **Windows 11:** Core 5 210H, Intel graphics, 1920×1200 at 60 Hz, maximum performance power plan.
- **Fedora 44:** Core i7-13620H, 1920×1080, balanced power profile.

Both were plugged in. On Windows, "shown" is when the window becomes visible; on KDE, it is when the first frame is drawn. Graphics memory is not included.

## Wallpapers

On Windows, Slant reads `%USERPROFILE%\Pictures\Wallpapers` unless you choose another folder. It supports JPG, PNG, WebP, BMP and GIF (as a still image). New files appear the next time you open the picker.

## Settings on Windows

Edit `config.ini` next to `slant.exe`. Changes apply the next time you open the picker.

| Setting | Meaning |
| --- | --- |
| `wallpaper_dir` | Folder to read wallpapers from |
| `card_width`, `card_height`, `card_gap` | Card size and spacing |
| `sync_lock_screen` | `true` also sets the lock screen (default `false`) |
| `duration_ms`, `outline_color` | Only used by the `--apply` transition below |

## Command line on Windows

| Command | Action |
| --- | --- |
| `slant.exe --hotkey` | Wait in the background for the shortcut |
| `slant.exe --picker` | Open the picker once |
| `slant.exe --warm-thumbs` | Build thumbnails ahead of time |
| `slant.exe --apply <path>` | Set a wallpaper with Wallpick's animated desktop transition |
| `slant.exe --lockscreen <path>` | Set the lock screen only |

## License

MIT. See [LICENSE](LICENSE).
