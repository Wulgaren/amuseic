import QtQuick
import QtTest
import "../../qml/overlays"

Item {
    id: root
    width: 400
    height: 700

    QtObject {
        id: player

        property string upcoming_json: "[]"
        property bool upcoming_has_more: true
        property var requested: []

        property bool has_track: true
        property string track_id: "i.now"
        property string track_title: "Now"
        property string track_artist: "Artist"
        property string track_album: "Album"
        property string track_kind: "songs"
        property string track_artwork_url: ""
        property int position_ms: 0
        property int duration_ms: 200000
        property real progress: 0
        property real volume: 1
        property bool is_muted: false
        property bool is_playing: false
        property bool is_loading: false
        property bool is_shuffled: false
        property int repeat_mode: 0

        function show_upcoming(count) {
            requested = requested.concat(count)
        }
    }

    function setUpcoming(count, prefix) {
        player.upcoming_json = JSON.stringify(Array.from({ length: count }, (_, i) => ({
            queueIndex: i + 1,
            item: { id: prefix + i, title: prefix + i, artist_name: "Artist", artwork_url: "" }
        })))
    }

    MiniPlayerWindow {
        id: mini
        visible: true
        playerBridge: player
        paneMode: "queue"
    }

    TestCase {
        name: "MiniPlayerQueue"
        when: windowShown

        function queueList() {
            return findChild(mini, "miniQueueList")
        }

        function init() {
            player.requested = []
            setUpcoming(0, "none")
            setUpcoming(200, "a")
            tryCompare(queueList(), "count", 200)
        }

        function test_loading_more_keeps_the_scroll_position() {
            const list = queueList()
            list.positionViewAtEnd()
            tryVerify(() => player.requested.length > 0)
            compare(player.requested[0], 400)
            const before = list.contentY
            verify(before > 1000)

            setUpcoming(400, "a")
            tryCompare(list, "count", 400)
            compare(list.contentY, before)
        }

        function test_a_different_queue_starts_at_the_top() {
            const list = queueList()
            list.contentY = 2000
            setUpcoming(200, "b")
            tryCompare(list, "contentY", 0)
        }
    }
}
