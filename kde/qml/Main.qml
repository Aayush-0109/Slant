// SPDX-License-Identifier: MIT
import QtQuick
import org.kde.layershell as LayerShell

Window {
    id: root

    required property Library library
    required property Wallpaper wallpaper

    function dismiss() {
        picker.dismiss();
    }

    function present() {
        if (!visible) {
            visible = true;
            picker.open();
        }
    }

    width: Screen.width
    height: Screen.height
    color: "transparent"
    flags: Qt.FramelessWindowHint
    visible: false

    LayerShell.Window.scope: "slant"
    LayerShell.Window.layer: LayerShell.Window.LayerOverlay
    LayerShell.Window.anchors: LayerShell.Window.AnchorTop | LayerShell.Window.AnchorBottom
        | LayerShell.Window.AnchorLeft | LayerShell.Window.AnchorRight
    LayerShell.Window.exclusionZone: -1
    LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityExclusive
    LayerShell.Window.wantsToBeOnActiveScreen: true

    Picker {
        id: picker

        anchors.fill: parent
        library: root.library
        wallpaper: root.wallpaper
        screenPixels: Qt.size(Math.round(Screen.width * Screen.devicePixelRatio),
            Math.round(Screen.height * Screen.devicePixelRatio))
        onReady: root.present()
        onApplied: backdrop.cover(root.library.preview(selectedPath, screenPixels))
        onFinished: {
            if (backdrop.source.toString().length > 0) {
                root.visible = false;
            } else {
                Qt.quit();
            }
        }
    }

    Backdrop {
        id: backdrop

        onShown: picker.leave()
        onFinished: Qt.quit()
    }

    // Opens anyway if the first picture is slow to load.
    Timer {
        interval: 700
        running: true
        onTriggered: root.present()
    }
}
