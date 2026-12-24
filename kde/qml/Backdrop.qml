// SPDX-License-Identifier: MIT
import QtQuick
import org.kde.layershell as LayerShell

// Shows the new wallpaper just above the desktop, below panels and windows, while Plasma
// fades it in underneath. This lets the picker leave at once without showing the old one.
Window {
    id: root

    property url source

    signal shown()
    signal finished()

    function cover(preview: url) {
        source = preview;
        fallback.start();
        plasmaFade.start();
    }

    width: Screen.width
    height: Screen.height
    color: "transparent"
    flags: Qt.FramelessWindowHint | Qt.WindowTransparentForInput
    visible: false

    LayerShell.Window.scope: "slant-backdrop"
    LayerShell.Window.layer: LayerShell.Window.LayerBottom
    LayerShell.Window.anchors: LayerShell.Window.AnchorTop | LayerShell.Window.AnchorBottom
        | LayerShell.Window.AnchorLeft | LayerShell.Window.AnchorRight
    LayerShell.Window.exclusionZone: -1
    LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityNone
    LayerShell.Window.wantsToBeOnActiveScreen: true

    onFrameSwapped: {
        if (fallback.running) {
            fallback.stop();
            shown();
        }
    }

    Image {
        id: picture

        anchors.fill: parent
        asynchronous: true
        cache: false
        fillMode: Image.PreserveAspectCrop
        source: root.source
        onStatusChanged: {
            if (status === Image.Ready) {
                root.visible = true;
            }
        }
    }

    Timer {
        id: fallback

        interval: 300
        onTriggered: root.shown()
    }

    SequentialAnimation {
        id: plasmaFade

        // Plasma takes up to 1.3 s to load the picture and fade it in.
        PauseAnimation { duration: 1400 }
        NumberAnimation {
            target: picture
            property: "opacity"
            to: 0
            duration: 200
        }
        ScriptAction { script: root.finished() }
    }
}
