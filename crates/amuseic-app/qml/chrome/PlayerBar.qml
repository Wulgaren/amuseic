import QtQuick
import QtQuick.Layouts
import QtQuick.Effects
import QtQuick.Window
import "../singletons"
import "../components"

Item {
    id: root
    property var playerBridge: null
    property Item backdropSource: null
    property bool lyricsAvailable: false
    property bool darkAmbient: false

    signal contextMenuRequested(var payload, real gx, real gy)
    signal expandRequested()
    signal favoriteRequested()
    signal artistClicked(string artistId, string artistName)
    signal albumClicked(string albumId, string albumName)

    readonly property bool activeTrack: playerBridge ? playerBridge.has_track : false
    readonly property bool barIsDark: root.darkAmbient || Theme.isDark
    readonly property color barFgPrimary: barIsDark ? "#f2ffffff" : "#e8141417"
    readonly property color barFgSecondary: barIsDark ? "#b3ffffff" : "#8f141417"
    readonly property color barFgTertiary: barIsDark ? "#78ffffff" : "#66141417"
    readonly property color barFgQuaternary: barIsDark ? "#24ffffff" : "#1a000000"
    readonly property color barFgQuinary: barIsDark ? "#14ffffff" : "#0e000000"

    implicitHeight: Theme.chromePlayerHeight

    Item {
        id: bar
        anchors.centerIn: parent
        width: Math.min(Theme.chromePlayerMaxWidth, parent.width - 24)
        height: Theme.chromePlayerHeight

        readonly property int barRadius: Theme.radiusLg + 2
        readonly property bool wideLayout: width >= 560

        readonly property real barDpr: (Window.window && Window.window.devicePixelRatio > 0)
            ? Window.window.devicePixelRatio
            : Screen.devicePixelRatio

        Rectangle {
            id: barMask
            anchors.fill: parent
            radius: bar.barRadius
            visible: false
            layer.enabled: true
            layer.smooth: true
            layer.textureSize: Qt.size(Math.max(1, Math.round(width * bar.barDpr)), Math.max(1, Math.round(height * bar.barDpr)))
        }

        ShaderEffectSource {
            id: backdropCapture
            anchors.fill: parent
            sourceItem: root.backdropSource
            visible: false
            live: root.visible
            smooth: true
            sourceRect: {
                if (!root.backdropSource) return Qt.rect(0, 0, 1, 1)
                const bw = root.backdropSource.width
                const bh = root.backdropSource.height
                if (bw <= 0 || bh <= 0 || bar.width <= 0 || bar.height <= 0) return Qt.rect(0, 0, 1, 1)
                const srcOffsetX = root.backdropSource.x + (root.backdropSource.parent ? root.backdropSource.parent.x : 0)
                const srcOffsetY = root.backdropSource.y + (root.backdropSource.parent ? root.backdropSource.parent.y : 0)
                const rx = Math.max(0, Math.min(bw - 1, root.x + bar.x - srcOffsetX))
                const ry = Math.max(0, Math.min(bh - 1, root.y + bar.y - srcOffsetY))
                const rw = Math.max(1, Math.min(bw - rx, bar.width))
                const rh = Math.max(1, Math.min(bh - ry, bar.height))
                return Qt.rect(rx, ry, rw, rh)
            }
        }

        Rectangle {
            anchors.fill: parent
            anchors.topMargin: 3
            radius: bar.barRadius
            color: "transparent"
            layer.enabled: !Theme.increasedContrast
            layer.effect: MultiEffect {
                shadowEnabled: true
                shadowColor: root.barIsDark ? "#59000000" : Theme.glassMaterialShadowColor
                shadowBlur: 0.75
                shadowVerticalOffset: 6
            }
        }

        MultiEffect {
            anchors.fill: parent
            visible: !Theme.increasedContrast && root.backdropSource !== null
            source: backdropCapture
            autoPaddingEnabled: false
            blurEnabled: true
            blur: 0.90
            blurMax: 48
            saturation: 1.35
            maskEnabled: true
            maskSource: barMask
        }

        Rectangle {
            id: glassBg
            anchors.fill: parent
            radius: bar.barRadius
            color: Theme.increasedContrast
                ? (root.barIsDark ? "#f216161a" : "#f5f0f0f3")
                : (root.barIsDark ? "#b81e1e22" : "#ccf7f7f9")
            border.width: 1
            border.color: root.barIsDark ? "#2bffffff" : "#1f000000"
        }

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
            hoverEnabled: true
        }
        WheelHandler {
            acceptedDevices: PointerDevice.AllDevices
            onWheel: (wheel) => { wheel.accepted = true }
        }

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 14
            anchors.rightMargin: 14
            spacing: 12

            Item {
                Layout.preferredWidth: bar.wideLayout ? 184 : leftControls.implicitWidth
                Layout.fillHeight: true

                RowLayout {
                    id: leftControls
                    anchors.left: parent.left
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 4
                    opacity: root.activeTrack ? 1.0 : 0.35

                    PlayerIconButton {
                        iconSource: "qrc:/icons/shuffle.svg"
                        iconSize: 17
                        enabled: root.activeTrack
                        active: root.playerBridge ? root.playerBridge.is_shuffled : false
                        visible: bar.width >= 520
                        onClicked: if (root.playerBridge) root.playerBridge.toggle_shuffle()
                    }

                    PlayerIconButton {
                        iconSource: "qrc:/icons/previous.svg"
                        iconSize: 20
                        enabled: root.activeTrack
                        onClicked: if (root.playerBridge) root.playerBridge.previous_track()
                    }

                    PlayerIconButton {
                        iconSource: (root.playerBridge && root.playerBridge.is_playing) ? "qrc:/icons/pause.svg" : "qrc:/icons/play.svg"
                        iconSize: 22
                        buttonSize: 38
                        enabled: root.activeTrack
                        iconColorOverride: root.barFgPrimary
                        onClicked: if (root.playerBridge) root.playerBridge.toggle_play()
                    }

                    PlayerIconButton {
                        iconSource: "qrc:/icons/next.svg"
                        iconSize: 20
                        enabled: root.activeTrack
                        onClicked: if (root.playerBridge) root.playerBridge.next_track()
                    }

                    PlayerIconButton {
                        iconSource: (root.playerBridge && root.playerBridge.repeat_mode === 1) ? "qrc:/icons/repeat-one.svg" : "qrc:/icons/repeat.svg"
                        iconSize: 17
                        enabled: root.activeTrack
                        active: root.playerBridge ? root.playerBridge.repeat_mode > 0 : false
                        visible: bar.width >= 520
                        onClicked: if (root.playerBridge) root.playerBridge.cycle_repeat()
                    }
                }
            }

            LcdDisplay {
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignVCenter
                darkSurface: root.barIsDark
                hasTrack: root.activeTrack
                isLoading: root.playerBridge ? root.playerBridge.is_loading : false
                isFavorited: root.playerBridge ? root.playerBridge.track_is_favorited : false
                title: root.playerBridge ? root.playerBridge.track_title : ""
                subtitle: root.playerBridge ? root.playerBridge.track_subtitle : ""
                artistName: root.playerBridge ? root.playerBridge.track_artist : ""
                albumName: root.playerBridge ? root.playerBridge.track_album : ""
                artistId: root.playerBridge ? root.playerBridge.track_artist_id : ""
                albumId: root.playerBridge ? root.playerBridge.track_album_id : ""
                artworkUrl: root.playerBridge ? root.playerBridge.track_artwork_url : ""
                audioBadge: root.playerBridge ? root.playerBridge.audio_badge : ""
                positionMs: root.playerBridge ? root.playerBridge.position_ms : 0
                durationMs: root.playerBridge ? root.playerBridge.duration_ms : 0
                progress: root.playerBridge ? root.playerBridge.progress : 0.0
                onSeekRequested: (fraction) => {
                    if (root.playerBridge) root.playerBridge.seek_fraction(fraction)
                }
                onExpandRequested: root.expandRequested()
                onFavoriteRequested: root.favoriteRequested()
                onArtistClicked: (aid, aname) => root.artistClicked(aid, aname)
                onAlbumClicked: (albid, albname) => root.albumClicked(albid, albname)
                onContextMenuRequested: (gx, gy) => {
                    if (!root.playerBridge || !root.playerBridge.has_track) return
                    root.contextMenuRequested({
                        id: root.playerBridge.track_id,
                        kind: root.playerBridge.track_kind || "songs",
                        title: root.playerBridge.track_title,
                        artist_name: root.playerBridge.track_artist,
                        album_name: root.playerBridge.track_album,
                        artwork_url: root.playerBridge.track_artwork_url,
                        artist_id: root.playerBridge.track_artist_id,
                        album_id: root.playerBridge.track_album_id
                    }, gx, gy)
                }
            }

            Item {
                Layout.preferredWidth: bar.wideLayout ? 184 : rightControls.implicitWidth
                Layout.fillHeight: true

                RowLayout {
                    id: rightControls
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 6

                    PlayerIconButton {
                        id: lyricsBtn
                        iconSource: (root.playerBridge && root.playerBridge.lyrics_open) ? "qrc:/icons/lyrics-filled.svg" : "qrc:/icons/lyrics.svg"
                        iconSize: 19
                        active: root.playerBridge ? root.playerBridge.lyrics_open : false
                        enabled: root.activeTrack
                        opacity: (root.activeTrack && !enabled) ? 0.35 : 1.0
                        onClicked: {
                            if (!root.playerBridge) return
                            var next = !root.playerBridge.lyrics_open
                            root.playerBridge.lyrics_open = next
                            if (next) root.playerBridge.queue_open = false
                        }
                    }

                    PlayerIconButton {
                        iconSource: (root.playerBridge && root.playerBridge.queue_open) ? "qrc:/icons/queue-filled.svg" : "qrc:/icons/queue.svg"
                        iconSize: 19
                        active: root.playerBridge ? root.playerBridge.queue_open : false
                        onClicked: {
                            if (!root.playerBridge) return
                            var next = !root.playerBridge.queue_open
                            root.playerBridge.queue_open = next
                            if (next) root.playerBridge.lyrics_open = false
                        }
                    }

                    VolumeControl {
                        darkSurface: root.barIsDark
                        volume: root.playerBridge ? root.playerBridge.volume : 0.8
                        muted: root.playerBridge ? root.playerBridge.is_muted : false
                        compact: !bar.wideLayout
                        onToggleMute: if (root.playerBridge) root.playerBridge.toggle_mute()
                        onVolumeChangedByUser: (v) => { if (root.playerBridge) root.playerBridge.set_volume_level(v) }
                    }
                }
            }
        }
    }

    component PlayerIconButton: Item {
        id: btnRoot
        property url iconSource: ""
        property int iconSize: 18
        property int buttonSize: 32
        property bool active: false
        property color iconColorOverride: active ? Theme.accentColor : root.barFgSecondary
        signal clicked()

        width: buttonSize
        height: buttonSize
        scale: (btnRoot.enabled && btnMouse.pressed) ? 0.88 : 1.0
        Behavior on scale {
            enabled: !Theme.reducedMotion
            SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
        }

        Rectangle {
            anchors.fill: parent
            radius: Theme.radiusSm + 2
            color: !btnRoot.enabled
                ? "transparent"
                : (btnRoot.active
                    ? (btnMouse.pressed ? Qt.rgba(Theme.accentColor.r, Theme.accentColor.g, Theme.accentColor.b, 0.28) : Qt.rgba(Theme.accentColor.r, Theme.accentColor.g, Theme.accentColor.b, 0.16))
                    : (btnMouse.pressed ? root.barFgQuaternary : (btnMouse.containsMouse ? root.barFgQuinary : "transparent")))
            Behavior on color { ColorAnimation { duration: 110 } }
        }

        SvgIcon {
            anchors.centerIn: parent
            width: iconSize
            height: iconSize
            iconWidth: iconSize
            iconHeight: iconSize
            source: iconSource
            iconColor: iconColorOverride
        }

        MouseArea {
            id: btnMouse
            anchors.fill: parent
            enabled: btnRoot.enabled
            hoverEnabled: btnRoot.enabled
            cursorShape: btnRoot.enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
            onClicked: if (btnRoot.enabled) btnRoot.clicked()
        }
    }
}
