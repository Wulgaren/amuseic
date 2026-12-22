import QtQuick
import QtTest
import "../../qml/components" as Components

Item {
    id: host
    width: 400
    height: 700

    QtObject {
        id: bridge
        property bool autoplay_enabled: true
        property int current_index: 0
        property string upcoming_json: "[]"
        property bool upcoming_has_more: false
        property string history_json: "[]"
        property string queue_context_title: ""
        property string track_album: ""
        property var calls: []
        function show_upcoming(count) { calls = calls.concat([["show_upcoming", count]]) }
        function move_queue_items(indices, slot) { calls = calls.concat([["move", indices, slot]]) }
        function remove_queue_items(indices) { calls = calls.concat([["remove", indices]]) }
        function play_queue_index(index) { calls = calls.concat([["play", index]]) }
    }

    Components.AppleQueueView {
        id: view
        anchors.fill: parent
        playerBridge: bridge
        panelOpen: true
    }

    TestCase {
        name: "QueueView"
        when: windowShown

        function entries(count, autoplay) {
            const out = []
            for (let i = 1; i <= count + autoplay; i++) {
                out.push({ queueIndex: i, item: { id: "i." + i, title: "Song " + i, artist_name: "Artist", album_name: "Album " + i, is_autoplay: i > count } })
            }
            return out
        }
        function find(item, match, out) {
            for (const child of item.children) {
                if (match(child)) out.push(child)
                find(child, match, out)
            }
            return out
        }
        function rows() {
            return find(view, c => "itemObj" in c && "queueIndex" in c && c.visible, [])
        }
        function row(queueIndex) {
            return rows().find(r => r.queueIndex === queueIndex)
        }
        function flick() {
            return find(view, c => "contentY" in c && "flickableDirection" in c, [])[0]
        }
        function show(count, autoplay, history, hasMore) {
            view.clearSelection()
            bridge.history_json = JSON.stringify(entries(history, 0).map(e => e.item))
            bridge.upcoming_has_more = hasMore
            bridge.upcoming_json = JSON.stringify(entries(count, autoplay))
            wait(50)
            view.snapToAnchor()
            wait(50)
            bridge.calls = []
        }

        function test_a_long_queue_creates_few_rows() {
            show(5000, 0, 0, false)
            verify(rows().length < 80, "created " + rows().length)
            compare(row(1).itemObj.title, "Song 1")
        }

        function test_scrolling_shows_the_rows_at_that_position() {
            show(5000, 0, 0, false)
            const top = row(1).mapToItem(flick().contentItem, 0, 0).y
            flick().contentY = top + 3000 * view.trackRowHeight
            wait(50)
            for (let i = 3001; i < 3010; i++) {
                compare(row(i).itemObj.title, "Song " + i)
                compare(row(i).mapToItem(flick().contentItem, 0, 0).y, top + (i - 1) * view.trackRowHeight)
            }
        }

        function test_sections_follow_each_other() {
            show(3, 2, 2, false)
            const y = r => r.mapToItem(flick().contentItem, 0, 0).y
            const history = rows().filter(r => r.isHistory)
            compare(history.length, 2)
            verify(y(history[1]) < y(row(1)))
            compare(y(row(3)) - y(row(1)), 2 * view.trackRowHeight)
            verify(y(row(4)) >= y(row(3)) + view.trackRowHeight + view.autoplayHeaderHeight)
        }

        function test_more_tracks_are_requested_near_the_end() {
            show(200, 0, 0, true)
            compare(bridge.calls.length, 0)
            flick().contentY = 190 * view.trackRowHeight
            wait(50)
            compare(bridge.calls, [["show_upcoming", 400]])
        }

        function test_dragging_moves_a_track() {
            show(10, 0, 0, false)
            const source = row(2)
            mousePress(source, 100, 20)
            for (let step = 1; step <= 10; step++) mouseMove(source, 100, 20 + step * view.trackRowHeight * 0.3, 10)
            mouseRelease(source, 100, 20 + view.trackRowHeight * 3)
            compare(bridge.calls, [["move", "2", 5]])
        }

        function test_a_dragged_track_survives_scrolling() {
            show(500, 0, 0, false)
            const source = row(2)
            view.beginDrag(2, source.itemObj, 100, 10)
            flick().contentY = 300 * view.trackRowHeight
            wait(50)
            compare(source.queueIndex, 2)
            for (let i = 302; i < 310; i++) verify(row(i), "row " + i + " is rendered")
            view.cancelDrag()
        }

        function test_selection_drops_tracks_that_left_the_queue() {
            show(10, 0, 0, false)
            view.selectSingle(8)
            view.extendSelectionTo(10)
            compare(view.selectedQueueIndices, [8, 9, 10])
            bridge.upcoming_json = JSON.stringify(entries(9, 0))
            compare(view.selectedQueueIndices, [8, 9])
            view.deleteSelection()
            compare(bridge.calls, [["remove", "8,9"]])
        }
    }
}
