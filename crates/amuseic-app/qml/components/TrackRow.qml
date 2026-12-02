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
    property string highlightedTrackId: ""
    property bool isPlaying: false
    signal playRequested(var trackData, int rowIndex)
    signal contextMenuRequested(var payload, real gx, real gy)
    signal toggleFavoriteRequested(var payload)
    signal artistClicked(string artistId, string artistName)
    signal albumClicked(string albumId, string albumName, string trackId, string trackKind)

    readonly property string trackIdVal: (trackData && (trackData.id || "")) || ""
    readonly property string trackCatalogIdVal: (trackData && (trackData.catalog_id || "")) || ""
    readonly property bool isCurrentTrack: activeTrackId.length > 0 && (trackIdVal === activeTrackId || (trackCatalogIdVal.length > 0 && trackCatalogIdVal === activeTrackId))
    readonly property bool isHighlightedTrack: highlightedTrackId.length > 0 && (trackIdVal === highlightedTrackId || (trackCatalogIdVal.length > 0 && trackCatalogIdVal === highlightedTrackId))
    readonly property bool showPointerDot: isHighlightedTrack
    readonly property bool isDownloaded: Theme.isTrackDownloaded(trackIdVal, trackCatalogIdVal)
    readonly property bool isDownloading: Theme.isTrackDownloading(trackIdVal, trackCatalogIdVal)

    readonly property bool rowHovered: rowMouse.containsMouse || trackMoreMouse.containsMouse || trackFavMouse.containsMouse || subArtistMouse.containsMouse || colArtistMouse.containsMouse || colAlbumMouse.containsMouse
    readonly property bool effDark: hasAmbientBg ? isDarkAmbient : Theme.isDark
    readonly property color fgPrimary: hasAmbientBg ? (isDarkAmbient ? "#ebffffff" : "#e0000000") : Theme.systemPrimary
    readonly property color fgSecondary: hasAmbientBg ? (isDarkAmbient ? "#a3ffffff" : "#8f000000") : Theme.systemSecondary
    readonly property color rowHairline: effDark ? "#14ffffff" : "#0f000000"
    readonly property color rowHover: effDark ? "#14ffffff" : "#0f000000"
    readonly property color rowHighlight: effDark ? "#1cffffff" : "#12000000"

    // Fixed column metrics so every row (and header) aligns to the exact same pixel columns
    readonly property int rowPaddingLeft: 8
    readonly property int rowPaddingRight: 12
    readonly property int colSpacing: 12
    readonly property int dotColW: (showNumber || isPlaylist) ? 12 : 0
    readonly property int numColW: showNumber ? 24 : 0
    readonly property int artColW: showArtwork ? 40 : 0
    readonly property int timeColW: 40
    readonly property int dlColW: 18
    readonly property int favColW: 22
    readonly property int moreColW: 22
    readonly property int actionsGap: 2
    readonly property int actionsGroupW: dlColW + favColW + moreColW + (2 * actionsGap)

    readonly property int playlistFixedWidth: {
        // margins + dot + (number?) + (artwork?) + time + actionsGroup + spacing between visible items
        let count = 5 // dot, title, artist, album, time, actionsGroup -> 6 items => 5 gaps
        if (showNumber) count += 1
        if (showArtwork) count += 1
        return rowPaddingLeft + rowPaddingRight
            + dotColW + numColW + artColW
            + timeColW + actionsGroupW
            + (count * colSpacing)
    }
    readonly property real playlistFlexWidth: Math.max(120, root.width - playlistFixedWidth)
    readonly property real titleColW: Math.floor(playlistFlexWidth * 0.44)
    readonly property real artistColW: Math.floor(playlistFlexWidth * 0.28)
    readonly property real albumColW: Math.max(0, playlistFlexWidth - titleColW - artistColW)

    implicitHeight: isPlaylist ? 56 : (showArtwork ? 54 : 48)
    height: implicitHeight
    radius: 6
    color: root.rowHovered ? rowHover : (root.isCurrentTrack ? rowHighlight : "transparent")

    Rectangle {
        visible: root.rowIndex > 0 && !root.rowHovered && !root.isCurrentTrack
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.leftMargin: root.rowPaddingLeft + (root.dotColW > 0 ? (root.dotColW + root.colSpacing) : 0) + (root.showNumber ? (root.numColW + root.colSpacing) : 0) + (root.showArtwork ? (root.artColW + root.colSpacing) : 0)
        anchors.rightMargin: root.rowPaddingRight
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
        anchors.leftMargin: root.rowPaddingLeft
        anchors.rightMargin: root.rowPaddingRight
        spacing: root.colSpacing

        // Fixed left pointer-dot gutter (points to linked song on album / playlist)
        Item {
            visible: root.dotColW > 0
            Layout.preferredWidth: root.dotColW
            Layout.minimumWidth: root.dotColW
            Layout.maximumWidth: root.dotColW
            Layout.preferredHeight: 16
            Layout.alignment: Qt.AlignVCenter

            Rectangle {
                anchors.centerIn: parent
                visible: root.showPointerDot
                width: 6
                height: 6
                radius: 3
                color: root.effDark ? "#ffffff" : root.fgPrimary
            }
        }

        // Fixed track number / play indicator column (album view)
        Item {
            visible: root.showNumber
            Layout.preferredWidth: root.numColW
            Layout.minimumWidth: root.numColW
            Layout.maximumWidth: root.numColW
            Layout.preferredHeight: 24
            Layout.alignment: Qt.AlignVCenter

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
                width: 14
                height: 14
                iconWidth: 14
                iconHeight: 14
                source: (root.isCurrentTrack && root.isPlaying && !root.rowHovered) ? "qrc:/icons/volume.svg" : "qrc:/icons/play.svg"
                iconColor: Theme.systemRed
            }
        }

        // Fixed 40x40 artwork column (playlist / songlist / artist top songs)
        Item {
            visible: root.showArtwork
            Layout.preferredWidth: root.artColW
            Layout.minimumWidth: root.artColW
            Layout.maximumWidth: root.artColW
            Layout.preferredHeight: 40
            Layout.alignment: Qt.AlignVCenter

            ArtworkImage {
                anchors.fill: parent
                cornerRadius: 4
                sourceUrl: root.trackData.artwork_url || ""
            }

            Rectangle {
                anchors.fill: parent
                radius: 4
                visible: root.rowHovered || (root.isCurrentTrack && !root.showNumber)
                color: "#66000000"

                SvgIcon {
                    anchors.centerIn: parent
                    width: 15
                    height: 15
                    iconWidth: 15
                    iconHeight: 15
                    source: (root.isCurrentTrack && root.isPlaying && !root.rowHovered) ? "qrc:/icons/volume.svg" : "qrc:/icons/play.svg"
                    iconColor: "#ffffff"
                }
            }
        }

        // Title + Explicit badge (+ subtitle artist in non-playlist views)
        ColumnLayout {
            Layout.fillWidth: !root.isPlaylist
            Layout.preferredWidth: root.isPlaylist ? root.titleColW : 1
            Layout.minimumWidth: 0
            Layout.maximumWidth: root.isPlaylist ? root.titleColW : 100000
            Layout.alignment: Qt.AlignVCenter
            spacing: 2

            Item {
                id: titleRowBox
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                Layout.preferredHeight: Math.max(titleText.implicitHeight, 16)
                clip: true

                Text {
                    id: titleText
                    anchors.left: parent.left
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(implicitWidth, Math.max(0, parent.width - (explicitBadge.visible ? 20 : 0)))
                    text: root.trackData.title || ""
                    elide: Text.ElideRight
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.bodySize
                    font.weight: root.isCurrentTrack ? Font.DemiBold : Font.Medium
                    color: root.isCurrentTrack ? Theme.systemRed : root.fgPrimary
                }

                Rectangle {
                    id: explicitBadge
                    visible: !!root.trackData.is_explicit
                    anchors.left: titleText.right
                    anchors.leftMargin: 6
                    anchors.verticalCenter: parent.verticalCenter
                    width: 14
                    height: 14
                    radius: 3
                    color: root.effDark ? "#40ffffff" : "#26000000"

                    Text {
                        anchors.centerIn: parent
                        text: "E"
                        font.family: Typography.fontFamily
                        font.pixelSize: 9
                        font.weight: Font.Bold
                        color: root.effDark ? "#d9000000" : "#e6ffffff"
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

        // Fixed-proportion Artist column (playlist / songlist)
        Text {
            visible: root.isPlaylist
            Layout.fillWidth: false
            Layout.preferredWidth: root.artistColW
            Layout.minimumWidth: 0
            Layout.maximumWidth: root.artistColW
            Layout.alignment: Qt.AlignVCenter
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

        // Fixed-proportion Album column (playlist / songlist)
        Text {
            visible: root.isPlaylist
            Layout.fillWidth: false
            Layout.preferredWidth: root.albumColW
            Layout.minimumWidth: 0
            Layout.maximumWidth: root.albumColW
            Layout.alignment: Qt.AlignVCenter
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
                onClicked: root.albumClicked(
                    root.trackData.album_id || "",
                    root.trackData.album_name || "",
                    root.trackData.id || "",
                    root.trackData.kind || "songs"
                )
            }
        }

        // Fixed-width Time column
        Text {
            Layout.preferredWidth: root.timeColW
            Layout.minimumWidth: root.timeColW
            Layout.maximumWidth: root.timeColW
            Layout.alignment: Qt.AlignVCenter
            horizontalAlignment: Text.AlignRight
            text: formatDuration(root.trackData.duration_ms || 0)
            font.family: Typography.fontFamily
            font.pixelSize: Typography.calloutSize
            color: root.fgSecondary
        }

        // Tightly grouped trailing action icons (Download, Favorite star, More)
        RowLayout {
            Layout.preferredWidth: root.actionsGroupW
            Layout.minimumWidth: root.actionsGroupW
            Layout.maximumWidth: root.actionsGroupW
            Layout.preferredHeight: 24
            Layout.alignment: Qt.AlignVCenter
            spacing: root.actionsGap

            Item {
                id: trackDlBadge
                Layout.preferredWidth: root.dlColW
                Layout.minimumWidth: root.dlColW
                Layout.maximumWidth: root.dlColW
                Layout.preferredHeight: 22
                Layout.alignment: Qt.AlignVCenter
                opacity: root.isDownloaded ? 1.0 : (root.isDownloading ? 0.55 : 0.0)
                Behavior on opacity { NumberAnimation { duration: 100 } }

                SvgIcon {
                    anchors.centerIn: parent
                    width: 12
                    height: 12
                    iconWidth: 12
                    iconHeight: 12
                    source: "qrc:/icons/download.svg"
                    iconColor: root.isDownloaded ? Theme.systemRed : root.fgSecondary
                }
            }

            Rectangle {
                id: trackFavBtn
                Layout.preferredWidth: root.favColW
                Layout.minimumWidth: root.favColW
                Layout.maximumWidth: root.favColW
                Layout.preferredHeight: 22
                Layout.alignment: Qt.AlignVCenter
                radius: 11
                color: trackFavMouse.containsMouse ? Theme.systemQuaternary : "transparent"
                opacity: (root.rowHovered || !!root.trackData.is_favorited) ? 1.0 : 0.0
                Behavior on opacity { NumberAnimation { duration: 100 } }

                SvgIcon {
                    anchors.centerIn: parent
                    width: 12
                    height: 12
                    iconWidth: 12
                    iconHeight: 12
                    source: root.trackData.is_favorited ? "qrc:/icons/favorite-filled.svg" : "qrc:/icons/favorite.svg"
                    iconColor: root.trackData.is_favorited ? Theme.favoriteColor : root.fgSecondary
                }

                MouseArea {
                    id: trackFavMouse
                    anchors.fill: parent
                    enabled: trackFavBtn.opacity > 0.01
                    hoverEnabled: true
                    cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                    onClicked: root.toggleFavoriteRequested(root.trackData)
                }
            }

            Rectangle {
                id: trackMoreBtn
                Layout.preferredWidth: root.moreColW
                Layout.minimumWidth: root.moreColW
                Layout.maximumWidth: root.moreColW
                Layout.preferredHeight: 22
                Layout.alignment: Qt.AlignVCenter
                radius: 11
                color: trackMoreMouse.containsMouse ? Theme.systemQuaternary : "transparent"
                opacity: root.rowHovered ? 1.0 : 0.0
                Behavior on opacity { NumberAnimation { duration: 100 } }

                SvgIcon {
                    anchors.centerIn: parent
                    width: 13
                    height: 13
                    iconWidth: 13
                    iconHeight: 13
                    source: "qrc:/icons/more.svg"
                    iconColor: Theme.systemRed
                }

                MouseArea {
                    id: trackMoreMouse
                    anchors.fill: parent
                    enabled: trackMoreBtn.opacity > 0.01
                    hoverEnabled: true
                    cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
                    onClicked: {
                        const pt = trackMoreBtn.mapToGlobal(trackMoreBtn.width / 2, trackMoreBtn.height)
                        root.contextMenuRequested(root.trackData, pt.x, pt.y)
                    }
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
