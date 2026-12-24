// SPDX-License-Identifier: MIT
pragma ComponentBehavior: Bound

import QtQuick

// Fades each new wallpaper in over the last one. It has enough layers that a fast glide never
// has to reuse one that is still visible.
Item {
    id: root

    property int fadeDuration: 300
    property bool started: false
    property int topLayer: -1
    property int order: 0

    signal firstShown()

    function show(thumbnail: url, preview: url) {
        topLayer = (topLayer + 1) % layers.count;
        (layers.itemAt(topLayer) as Layer).load(thumbnail, preview, ++order);
    }

    component Layer: Item {
        id: layer

        property bool waiting: false
        // The very first picture sits over the same wallpaper on the desktop, so it must be sharp.
        readonly property bool ready: sharp.status === Image.Ready
            || (root.started && quick.status === Image.Ready)

        function load(thumbnail: url, preview: url, depth: int) {
            fade.stop();
            opacity = 0;
            z = depth;
            waiting = true;
            quick.source = thumbnail;
            sharp.source = preview;
            reveal();
        }

        function reveal() {
            if (!waiting || !ready) {
                return;
            }
            waiting = false;
            if (root.started) {
                fade.start();
            } else {
                opacity = 1;
                root.started = true;
                root.firstShown();
            }
        }

        opacity: 0
        visible: opacity > 0
        onReadyChanged: reveal()

        NumberAnimation {
            id: fade

            target: layer
            property: "opacity"
            to: 1
            duration: root.fadeDuration
            easing.type: Easing.OutCubic
        }

        Image {
            id: quick

            anchors.fill: parent
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
        }

        Image {
            id: sharp

            anchors.fill: parent
            asynchronous: true
            cache: false
            fillMode: Image.PreserveAspectCrop
        }
    }

    Repeater {
        id: layers

        model: 5

        Layer {
            anchors.fill: parent
        }
    }
}
