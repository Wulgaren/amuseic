import QtQuick
import QtQuick.Layouts
import "../singletons"
import "../components"

ColumnLayout {
    id: root
    property bool isAuthenticated: false
    property string currentPath: ""
    property string title: ""
    property string subtitle: ""
    property var shelves: []
    property var tracks: []
    property int gutter: 40
    property real scrollY: 0
    property real viewportHeight: 0

    signal itemActivated(string routePath)
    signal signInRequested()
    signal playRequested(var payload)
    signal playTrackListRequested(var tracks, int startIndex)
    signal contextMenuRequested(var payload, real gx, real gy)
    signal artistClicked(string artistId, string artistName)
    property string activeTrackId: ""
    property string highlightedTrackId: ""
    property bool isPlaying: false
    signal albumClicked(string albumId, string albumName, string trackId, string trackKind)
    signal toggleFavoriteRequested(var payload)

    readonly property var primaryItems: (shelves.length > 0 && shelves[0].items) ? shelves[0].items : []

    spacing: 20

    Rectangle {
        visible: !root.isAuthenticated && root.currentPath !== "/library/downloaded" && root.primaryItems.length === 0 && root.tracks.length === 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        Layout.preferredHeight: 200
        radius: 12
        color: Theme.shelfBg
        border.width: 1
        border.color: Theme.navigationBorderColor

        ColumnLayout {
            anchors.centerIn: parent
            spacing: 10

            Text {
                Layout.alignment: Qt.AlignHCenter
                text: root.currentPath.indexOf("favorite-songs") !== -1
                    ? Strings.t("ASE.Web.Music.Library.FavoriteMix.Unavailable.SignIn")
                    : Strings.t("ASE.Web.Music.Error.EmptyLibraryState.Header")
                font.family: Typography.fontFamily
                font.pixelSize: Typography.title2Size
                font.weight: Font.DemiBold
                color: Theme.systemPrimary
            }

            Text {
                Layout.alignment: Qt.AlignHCenter
                text: root.subtitle.length > 0
                    ? root.subtitle
                    : Strings.t("ASE.Web.Music.Error.EmptyLibraryState.Description")
                font.family: Typography.fontFamily
                font.pixelSize: Typography.bodySize
                color: Theme.systemSecondary
            }

            Rectangle {
                Layout.alignment: Qt.AlignHCenter
                Layout.topMargin: 4
                Layout.preferredWidth: 112
                Layout.preferredHeight: 34
                radius: 17
                color: libSignInMouse.containsMouse ? Qt.darker(Theme.systemRed, 1.08) : Theme.systemRed

                Text {
                    anchors.centerIn: parent
                    text: Strings.t("ASE.Web.Platform.Shared.AX.SignIn")
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.bodySize
                    font.weight: Font.DemiBold
                    color: "#ffffff"
                }

                MouseArea {
                    id: libSignInMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: root.signInRequested()
                }
            }
        }
    }

    Rectangle {
        visible: (root.isAuthenticated || root.currentPath === "/library/downloaded") && root.primaryItems.length === 0 && root.tracks.length === 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        Layout.preferredHeight: 170
        radius: 12
        color: Theme.shelfBg
        border.width: 1
        border.color: Theme.navigationBorderColor

        ColumnLayout {
            anchors.centerIn: parent
            spacing: 6

            Text {
                Layout.alignment: Qt.AlignHCenter
                text: root.currentPath === "/library/downloaded"
                    ? Strings.t("Amuseic.Offline.EmptyTitle")
                    : (root.currentPath.indexOf("made-for-you") !== -1
                        ? Strings.t("ASE.Web.Music.Library.MadeForYou.Empty")
                        : Strings.t("ASE.Web.Music.Error.EmptyLibraryState.Header"))
                font.family: Typography.fontFamily
                font.pixelSize: Typography.title3Size
                font.weight: Font.DemiBold
                color: Theme.systemPrimary
            }

            Text {
                Layout.alignment: Qt.AlignHCenter
                text: root.subtitle.length > 0
                    ? root.subtitle
                    : Strings.t("ASE.Web.Music.Error.EmptyLibraryState.Description")
                font.family: Typography.fontFamily
                font.pixelSize: Typography.bodySize
                color: Theme.systemSecondary
            }
        }
    }

    // Wrapper Item keeps Flow.implicitWidth (single-row sum) out of ColumnLayout sizing.
    Item {
        visible: root.primaryItems.length > 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        Layout.preferredHeight: libraryGrid.implicitHeight

        Flow {
            id: libraryGrid
            width: parent.width
            spacing: 20

            readonly property int cols: {
                const w = Math.max(300, width)
                if (w >= 1100) return 6
                if (w >= 860) return 5
                if (w >= 640) return 4
                if (w >= 440) return 3
                return 2
            }
            readonly property int computedCardWidth: Math.max(136, Math.floor((width - (cols - 1) * spacing) / cols))

            Repeater {
                model: root.primaryItems
                delegate: Item {
                    id: cardSlot
                    required property var modelData
                    width: libraryGrid.computedCardWidth
                    height: Math.max(1, cardDelegate.implicitHeight)
                    readonly property bool inRenderWindow: {
                        if (root.viewportHeight <= 0 || height <= 0) return true
                        const baseY = libraryGrid.parent ? libraryGrid.parent.y : 0
                        const top = baseY + y
                        const bot = top + height
                        const pad = Math.max(360, root.viewportHeight * 0.5)
                        return bot >= (root.scrollY - pad) && top <= (root.scrollY + root.viewportHeight + pad)
                    }

                    LockupCard {
                        id: cardDelegate
                        visible: cardSlot.inRenderWindow
                        itemData: cardSlot.modelData
                        cardWidth: libraryGrid.computedCardWidth
                        onActivated: (path) => root.itemActivated(path)
                        onPlayRequested: (payload) => root.playRequested(payload)
                        onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                    }
                }
            }
        }
    }

    ColumnLayout {
        id: libraryTracksCol
        visible: root.tracks.length > 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        spacing: 2

        Item {
            id: libSongsHeader
            Layout.fillWidth: true
            Layout.preferredHeight: 24
            Layout.bottomMargin: 4

            readonly property real flexW: Math.max(120, width - (8 + 12 + 12 + 40 + 44 + 26 + 26 + 26 + 8 * 12))
            readonly property real titleW: Math.floor(flexW * 0.44)
            readonly property real artistW: Math.floor(flexW * 0.28)
            readonly property real albumW: Math.max(0, flexW - titleW - artistW)

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 8
                anchors.rightMargin: 12
                spacing: 12

                Item { Layout.preferredWidth: 12; Layout.preferredHeight: 18 }
                Item { Layout.preferredWidth: 40; Layout.preferredHeight: 18 }

                Text {
                    Layout.preferredWidth: libSongsHeader.titleW
                    Layout.minimumWidth: 0
                    Layout.maximumWidth: libSongsHeader.titleW
                    elide: Text.ElideRight
                    text: Strings.t("ASE.Web.Music.SongsListHeaders.song")
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    color: Theme.systemSecondary
                }

                Text {
                    Layout.preferredWidth: libSongsHeader.artistW
                    Layout.minimumWidth: 0
                    Layout.maximumWidth: libSongsHeader.artistW
                    elide: Text.ElideRight
                    text: Strings.t("ASE.Web.Music.SongsListHeaders.artist")
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    color: Theme.systemSecondary
                }

                Text {
                    Layout.preferredWidth: libSongsHeader.albumW
                    Layout.minimumWidth: 0
                    Layout.maximumWidth: libSongsHeader.albumW
                    elide: Text.ElideRight
                    text: Strings.t("ASE.Web.Music.SongsListHeaders.album")
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    color: Theme.systemSecondary
                }

                Text {
                    Layout.preferredWidth: 44
                    Layout.minimumWidth: 44
                    Layout.maximumWidth: 44
                    horizontalAlignment: Text.AlignRight
                    text: Strings.t("ASE.Web.Music.SongsListHeaders.time")
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    color: Theme.systemSecondary
                }

                Item { Layout.preferredWidth: 26; Layout.preferredHeight: 18 }
                Item { Layout.preferredWidth: 26; Layout.preferredHeight: 18 }
                Item { Layout.preferredWidth: 26; Layout.preferredHeight: 18 }
            }
        }

        Repeater {
            model: root.tracks
            delegate: Item {
                id: trackSlot
                required property var modelData
                required property int index
                Layout.fillWidth: true
                Layout.preferredHeight: Math.max(44, trackItem.implicitHeight)
                readonly property bool inRenderWindow: {
                    if (root.viewportHeight <= 0 || height <= 0) return true
                    const top = libraryTracksCol.y + y
                    const bot = top + height
                    const pad = Math.max(360, root.viewportHeight * 0.5)
                    return bot >= (root.scrollY - pad) && top <= (root.scrollY + root.viewportHeight + pad)
                }

                TrackRow {
                    id: trackItem
                    anchors.left: parent.left
                    anchors.right: parent.right
                    visible: trackSlot.inRenderWindow
                    trackData: trackSlot.modelData
                    rowIndex: trackSlot.index
                    isPlaylist: true
                    showNumber: false
                    showArtwork: true
                    activeTrackId: root.activeTrackId
                    highlightedTrackId: root.highlightedTrackId
                    isPlaying: root.isPlaying
                    onPlayRequested: (trackData, rowIndex) => root.playTrackListRequested(root.tracks, rowIndex)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                    onArtistClicked: (aid, aname) => root.artistClicked(aid, aname)
                    onAlbumClicked: (albid, albname, tid, tkind) => root.albumClicked(albid, albname, tid, tkind)
                    onToggleFavoriteRequested: (payload) => root.toggleFavoriteRequested(payload)
                }
            }
        }
    }
}
