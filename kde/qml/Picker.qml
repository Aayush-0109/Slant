// SPDX-License-Identifier: MIT
pragma ComponentBehavior: Bound

import QtQuick

FocusScope {
    id: root

    required property var library
    required property var wallpaper
    required property size screenPixels

    readonly property int count: library.paths.length
    readonly property string selectedPath: count > 0 ? library.paths[selected] : ""
    property int selected: 0
    property bool loaded: false
    property bool leaving: false
    property string message: ""

    // Where the strip is scrolled to, in cards. It follows `selected` on a spring.
    property real position: 0
    property real velocity: 0

    readonly property real unit: height / 1200
    readonly property real cardWidth: 520 * unit
    readonly property real cardHeight: 300 * unit
    readonly property real cardGap: 14 * unit
    readonly property real sideWidth: cardWidth * 0.24
    readonly property real sideHeight: cardHeight * 0.86
    readonly property real slope: 0.17
    readonly property real stripCenter: height * 0.70
    readonly property int reach: Math.min(12, Math.ceil((width - cardWidth) / 2 / (sideWidth + cardGap)) + 1)

    property real introTime: 0
    property real cardsGone: 0

    signal ready()
    // The wallpaper is set. The picker stays up until leave() is called.
    signal applied()
    signal finished()

    function select(index: int) {
        if (!leaving && count > 0) {
            message = "";
            selected = Math.max(0, Math.min(count - 1, index));
        }
    }

    function dismiss() {
        if (!leaving) {
            leaving = true;
            hold.stop();
            closing.start();
        }
    }

    function leave() {
        closing.fadeDuration = 320;
        closing.start();
    }

    function applySelected() {
        if (leaving || count === 0) {
            return;
        }
        if (selectedPath === wallpaper.current) {
            dismiss();
            return;
        }
        leaving = true;
        hold.stop();
        cardsLeaving.start();
        wallpaper.apply(selectedPath);
    }

    function setFilter(text: string) {
        const previous = selectedPath;
        library.filter = text;
        message = "";
        selected = Math.max(0, library.paths.indexOf(previous));
        position = selected;
        velocity = 0;
    }

    // Distance from the middle card's centre, for a card `offset` places away.
    function cardOffset(offset: real): real {
        const first = (cardWidth + sideWidth) / 2 + cardGap;
        const distance = Math.abs(offset);
        return Math.sign(offset) * (distance <= 1
            ? distance * first
            : first + (distance - 1) * (sideWidth + cardGap));
    }

    function indexAt(x: real, y: real): int {
        const across = x - width / 2 + slope * (y - stripCenter);
        for (let index = Math.max(0, selected - reach); index <= Math.min(count - 1, selected + reach); ++index) {
            const emphasis = Math.max(0, 1 - Math.abs(index - position));
            const halfWidth = (sideWidth + (cardWidth - sideWidth) * emphasis) / 2;
            const halfHeight = (sideHeight + (cardHeight - sideHeight) * emphasis) / 2;
            if (Math.abs(across - cardOffset(index - position)) <= halfWidth
                    && Math.abs(y - stripCenter) <= halfHeight) {
                return index;
            }
        }
        return -1;
    }

    function showPreview() {
        if (loaded && selectedPath.length > 0) {
            previews.show(library.thumbnail(selectedPath), library.preview(selectedPath, screenPixels));
        }
    }

    focus: true
    opacity: 0
    // Fades as one picture. Otherwise older previews show through the newest one.
    layer.enabled: opacity < 1

    onSelectedPathChanged: showPreview()

    Component.onCompleted: {
        selected = Math.max(0, library.paths.indexOf(wallpaper.current));
        position = selected;
        loaded = true;
        showPreview();
        if (count === 0) {
            root.ready();
        }
    }

    function open() {
        opening.start();
    }

    Keys.onPressed: event => {
        event.accepted = true;
        switch (event.key) {
        case Qt.Key_Left:
        case Qt.Key_Right:
            if (!event.isAutoRepeat) {
                hold.begin(event.key === Qt.Key_Left ? -1 : 1);
            }
            break;
        case Qt.Key_Home:
            select(0);
            break;
        case Qt.Key_End:
            select(count - 1);
            break;
        case Qt.Key_Return:
        case Qt.Key_Enter:
            applySelected();
            break;
        case Qt.Key_Escape:
            if (library.filter.length > 0 && !leaving) {
                setFilter("");
            } else {
                dismiss();
            }
            break;
        case Qt.Key_Backspace:
            if (!leaving) {
                setFilter(library.filter.slice(0, -1));
            }
            break;
        default:
            if (!leaving && event.text.length > 0 && event.text >= " "
                    && !(event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))) {
                setFilter(library.filter + event.text);
            } else {
                event.accepted = false;
            }
        }
    }
    Keys.onReleased: event => {
        if (!event.isAutoRepeat && (event.key === Qt.Key_Left || event.key === Qt.Key_Right)) {
            hold.end(event.key === Qt.Key_Left ? -1 : 1);
        }
    }
    onActiveFocusChanged: {
        if (!activeFocus) {
            hold.stop();
        }
    }

    Connections {
        target: root.wallpaper

        function onApplied() {
            root.applied();
        }

        function onFailed(reason) {
            cardsLeaving.stop();
            root.cardsGone = 0;
            root.leaving = false;
            root.message = qsTr("Could not set the wallpaper: %1").arg(reason);
        }
    }

    Timer {
        id: hold

        readonly property int firstDelay: 180
        readonly property int stepDelay: 85
        property int direction: 0

        function begin(newDirection: int) {
            direction = newDirection;
            root.select(root.selected + direction);
            interval = firstDelay;
            restart();
        }

        function end(oldDirection: int) {
            if (direction === oldDirection) {
                stop();
            }
        }

        repeat: true
        onTriggered: {
            interval = stepDelay;
            root.select(root.selected + direction);
        }
    }

    FrameAnimation {
        readonly property real stiffness: 15

        running: root.position !== root.selected
        onTriggered: {
            // Exact step of a critically damped spring, so it moves the same at any refresh rate.
            const time = Math.min(frameTime, 0.05);
            const offset = root.position - root.selected;
            const pull = (root.velocity + stiffness * offset) * time;
            const decay = Math.exp(-stiffness * time);
            root.velocity = (root.velocity - stiffness * pull) * decay;
            root.position = root.selected + (offset + pull) * decay;
            if (Math.abs(root.position - root.selected) < 0.0005 && Math.abs(root.velocity) < 0.005) {
                root.velocity = 0;
                root.position = root.selected;
            }
        }
    }

    ParallelAnimation {
        id: opening

        NumberAnimation { target: root; property: "opacity"; to: 1; duration: 240; easing.type: Easing.OutCubic }
        NumberAnimation { target: root; property: "introTime"; to: 900; duration: 900 }
    }

    NumberAnimation {
        id: cardsLeaving

        target: root
        property: "cardsGone"
        to: 1
        duration: 200
        easing.type: Easing.InOutCubic
    }

    SequentialAnimation {
        id: closing

        property int fadeDuration: 170

        NumberAnimation {
            target: root
            property: "opacity"
            to: 0
            duration: closing.fadeDuration
            easing.type: Easing.InOutCubic
        }
        ScriptAction { script: root.finished() }
    }

    PreviewStack {
        id: previews

        anchors.fill: parent
        onFirstShown: root.ready()
    }

    Rectangle {
        anchors.fill: parent
        opacity: 1 - root.cardsGone
        gradient: Gradient {
            GradientStop { position: 0.0; color: "#40000000" }
            GradientStop { position: 0.45; color: "#33000000" }
            GradientStop { position: 1.0; color: "#c4000000" }
        }
    }

    Repeater {
        id: cards

        readonly property int first: Math.round(root.position) - root.reach

        model: 2 * root.reach + 1

        Card {
            id: card

            required property int index

            // Each card keeps its wallpaper while it is on screen and takes a new one only
            // when it wraps around to the other end, so long lists stay cheap.
            readonly property int item: cards.first
                + (((index - cards.first) % cards.count) + cards.count) % cards.count
            readonly property bool used: item >= 0 && item < root.count
            readonly property real offset: item - root.position
            readonly property real intro: {
                const progress = Math.max(0, Math.min(1, (root.introTime - Math.abs(offset) * 30) / 420));
                return 1 - Math.pow(1 - progress, 3);
            }

            visible: used && opacity > 0
            thumbnail: used ? root.library.thumbnail(root.library.paths[item]) : ""
            coverWidth: root.cardWidth + root.slope * root.cardHeight
            slope: root.slope
            emphasis: Math.max(0, 1 - Math.abs(offset))
            opacity: intro * (1 - root.cardsGone) * Math.max(0, 1 - Math.pow(Math.abs(offset) / root.reach, 3))
            width: root.sideWidth + (root.cardWidth - root.sideWidth) * emphasis
            height: root.sideHeight + (root.cardHeight - root.sideHeight) * emphasis
            x: root.width / 2 + root.cardOffset(offset) - width / 2
            y: root.stripCenter - height / 2 + 46 * root.unit * (1 - intro + root.cardsGone)
            z: emphasis
        }
    }

    Text {
        objectName: "status"
        anchors.horizontalCenter: parent.horizontalCenter
        y: root.stripCenter + root.cardHeight / 2 + 26 * root.unit
        opacity: (1 - root.cardsGone) * 0.8
        color: "white"
        font.pixelSize: Math.max(13, 15 * root.unit)
        text: {
            if (root.message.length > 0) {
                return root.message;
            }
            if (root.count === 0) {
                return root.library.filter.length > 0
                    ? qsTr("Nothing matches “%1”").arg(root.library.filter)
                    : qsTr("No wallpapers in %1").arg(root.library.folder);
            }
            const place = qsTr("%1 / %2").arg(root.selected + 1).arg(root.count);
            return root.library.filter.length > 0 ? "“" + root.library.filter + "”   " + place : place;
        }
    }

    WheelHandler {
        property real travelled: 0

        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
        orientation: Qt.Vertical
        target: null
        onWheel: event => {
            const delta = Math.abs(event.angleDelta.x) > Math.abs(event.angleDelta.y)
                ? event.angleDelta.x : event.angleDelta.y;
            travelled += delta;
            const steps = Math.trunc(travelled / 120);
            if (steps !== 0) {
                travelled -= steps * 120;
                root.select(root.selected - steps);
            }
        }
    }

    TapHandler {
        onTapped: eventPoint => {
            const index = root.indexAt(eventPoint.position.x, eventPoint.position.y);
            if (index >= 0 && index === root.selected) {
                root.applySelected();
            } else if (index >= 0) {
                root.select(index);
            }
        }
    }
}
