import QtQuick
import QtTest
import "../../qml/components" as Components

Item {
    id: harness
    width: 100
    height: 100

    Window {
        id: tile
        x: 200
        y: 200
        width: 300
        height: 160
        flags: Qt.Window | Qt.FramelessWindowHint
        visible: true

        Item {
            id: surface
            anchors.fill: parent

            Components.WindowDragHandler { id: handler }

            MouseArea {
                id: button
                property int clicks: 0
                anchors.fill: parent
                onClicked: clicks++
            }
        }
    }

    TestCase {
        name: "WindowDragHandler"
        when: windowShown && tile.visible

        function init() {
            tile.x = 200
            tile.y = 200
            button.clicks = 0
            handler.enabled = true
        }

        // The window follows the pointer, so its local position returns to the press point after every move.
        function dragBy(steps, dx, dy) {
            mousePress(surface, 50, 50)
            for (let i = 0; i < steps; i++) {
                const p = surface.mapFromGlobal(startX + dx * (i + 1), startY + dy * (i + 1))
                mouseMove(surface, p.x, p.y, 10, Qt.LeftButton)
            }
            const end = surface.mapFromGlobal(startX + dx * steps, startY + dy * steps)
            mouseRelease(surface, end.x, end.y)
        }
        readonly property int startX: 250
        readonly property int startY: 250

        function test_framelessWindowFollowsPointer() {
            if (Qt.platform.os !== "osx") skip("other platforms use startSystemMove")
            dragBy(10, 12, 7)
            compare(tile.x, 320)
            compare(tile.y, 270)
            compare(button.clicks, 0)
        }

        function test_clickStillReachesControl() {
            mouseClick(surface, 50, 50)
            compare(button.clicks, 1)
            compare(tile.x, 200)
        }

        function test_disabledHandlerLeavesWindow() {
            handler.enabled = false
            dragBy(10, 12, 7)
            compare(tile.x, 200)
        }
    }
}
