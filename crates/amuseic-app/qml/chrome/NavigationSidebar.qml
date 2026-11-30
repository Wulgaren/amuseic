import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Effects
import QtQuick.Window
import "../singletons"
import "../components"

Rectangle {
    id: root
    property real currentScrollY: 0
    property bool mobileDrawerMode: false
    property bool isAuthenticated: false
    property string userDisplayName: ""
    property string userAvatarUrl: ""
    property string storefront: "us"
    property var pinsList: []
    property var playlistsList: []
    property string ambientBgColor: ""
    property bool ambientIsDark: false
    property bool accountMenuOpen: false
    property bool canGoBack: false
    property bool canGoForward: false
    property bool hasLeftTrafficLights: Qt.platform.os === "osx"

    signal itemActivated()
    signal searchEdited(string term)
    signal signInRequested()
    signal signOutRequested()
    signal openMyProfileRequested()
    signal goBackRequested()
    signal goForwardRequested()
    signal settingsRequested()
    signal contextMenuRequested(var payload, real gx, real gy)

    property Item backdropSource: null
    readonly property bool hasAmbientBg: ambientBgColor.length > 0
    readonly property color fg: hasAmbientBg ? (ambientIsDark ? "#f2ffffff" : "#e8141417") : Theme.systemPrimary
    readonly property color fgSecondary: hasAmbientBg ? (ambientIsDark ? "#a8ffffff" : "#99141417") : Theme.systemSecondary

    color: "transparent"

    GlassBackdrop {
        anchors.fill: parent
        visible: !root.mobileDrawerMode && root.backdropSource !== null && !Theme.increasedContrast
        sourceItem: root.backdropSource
        live: !root.mobileDrawerMode && root.visible && root.backdropSource !== null && !Theme.increasedContrast
        blurStrength: Theme.glassBlurStrength
        saturation: Theme.glassSaturation
        downscale: 4.0
        sourceRect: {
            if (!root.backdropSource) return Qt.rect(0, 0, 1, 1)
            const bw = root.backdropSource.width
            const bh = root.backdropSource.height
            if (bw <= 0 || bh <= 0) return Qt.rect(0, 0, 1, 1)
            const srcOffsetY = root.backdropSource.parent ? root.backdropSource.parent.y : 0
            return Qt.rect(Math.max(0, root.x), Math.max(0, root.y - srcOffsetY), Math.max(1, root.width), Math.max(1, root.height))
        }
    }

    Rectangle {
        anchors.fill: parent
        color: root.mobileDrawerMode
            ? Theme.pageBg
            : Theme.sidebarGlassTint(root.ambientBgColor.length > 0, root.ambientIsDark)
    }

    Rectangle {
        visible: !root.mobileDrawerMode
        width: 1
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        color: Theme.navigationBorderColor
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

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: root.mobileDrawerMode ? 56 : 48

            DragHandler {
                enabled: !root.mobileDrawerMode
                target: null
                onActiveChanged: if (active && root.Window.window) root.Window.window.startSystemMove()
            }

            RowLayout {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.leftMargin: root.mobileDrawerMode ? 16 : (root.hasLeftTrafficLights ? 82 : 16)
                anchors.rightMargin: 12
                anchors.verticalCenter: parent.verticalCenter
                spacing: 6

                Rectangle {
                    visible: !root.mobileDrawerMode
                    width: 30
                    height: 30
                    radius: 15
                    color: root.canGoBack
                        ? (sbBackMouse.pressed ? Theme.systemQuaternary : (sbBackMouse.containsMouse ? Theme.systemQuinary : "transparent"))
                        : "transparent"
                    opacity: root.canGoBack ? 1.0 : 0.3
                    scale: (root.canGoBack && sbBackMouse.pressed) ? 0.9 : 1.0
                    Behavior on scale {
                        enabled: !Theme.reducedMotion
                        SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
                    }

                    SvgIcon {
                        anchors.centerIn: parent
                        width: 14
                        height: 14
                        iconWidth: 14
                        iconHeight: 8
                        rotation: 90
                        source: "qrc:/icons/chevron.svg"
                        iconColor: root.fg
                    }

                    MouseArea {
                        id: sbBackMouse
                        anchors.fill: parent
                        enabled: root.canGoBack
                        hoverEnabled: root.canGoBack
                        cursorShape: root.canGoBack ? Qt.PointingHandCursor : Qt.ArrowCursor
                        onClicked: root.goBackRequested()
                    }
                }

                Rectangle {
                    visible: !root.mobileDrawerMode
                    width: 30
                    height: 30
                    radius: 15
                    color: root.canGoForward
                        ? (sbFwdMouse.pressed ? Theme.systemQuaternary : (sbFwdMouse.containsMouse ? Theme.systemQuinary : "transparent"))
                        : "transparent"
                    opacity: root.canGoForward ? 1.0 : 0.3
                    scale: (root.canGoForward && sbFwdMouse.pressed) ? 0.9 : 1.0
                    Behavior on scale {
                        enabled: !Theme.reducedMotion
                        SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
                    }

                    SvgIcon {
                        anchors.centerIn: parent
                        width: 14
                        height: 14
                        iconWidth: 14
                        iconHeight: 8
                        rotation: -90
                        source: "qrc:/icons/chevron.svg"
                        iconColor: root.fg
                    }

                    MouseArea {
                        id: sbFwdMouse
                        anchors.fill: parent
                        enabled: root.canGoForward
                        hoverEnabled: root.canGoForward
                        cursorShape: root.canGoForward ? Qt.PointingHandCursor : Qt.ArrowCursor
                        onClicked: root.goForwardRequested()
                    }
                }

                SvgIcon {
                    visible: root.mobileDrawerMode
                    iconWidth: 104
                    iconHeight: 20
                    width: 104
                    height: 20
                    source: "qrc:/icons/apple-music-logo.svg"
                    iconColor: root.fg
                }

                Item { Layout.fillWidth: true }
            }
        }

        Flickable {
            Layout.fillWidth: true
            Layout.fillHeight: true
            contentHeight: navColumn.implicitHeight + 20
            clip: true

            ColumnLayout {
                id: navColumn
                width: parent.width
                spacing: 2

                NavRow {
                    label: Strings.t("ASE.Web.Music.Search.Pageheader")
                    iconSource: "qrc:/icons/search.svg"
                    routePath: "/search"
                }

                NavRow {
                    label: Strings.t("ASE.Web.Music.Home.Pageheader")
                    iconSource: "qrc:/icons/home.svg"
                    routePath: "/home"
                }
                NavRow {
                    label: Strings.t("ASE.Web.Music.New.Pageheader")
                    iconSource: "qrc:/icons/new.svg"
                    routePath: "/new"
                }
                NavRow {
                    label: Strings.t("ASE.Web.Music.Radio.Pageheader")
                    iconSource: "qrc:/icons/radio.svg"
                    routePath: "/radio"
                }
                NavRow {
                    label: Strings.t("Amuseic.Routes.Concerts")
                    iconSource: "qrc:/icons/pin.svg"
                    routePath: "/concerts"
                }

                SectionHeader {
                    visible: root.isAuthenticated
                    label: Strings.t("ASE.Web.Music.Your.Library")
                }
                NavRow {
                    visible: root.isAuthenticated
                    label: Strings.t("ASE.Web.Music.SideBar.RecentlyAdded")
                    iconSource: "qrc:/icons/library-recently-added.svg"
                    routePath: "/library/recently-added"
                }
                NavRow {
                    visible: root.isAuthenticated
                    label: Strings.t("ASE.Web.Music.SideBar.Artists")
                    iconSource: "qrc:/icons/library-artists.svg"
                    routePath: "/library/artist/all"
                }
                NavRow {
                    visible: root.isAuthenticated
                    label: Strings.t("ASE.Web.Music.SideBar.Album")
                    iconSource: "qrc:/icons/library-albums.svg"
                    routePath: "/library/albums"
                }
                NavRow {
                    visible: root.isAuthenticated
                    label: Strings.t("ASE.Web.Music.SideBar.Songs")
                    iconSource: "qrc:/icons/library-songs.svg"
                    routePath: "/library/songs"
                }
                NavRow {
                    visible: root.isAuthenticated
                    label: Strings.t("ASE.Web.Music.SideBar.MusicVideos")
                    iconSource: "qrc:/icons/library-music-videos.svg"
                    routePath: "/library/music-videos"
                }
                NavRow {
                    visible: root.isAuthenticated
                    label: Strings.t("ASE.Web.Music.MadeForYou")
                    iconSource: "qrc:/icons/library-made-for-you.svg"
                    routePath: "/library/made-for-you"
                }

                SectionHeader {
                    visible: root.isAuthenticated && root.pinsList.length > 0
                    label: Strings.t("ASE.Web.Music.SideBar.Pins")
                }
                Repeater {
                    model: root.isAuthenticated ? root.pinsList : []
                    delegate: Item {
                        required property var modelData
                        readonly property bool isSelected: Router.currentPath === (modelData.route_path || "")
                        Layout.fillWidth: true
                        Layout.preferredHeight: Theme.navItemHeight

                        Rectangle {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            radius: Theme.radiusSm + 2
                            color: isSelected
                                ? (root.ambientIsDark ? "#1affffff" : Theme.navSidebarSelectedState)
                                : (pinRowMouse.containsMouse || pinMoreMouse.containsMouse ? Theme.systemQuinary : "transparent")
                            scale: pinRowMouse.pressed ? 0.98 : 1.0
                            Behavior on scale {
                                enabled: !Theme.reducedMotion
                                SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
                            }
                            Behavior on color { ColorAnimation { duration: 100 } }

                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 10
                                anchors.rightMargin: 8
                                spacing: 10

                                ArtworkImage {
                                    Layout.preferredWidth: 22
                                    Layout.preferredHeight: 22
                                    width: 22
                                    height: 22
                                    cornerRadius: 4
                                    sourceUrl: modelData.artwork_url || ""
                                    visible: (modelData.artwork_url || "").length > 0
                                }

                                SvgIcon {
                                    visible: (modelData.artwork_url || "").length === 0
                                    Layout.preferredWidth: 20
                                    Layout.preferredHeight: 20
                                    width: 20
                                    height: 20
                                    iconWidth: 20
                                    iconHeight: 20
                                    source: "qrc:/icons/library-albums.svg"
                                    iconColor: Theme.accentColor
                                }

                                Text {
                                    Layout.fillWidth: true
                                    text: modelData.title || ""
                                    elide: Text.ElideRight
                                    font.family: Typography.fontFamily
                                    font.pixelSize: Typography.bodySize
                                    font.weight: isSelected ? Font.DemiBold : Font.Normal
                                    color: root.fg
                                }

                                Item {
                                    id: pinMoreBtn
                                    visible: pinRowMouse.containsMouse || pinMoreMouse.containsMouse
                                    Layout.preferredWidth: 22
                                    Layout.preferredHeight: 22

                                    SvgIcon {
                                        anchors.centerIn: parent
                                        width: 16
                                        height: 16
                                        iconWidth: 16
                                        iconHeight: 16
                                        source: "qrc:/icons/more.svg"
                                        iconColor: pinMoreMouse.containsMouse ? root.fg : Theme.systemSecondary
                                    }

                                    MouseArea {
                                        id: pinMoreMouse
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        onClicked: {
                                            const pt = pinMoreBtn.mapToGlobal(pinMoreBtn.width, pinMoreBtn.height)
                                            const payload = Object.assign({}, modelData, { is_pin_context: true })
                                            root.contextMenuRequested(payload, pt.x, pt.y)
                                        }
                                    }
                                }
                            }

                            MouseArea {
                                id: pinRowMouse
                                anchors.fill: parent
                                anchors.rightMargin: 24
                                hoverEnabled: true
                                acceptedButtons: Qt.LeftButton | Qt.RightButton
                                onClicked: (mouse) => {
                                    if (mouse.button === Qt.RightButton) {
                                        const pt = pinRowMouse.mapToGlobal(mouse.x, mouse.y)
                                        const payload = Object.assign({}, modelData, { is_pin_context: true })
                                        root.contextMenuRequested(payload, pt.x, pt.y)
                                        return
                                    }
                                    if (modelData.route_path) {
                                        root.accountMenuOpen = false
                                        Router.switchRoot(modelData.route_path)
                                        root.itemActivated()
                                    }
                                }
                            }
                        }
                    }
                }

                SectionHeader {
                    visible: root.isAuthenticated
                    label: Strings.t("ASE.Web.Music.Library.Playlists")
                }
                NavRow {
                    visible: root.isAuthenticated
                    label: Strings.t("ASE.Web.Music.AllPlaylists.Pageheader")
                    iconSource: "qrc:/icons/library-all-playlists.svg"
                    routePath: "/library/all-playlists/"
                }
                NavRow {
                    visible: root.isAuthenticated
                    label: Strings.t("Amuseic.Routes.FavoriteSongs")
                    iconSource: "qrc:/icons/favorite.svg"
                    routePath: "/library-mix/favorite-songs/fav"
                }

                Repeater {
                    model: root.isAuthenticated ? root.playlistsList : []
                    delegate: NavRow {
                        required property var modelData
                        label: modelData.title || Strings.t("ASE.Web.Music.IXDisplayableKind.playlist.one")
                        iconSource: modelData.is_folder
                            ? "qrc:/icons/folder.svg"
                            : "qrc:/icons/library-all-playlists.svg"
                        routePath: modelData.route_path || "/library/all-playlists/"
                        contextPayload: modelData.is_folder ? null : {
                            id: modelData.id || "",
                            kind: "library-playlists",
                            title: modelData.title || Strings.t("ASE.Web.Music.IXDisplayableKind.playlist.one"),
                            route_path: modelData.route_path || "",
                            in_library: true
                        }
                    }
                }
            }
        }

        Rectangle {
            visible: root.isAuthenticated && root.accountMenuOpen
            Layout.fillWidth: true
            Layout.leftMargin: 12
            Layout.rightMargin: 12
            Layout.bottomMargin: 6
            Layout.preferredHeight: accMenuCol.implicitHeight + 12
            radius: Theme.radiusMd
            color: Theme.isDark ? "#f226262b" : "#ffffff"
            border.width: 1
            border.color: Theme.glassMaterialInnerStroke

            ColumnLayout {
                id: accMenuCol
                anchors.fill: parent
                anchors.margins: 6
                spacing: 2

                Rectangle {
                    Layout.fillWidth: true
                    height: 30
                    radius: Theme.radiusSm
                    color: viewProfileRowMouse.containsMouse ? Theme.systemQuinary : "transparent"

                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        text: Strings.t("Amuseic.Routes.Profile")
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        font.weight: Font.Medium
                        color: Theme.systemPrimary
                    }

                    MouseArea {
                        id: viewProfileRowMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            root.accountMenuOpen = false
                            root.openMyProfileRequested()
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 30
                    radius: Theme.radiusSm
                    color: signOutRowMouse.containsMouse ? Theme.systemQuinary : "transparent"

                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        text: Strings.t("ASE.Web.Platform.Shared.AccountMenu.SignOut")
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        font.weight: Font.Medium
                        color: Theme.destructiveColor
                    }

                    MouseArea {
                        id: signOutRowMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: {
                            root.accountMenuOpen = false
                            root.signOutRequested()
                        }
                    }
                }
            }
        }

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: 52

            Rectangle {
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                height: 1
                color: Theme.navigationBorderColor
            }

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 12
                anchors.rightMargin: 12
                anchors.topMargin: 8
                anchors.bottomMargin: 8
                spacing: 6

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 34
                    radius: Theme.radiusSm + 2
                    color: signInMouse.pressed ? Theme.systemQuaternary : (signInMouse.containsMouse ? Theme.systemQuinary : "transparent")
                    scale: signInMouse.pressed ? 0.98 : 1.0
                    Behavior on scale {
                        enabled: !Theme.reducedMotion
                        SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
                    }

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 6
                        anchors.rightMargin: 6
                        spacing: 9

                        ArtworkImage {
                            visible: root.isAuthenticated && root.userAvatarUrl.length > 0
                            Layout.preferredWidth: 24
                            Layout.preferredHeight: 24
                            circular: true
                            sourceUrl: root.userAvatarUrl
                        }

                        SvgIcon {
                            visible: !(root.isAuthenticated && root.userAvatarUrl.length > 0)
                            iconWidth: 20
                            iconHeight: 20
                            Layout.preferredWidth: 20
                            Layout.preferredHeight: 20
                            source: "qrc:/icons/account.svg"
                            iconColor: root.isAuthenticated ? Theme.accentColor : root.fg
                        }

                        Text {
                            Layout.fillWidth: true
                            text: root.isAuthenticated
                                ? (root.userDisplayName.length > 0 ? root.userDisplayName : "Apple Account")
                                : Strings.t("ASE.Web.Platform.Shared.AX.SignIn")
                            elide: Text.ElideRight
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            font.weight: root.isAuthenticated ? Font.DemiBold : Font.Normal
                            color: root.fg
                        }

                        Text {
                            visible: root.isAuthenticated
                            text: root.storefront.toUpperCase()
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.caption1Size
                            font.weight: Font.Bold
                            color: Theme.systemSecondary
                        }

                        SvgIcon {
                            visible: root.isAuthenticated
                            width: 12
                            height: 12
                            iconWidth: 11
                            iconHeight: 7
                            rotation: root.accountMenuOpen ? 180 : 0
                            Behavior on rotation {
                                enabled: !Theme.reducedMotion
                                SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
                            }
                            source: "qrc:/icons/chevron.svg"
                            iconColor: Theme.systemSecondary
                        }
                    }

                    MouseArea {
                        id: signInMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: {
                            if (root.isAuthenticated) {
                                root.accountMenuOpen = !root.accountMenuOpen
                            } else {
                                root.signInRequested()
                            }
                        }
                    }
                }

                Rectangle {
                    Layout.preferredWidth: 34
                    Layout.preferredHeight: 34
                    radius: Theme.radiusSm + 2
                    color: settingsBtnMouse.pressed ? Theme.systemQuaternary : (settingsBtnMouse.containsMouse ? Theme.systemQuinary : "transparent")
                    scale: settingsBtnMouse.pressed ? 0.9 : 1.0
                    Behavior on scale {
                        enabled: !Theme.reducedMotion
                        SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
                    }

                    SvgIcon {
                        anchors.centerIn: parent
                        width: 18
                        height: 18
                        iconWidth: 18
                        iconHeight: 18
                        source: "qrc:/icons/settings.svg"
                        iconColor: root.fgSecondary
                    }

                    MouseArea {
                        id: settingsBtnMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            root.accountMenuOpen = false
                            root.settingsRequested()
                        }
                    }
                }

            }
        }
    }

    component SectionHeader: Item {
        property string label: ""
        Layout.fillWidth: true
        Layout.preferredHeight: 30
        Layout.topMargin: 12

        Text {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.leftMargin: 22
            anchors.rightMargin: 16
            anchors.bottom: parent.bottom
            anchors.bottomMargin: 4
            text: label
            font.family: Typography.fontFamily
            font.pixelSize: Typography.subheadSize
            font.weight: Font.DemiBold
            color: root.fgSecondary
            elide: Text.ElideRight
        }
    }

    component NavRow: Item {
        property string label: ""
        property url iconSource: ""
        property string routePath: ""
        property var contextPayload: null
        readonly property bool isSelected: Router.currentPath === routePath
            || (routePath === "/search" && Router.currentPath.startsWith("/search"))
            || (routePath === "/library/artist/all" && Router.currentPath === "/library/artists")

        Layout.fillWidth: true
        Layout.preferredHeight: root.mobileDrawerMode ? Theme.navItemHeightMobile : Theme.navItemHeight

        Rectangle {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 12
            radius: Theme.radiusSm + 2
            color: isSelected
                ? (root.ambientIsDark ? "#1affffff" : Theme.navSidebarSelectedState)
                : (rowMouse.pressed ? Theme.systemQuaternary : (rowMouse.containsMouse ? Theme.systemQuinary : "transparent"))
            scale: rowMouse.pressed ? 0.98 : 1.0
            Behavior on scale {
                enabled: !Theme.reducedMotion
                SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
            }
            Behavior on color { ColorAnimation { duration: 100 } }

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 10
                anchors.rightMargin: 8
                spacing: 11

                SvgIcon {
                    iconWidth: 20
                    iconHeight: 20
                    width: 20
                    height: 20
                    source: iconSource
                    iconColor: Theme.accentColor
                }

                Text {
                    Layout.fillWidth: true
                    text: label
                    elide: Text.ElideRight
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.bodySize
                    font.weight: isSelected ? Font.DemiBold : Font.Normal
                    color: root.fg
                }
            }

            MouseArea {
                id: rowMouse
                anchors.fill: parent
                hoverEnabled: true
                acceptedButtons: Qt.LeftButton | Qt.RightButton
                onClicked: (mouse) => {
                    if (mouse.button === Qt.RightButton && contextPayload) {
                        const pt = rowMouse.mapToGlobal(mouse.x, mouse.y)
                        root.contextMenuRequested(contextPayload, pt.x, pt.y)
                        return
                    }
                    root.accountMenuOpen = false
                    Router.switchRoot(routePath)
                    root.itemActivated()
                }
            }
        }
    }
}
