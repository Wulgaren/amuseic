import QtQuick
import "../singletons"

// @slot LockupCard itemData=root.itemData cardWidth=root.cardWidth
Item {
    id: root
    property var itemData: ({})
    property int cardWidth: 168
    property bool hasAmbientBg: false
    property bool isDarkAmbient: false
    property bool lazyArtwork: true
    // @style-prop LockupCard color
    readonly property color fgPrimary: hasAmbientBg ? (isDarkAmbient ? "#ebffffff" : "#e0000000") : Theme.systemPrimary
    // @style-prop "LockupCard > .subtitle" color
    readonly property color fgSecondary: hasAmbientBg ? (isDarkAmbient ? "#a3ffffff" : "#8f000000") : Theme.systemSecondary
    signal activated(string routePath)
    signal playRequested(var payload)
    signal contextMenuRequested(var payload, real gx, real gy)

    readonly property string itemKind: itemData.kind || ""
    readonly property bool isWide: (itemData.aspect_ratio || "") === "wide"
    readonly property int artHeight: isWide ? Math.round(cardWidth * 9 / 16) : cardWidth
    readonly property bool isArtist: itemKind === "artists" || itemKind === "library-artists" || itemKind === "social-profiles"
    readonly property bool isFolder: !!itemData.is_folder || itemKind === "library-playlist-folders"
    readonly property bool isSong: itemKind === "songs" || itemKind === "library-songs"
    readonly property bool playOnLeftPress: itemKind === "stations" || itemKind === "music-videos" || itemKind === "songs" || itemKind === "library-songs" || itemKind === "uploaded-audios"
    readonly property var socialBadges: (isArtist || !itemData.id) ? [] : Theme.socialBadgesFor(itemData.id, itemData.catalog_id || "", 3)

    width: cardWidth
    height: artHeight + 48
    implicitWidth: cardWidth
    implicitHeight: artHeight + 48
    scale: cardMouse.pressed ? 0.98 : 1.0
    Behavior on scale {
        enabled: !Theme.reducedMotion
        SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
    }

    GridView.onPooled: {
        scale = 1.0
        cardArtBox.hoverOverlayAlpha = 0.0
    }

    MouseArea {
        id: cardMouse
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        onClicked: (mouse) => {
            if (mouse.button === Qt.RightButton) {
                const pt = cardMouse.mapToGlobal(mouse.x, mouse.y)
                root.contextMenuRequested(root.itemData, pt.x, pt.y)
                return
            }
            if (root.playOnLeftPress) {
                root.playRequested(root.itemData)
                return
            }
            if (root.itemData.route_path) {
                root.activated(root.itemData.route_path)
            }
        }
    }

    Loader {
        anchors.fill: parent
        active: root.isSong && !Theme.fullScreenModalOpen
        sourceComponent: Item {
            TrackSelection {
                id: cardDragSelection
            }

            DragHandler {
                target: null
                dragThreshold: 8
                grabPermissions: PointerHandler.CanTakeOverFromAnything | PointerHandler.ApprovesCancellation
                cursorShape: active ? Qt.ClosedHandCursor : Qt.ArrowCursor
                onActiveChanged: {
                    if (active) {
                        cardDragSelection.beginTracksDrag([root.itemData], centroid.scenePosition.x, centroid.scenePosition.y)
                    } else {
                        cardDragSelection.endDrag()
                    }
                }
                onCentroidChanged: {
                    if (active) {
                        cardDragSelection.moveDrag(centroid.scenePosition.x, centroid.scenePosition.y)
                    }
                }
            }
        }
    }

    Column {
        anchors.fill: parent
        spacing: 6

        Item {
            id: cardArtBox
            width: root.cardWidth
            height: root.artHeight

            Rectangle {
                visible: !Theme.increasedContrast
                anchors.fill: parent
                anchors.topMargin: 3
                anchors.bottomMargin: -3
                radius: root.isArtist ? root.cardWidth * 0.5 : Theme.artworkRadius
                color: Theme.isDark ? "#26000000" : "#14000000"
            }

            ArtworkImage {
                id: cardArt
                anchors.fill: parent
                sourceUrl: root.isFolder ? "" : (root.itemData.artwork_url || root.itemData.hero_artwork_url || "")
                bgColor: root.itemData.bg_color || ""
                circular: root.isArtist
                artistPictures: root.itemKind === "artists" || root.itemKind === "library-artists"
                cornerRadius: Theme.artworkRadius
                lazyLoad: root.lazyArtwork
                placeholderIconSource: root.isFolder ? "qrc:/icons/library/folder.svg" : "qrc:/icons/brand/app-icon.svg"
                placeholderIconScale: root.isFolder ? 0.44 : 0.35
                placeholderIconMaxSize: root.isFolder ? 74 : 40
            }

            readonly property bool artHovered: cardMouse.containsMouse || (hoverOverlayLoader.item !== null && hoverOverlayLoader.item.childHovered)
            property real hoverOverlayAlpha: artHovered ? 1.0 : 0.0
            Behavior on hoverOverlayAlpha {
                enabled: !Theme.reducedMotion
                NumberAnimation { duration: 130; easing.type: Easing.OutQuad }
            }

            Loader {
                id: socialBadgeLoader
                active: root.socialBadges.length > 0
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                anchors.margins: 8
                sourceComponent: Row {
                    id: socialBadgeOverlay
                    visible: opacity > 0.01
                    spacing: -8
                    opacity: cardArtBox.artHovered ? 0.0 : 1.0
                    Behavior on opacity { NumberAnimation { duration: 130; easing.type: Easing.OutQuad } }

                    Repeater {
                        model: root.socialBadges
                        delegate: Item {
                            required property var modelData
                            required property int index
                            width: 32
                            height: 32
                            z: root.socialBadges.length - index

                            Rectangle {
                                anchors.centerIn: parent
                                width: parent.width + 2
                                height: parent.height + 2
                                radius: width / 2
                                color: "#40000000"
                            }

                            Rectangle {
                                anchors.fill: parent
                                radius: 16
                                color: "#3a3a40"
                                border.width: 1.5
                                border.color: "#ffffff"

                                ArtworkImage {
                                    visible: (modelData.artwork_url || "").length > 0
                                    anchors.fill: parent
                                    anchors.margins: 1.5
                                    circular: true
                                    lazyLoad: false
                                    sourceUrl: modelData.artwork_url || ""
                                }

                                Text {
                                    visible: (modelData.artwork_url || "").length === 0
                                    anchors.centerIn: parent
                                    text: ((modelData.name || modelData.handle || "?").replace(/^@/, "").slice(0, 1)).toUpperCase()
                                    font.family: Typography.fontFamily
                                    font.pixelSize: 12
                                    font.weight: Font.Bold
                                    color: "#ffffff"
                                }
                            }
                        }
                    }
                }
            }

            Loader {
                id: hoverOverlayLoader
                anchors.fill: parent
                active: cardArtBox.artHovered || cardArtBox.hoverOverlayAlpha > 0.01
                sourceComponent: Item {
                    anchors.fill: parent
                    opacity: cardArtBox.hoverOverlayAlpha
                    readonly property bool childHovered: playBtnMouse.containsMouse || moreBtnMouse.containsMouse

                    // @style "LockupCard > .artwork" keep-color
                    Rectangle {
                        anchors.fill: parent
                        radius: root.isArtist ? width / 2 : Theme.artworkRadius
                        color: "#38000000"
                    }

                    Item {
                        id: playBtn
                        anchors.left: parent.left
                        anchors.bottom: parent.bottom
                        anchors.margins: 8
                        width: 32
                        height: 32
                        visible: !root.isArtist && !root.isFolder
                        scale: playBtnMouse.pressed ? 0.88 : (playBtnMouse.containsMouse ? 1.06 : 1.0)
                        Behavior on scale {
                            enabled: !Theme.reducedMotion
                            SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
                        }

                        FrostedPillBackdrop {
                            anchors.fill: parent
                            sourceItem: cardArt
                            radius: 16
                            variant: "darkPlatter"
                            hovered: playBtnMouse.containsMouse
                            active: playBtn.visible
                        }

                        SvgIcon {
                            anchors.centerIn: parent
                            anchors.horizontalCenterOffset: 1
                            width: 15
                            height: 15
                            iconWidth: 15
                            iconHeight: 15
                            source: "qrc:/icons/player/play.svg"
                            iconColor: "#ffffff"
                        }

                        MouseArea {
                            id: playBtnMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onPressed: root.playRequested(root.itemData)
                        }
                    }

                    Item {
                        id: moreBtn
                        anchors.right: parent.right
                        anchors.bottom: parent.bottom
                        anchors.margins: 8
                        width: 32
                        height: 32

                        FrostedPillBackdrop {
                            anchors.fill: parent
                            sourceItem: cardArt
                            radius: 16
                            variant: "darkPlatter"
                            hovered: moreBtnMouse.containsMouse
                            active: true
                        }

                        SvgIcon {
                            anchors.centerIn: parent
                            width: 16
                            height: 16
                            iconWidth: 16
                            iconHeight: 16
                            source: "qrc:/icons/actions/more.svg"
                            iconColor: "#ffffff"
                        }

                        MouseArea {
                            id: moreBtnMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: {
                                const pt = moreBtn.mapToGlobal(moreBtn.width / 2, moreBtn.height)
                                root.contextMenuRequested(root.itemData, pt.x, pt.y)
                            }
                        }
                    }
                }
            }
        }

        Column {
            width: root.cardWidth
            spacing: 1

            Item {
                width: root.cardWidth
                height: 16

                // @style "LockupCard > .title"
                Text {
                    id: cardTitleTxt
                    anchors.left: parent.left
                    anchors.verticalCenter: parent.verticalCenter
                    width: Math.min(implicitWidth, Math.max(0, parent.width - (explicitBadge.visible ? 17 : 0)))
                    text: root.itemData.title || ""
                    textFormat: Text.PlainText
                    elide: Text.ElideRight
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    font.weight: Font.Medium
                    color: root.fgPrimary
                }

                // @style "LockupCard > .badge"
                Rectangle {
                    id: explicitBadge
                    visible: !!root.itemData.is_explicit
                    anchors.left: cardTitleTxt.right
                    anchors.leftMargin: 4
                    anchors.verticalCenter: parent.verticalCenter
                    width: 13
                    height: 13
                    radius: 2.5
                    color: Theme.systemTertiary

                    Text {
                        anchors.centerIn: parent
                        text: "E"
                        textFormat: Text.PlainText
                        font.family: Typography.fontFamily
                        font.pixelSize: 9
                        font.weight: Font.Bold
                        color: Theme.pageBg
                    }
                }
            }

            // @style "LockupCard > .subtitle"
            Text {
                width: root.cardWidth
                text: root.itemData.subtitle || ""
                textFormat: Text.PlainText
                elide: Text.ElideRight
                font.family: Typography.fontFamily
                font.pixelSize: 12
                color: root.fgSecondary
            }
        }
    }
}
