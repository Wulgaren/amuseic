import QtQuick
import QtQuick.Layouts
import "../singletons"
import "../components"

// @slot LibraryPage currentPath=root.currentPath shelves=root.shelves tracks=root.tracks
ColumnLayout {
    id: root
    property bool isAuthenticated: false
    property string currentPath: ""
    property string title: ""
    property string subtitle: ""
    property var shelves: []
    property var tracks: []
    property bool pageActive: true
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
    signal selectLibraryArtistRequested(string artistId)
    signal playShuffledRequested(var payload)
    signal loadMoreSongsRequested()
    signal shuffleSongsRequested()

    property bool moreSongsAvailable: false
    property bool moreSongsLoading: false

    property string selectedArtistJson: ""
    property bool selectedArtistLoading: false
    property string selectedArtistId: ""
    property bool artistsSortAsc: true
    readonly property bool isArtistsSplitView: currentPath === "/library/artist/all" || currentPath === "/library/artists" || currentPath === "/library/artists/"

    readonly property var parsedSelectedArtist: {
        if (!selectedArtistJson || selectedArtistJson.length === 0) return null
        try {
            const p = JSON.parse(selectedArtistJson)
            return (p && typeof p === "object") ? p : null
        } catch (e) {
            return null
        }
    }

    readonly property var rawPrimaryItems: (Array.isArray(shelves) && shelves.length > 0 && Array.isArray(shelves[0].items)) ? shelves[0].items : []

    readonly property bool isRecentlyAddedView: currentPath === "/library/recently-added" || currentPath === "/library/recently-added/"
    readonly property bool isAlbumsView: currentPath === "/library/albums" || currentPath === "/library/albums/"
    readonly property bool isSongsView: currentPath === "/library/songs" || currentPath === "/library/songs/"
    readonly property bool canShuffleLibrary: (isAlbumsView && rawPrimaryItems.length > 0) || (isSongsView && tracks.length > 0)
    readonly property string displayTitle: {
        if (root.title.length > 0) return root.title
        if (isArtistsSplitView) return Strings.t("ASE.Web.Music.SideBar.Artists")
        if (isRecentlyAddedView) return Strings.t("ASE.Web.Music.SideBar.RecentlyAdded")
        return ""
    }

    // The QML engine's Array.sort is not stable, so equal keys fall back to list order.
    function sortedBy(items, keyOf, asc) {
        const dir = asc ? 1 : -1
        return items
            .map((item, index) => ({ item: item, index: index, key: keyOf(item) }))
            .sort((a, b) => a.key < b.key ? -dir : (a.key > b.key ? dir : a.index - b.index))
            .map(entry => entry.item)
    }

    readonly property var sortedArtistsList: {
        let items = Array.isArray(rawPrimaryItems) ? rawPrimaryItems : []
        const q = searchQuery.trim().toLowerCase()
        if (q.length > 0) {
            items = items.filter(a => String(a.title || "").toLowerCase().indexOf(q) !== -1)
        }
        return sortedBy(items, a => String(a.title || "").toLowerCase(), artistsSortAsc)
    }

    readonly property var selectedArtistItem: {
        for (let i = 0; i < sortedArtistsList.length; i++) {
            if ((sortedArtistsList[i].id || "") === selectedArtistId) return sortedArtistsList[i]
        }
        return sortedArtistsList.length > 0 ? sortedArtistsList[0] : null
    }

    readonly property var selectedArtistAlbums: {
        if (!parsedSelectedArtist || !Array.isArray(parsedSelectedArtist.shelves) || parsedSelectedArtist.shelves.length === 0) return []
        return Array.isArray(parsedSelectedArtist.shelves[0].items) ? parsedSelectedArtist.shelves[0].items : []
    }

    function shuffleRandomAlbum() {
        const items = root.primaryItems
        if (!Array.isArray(items) || items.length === 0) return
        const pick = items[Math.floor(Math.random() * items.length)]
        root.playRequested(pick)
    }

    function selectArtist(artistObj) {
        if (!artistObj || !artistObj.id) return
        selectedArtistId = String(artistObj.id)
        selectLibraryArtistRequested(selectedArtistId)
    }

    function ensureInitialArtistSelected() {
        const items = Array.isArray(rawPrimaryItems) ? rawPrimaryItems : []
        if (isArtistsSplitView && items.length > 0) {
            const stillExists = items.some(a => (a.id || "") === selectedArtistId)
            if (!stillExists && sortedArtistsList.length > 0) {
                selectArtist(sortedArtistsList[0])
            }
        }
    }

    // Deferred: reading rawPrimaryItems inside the property-change handler runs
    // before its binding re-evaluates, so it would still see the previous shelves.
    function queueInitialArtistSelection() {
        Qt.callLater(ensureInitialArtistSelected)
    }

    onShelvesChanged: queueInitialArtistSelection()
    function applySavedSort() {
        if (isRecentlyAddedView) {
            sortKey = "dateAdded"
            sortAsc = false
        } else if (isAlbumsView) {
            sortKey = (Theme.albumsSortKey && Theme.albumsSortKey !== "default") ? Theme.albumsSortKey : "title"
            sortAsc = Theme.albumsSortAsc
        } else if (isSongsView) {
            sortKey = (Theme.songsSortKey && Theme.songsSortKey !== "default") ? Theme.songsSortKey : "title"
            sortAsc = Theme.songsSortAsc
        } else {
            sortKey = hasOriginalOrder ? "default" : "title"
            sortAsc = true
        }
    }
    Component.onCompleted: {
        applySavedSort()
        ensureInitialArtistSelected()
    }

    property string sortKey: "title"
    property bool sortAsc: true
    property string playlistTypeFilter: "all"
    property bool favoritesOnly: false
    property string searchQuery: ""
    property bool sortMenuOpen: false
    readonly property bool isAllPlaylistsPage: currentPath === "/library/all-playlists" || currentPath === "/library/all-playlists/"
    // Sorting can be cleared here because the incoming order carries meaning.
    readonly property bool hasOriginalOrder: /^\/library\/(all-playlists|playlist-folder|made-for-you|downloaded)(\/|\?|$)/.test(currentPath)
    readonly property bool canFilterFavorites: currentPath !== "/library/favorite-songs" && currentPath !== "/library/favorite-songs/"
    readonly property bool hasActiveFilter: favoritesOnly || (isAllPlaylistsPage && playlistTypeFilter !== "all")
    readonly property bool isFilterEmpty: (searchQuery.trim().length > 0 || hasActiveFilter) && primaryItems.length === 0 && sortedTracks.length === 0 && (rawPrimaryItems.length > 0 || tracks.length > 0)
    readonly property bool showGroupedRecentlyAdded: isRecentlyAddedView && sortKey === "dateAdded" && recentlyAddedGroups.length > 0
    readonly property bool hasFilterControls: rawPrimaryItems.length > 0 || tracks.length > 0 || isAllPlaylistsPage
    readonly property bool hasSearchControl: rawPrimaryItems.length > 0 || tracks.length > 0

    readonly property var sortOptions: {
        if (isRecentlyAddedView) {
            return [
                { key: "dateAdded", label: Strings.t("ASE.Web.Music.Sorts.RecentlyAdded") },
                { key: "title", label: Strings.t("ASE.Web.Music.Sorts.Title") },
                { key: "artist", label: Strings.t("ASE.Web.Music.SongsListHeaders.artist") }
            ]
        }
        if (tracks.length > 0 || isSongsView) {
            return [
                { key: "title", label: Strings.t("ASE.Web.Music.Sorts.Title") },
                { key: "artist", label: Strings.t("ASE.Web.Music.SongsListHeaders.artist") },
                { key: "album", label: Strings.t("ASE.Web.Music.SongsListHeaders.album") },
                { key: "time", label: Strings.t("ASE.Web.Music.SongsListHeaders.time") },
                { key: "dateAdded", label: Strings.t("ASE.Web.Music.Sorts.RecentlyAdded") }
            ]
        }
        return [
            { key: "title", label: Strings.t("ASE.Web.Music.Sorts.Title") },
            { key: "artist", label: Strings.t("ASE.Web.Music.SongsListHeaders.artist") },
            { key: "dateAdded", label: Strings.t("ASE.Web.Music.Sorts.RecentlyAdded") }
        ]
    }

    onCurrentPathChanged: {
        applySavedSort()
        playlistTypeFilter = "all"
        favoritesOnly = false
        searchQuery = ""
        sortMenuOpen = false
        queueInitialArtistSelection()
    }

    readonly property var primaryItems: {
        let base = Array.isArray(rawPrimaryItems) ? rawPrimaryItems : []
        if (isAllPlaylistsPage && playlistTypeFilter === "yours") {
            base = base.filter(it => !!it.can_edit || !!it.is_folder)
        } else if (isAllPlaylistsPage && playlistTypeFilter === "apple") {
            base = base.filter(it => !it.can_edit && !it.is_folder)
        }
        if (favoritesOnly) {
            base = base.filter(it => !!it.is_favorited)
        }
        const q = searchQuery.trim().toLowerCase()
        if (q.length > 0) {
            base = base.filter(it => {
                const t = String(it.title || "").toLowerCase()
                const s = String(it.subtitle || "").toLowerCase()
                return t.indexOf(q) !== -1 || s.indexOf(q) !== -1
            })
        }
        if (sortKey === "default" || base.length <= 1) return base
        if (sortKey === "dateAdded") {
            const dir = sortAsc ? 1 : -1
            return base
                .map((item, index) => ({
                    item: item,
                    index: index,
                    date: Number(item.date_added_unix || 0),
                    title: String(item.title || "").toLowerCase()
                }))
                .sort((a, b) => {
                    if (a.date !== b.date) return (a.date - b.date) * dir
                    if (a.title < b.title) return -1
                    if (a.title > b.title) return 1
                    return a.index - b.index
                })
                .map(entry => entry.item)
        }
        const field = sortKey === "artist" ? "subtitle" : "title"
        return sortedBy(base, it => String(it[field] || "").toLowerCase(), sortAsc)
    }

    readonly property var recentlyAddedGroups: {
        if (!isRecentlyAddedView || sortKey !== "dateAdded") return []
        const items = primaryItems
        if (!Array.isArray(items) || items.length === 0) return []
        const now = new Date()
        const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime() / 1000
        const startOfYesterday = startOfToday - 86400
        const startOfWeek = startOfToday - 7 * 86400
        const startOfThisMonth = new Date(now.getFullYear(), now.getMonth(), 1).getTime() / 1000
        const startOfLastMonth = new Date(now.getFullYear(), now.getMonth() - 1, 1).getTime() / 1000
        const startOfLast3Months = new Date(now.getFullYear(), now.getMonth() - 3, 1).getTime() / 1000
        const startOfLast6Months = new Date(now.getFullYear(), now.getMonth() - 6, 1).getTime() / 1000
        const startOfThisYear = new Date(now.getFullYear(), 0, 1).getTime() / 1000
        const buckets = []
        const bucketMap = {}
        for (let i = 0; i < items.length; i++) {
            const it = items[i]
            const ts = Number(it.date_added_unix || 0)
            let key = ""
            let label = ""
            if (ts <= 0) {
                key = "earlier"
                label = Strings.t("Amuseic.Library.RecentlyAdded.Earlier")
            } else if (ts >= startOfToday) {
                key = "today"
                label = Strings.t("ASE.Web.Music.DatePicker.Preset.Today")
            } else if (ts >= startOfYesterday) {
                key = "yesterday"
                label = Strings.t("Amuseic.Library.RecentlyAdded.Yesterday")
            } else if (ts >= startOfWeek) {
                key = "this_week"
                label = Strings.t("Amuseic.Library.RecentlyAdded.ThisWeek")
            } else if (ts >= startOfThisMonth) {
                key = "this_month"
                label = Strings.t("ASE.Web.Music.DatePicker.Preset.ThisMonth")
            } else if (ts >= startOfLastMonth) {
                key = "last_month"
                label = Strings.t("Amuseic.Library.RecentlyAdded.LastMonth")
            } else if (ts >= startOfLast3Months) {
                key = "last_3_months"
                label = Strings.t("Amuseic.Library.RecentlyAdded.Last3Months")
            } else if (ts >= startOfLast6Months) {
                key = "last_6_months"
                label = Strings.t("Amuseic.Library.RecentlyAdded.Last6Months")
            } else if (ts >= startOfThisYear) {
                key = "this_year"
                label = Strings.t("Amuseic.Library.RecentlyAdded.ThisYear")
            } else {
                const yr = new Date(ts * 1000).getFullYear()
                key = "year_" + yr
                label = String(yr)
            }
            if (!bucketMap[key]) {
                bucketMap[key] = { key: key, label: label, items: [] }
                buckets.push(bucketMap[key])
            }
            bucketMap[key].items.push(it)
        }
        return buckets
    }

    readonly property var sortedTracks: {
        let list = Array.isArray(tracks) ? tracks : []
        if (favoritesOnly) {
            list = list.filter(t => !!t.is_favorited)
        }
        const q = searchQuery.trim().toLowerCase()
        if (q.length > 0) {
            list = list.filter(t => {
                const title = String(t.title || "").toLowerCase()
                const artist = String(t.artist_name || "").toLowerCase()
                const album = String(t.album_name || "").toLowerCase()
                const genre = String(t.genre || "").toLowerCase()
                return title.indexOf(q) !== -1 || artist.indexOf(q) !== -1 || album.indexOf(q) !== -1 || genre.indexOf(q) !== -1
            })
        }
        if (sortKey === "default" || list.length <= 1) return list
        if (sortKey === "dateAdded") {
            const dir = sortAsc ? 1 : -1
            return list
                .map((item, index) => ({
                    item: item,
                    index: index,
                    date: Number(item.date_added_unix || 0),
                    title: String(item.title || "").toLowerCase()
                }))
                .sort((a, b) => {
                    if (a.date !== b.date) return (a.date - b.date) * dir
                    if (a.title < b.title) return -dir
                    if (a.title > b.title) return dir
                    return a.index - b.index
                })
                .map(entry => entry.item)
        }
        if (sortKey === "time") return sortedBy(list, t => Number(t.duration_ms || 0), sortAsc)
        const field = sortKey === "artist" ? "artist_name" : (sortKey === "album" ? "album_name" : "title")
        return sortedBy(list, t => String(t[field] || "").toLowerCase(), sortAsc)
    }

    function toggleSort(key) {
        const firstAsc = key !== "dateAdded"
        if (sortKey !== key) {
            sortKey = key
            sortAsc = firstAsc
        } else if (hasOriginalOrder && sortAsc !== firstAsc) {
            sortKey = "default"
            sortAsc = true
        } else {
            sortAsc = !sortAsc
        }
        if (isAlbumsView) {
            Theme.albumsSortKey = sortKey
            Theme.albumsSortAsc = sortAsc
        } else if (isSongsView) {
            Theme.songsSortKey = sortKey
            Theme.songsSortAsc = sortAsc
        }
    }

    spacing: root.isArtistsSplitView ? 0 : 16

    Rectangle {
        visible: !root.isAuthenticated && root.currentPath !== "/library/downloaded" && root.rawPrimaryItems.length === 0 && root.tracks.length === 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        Layout.preferredHeight: 200
        radius: 12
        color: Theme.shelfBg
        border.width: 1
        border.color: Theme.navigationBorderColor

        ColumnLayout {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            anchors.margins: 24
            spacing: 10

            // @style "LibraryPage > .title"
            Text {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
                text: Strings.t("ASE.Web.Music.Error.EmptyLibraryState.Header")
                font.family: Typography.fontFamily
                font.pixelSize: Typography.title2Size
                font.weight: Font.DemiBold
                color: Theme.systemPrimary
            }

            // @style "LibraryPage > .subtitle"
            Text {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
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
        visible: (root.isAuthenticated || root.currentPath === "/library/downloaded") && root.rawPrimaryItems.length === 0 && root.tracks.length === 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        Layout.preferredHeight: 170
        radius: 12
        color: Theme.shelfBg
        border.width: 1
        border.color: Theme.navigationBorderColor

        ColumnLayout {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            anchors.margins: 24
            spacing: 6

            Text {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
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

            // @style "LibraryPage > .subtitle"
            Text {
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.WordWrap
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
        id: artistsSplitContainer
        visible: root.isArtistsSplitView && root.rawPrimaryItems.length > 0
        Layout.fillWidth: true
        Layout.preferredHeight: Math.max(400, root.viewportHeight)
        Layout.minimumHeight: Math.max(400, root.viewportHeight)
        Layout.maximumHeight: Math.max(400, root.viewportHeight)

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            Item {
                Layout.fillWidth: true
                Layout.preferredHeight: 52
                Layout.minimumHeight: 52
                Layout.maximumHeight: 52
                Layout.fillHeight: false

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 20
                    anchors.rightMargin: 18
                    spacing: 10

                    Text {
                        Layout.fillWidth: true
                        text: root.displayTitle
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.title3Size
                        font.weight: Font.DemiBold
                        color: Theme.systemPrimary
                        elide: Text.ElideRight
                    }

                    // @style Button.icon hover=artistSortM.containsMouse pressed=artistSortM.pressed morph
                    Rectangle {
                        Layout.preferredWidth: 38
                        Layout.preferredHeight: 38
                        radius: 19
                        color: artistSortM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary

                        // @style Button.icon kind=icon
                        SvgIcon {
                            anchors.centerIn: parent
                            width: 15
                            height: 15
                            iconWidth: 15
                            iconHeight: 15
                            source: "qrc:/icons/filter.svg"
                            iconColor: Theme.systemPrimary
                        }

                        MouseArea {
                            id: artistSortM
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.artistsSortAsc = !root.artistsSortAsc
                        }
                    }

                    // @style "Window Input" focus=artistSearchInput.activeFocus
                    Rectangle {
                        Layout.preferredWidth: Math.min(240, Math.max(150, root.width * 0.24))
                        Layout.preferredHeight: 38
                        radius: 19
                        color: Theme.isDark ? "#1c1c1e" : "#ffffff"
                        border.width: artistSearchInput.activeFocus ? 2 : 1
                        border.color: artistSearchInput.activeFocus ? Theme.systemBlue : Theme.navigationBorderColor
                        Behavior on border.color {
                            ColorAnimation { duration: Theme.reducedMotion ? 0 : 180; easing.type: Easing.OutCubic }
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.IBeamCursor
                            onClicked: artistSearchInput.forceActiveFocus()
                        }

                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 12
                            anchors.rightMargin: 10
                            spacing: 8

                            SvgIcon {
                                Layout.preferredWidth: 14
                                Layout.preferredHeight: 14
                                iconWidth: 14
                                iconHeight: 14
                                source: "qrc:/icons/search.svg"
                                iconColor: Theme.systemSecondary
                            }

                            // @style "Window Input" kind=text
                            TextInput {
                                id: artistSearchInput
                                Layout.fillWidth: true
                                verticalAlignment: TextInput.AlignVCenter
                                text: root.searchQuery
                                onTextEdited: root.searchQuery = text
                                font.family: Typography.fontFamily
                                font.pixelSize: Typography.bodySize
                                color: Theme.systemPrimary
                                clip: true
                                selectByMouse: true
                                Keys.onEscapePressed: artistSearchInput.focus = false

                                Text {
                                    anchors.fill: parent
                                    verticalAlignment: Text.AlignVCenter
                                    visible: artistSearchInput.text.length === 0
                                    text: Strings.t("Amuseic.Library.FindIn", { section: root.displayTitle })
                                    font: artistSearchInput.font
                                    color: Theme.systemTertiary
                                    elide: Text.ElideRight
                                }
                            }

                            Rectangle {
                                visible: root.searchQuery.length > 0
                                Layout.preferredWidth: 18
                                Layout.preferredHeight: 18
                                radius: 9
                                color: artistClearMouse.containsMouse ? Theme.systemQuinary : "transparent"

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
                                    id: artistClearMouse
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        root.searchQuery = ""
                                        artistSearchInput.forceActiveFocus()
                                    }
                                }
                            }
                        }
                    }
                }

                Rectangle {
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    height: 1
                    color: Theme.navigationBorderColor
                }
            }

            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                Item {
                    Layout.preferredWidth: 240
                    Layout.minimumWidth: 200
                    Layout.maximumWidth: 260
                    Layout.fillHeight: true

                    ListView {
                        anchors.fill: parent
                        bottomMargin: 96
                        clip: true
                        boundsBehavior: Flickable.StopAtBounds
                        model: root.pageActive ? root.sortedArtistsList.length : 0
                        delegate: Rectangle {
                            id: artistRow
                            required property int index
                            readonly property var artist: root.sortedArtistsList[index] || ({})
                            readonly property bool isSel: root.selectedArtistItem && (root.selectedArtistItem.id || "") === (artist.id || "")
                            width: ListView.view.width
                            height: 54
                            color: isSel
                                ? (Theme.isDark ? "#2c2c2e" : "#dcdce0")
                                : (artistRowM.containsMouse ? Theme.systemQuinary : "transparent")

                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 12
                                anchors.rightMargin: 12
                                spacing: 10

                                ArtworkImage {
                                    Layout.preferredWidth: 36
                                    Layout.preferredHeight: 36
                                    width: 36
                                    height: 36
                                    cornerRadius: 18
                                    artistPictures: true
                                    sourceUrl: artistRow.artist.artwork_url || ""
                                }

                                Text {
                                    Layout.fillWidth: true
                                    text: artistRow.artist.title || ""
                                    elide: Text.ElideRight
                                    font.family: Typography.fontFamily
                                    font.pixelSize: 13
                                    font.weight: isSel ? Font.DemiBold : Font.Normal
                                    color: Theme.systemPrimary
                                }
                            }

                            Rectangle {
                                anchors.left: parent.left
                                anchors.leftMargin: 14
                                anchors.right: parent.right
                                anchors.bottom: parent.bottom
                                height: 1
                                color: Theme.navigationBorderColor
                                opacity: isSel ? 0.0 : 0.65
                            }

                            MouseArea {
                                id: artistRowM
                                anchors.fill: parent
                                hoverEnabled: true
                                acceptedButtons: Qt.LeftButton | Qt.RightButton
                                onClicked: (mouse) => {
                                    if (mouse.button === Qt.RightButton) {
                                        const pt = artistRowM.mapToGlobal(mouse.x, mouse.y)
                                        root.contextMenuRequested(artistRow.artist, pt.x, pt.y)
                                        return
                                    }
                                    root.selectArtist(artistRow.artist)
                                }
                            }
                        }
                    }

                    Rectangle {
                        anchors.top: parent.top
                        anchors.bottom: parent.bottom
                        anchors.right: parent.right
                        width: 1
                        color: Theme.navigationBorderColor
                    }
                }

                Flickable {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    contentHeight: artistDetailCol.implicitHeight + 112
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds

                    ColumnLayout {
                        id: artistDetailCol
                        width: parent.width
                        spacing: 20

                        RowLayout {
                            id: artistDetailHeaderRow
                            Layout.fillWidth: true
                            Layout.leftMargin: 28
                            Layout.rightMargin: 28
                            Layout.topMargin: 20
                            spacing: 12

                            readonly property var curArtist: root.parsedSelectedArtist || root.selectedArtistItem || ({})
                            readonly property string curTitle: curArtist.title || ""
                            readonly property string curCatalogId: (root.parsedSelectedArtist && root.parsedSelectedArtist.catalog_id)
                                ? String(root.parsedSelectedArtist.catalog_id)
                                : ((root.selectedArtistItem && root.selectedArtistItem.catalog_id) ? String(root.selectedArtistItem.catalog_id) : "")
                            readonly property string curLibId: (root.selectedArtistItem && root.selectedArtistItem.id) ? String(root.selectedArtistItem.id) : ""
                            readonly property var curPayload: ({
                                id: curCatalogId.length > 0 ? curCatalogId : curLibId,
                                kind: curCatalogId.length > 0 ? "artists" : "library-artists",
                                title: curTitle,
                                artwork_url: curArtist.artwork_url || "",
                                catalog_id: curCatalogId,
                                in_library: true,
                                is_favorited: !!(root.parsedSelectedArtist && root.parsedSelectedArtist.is_favorited)
                            })

                            Row {
                                spacing: 4
                                Layout.fillWidth: true

                                Text {
                                    text: artistDetailHeaderRow.curTitle
                                    font.family: Typography.fontFamily
                                    font.pixelSize: 22
                                    font.weight: Font.Bold
                                    color: Theme.systemPrimary
                                    font.underline: artistNameLinkM.containsMouse

                                    MouseArea {
                                        id: artistNameLinkM
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        onClicked: {
                                            const cid = artistDetailHeaderRow.curCatalogId
                                            const lid = artistDetailHeaderRow.curLibId
                                            if (cid.length > 0) root.itemActivated("/artist/" + cid)
                                            else if (lid.length > 0) root.itemActivated("/library/artist/" + lid)
                                        }
                                    }
                                }

                                SvgIcon {
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 12
                                    height: 12
                                    iconWidth: 12
                                    iconHeight: 8
                                    rotation: -90
                                    source: "qrc:/icons/chevron.svg"
                                    iconColor: Theme.systemSecondary
                                }
                            }

                            Rectangle {
                                width: 32
                                height: 32
                                radius: 16
                                color: artPlayM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary

                                SvgIcon {
                                    anchors.centerIn: parent
                                    width: 12
                                    height: 12
                                    iconWidth: 12
                                    iconHeight: 12
                                    source: "qrc:/icons/play.svg"
                                    iconColor: Theme.systemPrimary
                                }

                                MouseArea {
                                    id: artPlayM
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: root.playRequested(artistDetailHeaderRow.curPayload)
                                }
                            }

                            Rectangle {
                                width: 32
                                height: 32
                                radius: 16
                                color: artShufM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary

                                SvgIcon {
                                    anchors.centerIn: parent
                                    width: 14
                                    height: 14
                                    iconWidth: 14
                                    iconHeight: 14
                                    source: "qrc:/icons/shuffle.svg"
                                    iconColor: Theme.systemPrimary
                                }

                                MouseArea {
                                    id: artShufM
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: root.playShuffledRequested(artistDetailHeaderRow.curPayload)
                                }
                            }

                            Rectangle {
                                width: 32
                                height: 32
                                radius: 16
                                color: artFavM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary

                                SvgIcon {
                                    anchors.centerIn: parent
                                    width: 14
                                    height: 14
                                    iconWidth: 14
                                    iconHeight: 14
                                    source: (artistDetailHeaderRow.curPayload.is_favorited) ? "qrc:/icons/favorite-filled.svg" : "qrc:/icons/favorite.svg"
                                    iconColor: (artistDetailHeaderRow.curPayload.is_favorited) ? Theme.favoriteColor : Theme.systemPrimary
                                }

                                MouseArea {
                                    id: artFavM
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: root.toggleFavoriteRequested(artistDetailHeaderRow.curPayload)
                                }
                            }

                            Rectangle {
                                id: artMoreBtn
                                width: 32
                                height: 32
                                radius: 16
                                color: artMoreM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary

                                SvgIcon {
                                    anchors.centerIn: parent
                                    width: 14
                                    height: 14
                                    iconWidth: 14
                                    iconHeight: 14
                                    source: "qrc:/icons/more.svg"
                                    iconColor: Theme.systemPrimary
                                }

                                MouseArea {
                                    id: artMoreM
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: {
                                        const pt = artMoreBtn.mapToGlobal(artMoreBtn.width / 2, artMoreBtn.height)
                                        root.contextMenuRequested(artistDetailHeaderRow.curPayload, pt.x, pt.y)
                                    }
                                }
                            }
                        }

                        Item {
                            Layout.fillWidth: true
                            Layout.leftMargin: 28
                            Layout.rightMargin: 28
                            Layout.preferredHeight: artistAlbumsFlow.implicitHeight

                            Flow {
                                id: artistAlbumsFlow
                                width: parent.width
                                spacing: 20

                                readonly property int cols: {
                                    const w = Math.max(200, width)
                                    if (w >= 960) return 5
                                    if (w >= 720) return 4
                                    if (w >= 500) return 3
                                    return 2
                                }
                                readonly property int cardW: Math.min(200, Math.max(140, Math.floor((width - (cols - 1) * spacing) / cols)))

                                Repeater {
                                    model: root.pageActive ? root.selectedArtistAlbums : []
                                    delegate: LockupCard {
                                        required property var modelData
                                        itemData: modelData
                                        cardWidth: artistAlbumsFlow.cardW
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
    }

    Item {
        id: libraryHeaderBar
        visible: !root.isArtistsSplitView
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        Layout.topMargin: 14
        Layout.preferredHeight: 42

        RowLayout {
            anchors.fill: parent
            spacing: 10

            // @style "LibraryPage > .title"
            Text {
                Layout.fillWidth: true
                Layout.rightMargin: root.hasFilterControls ? (Math.min(240, Math.max(150, root.width * 0.24)) + 54) : 0
                text: root.displayTitle
                font.family: Typography.fontFamily
                font.pixelSize: Typography.largeTitleSize
                font.weight: Font.Bold
                color: Theme.systemPrimary
                elide: Text.ElideRight
            }
        }
    }

    Text {
        visible: !root.isArtistsSplitView && root.isFilterEmpty
        Layout.fillWidth: true
        Layout.topMargin: 48
        horizontalAlignment: Text.AlignHCenter
        text: Strings.t("Amuseic.Library.NoMatchingItems")
        font.family: Typography.fontFamily
        font.pixelSize: Typography.bodySize
        color: Theme.systemSecondary
    }

    ColumnLayout {
        id: recentlyAddedGroupsCol
        visible: !root.isArtistsSplitView && root.showGroupedRecentlyAdded
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        spacing: 24

        readonly property int gridSpacing: 20
        readonly property int cols: {
            const w = Math.max(300, width)
            if (w >= 1100) return 6
            if (w >= 860) return 5
            if (w >= 640) return 4
            if (w >= 440) return 3
            return 2
        }
        readonly property int cardWidth: Math.max(136, Math.floor((width - (cols - 1) * gridSpacing) / cols))

        Repeater {
            model: root.showGroupedRecentlyAdded ? root.recentlyAddedGroups : []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 12

                Text {
                    Layout.fillWidth: true
                    text: modelData.label
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.title3Size
                    font.weight: Font.Bold
                    color: Theme.systemPrimary
                }

                Item {
                    Layout.fillWidth: true
                    Layout.preferredHeight: groupFlow.implicitHeight

                    Flow {
                        id: groupFlow
                        width: parent.width
                        spacing: recentlyAddedGroupsCol.gridSpacing

                        Repeater {
                            model: root.pageActive ? modelData.items : []
                            delegate: LockupCard {
                                required property var modelData
                                itemData: modelData
                                cardWidth: recentlyAddedGroupsCol.cardWidth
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

    Item {
        id: libraryGridHost
        visible: !root.isArtistsSplitView && !root.showGroupedRecentlyAdded && root.primaryItems.length > 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter

        readonly property int spacing: 20
        readonly property int cols: {
            const w = Math.max(300, width)
            if (w >= 1100) return 6
            if (w >= 860) return 5
            if (w >= 640) return 4
            if (w >= 440) return 3
            return 2
        }
        readonly property int cardWidth: Math.max(136, Math.floor((width - (cols - 1) * spacing) / cols))
        readonly property int cardHeight: {
            const items = root.primaryItems
            const wide = items.length > 0 && (items[0].aspect_ratio || "") === "wide"
            return (wide ? Math.round(cardWidth * 9 / 16) : cardWidth) + 48
        }
        readonly property int rowCount: Math.ceil(root.primaryItems.length / cols)
        Layout.preferredHeight: Math.max(0, rowCount * (cardHeight + spacing) - spacing)

        // Non-interactive: the outer page Flickable scrolls, so this window tracks root.scrollY instead.
        GridView {
            id: libraryGrid
            width: parent.width + parent.spacing
            height: Math.min(parent.height, root.viewportHeight > 0 ? root.viewportHeight : parent.height)
            y: Math.max(0, Math.min(root.scrollY - (root.y + libraryGridHost.y), libraryGridHost.height - height))
            interactive: false
            cellWidth: libraryGridHost.cardWidth + libraryGridHost.spacing
            cellHeight: libraryGridHost.cardHeight + libraryGridHost.spacing
            cacheBuffer: Math.max(400, Math.round(height * 0.5))
            reuseItems: false
            // A count, not the items: handing Qt the array deep-copies the whole library.
            model: root.pageActive ? root.primaryItems.length : 0
            contentY: y

            onCountChanged: Qt.callLater(() => { libraryGrid.contentY = Qt.binding(() => libraryGrid.y) })

            delegate: LockupCard {
                required property int index
                itemData: root.primaryItems[index] || ({})
                cardWidth: libraryGridHost.cardWidth
                onActivated: (path) => root.itemActivated(path)
                onPlayRequested: (payload) => root.playRequested(payload)
                onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
            }
        }
    }

    readonly property bool nearTracksEnd: root.viewportHeight > 0
        && (root.scrollY + root.viewportHeight) >= (libraryTracksCol.y + libraryTracksCol.implicitHeight - 1200)

    function maybeLoadMoreSongs() {
        if (root.currentPath !== "/library/songs") return
        if (!root.nearTracksEnd || !root.moreSongsAvailable || root.moreSongsLoading) return
        root.loadMoreSongsRequested()
    }

    onNearTracksEndChanged: if (nearTracksEnd) root.maybeLoadMoreSongs()
    onMoreSongsAvailableChanged: if (moreSongsAvailable) Qt.callLater(root.maybeLoadMoreSongs)
    // Appending a page does not change nearTracksEnd, so re-check when a load finishes.
    onMoreSongsLoadingChanged: if (!moreSongsLoading) Qt.callLater(root.maybeLoadMoreSongs)

    ColumnLayout {
        id: libraryTracksCol
        visible: root.sortedTracks.length > 0
        Layout.fillWidth: true
        Layout.leftMargin: root.gutter
        Layout.rightMargin: root.gutter
        spacing: 2

        Item {
            id: libSongsHeader
            Layout.fillWidth: true
            Layout.preferredHeight: 24
            Layout.bottomMargin: 4

            readonly property real flexW: Math.max(120, width - (8 + 12 + 12 + 40 + 40 + 66 + 6 * 12))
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
                    text: Strings.t("ASE.Web.Music.SongsListHeaders.song") + (root.sortKey === "title" ? (root.sortAsc ? " ↑" : " ↓") : "")
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    font.weight: root.sortKey === "title" ? Font.DemiBold : Font.Normal
                    color: (root.sortKey === "title" || hdrTitleMouse.containsMouse) ? Theme.systemPrimary : Theme.systemSecondary
                    MouseArea {
                        id: hdrTitleMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: root.toggleSort("title")
                    }
                }

                Text {
                    Layout.preferredWidth: libSongsHeader.artistW
                    Layout.minimumWidth: 0
                    Layout.maximumWidth: libSongsHeader.artistW
                    elide: Text.ElideRight
                    text: Strings.t("ASE.Web.Music.SongsListHeaders.artist") + (root.sortKey === "artist" ? (root.sortAsc ? " ↑" : " ↓") : "")
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    font.weight: root.sortKey === "artist" ? Font.DemiBold : Font.Normal
                    color: (root.sortKey === "artist" || hdrArtistMouse.containsMouse) ? Theme.systemPrimary : Theme.systemSecondary
                    MouseArea {
                        id: hdrArtistMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: root.toggleSort("artist")
                    }
                }

                Text {
                    Layout.preferredWidth: libSongsHeader.albumW
                    Layout.minimumWidth: 0
                    Layout.maximumWidth: libSongsHeader.albumW
                    elide: Text.ElideRight
                    text: Strings.t("ASE.Web.Music.SongsListHeaders.album") + (root.sortKey === "album" ? (root.sortAsc ? " ↑" : " ↓") : "")
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    font.weight: root.sortKey === "album" ? Font.DemiBold : Font.Normal
                    color: (root.sortKey === "album" || hdrAlbumMouse.containsMouse) ? Theme.systemPrimary : Theme.systemSecondary
                    MouseArea {
                        id: hdrAlbumMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: root.toggleSort("album")
                    }
                }

                Text {
                    Layout.preferredWidth: 40
                    Layout.minimumWidth: 40
                    Layout.maximumWidth: 40
                    horizontalAlignment: Text.AlignRight
                    text: Strings.t("ASE.Web.Music.SongsListHeaders.time") + (root.sortKey === "time" ? (root.sortAsc ? " ↑" : " ↓") : "")
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    font.weight: root.sortKey === "time" ? Font.DemiBold : Font.Normal
                    color: (root.sortKey === "time" || hdrTimeMouse.containsMouse) ? Theme.systemPrimary : Theme.systemSecondary
                    MouseArea {
                        id: hdrTimeMouse
                        anchors.fill: parent
                        hoverEnabled: true
                        onClicked: root.toggleSort("time")
                    }
                }

                Item { Layout.preferredWidth: 66; Layout.preferredHeight: 18 }
            }
        }

        TrackSelection {
            id: songsSelection
            tracks: root.sortedTracks
        }

        RowWindow {
            id: songRows
            Layout.fillWidth: true
            Layout.preferredHeight: implicitHeight
            count: root.sortedTracks.length
            readonly property var firstTrackRow: rowPool.count > 0 ? rowPool.itemAt(0) : null
            rowHeight: firstTrackRow ? firstTrackRow.baseHeight : 56
            extraHeight: row => firstTrackRow ? firstTrackRow.extraLinesHeight(root.sortedTracks[row]) : 0
            spacing: libraryTracksCol.spacing
            active: root.pageActive
            viewTop: root.scrollY - libraryTracksCol.y - y
            viewHeight: root.viewportHeight

            Repeater {
                id: rowPool
                model: songRows.slotCount
                delegate: TrackRow {
                    required property int index
                    rowIndex: songRows.rowAt(index)
                    visible: rowIndex >= 0
                    y: songRows.rowTop(rowIndex)
                    width: songRows.width
                    trackData: root.sortedTracks[rowIndex] || ({})
                    selection: songsSelection
                    isPlaylist: true
                    showNumber: false
                    showArtwork: true
                    activeTrackId: root.activeTrackId
                    highlightedTrackId: root.highlightedTrackId
                    isPlaying: root.isPlaying
                    onPlayRequested: (trackData, rowIndex) => root.playTrackListRequested(root.sortedTracks, rowIndex)
                    onContextMenuRequested: (payload, gx, gy) => root.contextMenuRequested(payload, gx, gy)
                    onArtistClicked: (aid, aname) => root.artistClicked(aid, aname)
                    onAlbumClicked: (albid, albname, tid, tkind) => root.albumClicked(albid, albname, tid, tkind)
                    onToggleFavoriteRequested: (payload) => root.toggleFavoriteRequested(payload)
                }
            }
        }
    }
}
