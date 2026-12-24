// SPDX-License-Identifier: MIT
import QtQuick

Item {
    id: root

    required property url thumbnail
    required property real slope
    // 0 for a card at the side, 1 for the card in the middle.
    required property real emphasis

    readonly property real shadowRoom: 34
    readonly property alias shader: effect.fragmentShader
    property alias coverWidth: picture.coverWidth

    ShaderEffect {
        id: effect

        readonly property Image source: picture
        readonly property real slope: root.slope
        readonly property real radius: 14
        readonly property real emphasis: root.emphasis
        readonly property size itemSize: Qt.size(width, height)
        readonly property size cardSize: Qt.size(root.width, root.height)
        readonly property size pictureSize: Qt.size(picture.width, picture.height)
        property real loaded: picture.status === Image.Ready ? 1 : 0

        Behavior on loaded {
            NumberAnimation { duration: 140 }
        }

        anchors.centerIn: parent
        width: root.width + root.slope * root.height + 2 * root.shadowRoom
        height: root.height + 2 * root.shadowRoom
        fragmentShader: "qrc:/qt/qml/Slant/card.frag.qsb"
    }

    Image {
        id: picture

        // Covers the widest card at any height, so a card reveals more of the picture as it opens.
        readonly property real aspect: status === Image.Ready ? implicitWidth / implicitHeight : 16 / 9
        property real coverWidth: 0

        visible: false
        source: root.thumbnail
        asynchronous: true
        mipmap: true
        height: Math.max(root.height, coverWidth / aspect)
        width: height * aspect
    }
}
