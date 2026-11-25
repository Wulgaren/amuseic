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

    signal itemActivated(string routePath)
    signal signInRequested()
    signal playRequested(var payload)
    signal playTrackListRequested(var tracks, int startIndex)
    signal contextMenuRequested(var payload, real gx, real gy)
    signal artistClicked(string artistId, string artistName)
    signal albumClicked(string albumId, string albumName)
    signal toggleFavoriteRequested(var payload)

    readonly property var primaryItems: (shelves.length > 0 && shelves[0].items) ? shelves[0].items : []

    spacing: 20

    Rectangle {
        visible: !root.isAuthenticated && root.primaryItems.length === 0 && root.tracks.length === 0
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
        visible: root.isAuthenticated && root.primaryItems.length === 0 && root.tracks.length === 0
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
                text: root.currentPath.indexOf("made-for-you") !== -1
                    ? Strings.t("ASE.Web.Music.Library.MadeForYou.Empty")
                    : Strings.t("ASE.Web.Music.Error.EmptyLibraryState.Header")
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
                delegate: LockupCard {
                    required property var modelData
                    itemData: modelData
                    cardWidth: libraryGrid.computedCardWidth
                    onActivated: (path) => root.itemActivated(path)
                    onPlayRequested: (payload) => root.playRequested(payload)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                }
            }
        }
    }

    ColumnLayout {
        visible: root.tracks.length > 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        spacing: 2

        Repeater {
            model: root.tracks
            delegate: TrackRow {
                required property var modelData
                required property int index
                Layout.fillWidth: true
                trackData: modelData
                rowIndex: index
                isPlaylist: true
                showNumber: false
                showArtwork: true
                onPlayRequested: (trackData, rowIndex) => root.playTrackListRequested(root.tracks, rowIndex)
                onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                onArtistClicked: (aid, aname) => root.artistClicked(aid, aname)
                onAlbumClicked: (albid, albname) => root.albumClicked(albid, albname)
                onToggleFavoriteRequested: (payload) => root.toggleFavoriteRequested(payload)
            }
        }
    }
}
