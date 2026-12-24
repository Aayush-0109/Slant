# Slant for KDE Plasma

The same picker for KDE Plasma 6 on Wayland, built with C++ and Qt Quick. It starts when you press the shortcut and exits when it closes, so nothing runs in the background.

![Slant on KDE Plasma](../docs/kde.jpg)

The controls are the same as [on Windows](../README.md#controls).

## Install

On Fedora:

```bash
sudo dnf install cmake ninja-build gcc-c++ qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtshadertools kf6-kconfig-devel layer-shell-qt
git clone https://github.com/Aayush-0109/Slant.git
cd Slant/kde
cmake -B build -G Ninja -DCMAKE_INSTALL_PREFIX="$HOME/.local"
cmake --build build
cmake --install build
```

Other distributions need the same packages under their own names.

`Ctrl + Alt + W` works after installing. If it does not, sign out and back in. To change it, open **System Settings > Keyboard > Shortcuts > Slant**.

To uninstall, run `xargs rm < build/install_manifest.txt` in the `kde` folder.

## Settings

Slant reads `~/Pictures/Wallpapers`. To change its settings, create `~/.config/slantrc`:

```ini
[General]
Folder=/path/to/wallpapers
SyncLockScreen=true
MatchClockWidget=true
```

Both options are off by default:

- `SyncLockScreen` also sets the lock screen.
- `MatchClockWidget` recolours the [Modern Clock](https://store.kde.org/p/2135653) desktop widget to suit each wallpaper you apply.

`slant --folder <path>` shows another folder once.

Screen-sized copies of your wallpapers are kept in `~/.cache/slant`.

## Tests

```bash
ctest --test-dir build --output-on-failure
```
