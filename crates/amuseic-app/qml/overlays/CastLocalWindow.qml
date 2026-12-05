import QtQuick
import QtQuick.Window
import "../singletons"
import "../components"
import com.amuseic.lyrics 1.0
import com.amuseic.rhi 1.0

Window {
    id: win
    width: 1280
    height: 720
    minimumWidth: 640
    minimumHeight: 360
    visible: true
    color: "#0e0e14"
    title: "AMuseic — Second Screen"

    property var playerBridge: null
    property var lyricsBridge: null

    signal closedByUser()

    readonly property string artworkUrl: playerBridge ? (playerBridge.track_artwork_url || "") : ""
    readonly property string trackTitle: playerBridge ? (playerBridge.track_title || "AMuseic") : "AMuseic"
    readonly property string trackArtist: playerBridge ? (playerBridge.track_artist || "") : ""
    readonly property string trackAlbum: playerBridge ? (playerBridge.track_album || "") : ""
    readonly property bool isPlaying: playerBridge ? playerBridge.is_playing : false
    readonly property string subtitleText: {
        if (trackArtist.length > 0 && trackAlbum.length > 0) return trackArtist + " — " + trackAlbum
        return trackArtist.length > 0 ? trackArtist : trackAlbum
    }

    readonly property real uiScale: Math.max(0.55, Math.min(width / 1280.0, height / 720.0))
    readonly property real artSize: Math.round(380 * uiScale)
    readonly property real padX: Math.round(76 * uiScale)
    readonly property real padY: Math.round(44 * uiScale)
    readonly property real colGap: Math.round(64 * uiScale)

    function toggleFullscreen() {
        if (win.visibility === Window.FullScreen) {
            win.showNormal()
        } else {
            win.showFullScreen()
        }
    }

    onClosing: (close) => {
        close.accepted = true
        win.closedByUser()
    }

    Item {
        id: rootFocus
        anchors.fill: parent
        focus: true

        Keys.onPressed: (event) => {
            if (event.key === Qt.Key_F11) {
                win.toggleFullscreen()
                event.accepted = true
            } else if (event.key === Qt.Key_Escape && win.visibility === Window.FullScreen) {
                win.showNormal()
                event.accepted = true
            }
        }

        Rectangle {
            anchors.fill: parent
            color: "#0e0e14"
        }

        YouLyDynamicBkg {
            anchors.fill: parent
            artworkUrl: win.artworkUrl
            active: win.visible
            playing: win.isPlaying
            pinchEnabled: true
            reducedMotion: !win.visible || Theme.reducedMotion
        }

        Rectangle {
            anchors.fill: parent
            color: "#24000000"
        }

        MouseArea {
            anchors.fill: parent
            onDoubleClicked: win.toggleFullscreen()
        }

        Item {
            id: leftPane
            x: win.padX
            width: win.artSize
            height: leftCol.implicitHeight
            anchors.verticalCenter: parent.verticalCenter

            Column {
                id: leftCol
                width: parent.width
                spacing: Math.round(22 * win.uiScale)

                Item {
                    width: win.artSize
                    height: win.artSize

                    RectShadow {
                        radius: Math.round(16 * win.uiScale)
                        blur: Math.round(42 * win.uiScale)
                        offsetY: Math.round(16 * win.uiScale)
                        color: "#73000000"
                    }

                    Rectangle {
                        anchors.fill: parent
                        radius: Math.round(16 * win.uiScale)
                        color: "#22ffffff"
                        visible: !tvCover.ready
                    }

                    RoundedArtworkItem {
                        id: tvCover
                        anchors.fill: parent
                        source: win.artworkUrl
                        radius: Math.round(16 * win.uiScale)
                        sourceSize: Qt.size(600, 600)
                    }
                }

                Column {
                    width: parent.width
                    spacing: Math.round(6 * win.uiScale)

                    Text {
                        width: parent.width
                        text: win.trackTitle
                        elide: Text.ElideRight
                        maximumLineCount: 2
                        wrapMode: Text.WordWrap
                        font.family: Typography.fontFamily
                        font.pixelSize: Math.round(28 * win.uiScale)
                        font.weight: Font.Bold
                        color: "#ffffff"
                    }

                    Text {
                        width: parent.width
                        visible: win.subtitleText.length > 0
                        text: win.subtitleText
                        elide: Text.ElideRight
                        font.family: Typography.fontFamily
                        font.pixelSize: Math.round(19 * win.uiScale)
                        color: "#c2ffffff"
                    }
                }
            }
        }

        Item {
            id: rightPane
            x: win.padX + win.artSize + win.colGap
            y: win.padY
            width: Math.max(200, parent.width - x - Math.round(64 * win.uiScale))
            height: Math.max(200, parent.height - win.padY * 2)
            clip: true

            LyricsView {
                rendererId: Theme.lyricsRenderer
                anchors.fill: parent
                playerBridge: win.playerBridge
                lyricsBridge: win.lyricsBridge
                fullscreenMode: true
                defaultLyricColor: "#ffffff"
                active: win.visible
                baseFontSize: Math.round(36 * win.uiScale)
                blurInactiveEnabled: Theme.lyricsBlurInactive
                relaxScroll: true
                writtenByLabel: Strings.t("Amuseic.Lyrics.WrittenBy")
                providedByLabel: Strings.t("Amuseic.Lyrics.ProvidedBy")
                syncedByLabel: Strings.t("Amuseic.Lyrics.SyncedBy")
                lyricsNotAvailableLabel: Strings.t("Amuseic.Lyrics.NotAvailable")
                timingResetToastText: Strings.t("Amuseic.Lyrics.TimingReset")
                timingOffsetToastTemplate: Strings.t("Amuseic.Lyrics.TimingOffset")
            }
        }
    }
}
