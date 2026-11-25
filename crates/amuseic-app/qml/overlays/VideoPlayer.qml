import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window
import QtMultimedia
import "../singletons"
import "../components"

Item {
    id: root
    property var playerBridge: null
    readonly property alias mediaPosMs: videoMedia.position
    readonly property alias mediaHasVideo: videoMedia.hasVideo
    readonly property alias mediaErrorStr: videoMedia.errorString

    readonly property bool activeVideo: playerBridge ? (playerBridge.is_video && playerBridge.video_url.length > 0) : false
    property bool hudVisible: true
    property bool ccMenuOpen: false
    property int selectedSubtitleIndex: 0
    property bool isWindowFullscreen: false
    property real _lastPointerX: -1
    property real _lastPointerY: -1

    readonly property var subtitleTracks: {
        if (!playerBridge || !playerBridge.video_subtitles_json) return []
        try {
            const parsed = JSON.parse(playerBridge.video_subtitles_json)
            return Array.isArray(parsed) ? parsed : []
        } catch (e) {
            return []
        }
    }

    readonly property string activeCueText: {
        if (selectedSubtitleIndex < 0 || selectedSubtitleIndex >= subtitleTracks.length) return ""
        const cues = subtitleTracks[selectedSubtitleIndex].cues || []
        const pos = videoMedia.position
        for (let i = 0; i < cues.length; i++) {
            if (pos >= cues[i].start_ms && pos <= cues[i].end_ms) {
                return cues[i].text || ""
            }
        }
        return ""
    }

    function formatClock(ms) {
        const s = Math.max(0, Math.floor((ms || 0) / 1000))
        const m = Math.floor(s / 60)
        const sec = s % 60
        return m + ":" + (sec < 10 ? "0" : "") + sec
    }

    function revealHud() {
        hudVisible = true
        if (videoMedia.playbackState === MediaPlayer.PlayingState && !ccMenuOpen && !scrubMouse.pressed && !volSliderMouse.pressed) {
            hudHideTimer.restart()
        } else {
            hudHideTimer.stop()
        }
    }

    anchors.fill: parent
    z: Theme.zModal - 1
    visible: opacity > 0.01
    enabled: activeVideo
    opacity: activeVideo ? 1.0 : 0.0
    Behavior on opacity { NumberAnimation { duration: 150; easing.type: Easing.OutCubic } }

    onActiveVideoChanged: {
        if (activeVideo) {
            selectedSubtitleIndex = subtitleTracks.length > 0 ? 0 : -1
            ccMenuOpen = false
            _lastPointerX = -1
            _lastPointerY = -1
            hudVisible = true
            hudHideTimer.restart()
        } else {
            hudHideTimer.stop()
            videoMedia.stop()
            if (isWindowFullscreen && root.Window.window) {
                root.Window.window.showNormal()
                isWindowFullscreen = false
            }
        }
    }

    Shortcut {
        sequence: "Space"
        enabled: root.activeVideo
        onActivated: {
            if (videoMedia.playbackState === MediaPlayer.PlayingState) videoMedia.pause()
            else videoMedia.play()
            root.revealHud()
        }
    }
    Shortcut {
        sequence: "Left"
        enabled: root.activeVideo
        onActivated: {
            videoMedia.position = Math.max(0, videoMedia.position - 10000)
            root.revealHud()
        }
    }
    Shortcut {
        sequence: "Right"
        enabled: root.activeVideo
        onActivated: {
            const dur = videoMedia.duration > 0 ? videoMedia.duration : (videoMedia.position + 10000)
            videoMedia.position = Math.min(dur, videoMedia.position + 10000)
            root.revealHud()
        }
    }
    Shortcut {
        sequence: "Escape"
        enabled: root.activeVideo
        onActivated: {
            if (root.ccMenuOpen) {
                root.ccMenuOpen = false
                root.revealHud()
            } else {
                videoMedia.stop()
                if (playerBridge) playerBridge.close_video()
            }
        }
    }

    Timer {
        id: hudHideTimer
        interval: 2600
        repeat: false
        onTriggered: {
            if (root.activeVideo
                && videoMedia.playbackState === MediaPlayer.PlayingState
                && !root.ccMenuOpen
                && !scrubMouse.pressed
                && !volSliderMouse.pressed) {
                root.hudVisible = false
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        color: "#000000"
    }

    MediaPlayer {
        id: videoMedia
        source: root.activeVideo ? (playerBridge.video_url || "") : ""
        autoPlay: true
        audioOutput: AudioOutput {
            volume: playerBridge ? (playerBridge.is_muted ? 0.0 : playerBridge.volume) : 0.8
        }
        videoOutput: videoOutput
        onErrorOccurred: (err, errStr) => console.warn("[amuseic-video] MediaPlayer error:", err, errStr, "src=", source)
        onMediaStatusChanged: {
            if (mediaStatus === MediaPlayer.EndOfMedia && playerBridge) {
                playerBridge.report_video_ended()
            } else if ((mediaStatus === MediaPlayer.LoadedMedia || mediaStatus === MediaPlayer.BufferedMedia)
                       && playbackState === MediaPlayer.PlayingState) {
                hudHideTimer.restart()
            }
        }
        onPlaybackStateChanged: {
            if (playbackState !== MediaPlayer.PlayingState) {
                root.hudVisible = true
                hudHideTimer.stop()
            } else if (!root.ccMenuOpen && !scrubMouse.pressed && !volSliderMouse.pressed) {
                hudHideTimer.restart()
            }
        }
    }

    VideoOutput {
        id: videoOutput
        anchors.fill: parent
        fillMode: VideoOutput.PreserveAspectFit
    }

    // Passive pointer tracker across the entire player; ignores zero-delta macOS redraw hover events
    HoverHandler {
        id: pointerTracker
        enabled: root.activeVideo
        cursorShape: root.hudVisible ? Qt.ArrowCursor : Qt.BlankCursor
        onPointChanged: {
            const p = pointerTracker.point.position
            if (root._lastPointerX < 0 || Math.abs(p.x - root._lastPointerX) > 2 || Math.abs(p.y - root._lastPointerY) > 2) {
                root._lastPointerX = p.x
                root._lastPointerY = p.y
                root.revealHud()
            }
        }
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton
        cursorShape: root.hudVisible ? Qt.ArrowCursor : Qt.BlankCursor
        onClicked: {
            if (root.ccMenuOpen) {
                root.ccMenuOpen = false
                root.revealHud()
                return
            }
            if (videoMedia.playbackState === MediaPlayer.PlayingState) {
                videoMedia.pause()
            } else {
                videoMedia.play()
            }
            root.revealHud()
        }
    }

    Rectangle {
        visible: root.activeCueText.length > 0
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: root.hudVisible ? 180 : 40
        Behavior on anchors.bottomMargin { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
        width: Math.min(parent.width * 0.78, subtitleLabel.implicitWidth + 30)
        height: subtitleLabel.implicitHeight + 14
        radius: 8
        color: "#b8000000"

        Text {
            id: subtitleLabel
            anchors.centerIn: parent
            width: Math.min(root.width * 0.74, implicitWidth)
            text: root.activeCueText
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            font.family: Typography.fontFamily
            font.pixelSize: 20
            font.weight: Font.Medium
            color: "#ffffff"
        }
    }

    Rectangle {
        id: topHud
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: 110
        opacity: root.hudVisible ? 1.0 : 0.0
        visible: opacity > 0.01
        enabled: root.hudVisible
        Behavior on opacity { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        gradient: Gradient {
            GradientStop { position: 0.0; color: "#aa000000" }
            GradientStop { position: 1.0; color: "#00000000" }
        }

        Rectangle {
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.topMargin: 38
            anchors.leftMargin: 24
            width: 34
            height: 34
            radius: 17
            color: exitBtnMouse.containsMouse ? "#55ffffff" : "#26ffffff"
            border.width: 1
            border.color: "#28ffffff"

            SvgIcon {
                anchors.centerIn: parent
                width: 13
                height: 13
                iconWidth: 13
                iconHeight: 13
                source: "qrc:/icons/close.svg"
                iconColor: "#ffffff"
            }

            MouseArea {
                id: exitBtnMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: {
                    videoMedia.stop()
                    if (playerBridge) playerBridge.close_video()
                }
            }
        }

        Rectangle {
            visible: playerBridge && playerBridge.is_preview
            anchors.top: parent.top
            anchors.right: parent.right
            anchors.topMargin: 42
            anchors.rightMargin: 24
            width: previewTxt.implicitWidth + 18
            height: 24
            radius: 12
            color: "#33ffffff"

            Text {
                id: previewTxt
                anchors.centerIn: parent
                text: Strings.t("ASE.Web.Music.Preview.AllCaps")
                font.family: Typography.fontFamily
                font.pixelSize: 11
                font.weight: Font.Bold
                color: "#ffffff"
            }
        }
    }

    Rectangle {
        visible: root.ccMenuOpen && root.hudVisible
        anchors.right: bottomHud.right
        anchors.bottom: bottomHud.top
        anchors.rightMargin: 28
        anchors.bottomMargin: 8
        width: 210
        height: ccMenuCol.implicitHeight + 16
        radius: 12
        color: "#e61f1f1f"
        border.width: 1
        border.color: "#33ffffff"

        ColumnLayout {
            id: ccMenuCol
            anchors.fill: parent
            anchors.margins: 8
            spacing: 2

            Text {
                Layout.leftMargin: 8
                Layout.topMargin: 2
                Layout.bottomMargin: 4
                text: Strings.t("FUSE.OC.Languages.hasSubtitles")
                font.family: Typography.fontFamily
                font.pixelSize: 11
                font.weight: Font.Bold
                color: "#99ffffff"
            }

            Rectangle {
                Layout.fillWidth: true
                height: 30
                radius: 6
                color: offRowMouse.containsMouse ? "#22ffffff" : "transparent"

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 8
                    anchors.rightMargin: 8

                    Text {
                        Layout.fillWidth: true
                        text: Strings.t("ASE.Web.IPod.Settings.Value.Off")
                        font.family: Typography.fontFamily
                        font.pixelSize: 13
                        color: "#ffffff"
                    }

                    SvgIcon {
                        visible: root.selectedSubtitleIndex < 0
                        width: 12
                        height: 12
                        iconWidth: 12
                        iconHeight: 12
                        source: "qrc:/icons/checkmark.svg"
                        iconColor: "#ffffff"
                    }
                }

                MouseArea {
                    id: offRowMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        root.selectedSubtitleIndex = -1
                        root.ccMenuOpen = false
                        root.revealHud()
                    }
                }
            }

            Repeater {
                model: root.subtitleTracks
                delegate: Rectangle {
                    required property var modelData
                    required property int index
                    Layout.fillWidth: true
                    height: 30
                    radius: 6
                    color: langRowMouse.containsMouse ? "#22ffffff" : "transparent"

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 8
                        anchors.rightMargin: 8

                        Text {
                            Layout.fillWidth: true
                            text: modelData.name || modelData.language || Strings.t("Amuseic.Video.TrackNumber", { index: String(index + 1) })
                            elide: Text.ElideRight
                            font.family: Typography.fontFamily
                            font.pixelSize: 13
                            color: "#ffffff"
                        }

                        SvgIcon {
                            visible: root.selectedSubtitleIndex === index
                            width: 12
                            height: 12
                            iconWidth: 12
                            iconHeight: 12
                            source: "qrc:/icons/checkmark.svg"
                            iconColor: "#ffffff"
                        }
                    }

                    MouseArea {
                        id: langRowMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            root.selectedSubtitleIndex = index
                            root.ccMenuOpen = false
                            root.revealHud()
                        }
                    }
                }
            }
        }
    }

    Rectangle {
        id: bottomHud
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        height: 165
        opacity: root.hudVisible ? 1.0 : 0.0
        visible: opacity > 0.01
        enabled: root.hudVisible
        Behavior on opacity { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
        gradient: Gradient {
            GradientStop { position: 0.0; color: "#00000000" }
            GradientStop { position: 0.45; color: "#a8000000" }
            GradientStop { position: 1.0; color: "#e6000000" }
        }

        ColumnLayout {
            anchors.fill: parent
            anchors.leftMargin: 32
            anchors.rightMargin: 32
            anchors.bottomMargin: 24
            spacing: 10

            Item { Layout.fillHeight: true }

            ColumnLayout {
                spacing: 2

                Text {
                    text: playerBridge ? (playerBridge.track_title || "") : ""
                    font.family: Typography.fontFamily
                    font.pixelSize: 13
                    font.weight: Font.Medium
                    color: "#b3ffffff"
                }

                Text {
                    text: playerBridge ? (playerBridge.track_artist || "") : ""
                    font.family: Typography.fontFamily
                    font.pixelSize: 18
                    font.weight: Font.Bold
                    color: "#ffffff"
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 12

                Text {
                    text: root.formatClock(videoMedia.position)
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    color: "#ccffffff"
                    Layout.preferredWidth: 38
                }

                Item {
                    Layout.fillWidth: true
                    height: 18

                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.right: parent.right
                        height: scrubMouse.containsMouse || scrubMouse.pressed ? 6 : 4
                        radius: height / 2
                        color: "#3dffffff"

                        Rectangle {
                            width: videoMedia.duration > 0
                                ? parent.width * Math.max(0, Math.min(1, videoMedia.position / videoMedia.duration))
                                : 0
                            height: parent.height
                            radius: height / 2
                            color: "#ffffff"
                        }
                    }

                    MouseArea {
                        id: scrubMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onPressed: (mouse) => {
                            hudHideTimer.stop()
                            if (videoMedia.seekable && videoMedia.duration > 0) {
                                const frac = Math.max(0, Math.min(1, mouse.x / width))
                                videoMedia.position = Math.round(frac * videoMedia.duration)
                            }
                        }
                        onPositionChanged: (mouse) => {
                            if (pressed && videoMedia.seekable && videoMedia.duration > 0) {
                                const frac = Math.max(0, Math.min(1, mouse.x / width))
                                videoMedia.position = Math.round(frac * videoMedia.duration)
                            }
                        }
                        onReleased: root.revealHud()
                        onCanceled: root.revealHud()
                    }
                }

                Text {
                    text: videoMedia.duration > 0
                        ? ("-" + root.formatClock(Math.max(0, videoMedia.duration - videoMedia.position)))
                        : "0:00"
                    horizontalAlignment: Text.AlignRight
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    color: "#ccffffff"
                    Layout.preferredWidth: 44
                }
            }

            RowLayout {
                Layout.fillWidth: true

                RowLayout {
                    Layout.preferredWidth: 160
                    spacing: 8

                    SvgIcon {
                        width: 16
                        height: 16
                        iconWidth: 16
                        iconHeight: 16
                        source: "qrc:/icons/volume.svg"
                        iconColor: "#ffffff"
                        opacity: playerBridge && playerBridge.is_muted ? 0.45 : 1.0

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (playerBridge) playerBridge.toggle_mute()
                                root.revealHud()
                            }
                        }
                    }

                    Item {
                        width: 96
                        height: 18

                        Rectangle {
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width
                            height: 4
                            radius: 2
                            color: "#3dffffff"

                            Rectangle {
                                width: parent.width * (playerBridge ? (playerBridge.is_muted ? 0 : playerBridge.volume) : 0.8)
                                height: parent.height
                                radius: 2
                                color: "#ffffff"
                            }
                        }

                        MouseArea {
                            id: volSliderMouse
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onPressed: (m) => {
                                hudHideTimer.stop()
                                if (playerBridge) playerBridge.set_volume_level(Math.max(0, Math.min(1, m.x / width)))
                            }
                            onPositionChanged: (m) => {
                                if (pressed && playerBridge) playerBridge.set_volume_level(Math.max(0, Math.min(1, m.x / width)))
                            }
                            onReleased: root.revealHud()
                            onCanceled: root.revealHud()
                        }
                    }
                }

                Item { Layout.fillWidth: true }

                RowLayout {
                    spacing: 22

                    SvgIcon {
                        width: 20
                        height: 20
                        iconWidth: 20
                        iconHeight: 20
                        source: "qrc:/icons/previous.svg"
                        iconColor: "#d8ffffff"

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (playerBridge) playerBridge.previous_track()
                                root.revealHud()
                            }
                        }
                    }

                    SvgIcon {
                        width: 24
                        height: 24
                        iconWidth: 24
                        iconHeight: 24
                        source: "qrc:/icons/seek-back-10.svg"
                        iconColor: "#e6ffffff"

                        MouseArea {
                            anchors.fill: parent
                            anchors.margins: -4
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                videoMedia.position = Math.max(0, videoMedia.position - 10000)
                                root.revealHud()
                            }
                        }
                    }

                    Rectangle {
                        width: 44
                        height: 44
                        radius: 22
                        color: "#26ffffff"

                        SvgIcon {
                            anchors.centerIn: parent
                            width: 18
                            height: 18
                            iconWidth: 18
                            iconHeight: 18
                            source: videoMedia.playbackState === MediaPlayer.PlayingState ? "qrc:/icons/pause.svg" : "qrc:/icons/play.svg"
                            iconColor: "#ffffff"
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (videoMedia.playbackState === MediaPlayer.PlayingState) videoMedia.pause()
                                else videoMedia.play()
                                root.revealHud()
                            }
                        }
                    }

                    SvgIcon {
                        width: 24
                        height: 24
                        iconWidth: 24
                        iconHeight: 24
                        source: "qrc:/icons/seek-forward-10.svg"
                        iconColor: "#e6ffffff"

                        MouseArea {
                            anchors.fill: parent
                            anchors.margins: -4
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                const dur = videoMedia.duration > 0 ? videoMedia.duration : (videoMedia.position + 10000)
                                videoMedia.position = Math.min(dur, videoMedia.position + 10000)
                                root.revealHud()
                            }
                        }
                    }

                    SvgIcon {
                        width: 20
                        height: 20
                        iconWidth: 20
                        iconHeight: 20
                        source: "qrc:/icons/next.svg"
                        iconColor: "#d8ffffff"

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (playerBridge) playerBridge.next_track()
                                root.revealHud()
                            }
                        }
                    }
                }

                Item { Layout.fillWidth: true }

                RowLayout {
                    Layout.preferredWidth: 160
                    spacing: 14

                    Item { Layout.fillWidth: true }

                    Rectangle {
                        width: 34
                        height: 24
                        radius: 6
                        color: root.selectedSubtitleIndex >= 0 ? "#ffffff" : "#26ffffff"
                        border.width: 1
                        border.color: "#44ffffff"
                        opacity: root.subtitleTracks.length > 0 ? 1.0 : 0.45

                        Text {
                            anchors.centerIn: parent
                            text: "CC"
                            font.family: Typography.fontFamily
                            font.pixelSize: 11
                            font.weight: Font.Bold
                            color: root.selectedSubtitleIndex >= 0 ? "#000000" : "#ffffff"
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: root.subtitleTracks.length > 0 ? Qt.PointingHandCursor : Qt.ArrowCursor
                            onClicked: {
                                if (root.subtitleTracks.length > 0) {
                                    root.ccMenuOpen = !root.ccMenuOpen
                                    root.revealHud()
                                }
                            }
                        }
                    }

                    Rectangle {
                        width: 28
                        height: 24
                        radius: 6
                        color: "#26ffffff"

                        Text {
                            anchors.centerIn: parent
                            text: root.isWindowFullscreen ? "⤢" : "⛶"
                            font.pixelSize: 14
                            color: "#ffffff"
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                if (!root.Window.window) return
                                if (root.isWindowFullscreen) {
                                    root.Window.window.showNormal()
                                    root.isWindowFullscreen = false
                                } else {
                                    root.Window.window.showFullScreen()
                                    root.isWindowFullscreen = true
                                }
                                root.revealHud()
                            }
                        }
                    }
                }
            }
        }
    }
}
