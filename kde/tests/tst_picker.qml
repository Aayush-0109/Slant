// SPDX-License-Identifier: MIT
import QtQuick
import QtTest
import Slant

Item {
    id: root

    width: 1920
    height: 1080

    Rectangle {
        anchors.fill: parent
        color: "black"
    }

    component FakeWallpaper: QtObject {
        property string current: testLibrary.paths[1]
        property var requests: []

        signal applied()
        signal failed(string reason)

        function apply(path) {
            requests.push(path);
        }
    }

    Component { id: fakeWallpaper; FakeWallpaper {} }
    Component {
        id: pickerComponent

        Picker {
            library: testLibrary
            anchors.fill: parent
            screenPixels: Qt.size(320, 180)
        }
    }
    Component {
        id: cardComponent

        Card {
            thumbnail: testLibrary.thumbnail(testLibrary.paths[0])
            slope: 0.17
            emphasis: 1
            width: 300
            height: 200
        }
    }
    SignalSpy { id: finished; signalName: "finished" }
    SignalSpy { id: applied; signalName: "applied" }
    SignalSpy { id: ready; signalName: "ready" }

    TestCase {
        name: "Picker"
        when: windowShown

        property Picker picker
        property FakeWallpaper wallpaper

        function init() {
            failOnWarning(/TypeError|ReferenceError/);
            testLibrary.filter = "";
            wallpaper = createTemporaryObject(fakeWallpaper, root);
            picker = createTemporaryObject(pickerComponent, root, { wallpaper: wallpaper });
            ready.target = null;
            ready.clear();
            ready.target = picker;
            finished.target = picker;
            finished.clear();
            applied.target = picker;
            applied.clear();
            picker.forceActiveFocus();
            picker.open();
        }

        function test_startsOnTheCurrentWallpaper() {
            compare(picker.selected, 1);
            compare(picker.position, 1);
            tryCompare(ready, "count", 1);
        }

        function test_tapMovesOneCard() {
            keyClick(Qt.Key_Right);
            compare(picker.selected, 2);
            wait(250);
            compare(picker.selected, 2);
            tryCompare(picker, "position", 2);
        }

        function test_holdGlidesAndStopsAtTheEnd() {
            keyPress(Qt.Key_Right);
            tryCompare(picker, "selected", 4, 1500);
            wait(200);
            compare(picker.selected, 4);
            keyRelease(Qt.Key_Right);
        }

        function test_releaseStopsTheGlide() {
            keyPress(Qt.Key_Right);
            keyRelease(Qt.Key_Right);
            keyClick(Qt.Key_Left);
            wait(300);
            compare(picker.selected, 1);
        }

        function test_homeAndEnd() {
            keyClick(Qt.Key_End);
            compare(picker.selected, 4);
            keyClick(Qt.Key_Home);
            compare(picker.selected, 0);
            keyClick(Qt.Key_Left);
            compare(picker.selected, 0);
        }

        function test_typingFiltersAndEscapeClearsFirst() {
            keyClick("t");
            keyClick("r");
            compare(testLibrary.filter, "tr");
            compare(picker.count, 1);
            keyClick(Qt.Key_Backspace);
            compare(testLibrary.filter, "t");
            keyClick(Qt.Key_Escape);
            compare(testLibrary.filter, "");
            compare(picker.count, 5);
            compare(finished.count, 0);
            keyClick(Qt.Key_Escape);
            tryCompare(finished, "count", 1);
            compare(wallpaper.requests.length, 0);
        }

        function test_filterWithNoMatches() {
            keyClick("z");
            compare(picker.count, 0);
            keyClick(Qt.Key_Return);
            keyClick(Qt.Key_Right);
            compare(wallpaper.requests.length, 0);
            verify(findChild(picker, "status").text.includes("z"));
        }

        function test_enterAppliesOnceThenCloses() {
            keyClick(Qt.Key_Right);
            keyClick(Qt.Key_Return);
            keyClick(Qt.Key_Return);
            compare(wallpaper.requests, [testLibrary.paths[2]]);
            compare(finished.count, 0);
            wallpaper.applied();
            compare(applied.count, 1);
            compare(finished.count, 0);
            picker.leave();
            tryCompare(finished, "count", 1);
        }

        function test_enterOnTheCurrentWallpaperJustCloses() {
            keyClick(Qt.Key_Return);
            tryCompare(finished, "count", 1);
            compare(wallpaper.requests.length, 0);
        }

        function test_failureKeepsThePickerOpen() {
            keyClick(Qt.Key_Right);
            keyClick(Qt.Key_Return);
            wallpaper.failed("Plasma is not running");
            verify(findChild(picker, "status").text.includes("Plasma is not running"));
            keyClick(Qt.Key_Right);
            compare(picker.selected, 3);
            compare(finished.count, 0);
        }

        function test_clickSelectsThenApplies() {
            const next = picker.width / 2 + picker.cardOffset(1);
            mouseClick(picker, next, picker.stripCenter);
            compare(picker.selected, 2);
            tryCompare(picker, "position", 2);
            mouseClick(picker, picker.width / 2, picker.stripCenter);
            compare(wallpaper.requests, [testLibrary.paths[2]]);
        }

        function test_clickFollowsTheSlant() {
            const top = picker.stripCenter - picker.cardHeight * 0.45;
            const leftEdge = picker.width / 2 - picker.cardWidth / 2;
            compare(picker.indexAt(leftEdge + 8, picker.stripCenter), 1);
            verify(picker.indexAt(leftEdge + 8, top) !== 1);
            compare(picker.indexAt(10, 10), -1);
        }

        function test_cardShaderIsBundled() {
            const card = createTemporaryObject(cardComponent, root);
            const request = new XMLHttpRequest();
            request.open("GET", card.shader, false);
            request.send();
            verify(request.response.length > 0);
        }

        function test_olderPreviewsStayHiddenWhileFadingOut() {
            tryCompare(picker, "opacity", 1);
            keyClick(Qt.Key_Right);
            wait(400);
            keyClick(Qt.Key_Right);
            wait(400);
            picker.cardsGone = 1;
            picker.opacity = 0.5;
            const image = grabImage(root);
            fuzzyCompare(image.blue(960, 300), 128, 6);
            fuzzyCompare(image.green(960, 300), 0, 6);
            fuzzyCompare(image.red(960, 300), 0, 6);
        }

        function test_wheel() {
            mouseWheel(picker, 100, 100, 0, -120);
            compare(picker.selected, 2);
            mouseWheel(picker, 100, 100, 0, 120);
            compare(picker.selected, 1);
        }
    }
}
