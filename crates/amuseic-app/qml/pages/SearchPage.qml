import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Effects
import "../singletons"
import "../components"

ColumnLayout {
    id: root
    property var shelves: []
    property var tracks: []
    property var suggestions: []
    property int gutter: 40
    property bool loading: false
    property bool isAuthenticated: false
    property string searchScope: "apple_music"
    property bool hasActiveQuery: false
    property var recentSearches: []
    property bool sugHovered: false
    signal itemActivated(string routePath)
    signal suggestionClicked(string term)
    signal searchEdited(string term)
    signal searchSubmitted(string term)
    signal searchCleared()
    signal scopeChanged(string scope, string term)
    signal signInRequested()
    signal playRequested(var payload)
    signal playTrackListRequested(var tracks, int startIndex)
    signal contextMenuRequested(var payload, real gx, real gy)
    signal seeAllRequested(var shelfPayload)

    property bool _suppressEdit: false
    function setQuery(term) {
        if (pageSearchInput.text !== term) {
            _suppressEdit = true
            pageSearchInput.text = term
            _suppressEdit = false
        }
    }

    function setScope(scope) {
        searchScope = scope === "library" ? "library" : "apple_music"
    }

    function focusInput() {
        pageSearchInput.forceActiveFocus()
        pageSearchInput.selectAll()
    }

    function addRecent(term) {
        const clean = term.trim()
        if (clean.length === 0) return
        const next = [clean]
        for (let i = 0; i < recentSearches.length; i++) {
            if (recentSearches[i].toLowerCase() !== clean.toLowerCase()) {
                next.push(recentSearches[i])
            }
        }
        recentSearches = next.slice(0, 4)
    }

    property var _cachedCategoryShelf: null
    readonly property var categoryShelf: {
        for (let i = 0; i < shelves.length; i++) {
            if ((shelves[i].kind || "") === "category_grid") return shelves[i]
        }
        return null
    }
    readonly property var effectiveCategoryShelf: categoryShelf !== null ? categoryShelf : _cachedCategoryShelf
    onCategoryShelfChanged: {
        if (categoryShelf !== null) _cachedCategoryShelf = categoryShelf
    }
    readonly property var regularShelves: {
        const out = []
        for (let i = 0; i < shelves.length; i++) {
            if ((shelves[i].kind || "") !== "category_grid") out.push(shelves[i])
        }
        return out
    }

    spacing: 24

    Item {
        id: searchBarContainer
        readonly property bool inlineMode: width >= 660
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        Layout.topMargin: 14
        Layout.preferredHeight: inlineMode ? 42 : 84
        z: 50

        Rectangle {
            id: searchPill
            anchors.top: parent.top
            anchors.topMargin: 2
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(420, Math.max(220, searchBarContainer.inlineMode ? parent.width - 412 : parent.width))
            height: 38
            radius: 19
            color: Theme.isDark ? "#1c1c1e" : "#ffffff"
            border.width: pageSearchInput.activeFocus ? 2 : 1
            border.color: pageSearchInput.activeFocus ? Theme.systemBlue : Theme.navigationBorderColor

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.IBeamCursor
                onClicked: pageSearchInput.forceActiveFocus()
            }

            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 14
                anchors.rightMargin: 12
                spacing: 8

                SvgIcon {
                    Layout.preferredWidth: 15
                    Layout.preferredHeight: 15
                    iconWidth: 15
                    iconHeight: 15
                    source: "qrc:/icons/search.svg"
                    iconColor: Theme.systemSecondary
                }

                TextInput {
                    id: pageSearchInput
                    Layout.fillWidth: true
                    verticalAlignment: TextInput.AlignVCenter
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.bodySize
                    color: Theme.systemPrimary
                    clip: true
                    selectByMouse: true

                    Text {
                        anchors.fill: parent
                        verticalAlignment: Text.AlignVCenter
                        text: Strings.t("ASE.Web.Music.Search.Pageheader")
                        font: pageSearchInput.font
                        color: Theme.systemTertiary
                        visible: pageSearchInput.text.length === 0
                    }

                    onTextChanged: if (!root._suppressEdit) root.searchEdited(text)
                    onAccepted: {
                        const clean = text.trim()
                        if (clean.length === 0) {
                            root.searchCleared()
                            return
                        }
                        root.addRecent(clean)
                        pageSearchInput.focus = false
                        root.searchSubmitted(clean)
                    }
                }

                Rectangle {
                    visible: pageSearchInput.text.length > 0
                    Layout.preferredWidth: 18
                    Layout.preferredHeight: 18
                    radius: 9
                    color: clearSearchMouse.containsMouse ? Theme.systemQuinary : "transparent"

                    SvgIcon {
                        anchors.centerIn: parent
                        width: 10
                        height: 10
                        iconWidth: 10
                        iconHeight: 10
                        source: "qrc:/icons/close.svg"
                        iconColor: Theme.systemSecondary
                    }

                    MouseArea {
                        id: clearSearchMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: {
                            root._suppressEdit = true
                            pageSearchInput.text = ""
                            root._suppressEdit = false
                            root.searchCleared()
                            pageSearchInput.forceActiveFocus()
                        }
                    }
                }
            }
        }

        Rectangle {
            id: scopeToggle
            x: searchBarContainer.inlineMode
                ? (parent.width - width)
                : Math.round((parent.width - width) / 2)
            y: searchBarContainer.inlineMode ? 5 : 46
            width: 186
            height: 32
            radius: 16
            color: Theme.isDark ? "#1affffff" : "#0d000000"

                Row {
                    anchors.fill: parent
                    anchors.margins: 3
                    spacing: 2

                    Rectangle {
                        width: 90
                        height: parent.height
                        radius: 13
                        color: root.searchScope === "apple_music"
                            ? (Theme.isDark ? "#3a3a3c" : "#ffffff")
                            : "transparent"

                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.AppleMusic")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.calloutSize
                            font.weight: root.searchScope === "apple_music" ? Font.DemiBold : Font.Normal
                            color: Theme.systemPrimary
                        }

                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                root.searchScope = "apple_music"
                                root.scopeChanged("apple_music", pageSearchInput.text.trim())
                            }
                        }
                    }

                    Rectangle {
                        width: 88
                        height: parent.height
                        radius: 13
                        opacity: root.isAuthenticated ? 1.0 : 0.65
                        color: root.searchScope === "library"
                            ? (Theme.isDark ? "#3a3a3c" : "#ffffff")
                            : "transparent"

                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.Your.Library")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.calloutSize
                            font.weight: root.searchScope === "library" ? Font.DemiBold : Font.Normal
                            color: Theme.systemPrimary
                        }

                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                if (!root.isAuthenticated) {
                                    root.signInRequested()
                                    return
                                }
                                root.searchScope = "library"
                                root.scopeChanged("library", pageSearchInput.text.trim())
                            }
                        }
                    }
                }
            }

            Rectangle {
                id: suggestionsPopup
                visible: !root.loading && root.suggestions.length > 0 && (pageSearchInput.activeFocus || root.sugHovered)
                anchors.top: searchPill.bottom
                anchors.topMargin: 6
                anchors.horizontalCenter: searchPill.horizontalCenter
                width: searchPill.width
                height: Math.min(320, sugCol.implicitHeight + 12)
                radius: 12
                z: 200
                color: Theme.isDark ? "#f2262629" : "#f7ffffff"
                border.width: 1
                border.color: Theme.isDark ? "#2affffff" : "#18000000"
                layer.enabled: visible
                layer.effect: MultiEffect {
                    shadowEnabled: true
                    shadowColor: Theme.isDark ? "#70000000" : "#26000000"
                    shadowBlur: 0.75
                    shadowVerticalOffset: 8
                }

                HoverHandler {
                    onHoveredChanged: root.sugHovered = hovered
                }

                Flickable {
                    anchors.fill: parent
                    anchors.margins: 6
                    contentWidth: width
                    contentHeight: sugCol.implicitHeight
                    clip: true

                    Column {
                        id: sugCol
                        width: parent.width
                        spacing: 2

                        Repeater {
                            model: suggestionsPopup.visible ? root.suggestions : []
                            delegate: Rectangle {
                                required property var modelData
                                readonly property bool isObject: typeof modelData === "object" && modelData !== null
                                readonly property bool isTerm: !isObject || (modelData.kind || "term") === "term"
                                readonly property string itemTitle: isObject ? (modelData.title || modelData.search_term || "") : String(modelData)
                                readonly property string itemSubtitle: isObject ? (modelData.subtitle || "") : ""
                                readonly property string itemArtwork: isObject ? (modelData.artwork_url || "") : ""
                                readonly property string itemRoute: isObject ? (modelData.route || "") : ""
                                readonly property string itemTerm: isObject ? (modelData.search_term || itemTitle) : String(modelData)
                                readonly property bool isArtist: isObject && (modelData.kind || "") === "artists"
                                width: sugCol.width
                                height: isTerm ? 36 : 50
                                radius: 8
                                color: sugMouse.containsMouse ? Theme.tracklistHoverColor : "transparent"

                                RowLayout {
                                    anchors.fill: parent
                                    anchors.leftMargin: 10
                                    anchors.rightMargin: 10
                                    spacing: 10

                                    SvgIcon {
                                        visible: isTerm || itemArtwork.length === 0
                                        Layout.alignment: Qt.AlignVCenter
                                        width: 13
                                        height: 13
                                        iconWidth: 13
                                        iconHeight: 13
                                        source: "qrc:/icons/search.svg"
                                        iconColor: Theme.systemSecondary
                                    }

                                    ArtworkImage {
                                        visible: !isTerm && itemArtwork.length > 0
                                        Layout.alignment: Qt.AlignVCenter
                                        Layout.preferredWidth: 36
                                        Layout.preferredHeight: 36
                                        sourceUrl: itemArtwork
                                        cornerRadius: 6; circular: isArtist
                                    }

                                    ColumnLayout {
                                        Layout.fillWidth: true
                                        Layout.alignment: Qt.AlignVCenter
                                        spacing: 1

                                        Text {
                                            Layout.fillWidth: true
                                            text: itemTitle
                                            elide: Text.ElideRight
                                            font.family: Typography.fontFamily
                                            font.pixelSize: Typography.bodySize
                                            font.weight: isTerm ? Font.Normal : Font.Medium
                                            color: Theme.systemPrimary
                                        }

                                        Text {
                                            visible: !isTerm && itemSubtitle.length > 0
                                            Layout.fillWidth: true
                                            text: itemSubtitle
                                            elide: Text.ElideRight
                                            font.family: Typography.fontFamily
                                            font.pixelSize: Typography.subheadSize
                                            color: Theme.systemSecondary
                                        }
                                    }
                                }

                                MouseArea {
                                    id: sugMouse
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        pageSearchInput.focus = false
                                        if (!isTerm && itemRoute.length > 0) {
                                            root.addRecent(itemTitle)
                                            root.itemActivated(itemRoute)
                                        } else {
                                            root.setQuery(itemTerm)
                                            root.addRecent(itemTerm)
                                            root.suggestionClicked(itemTerm)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

    BusyIndicator {
        Layout.alignment: Qt.AlignHCenter
        Layout.topMargin: 24
        running: root.loading
        visible: root.loading
    }

    ColumnLayout {
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        visible: !root.loading && root.recentSearches.length > 0 && !root.hasActiveQuery && root.regularShelves.length === 0 && root.tracks.length === 0
        spacing: 10

        RowLayout {
            Layout.fillWidth: true

            Text {
                Layout.fillWidth: true
                text: Strings.t("FUSE.Search.RecentlySearched")
                font.family: Typography.fontFamily
                font.pixelSize: Typography.title2Size
                font.weight: Font.Bold
                color: Theme.systemPrimary
            }

            Text {
                text: Strings.t("FUSE.Search.Clear")
                font.family: Typography.fontFamily
                font.pixelSize: Typography.calloutSize
                font.weight: Font.Medium
                color: Theme.systemRed

                MouseArea {
                    anchors.fill: parent
                    onClicked: root.recentSearches = []
                }
            }
        }

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: recentFlow.implicitHeight

            Flow {
                id: recentFlow
                width: parent.width
                spacing: 12

                Repeater {
                    model: root.recentSearches
                    delegate: Rectangle {
                        required property string modelData
                        width: Math.max(170, Math.floor((recentFlow.width - 36) / 4))
                        height: 48
                        radius: 8
                        color: recMouse.containsMouse ? Theme.tracklistHoverColor : Theme.shelfBg

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 10
                            anchors.rightMargin: 10
                            spacing: 10

                            SvgIcon {
                                width: 14
                                height: 14
                                iconWidth: 14
                                iconHeight: 14
                                source: "qrc:/icons/search.svg"
                                iconColor: Theme.systemSecondary
                            }

                            Text {
                                Layout.fillWidth: true
                                text: modelData
                                elide: Text.ElideRight
                                font.family: Typography.fontFamily
                                font.pixelSize: Typography.bodySize
                                font.weight: Font.Medium
                                color: Theme.systemPrimary
                            }
                        }

                        MouseArea {
                            id: recMouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: {
                                root.setQuery(modelData)
                                root.suggestionClicked(modelData)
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
        visible: !root.loading && !root.hasActiveQuery && root.effectiveCategoryShelf !== null && root.regularShelves.length === 0 && root.tracks.length === 0
        spacing: 14

        Text {
            text: root.effectiveCategoryShelf ? (root.effectiveCategoryShelf.title || Strings.t("Amuseic.Search.BrowseCategories")) : ""
            font.family: Typography.fontFamily
            font.pixelSize: Typography.title2Size
            font.weight: Font.Bold
            color: Theme.systemPrimary
        }

        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: categoryFlow.implicitHeight

            Flow {
                id: categoryFlow
                width: parent.width
                spacing: 16

                Repeater {
                    model: root.effectiveCategoryShelf ? (root.effectiveCategoryShelf.items || []) : []
                    delegate: Item {
                        required property var modelData
                        width: Math.max(170, Math.floor((categoryFlow.width - 48) / 4))
                        height: Math.round(width * 0.56)

                        ArtworkImage {
                            anchors.fill: parent
                            cornerRadius: 10
                            sourceUrl: modelData.artwork_url || ""
                        }

                        Rectangle {
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.bottom: parent.bottom
                            height: 54
                            radius: 10
                            gradient: Gradient {
                                GradientStop { position: 0.0; color: "#00000000" }
                                GradientStop { position: 1.0; color: "#b0000000" }
                            }
                        }

                        Text {
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.bottom: parent.bottom
                            anchors.leftMargin: 12
                            anchors.rightMargin: 12
                            anchors.bottomMargin: 9
                            text: modelData.title || ""
                            elide: Text.ElideRight
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.title3Size
                            font.weight: Font.DemiBold
                            color: "#ffffff"
                        }

                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                if (modelData.route_path) {
                                    root.itemActivated(modelData.route_path)
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Rectangle {
        visible: !root.loading && root.hasActiveQuery && root.regularShelves.length === 0 && root.tracks.length === 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        Layout.preferredHeight: 160
        radius: 12
        color: Theme.shelfBg
        border.width: 1
        border.color: Theme.navigationBorderColor

        ColumnLayout {
            anchors.centerIn: parent
            spacing: 6

            Text {
                Layout.alignment: Qt.AlignHCenter
                text: Strings.t("FUSE.Search.NoResults.PageHeader")
                font.family: Typography.fontFamily
                font.pixelSize: Typography.title2Size
                font.weight: Font.DemiBold
                color: Theme.systemPrimary
            }

            Text {
                Layout.alignment: Qt.AlignHCenter
                text: Strings.t("Amuseic.Search.NoResultsDescription")
                font.family: Typography.fontFamily
                font.pixelSize: Typography.bodySize
                color: Theme.systemSecondary
            }
        }
    }

    CatalogPage {
        Layout.fillWidth: true
        visible: !root.loading && (root.regularShelves.length > 0 || root.tracks.length > 0)
        shelves: root.regularShelves
        tracks: root.tracks
        gutter: root.gutter
        onItemActivated: (path) => root.itemActivated(path)
        onPlayRequested: (payload) => root.playRequested(payload)
        onPlayTrackListRequested: (tracks, startIndex) => root.playTrackListRequested(tracks, startIndex)
        onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
        onSeeAllRequested: (shelfPayload) => root.seeAllRequested(shelfPayload)
    }
}
