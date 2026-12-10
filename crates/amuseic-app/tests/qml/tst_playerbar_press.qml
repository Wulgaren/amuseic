import QtQuick
import QtTest
import "../../qml/chrome" as Chrome

Item {
    id: harness
    width: 900
    height: 120

    QtObject {
        id: bridge
        property bool has_track: true
        property bool is_playing: false
        property bool is_shuffled: false
        property bool is_muted: false
        property bool is_loading: false
        property bool track_is_favorited: false
        property bool track_is_explicit: false
        property bool lyrics_open: false
        property bool queue_open: false
        property int position_ms: 0
        property int duration_ms: 180000
        property int repeat_mode: 0
        property real progress: 0.0
        property real volume: 0.8
        property string track_kind: "songs"
        property string track_title: "Track One"
        property string track_subtitle: ""
        property string track_artist: "Artist"
        property string track_album: "Album"
        property string track_artist_id: "artist-1"
        property string track_album_id: "album-1"
        property string track_artwork_url: ""
        property string audio_badge: ""
        property int toggleCount: 0

        function toggle_play() { toggleCount++ }
        function toggle_shuffle() {}
        function toggle_mute() {}
        function previous_track() {}
        function next_track() {}
        function cycle_repeat() {}
        function seek_ms(ms) {}
        function seek_fraction(fraction) {}
        function set_volume_level(volume) {}
    }

    Chrome.PlayerBar {
        id: bar
        anchors.top: parent.top
        width: 900
        playerBridge: bridge
    }

    TestCase {
        name: "PlayerBarPress"
        when: windowShown

        function test_playTogglesOnceOnPress() {
            bridge.toggleCount = 0
            const playBtn = findChild(bar, "playPauseButton")
            verify(playBtn !== null, "play button should exist")
            mousePress(playBtn, playBtn.width / 2, playBtn.height / 2, Qt.LeftButton)
            compare(bridge.toggleCount, 1, "play should toggle on press")
            mouseRelease(playBtn, playBtn.width / 2, playBtn.height / 2, Qt.LeftButton)
            compare(bridge.toggleCount, 1, "release must not toggle again")
        }
    }
}
