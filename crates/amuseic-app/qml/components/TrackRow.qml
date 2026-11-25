import QtQuick
import QtQuick.Layouts
import "../singletons"

Rectangle {
    id: root
    property var trackData: ({})
    property bool showArtwork: true
    property bool showNumber: true
    property bool isPlaylist: false
    property bool hasAmbientBg: false
    property bool isDarkAmbient: false
    property int rowIndex: 0
    property string activeTrackId: ""
    property bool isPlaying: false
    signal playRequested(var trackData, int rowIndex)
    signal contextMenuRequested(var payload, real gx, real gy)
    signal toggleFavoriteRequested(var payload)
    signal artistClicked(string artistId, string artistName)
    signal albumClicked(string albumId, string albumName)

    readonly property bool isCurrentTrack: activeTrackId.length > 0 && (trackData.id || "") === activeTrackId
    readonly property bool rowHovered: rowMouse.containsMouse || trackMoreMouse.containsMouse || trackFavMouse.containsMouse || subArtistMouse.containsMouse || colArtistMouse.containsMouse || colAlbumMouse.containsMouse
    readonly property bool effDark: hasAmbientBg ? isDarkAmbient : Theme.isDark
    readonly property color fgPrimary: hasAmbientBg ? (isDarkAmbient ? "#ebffffff" : "#e0000000") : Theme.systemPrimary
    readonly property color fgSecondary: hasAmbientBg ? (isDarkAmbient ? "#a3ffffff" : "#8f000000") : Theme.systemSecondary
    readonly property color rowHairline: effDark ? "#14ffffff" : "#0f000000"
    readonly property color rowHover: effDark ? "#14ffffff" : "#0f000000"

    height: isPlaylist ? 56 : 50
    radius: 6
    color: (root.rowHovered || root.isCurrentTrack) ? rowHover : "transparent"

    Rectangle {
        visible: root.rowIndex > 0 && !root.rowHovered && !root.isCurrentTrack
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.leftMargin: root.showArtwork ? 54 : 12
        anchors.rightMargin: 12
        height: 1
        color: root.rowHairline
    }

    MouseArea {
        id: rowMouse
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: (mouse) => {
            if (mouse.button === Qt.RightButton) {
                const pt = rowMouse.mapToGlobal(mouse.x, mouse.y)
                root.contextMenuRequested(root.trackData, pt.x, pt.y)
                return
            }
            root.playRequested(root.trackData, root.rowIndex)
        }
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 10
        anchors.rightMargin: 12
        spacing: 12

        Item {
            visible: root.showNumber
            width: 24
            height: 24

            Text {
                anchors.centerIn: parent
                visible: !root.rowHovered && !root.isCurrentTrack
                text: String(root.trackData.track_number || (root.rowIndex + 1))
                font.family: Typography.fontFamily
                font.pixelSize: Typography.calloutSize
                color: root.fgSecondary
            }

            SvgIcon {
                anchors.centerIn: parent
                visible: root.rowHovered || root.isCurrentTrack
                width: 16
                height: 16
                iconWidth: 16
                iconHeight: 16
                source: (root.isCurrentTrack && root.isPlaying && !root.rowHovered) ? "qrc:/icons/volume.svg" : "qrc:/icons/play.svg"
                iconColor: Theme.systemRed
            }
        }

        ArtworkImage {
            visible: root.showArtwork
            width: 40
            height: 40
            cornerRadius: 4
            sourceUrl: root.trackData.artwork_url || ""
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.preferredWidth: root.isPlaylist ? 3 : -1
            spacing: 1

            RowLayout {
                Layout.fillWidth: true
                spacing: 6

                Text {
                    Layout.fillWidth: true
                    text: root.trackData.title || ""
                    elide: Text.ElideRight
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.bodySize
                    font.weight: root.isCurrentTrack ? Font.DemiBold : Font.Medium
                    color: root.isCurrentTrack ? Theme.systemRed : root.fgPrimary
                }

                Rectangle {
                    visible: !!root.trackData.is_explicit
                    width: 13
                    height: 13
                    radius: 2
                    color: Theme.systemTertiary

                    Text {
                        anchors.centerIn: parent
                        text: "E"
                        font.family: Typography.fontFamily
                        font.pixelSize: 9
                        font.weight: Font.Bold
                        color: Theme.pageBg
                    }
                }
            }

            Text {
                Layout.fillWidth: true
                visible: !root.isPlaylist && (root.trackData.artist_name || "").length > 0
                text: root.trackData.artist_name || ""
                elide: Text.ElideRight
                font.family: Typography.fontFamily
                font.pixelSize: Typography.calloutSize
                font.underline: subArtistMouse.containsMouse
                color: subArtistMouse.containsMouse ? root.fgPrimary : root.fgSecondary

                MouseArea {
                    id: subArtistMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.artistClicked(root.trackData.artist_id || "", root.trackData.artist_name || "")
                }
            }
        }

        Text {
            visible: root.isPlaylist
            Layout.fillWidth: true
            Layout.preferredWidth: 2
            text: root.trackData.artist_name || ""
            elide: Text.ElideRight
            font.family: Typography.fontFamily
            font.pixelSize: Typography.calloutSize
            font.underline: colArtistMouse.containsMouse
            color: colArtistMouse.containsMouse ? root.fgPrimary : root.fgSecondary

            MouseArea {
                id: colArtistMouse
                anchors.fill: parent
                enabled: (root.trackData.artist_name || "").length > 0
                hoverEnabled: enabled
                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: root.artistClicked(root.trackData.artist_id || "", root.trackData.artist_name || "")
            }
        }

        Text {
            visible: root.isPlaylist
            Layout.fillWidth: true
            Layout.preferredWidth: 2
            text: root.trackData.album_name || ""
            elide: Text.ElideRight
            font.family: Typography.fontFamily
            font.pixelSize: Typography.calloutSize
            font.underline: colAlbumMouse.containsMouse
            color: colAlbumMouse.containsMouse ? root.fgPrimary : root.fgSecondary

            MouseArea {
                id: colAlbumMouse
                anchors.fill: parent
                enabled: (root.trackData.album_name || "").length > 0
                hoverEnabled: enabled
                cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                onClicked: root.albumClicked(root.trackData.album_id || "", root.trackData.album_name || "")
            }
        }

        Text {
            text: formatDuration(root.trackData.duration_ms || 0)
            font.family: Typography.fontFamily
            font.pixelSize: Typography.calloutSize
            color: root.fgSecondary
        }

        Rectangle {
            id: trackFavBtn
            width: 24
            height: 24
            radius: 12
            color: trackFavMouse.containsMouse ? Theme.systemQuaternary : "transparent"
            opacity: (root.rowHovered || !!root.trackData.is_favorited) ? 1.0 : 0.0
            visible: opacity > 0.01
            Behavior on opacity { NumberAnimation { duration: 100 } }

            SvgIcon {
                anchors.centerIn: parent
                width: 13
                height: 13
                iconWidth: 13
                iconHeight: 13
                source: root.trackData.is_favorited ? "qrc:/icons/favorite-filled.svg" : "qrc:/icons/favorite.svg"
                iconColor: root.trackData.is_favorited ? Theme.favoriteColor : root.fgSecondary
            }

            MouseArea {
                id: trackFavMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: root.toggleFavoriteRequested(root.trackData)
            }
        }

        Rectangle {
            id: trackMoreBtn
            width: 26
            height: 24
            radius: 12
            color: trackMoreMouse.containsMouse ? Theme.systemQuaternary : "transparent"
            opacity: root.rowHovered ? 1.0 : 0.0
            visible: opacity > 0.01
            Behavior on opacity { NumberAnimation { duration: 100 } }

            SvgIcon {
                anchors.centerIn: parent
                width: 14
                height: 14
                iconWidth: 14
                iconHeight: 14
                source: "qrc:/icons/more.svg"
                iconColor: Theme.systemRed
            }

            MouseArea {
                id: trackMoreMouse
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: {
                    const pt = trackMoreBtn.mapToGlobal(trackMoreBtn.width / 2, trackMoreBtn.height)
                    root.contextMenuRequested(root.trackData, pt.x, pt.y)
                }
            }
        }
    }

    function formatDuration(ms) {
        const totalSec = Math.floor(ms / 1000)
        const mins = Math.floor(totalSec / 60)
        const secs = totalSec % 60
        return mins + ":" + (secs < 10 ? "0" : "") + secs
    }
}
