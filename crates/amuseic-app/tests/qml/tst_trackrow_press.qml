import QtQuick
import QtTest
import "../../qml/components" as Components

Item {
    id: harness
    width: 900
    height: 200

    Components.TrackRow {
        id: row
        width: 900
        isPlaylist: true
        showNumber: false
        trackData: ({
            id: "track-1",
            title: "Track One",
            artist_name: "Artist",
            artists: [{ id: "artist-1", name: "Artist" }],
            album_name: "Album",
            duration_ms: 180000
        })
    }

    SignalSpy {
        id: playSpy
        target: row
        signalName: "playRequested"
    }
    SignalSpy {
        id: contextSpy
        target: row
        signalName: "contextMenuRequested"
    }
    SignalSpy {
        id: favoriteSpy
        target: row
        signalName: "toggleFavoriteRequested"
    }
    SignalSpy {
        id: artistSpy
        target: row
        signalName: "artistClicked"
    }

    TestCase {
        name: "TrackRowPress"
        when: windowShown

        function init() {
            row.trackData = {
                id: "track-1",
                title: "Track One",
                artist_name: "Artist",
                artists: [{ id: "artist-1", name: "Artist" }],
                album_name: "Album",
                duration_ms: 180000,
                is_favorited: true
            }
            playSpy.clear()
            contextSpy.clear()
            favoriteSpy.clear()
            artistSpy.clear()
        }

        function test_leftPressEmitsOnceBeforeRelease() {
            mousePress(row, 14, 27, Qt.LeftButton)
            compare(playSpy.count, 1, "playback should start on left press")
            mouseRelease(row, 14, 27, Qt.LeftButton)
            compare(playSpy.count, 1, "release must not start playback a second time")
        }

        function test_rightClickStaysContextMenuOnly() {
            mouseClick(row, 300, 27, Qt.RightButton)
            compare(playSpy.count, 0, "right click must not start playback")
            compare(contextSpy.count, 1, "right click should open the context menu")
        }

        function test_nestedArtistActionDoesNotPlay() {
            mouseClick(row, 400, 27, Qt.LeftButton)
            compare(playSpy.count, 0, "artist action must not start playback")
            compare(artistSpy.count, 1, "artist action should fire")
        }

        function test_nestedFavoriteActionDoesNotPlay() {
            mouseMove(row, 853, 27)
            wait(150)
            mouseClick(row, 853, 27, Qt.LeftButton)
            compare(playSpy.count, 0, "favorite action must not start playback")
            compare(favoriteSpy.count, 1, "favorite action should fire")
        }
    }
}
