import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window
import QtMultimedia
import "../singletons"
import "../components"

Window {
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
    property bool miniMode: false
    property real _lastPointerX: -1
    property real _lastPointerY: -1
    property int _savedNormalW: 960
    property int _savedNormalH: 540
    property int _savedNormalX: -1
    property int _savedNormalY: -1

    visible: root.activeVideo
    color: "#000000"
    width: 960
    height: 540
    minimumWidth: miniMode ? 288 : 480
    minimumHeight: miniMode ? 162 : 270
    flags: miniMode
        ? (Qt.Window | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint)
        : Qt.Window
    title: {
        if (!playerBridge) return "Amuseic Video"
        const t = playerBridge.track_title || ""
        const a = playerBridge.track_artist || ""
        if (t.length > 0 && a.length > 0) return t + " \u2014 " + a
        return t.length > 0 ? t : "Amuseic Video"
    }

    function setMiniMode(enable) {
        if (root.miniMode === enable) return
        if (enable) {
            if (root.isWindowFullscreen) {
                root.showNormal()
                root.isWindowFullscreen = false
            }
            root._savedNormalW = Math.max(480, root.width)
            root._savedNormalH = Math.max(270, root.height)
            root._savedNormalX = root.x
            root._savedNormalY = root.y
            root.ccMenuOpen = false
            root.miniMode = true
            root.width = 384
            root.height = 216
            if (Screen.desktopAvailableWidth > 0 && Screen.desktopAvailableHeight > 0) {
                root.x = Math.max(20, Screen.desktopAvailableWidth - root.width - 28)
                root.y = Math.max(40, Screen.desktopAvailableHeight - root.height - 28)
            }
        } else {
            root.miniMode = false
            root.width = root._savedNormalW
            root.height = root._savedNormalH
            if (root._savedNormalX >= 0 && root._savedNormalY >= 0) {
                root.x = root._savedNormalX
                root.y = root._savedNormalY
            }
        }
        root.raise()
        root.requestActivate()
        root.revealHud()
    }

    onClosing: (close) => {
        videoMedia.stop()
        if (root.isWindowFullscreen) {
            root.showNormal()
            root.isWindowFullscreen = false
        }
        root.miniMode = false
        if (playerBridge) playerBridge.close_video()
    }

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

    onActiveVideoChanged: {
        if (activeVideo) {
            selectedSubtitleIndex = subtitleTracks.length > 0 ? 0 : -1
            ccMenuOpen = false
            _lastPointerX = -1
            _lastPointerY = -1
            hudVisible = true
            hudHideTimer.restart()
            Qt.callLater(function() {
                if (root.activeVideo) {
                    root.raise()
                    root.requestActivate()
                }
            })
        } else {
            hudHideTimer.stop()
            videoMedia.stop()
            if (isWindowFullscreen) {
                root.showNormal()
                isWindowFullscreen = false
            }
            root.miniMode = false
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
            } else if (root.isWindowFullscreen) {
                root.showNormal()
                root.isWindowFullscreen = false
                root.revealHud()
            } else if (root.miniMode) {
                root.setMiniMode(false)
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

    Item {
        id: viewport
        anchors.fill: parent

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

        // Allow dragging the frameless floating miniplayer window anywhere on the video surface
        DragHandler {
            enabled: root.miniMode
            target: null
            onActiveChanged: if (active) root.startSystemMove()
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
            onDoubleClicked: {
                if (root.miniMode) {
                    root.setMiniMode(false)
                } else if (root.isWindowFullscreen) {
                    root.showNormal()
                    root.isWindowFullscreen = false
                } else {
                    root.showFullScreen()
                    root.isWindowFullscreen = true
                }
                root.revealHud()
            }
        }

        Rectangle {
            visible: root.activeCueText.length > 0
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.bottom: parent.bottom
            anchors.bottomMargin: root.miniMode
                ? (root.hudVisible ? 64 : 12)
                : (root.hudVisible ? 172 : 36)
            Behavior on anchors.bottomMargin { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
            width: Math.min(parent.width * 0.84, subtitleLabel.implicitWidth + (root.miniMode ? 16 : 30))
            height: subtitleLabel.implicitHeight + (root.miniMode ? 8 : 14)
            radius: root.miniMode ? 6 : 8
            color: "#b8000000"

            Text {
                id: subtitleLabel
                anchors.centerIn: parent
                width: Math.min(viewport.width * 0.80, implicitWidth)
                text: root.activeCueText
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                font.family: Typography.fontFamily
                font.pixelSize: root.miniMode ? 12 : 20
                font.weight: Font.Medium
                color: "#ffffff"
            }
        }

        Rectangle {
            id: topHud
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            height: root.miniMode ? 52 : 96
            opacity: root.hudVisible ? 1.0 : 0.0
            visible: opacity > 0.01
            enabled: root.hudVisible
            Behavior on opacity { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
            gradient: Gradient {
                GradientStop { position: 0.0; color: "#b3000000" }
                GradientStop { position: 1.0; color: "#00000000" }
            }

            Rectangle {
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.topMargin: root.miniMode ? 10 : 18
                anchors.leftMargin: root.miniMode ? 10 : 18
                width: root.miniMode ? 28 : 34
                height: root.miniMode ? 28 : 34
                radius: width * 0.5
                color: exitBtnMouse.containsMouse ? "#55ffffff" : "#26ffffff"
                border.width: 1
                border.color: "#28ffffff"

                SvgIcon {
                    anchors.centerIn: parent
                    width: root.miniMode ? 11 : 13
                    height: root.miniMode ? 11 : 13
                    iconWidth: width
                    iconHeight: height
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

            RowLayout {
                anchors.top: parent.top
                anchors.right: parent.right
                anchors.topMargin: root.miniMode ? 10 : 18
                anchors.rightMargin: root.miniMode ? 10 : 18
                spacing: 8

                Rectangle {
                    visible: playerBridge && playerBridge.is_preview && !root.miniMode
                    Layout.preferredWidth: previewTxt.implicitWidth + 18
                    Layout.preferredHeight: 24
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

                // MiniPlayer / Restore Full Video Window button
                Rectangle {
                    Layout.preferredWidth: root.miniMode ? 28 : 34
                    Layout.preferredHeight: root.miniMode ? 28 : 34
                    radius: Layout.preferredWidth * 0.5
                    color: miniToggleMouse.containsMouse ? "#55ffffff" : "#26ffffff"
                    border.width: 1
                    border.color: "#28ffffff"

                    SvgIcon {
                        anchors.centerIn: parent
                        width: root.miniMode ? 13 : 15
                        height: root.miniMode ? 13 : 15
                        iconWidth: width
                        iconHeight: height
                        source: root.miniMode ? "qrc:/icons/expand.svg" : "qrc:/icons/miniplayer.svg"
                        iconColor: "#ffffff"
                    }

                    MouseArea {
                        id: miniToggleMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: root.setMiniMode(!root.miniMode)
                    }
                }
            }
        }

        Rectangle {
            visible: root.ccMenuOpen && root.hudVisible && !root.miniMode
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
            height: root.miniMode ? 76 : 160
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
                anchors.leftMargin: root.miniMode ? 12 : 28
                anchors.rightMargin: root.miniMode ? 12 : 28
                anchors.bottomMargin: root.miniMode ? 10 : 20
                spacing: root.miniMode ? 6 : 10

                Item { Layout.fillHeight: true }

                ColumnLayout {
                    visible: !root.miniMode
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
                    spacing: root.miniMode ? 8 : 12

                    Text {
                        text: root.formatClock(videoMedia.position)
                        font.family: Typography.fontFamily
                        font.pixelSize: root.miniMode ? 10 : 12
                        color: "#ccffffff"
                        Layout.preferredWidth: root.miniMode ? 30 : 38
                    }

                    Item {
                        Layout.fillWidth: true
                        height: root.miniMode ? 14 : 18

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
                        font.pixelSize: root.miniMode ? 10 : 12
                        color: "#ccffffff"
                        Layout.preferredWidth: root.miniMode ? 34 : 44
                    }
                }

                RowLayout {
                    Layout.fillWidth: true

                    RowLayout {
                        visible: !root.miniMode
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
                        spacing: root.miniMode ? 16 : 22

                        SvgIcon {
                            width: root.miniMode ? 16 : 20
                            height: root.miniMode ? 16 : 20
                            iconWidth: width
                            iconHeight: height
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
                            visible: !root.miniMode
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
                            width: root.miniMode ? 32 : 44
                            height: root.miniMode ? 32 : 44
                            radius: width * 0.5
                            color: "#26ffffff"

                            SvgIcon {
                                anchors.centerIn: parent
                                width: root.miniMode ? 14 : 18
                                height: root.miniMode ? 14 : 18
                                iconWidth: width
                                iconHeight: height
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
                            visible: !root.miniMode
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
                            width: root.miniMode ? 16 : 20
                            height: root.miniMode ? 16 : 20
                            iconWidth: width
                            iconHeight: height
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
                        visible: !root.miniMode
                        Layout.preferredWidth: 160
                        spacing: 12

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
                                text: root.isWindowFullscreen ? "\u2922" : "\u26f6"
                                font.pixelSize: 14
                                color: "#ffffff"
                            }

                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    if (root.isWindowFullscreen) {
                                        root.showNormal()
                                        root.isWindowFullscreen = false
                                    } else {
                                        root.showFullScreen()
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

        // Subtle frameless border in MiniPlayer mode
        Rectangle {
            visible: root.miniMode
            anchors.fill: parent
            color: "transparent"
            border.width: 1
            border.color: "#38ffffff"
        }
    }
}
