import QtQuick
import QtQuick.Layouts
import "../singletons"
import "../components"

ColumnLayout {
    id: root
    property var shelves: []
    property var tracks: []
    property int gutter: 25
    property real scrollY: 0
    property real viewportHeight: 0
    property real yOffset: 0
    signal itemActivated(string routePath)
    signal playRequested(var payload)
    signal playTrackListRequested(var tracks, int startIndex)
    signal contextMenuRequested(var payload, real gx, real gy)
    signal seeAllRequested(var shelfPayload)

    spacing: 20

    Repeater {
        model: root.shelves
        delegate: Item {
            id: shelfSlot
            required property var modelData
            Layout.fillWidth: true
            Layout.preferredHeight: shelfLoader.item ? Math.max(1, shelfLoader.item.implicitHeight) : 260
            readonly property bool inRenderWindow: {
                if (root.viewportHeight <= 0 || height <= 0) return true
                const top = root.yOffset + y
                const bot = top + height
                const pad = Math.max(360, root.viewportHeight * 0.5)
                return bot >= (root.scrollY - pad) && top <= (root.scrollY + root.viewportHeight + pad)
            }

            Loader {
                id: shelfLoader
                anchors.left: parent.left
                anchors.right: parent.right
                visible: shelfSlot.inRenderWindow
                sourceComponent: {
                const k = modelData.kind || "lockup"
                if (k === "hero") return heroComp
                if (k === "powerswoosh") return powerswooshComp
                if (k === "circle_lockup") return circleLockupComp
                if (k === "brick") return brickComp
                if (k === "two_row_lockup") return twoRowComp
                if (k === "top_search_lockup") return topSearchComp
                if (k === "song_grid") return songGridComp
                if (k === "link_list") return linkListComp
                if (k === "grid") return gridComp
                return lockupComp
            }

            Component {
                id: powerswooshComp
                PowerSwooshShelf {
                    title: modelData.title || ""
                    items: modelData.items || []
                    gutter: root.gutter
                    showChevron: !(modelData.hide_chevron === true)
                    seeAllRoute: modelData.see_all_route || ""
                    onItemActivated: (path) => root.itemActivated(path)
                    onPlayRequested: (payload) => root.playRequested(payload)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                    onSeeAllRequested: (shelfPayload) => root.seeAllRequested(shelfPayload)
                }
            }

            Component {
                id: circleLockupComp
                CircleLockupShelf {
                    title: modelData.title || ""
                    items: modelData.items || []
                    gutter: root.gutter
                    seeAllRoute: modelData.see_all_route || ""
                    onItemActivated: (path) => root.itemActivated(path)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                    onSeeAllRequested: (shelfPayload) => root.seeAllRequested(shelfPayload)
                }
            }

            Component {
                id: twoRowComp
                TwoRowLockupShelf {
                    title: modelData.title || ""
                    items: modelData.items || []
                    gutter: root.gutter
                    seeAllRoute: modelData.see_all_route || ""
                    onItemActivated: (path) => root.itemActivated(path)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                    onSeeAllRequested: (shelfPayload) => root.seeAllRequested(shelfPayload)
                }
            }

            Component {
                id: topSearchComp
                TopSearchLockupShelf {
                    title: modelData.title || ""
                    items: modelData.items || []
                    gutter: root.gutter
                    showChevron: !(modelData.hide_chevron === true)
                    seeAllRoute: modelData.see_all_route || ""
                    onItemActivated: (path) => root.itemActivated(path)
                    onPlayRequested: (payload) => root.playRequested(payload)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                    onSeeAllRequested: (shelfPayload) => root.seeAllRequested(shelfPayload)
                }
            }

            Component {
                id: heroComp
                HeroShelf {
                    title: modelData.title || ""
                    items: modelData.items || []
                    gutter: root.gutter
                    onItemActivated: (path) => root.itemActivated(path)
                    onPlayRequested: (payload) => root.playRequested(payload)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                }
            }

            Component {
                id: brickComp
                ShelfGrid {
                    title: modelData.title || ""
                    items: modelData.items || []
                    gutter: root.gutter
                    wideCards: true
                    showChevron: false
                    onItemActivated: (path) => root.itemActivated(path)
                    onPlayRequested: (payload) => root.playRequested(payload)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                }
            }

            Component {
                id: linkListComp
                MoreToExploreShelf {
                    title: modelData.title || ""
                    items: modelData.items || []
                    gutter: root.gutter
                    onItemActivated: (path) => root.itemActivated(path)
                }
            }

            Component {
                id: songGridComp
                SongGridShelf {
                    title: modelData.title || ""
                    tracks: modelData.tracks || []
                    gutter: root.gutter
                    seeAllRoute: modelData.see_all_route || ""
                    onPlayTrackListRequested: (tracks, startIndex) => root.playTrackListRequested(tracks, startIndex)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                    onSeeAllRequested: (shelfPayload) => root.seeAllRequested(shelfPayload)
                }
            }

            Component {
                id: lockupComp
                ShelfGrid {
                    title: modelData.title || ""
                    items: modelData.items || []
                    gutter: root.gutter
                    wideCards: (modelData.kind || "") === "category_grid"
                    showChevron: !(modelData.hide_chevron === true)
                    seeAllRoute: modelData.see_all_route || ""
                    headerEyebrow: modelData.header_eyebrow || ""
                    headerArtworkUrl: modelData.header_artwork_url || ""
                    headerArtworkKind: modelData.header_artwork_kind || ""
                    onItemActivated: (path) => root.itemActivated(path)
                    onPlayRequested: (payload) => root.playRequested(payload)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                    onSeeAllRequested: (shelfPayload) => root.seeAllRequested(shelfPayload)
                }
            }

            Component {
                id: gridComp
                ColumnLayout {
                    readonly property var gridItems: modelData.items || []
                    readonly property bool isWideGrid: gridItems.length > 0 && ((gridItems[0].aspect_ratio || "") === "wide")
                    spacing: 14
                    Layout.fillWidth: true
                    Layout.leftMargin: root.gutter
                    Layout.rightMargin: root.gutter

                    Flow {
                        id: shelfFlow
                        Layout.fillWidth: true
                        spacing: 16
                        readonly property int cols: {
                            const w = Math.max(width, 320)
                            if (isWideGrid) return w >= 900 ? 4 : (w >= 560 ? 3 : 2)
                            return w >= 1200 ? 6 : (w >= 960 ? 5 : (w >= 720 ? 4 : (w >= 480 ? 3 : 2)))
                        }
                        readonly property real cardW: Math.max(120, Math.floor((width - spacing * (cols - 1)) / cols))

                        Repeater {
                            model: gridItems
                            delegate: LockupCard {
                                required property var modelData
                                itemData: modelData
                                cardWidth: shelfFlow.cardW
                                onActivated: (path) => root.itemActivated(path)
                                onPlayRequested: (payload) => root.playRequested(payload)
                                onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                            }
                        }
                    }
                }
            }
            }
        }
    }

    ColumnLayout {
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        visible: root.tracks.length > 0
        spacing: 8

        Text {
            text: Strings.t("ASE.Web.Music.SideBar.Songs")
            font.family: Typography.fontFamily
            font.pixelSize: Typography.title2Size
            font.weight: Font.Bold
            color: Theme.systemPrimary
        }

        Repeater {
            model: root.tracks
            delegate: TrackRow {
                required property var modelData
                required property int index
                Layout.fillWidth: true
                trackData: modelData
                rowIndex: index
                showArtwork: true
                onPlayRequested: (trackData, rowIndex) => root.playTrackListRequested(root.tracks, rowIndex)
                onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
            }
        }
    }
}
