import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic as Basic
import QtQuick.Layouts
import QtQuick.Effects
import QtQuick.Window
import com.amuseic.app 1.0
import com.amuseic.rhi 1.0
import "singletons"
import "chrome"
import "components"
import "pages"
import "overlays"

ApplicationWindow {
    id: root
    width: 1280
    height: 800
    minimumWidth: 320
    minimumHeight: 480
    visible: true
    readonly property string windowChromeMode: bridge.window_chrome_mode()
    readonly property bool isMacChrome: windowChromeMode === "macos"
    readonly property bool isWindowsExpandedChrome: windowChromeMode === "windows-expanded"
    readonly property bool isLinuxCsdChrome: windowChromeMode === "linux-csd"
    readonly property int topRightWindowInset: isWindowsExpandedChrome ? 142 : (isLinuxCsdChrome ? 116 : 0)
    readonly property int topWindowControlsHeight: (isWindowsExpandedChrome || isLinuxCsdChrome) ? 38 : 0
    flags: (isMacChrome || isWindowsExpandedChrome)
        ? (Qt.Window | Qt.ExpandedClientAreaHint | Qt.NoTitleBarBackgroundHint)
        : (isLinuxCsdChrome ? (Qt.Window | Qt.FramelessWindowHint) : Qt.Window)
    topPadding: 0
    bottomPadding: 0
    leftPadding: 0
    rightPadding: 0
    readonly property var activeEntry: scrollViewportContainer.activeEntry
    readonly property var pageModel: activeEntry ? activeEntry.model : fallbackPageModel
    readonly property var pageFlickable: activeEntry ? activeEntry.flickable : fallbackFlickable
    readonly property var searchPage: activeEntry ? activeEntry.searchPageItem : null
    readonly property string effectiveBgHex: activeEntry ? activeEntry.effectiveBgHex : ""
    readonly property bool effectiveDarkAmbient: activeEntry ? activeEntry.effectiveDarkAmbient : Theme.isDark
    property var activeSeeAllShelf: null
    property real _savedSeeAllScrollY: 0
    property bool artistBioOpen: false
    property bool socialEditorOpen: false
    property string socialEditName: ""
    property string socialEditHandle: ""
    property bool socialEditPrivate: false
    property bool socialEditHideListening: false
    property var socialEditPlaylists: []
    property bool newPlaylistModalOpen: false
    property var newPlaylistItem: ({})
    property bool editPlaylistModalOpen: false
    property string editPlaylistId: ""
    property string editPlaylistTitle: ""
    property string editPlaylistDescription: ""
    property bool editPlaylistIsPublic: false
    property bool newFolderModalOpen: false
    property var miniPlayerWindow: null
    property var videoPlayer: null
    property var castTvView: null
    property var castLocalWindow: null
    property bool localCastActive: false
    readonly property bool castTvActive: playerBridge.cast_ffmpeg_available && Theme.castTvVisuals && (playerBridge.cast_connecting || (playerBridge.cast_connected && playerBridge.cast_tv_visuals_active))

    onLocalCastActiveChanged: {
        if (localCastActive && playerBridge.cast_local_screen_enabled) {
            if (!root.castLocalWindow) {
                root.castLocalWindow = castLocalWindowComponent.createObject(null, {
                    playerBridge: playerBridge,
                    lyricsBridge: lyricsBridge
                })
                if (root.castLocalWindow) {
                    root.castLocalWindow.closedByUser.connect(function() {
                        root.localCastActive = false
                    })
                }
            }
            if (root.castLocalWindow) {
                root.castLocalWindow.show()
                root.castLocalWindow.raise()
            }
        } else if (root.castLocalWindow) {
            const w = root.castLocalWindow
            root.castLocalWindow = null
            w.visible = false
            w.destroy()
        }
    }

    onCastTvActiveChanged: {
        if (castTvActive) {
            if (!root.castTvView) {
                root.castTvView = castTvViewComponent.createObject(root.contentItem, {
                    playerBridge: playerBridge,
                    lyricsBridge: lyricsBridge
                })
            }
        } else if (root.castTvView) {
            const w = root.castTvView
            root.castTvView = null
            w.visible = false
            w.destroy()
        }
    }
    readonly property bool videoPlayerActive: playerBridge.is_video && playerBridge.video_url.length > 0 && !playerBridge.cast_connected

    onVideoPlayerActiveChanged: {
        if (videoPlayerActive) {
            if (!root.videoPlayer) {
                root.videoPlayer = videoPlayerComponent.createObject(null, {
                    appBridge: bridge,
                    playerBridge: playerBridge
                })
            }
        } else if (root.videoPlayer) {
            Qt.callLater(root.destroyVideoPlayer)
        }
    }

    function openMiniPlayer() {
        if (!root.miniPlayerWindow) {
            root.miniPlayerWindow = miniPlayerWindowComponent.createObject(null, {
                appBridge: bridge,
                playerBridge: playerBridge,
                lyricsBridge: lyricsBridge
            })
        }
        if (root.miniPlayerWindow) {
            root.miniPlayerWindow.visible = true
            root.miniPlayerWindow.raise()
        }
    }

    function closeMiniPlayer() {
        if (root.miniPlayerWindow) {
            const w = root.miniPlayerWindow
            root.miniPlayerWindow = null
            w.visible = false
            w.destroy()
            root.syncMacMenuState()
        }
    }

    function toggleMiniPlayer() {
        if (root.miniPlayerWindow && root.miniPlayerWindow.visible) {
            root.closeMiniPlayer()
        } else {
            root.openMiniPlayer()
        }
    }

    function destroyVideoPlayer() {
        if (!root.videoPlayerActive && root.videoPlayer) {
            const w = root.videoPlayer
            root.videoPlayer = null
            w.visible = false
            w.destroy()
        }
    }

    function openEditPlaylistModal(it) {
        if (!it || !it.id) return
        root.editPlaylistId = String(it.id || "")
        root.editPlaylistTitle = String(it.title || "")
        root.editPlaylistDescription = String(it.description || "")
        root.editPlaylistIsPublic = !!it.is_public
        editPlNameInput.text = root.editPlaylistTitle
        editPlDescInput.text = root.editPlaylistDescription
        root.editPlaylistModalOpen = true
    }
    property string artistBioTitle: ""
    property string artistBioNotes: ""
    property string artistBioArtwork: ""
    readonly property bool artistHeroFlush: activeEntry ? activeEntry.artistHeroFlush : false
    readonly property int artistHeroHeight: {
        const contentW = Math.max(320, width - sidebarWidth - dockedRightInset)
        const hasVideo = pageModel && pageModel.video_url && pageModel.video_url.length > 0
        const aspect = contentW >= 1260 ? 2.5714285714 : (hasVideo ? 2.11921 : 2.2857142857)
        return Math.min(654, Math.max(324, Math.round(contentW / aspect)))
    }
    color: root.effectiveBgHex.length > 0 ? root.effectiveBgHex : Theme.pageBg

    function openSeeAllShelf(shelfPayload) {
        if (!shelfPayload) return
        if (shelfPayload.see_all_route && shelfPayload.see_all_route.length > 0) {
            Router.navigate(shelfPayload.see_all_route, pageFlickable.contentY)
            return
        }
        root._savedSeeAllScrollY = pageFlickable.contentY
        root.activeSeeAllShelf = shelfPayload
        pageFlickable.contentY = 0
    }
    function closeSeeAllShelf() {
        root.activeSeeAllShelf = null
        pageFlickable.contentY = root._savedSeeAllScrollY
    }
    function navigateToArtist(artistId, artistName, trackId, trackKind) {
        if (artistId && artistId.length > 0) {
            const artRoute = artistId.startsWith("r.") ? ("/library/artist/" + artistId) : ("/artist/" + artistId)
            Router.navigate(artRoute, pageFlickable.contentY)
        } else if (trackId && trackId.length > 0) {
            pageModel.resolve_track_route(trackId, trackKind || "songs", "artist", artistName || "")
        } else if (playerBridge && playerBridge.track_id && playerBridge.track_id.length > 0 && artistName === playerBridge.track_artist) {
            pageModel.resolve_track_route(playerBridge.track_id, playerBridge.track_kind || "songs", "artist", artistName || "")
        } else if (artistName && artistName.length > 0) {
            pageModel.resolve_artist_route(artistName)
        }
    }
    property string highlightedTrackId: ""

    function navigateToAlbum(albumId, albumName, trackId, trackKind) {
        if (trackId && trackId.length > 0) {
            root.highlightedTrackId = trackId
        } else if (playerBridge && playerBridge.track_id && playerBridge.track_id.length > 0 && albumName === playerBridge.track_album) {
            root.highlightedTrackId = playerBridge.track_id
        } else {
            root.highlightedTrackId = ""
        }
        if (albumId && albumId.length > 0) {
            const albRoute = albumId.startsWith("l.") ? ("/library/albums/" + albumId) : ("/album/" + albumId)
            Router.navigate(albRoute, pageFlickable.contentY)
        } else if (trackId && trackId.length > 0) {
            pageModel.resolve_track_route(trackId, trackKind || "songs", "album", albumName || "")
        } else if (playerBridge && playerBridge.track_id && playerBridge.track_id.length > 0 && albumName === playerBridge.track_album) {
            pageModel.resolve_track_route(playerBridge.track_id, playerBridge.track_kind || "songs", "album", albumName || "")
        } else if (albumName && albumName.length > 0) {
            Router.navigate("/search?term=" + encodeURIComponent(albumName), pageFlickable.contentY)
        }
    }
    title: bridge.app_title
    property bool _windowStateReady: false
    readonly property bool _isOverlayLaunch: Qt.application.arguments.some(a => a.startsWith("--overlay="))

    function captureWindowState() {
        if (!_windowStateReady || _isOverlayLaunch) return
        if (root.visibility === Window.Maximized) {
            Theme.windowMaximized = true
        } else if (root.visibility === Window.Windowed) {
            Theme.windowMaximized = false
            if (root.width >= root.minimumWidth && root.height >= root.minimumHeight) {
                Theme.windowWidth = Math.round(root.width)
                Theme.windowHeight = Math.round(root.height)
                Theme.windowX = Math.round(root.x)
                Theme.windowY = Math.round(root.y)
                Theme.windowHasPosition = true
            }
        }
    }

    function restoreWindowState() {
        if (_isOverlayLaunch) return
        const maxW = Screen.desktopAvailableWidth > 0 ? Screen.desktopAvailableWidth : 3840
        const maxH = Screen.desktopAvailableHeight > 0 ? Screen.desktopAvailableHeight : 2160
        const w = Math.max(root.minimumWidth, Math.min(Theme.windowWidth, maxW))
        const h = Math.max(root.minimumHeight, Math.min(Theme.windowHeight, maxH))
        root.width = w
        root.height = h
        if (Theme.windowHasPosition) {
            const minX = Screen.virtualX - w + 80
            const maxX = Screen.virtualX + Screen.desktopAvailableWidth - 80
            const minY = Screen.virtualY
            const maxY = Screen.virtualY + Screen.desktopAvailableHeight - 80
            if (Theme.windowX >= minX && Theme.windowX <= maxX && Theme.windowY >= minY && Theme.windowY <= maxY) {
                root.x = Theme.windowX
                root.y = Theme.windowY
            }
        }
        if (Theme.windowMaximized) {
            root.showMaximized()
        }
    }

    Timer {
        id: windowSaveTimer
        interval: 250
        repeat: false
        onTriggered: root.captureWindowState()
    }

    onWidthChanged: if (_windowStateReady) windowSaveTimer.restart()
    onHeightChanged: if (_windowStateReady) windowSaveTimer.restart()
    onXChanged: if (_windowStateReady) windowSaveTimer.restart()
    onYChanged: if (_windowStateReady) windowSaveTimer.restart()
    onVisibilityChanged: if (_windowStateReady) windowSaveTimer.restart()
    onClosing: {
        windowSaveTimer.stop()
        root.captureWindowState()
        root.closeMiniPlayer()
        if (root.videoPlayer) {
            const vw = root.videoPlayer
            root.videoPlayer = null
            vw.visible = false
            vw.destroy()
        }
        if (root.castLocalWindow) {
            const lw = root.castLocalWindow
            root.castLocalWindow = null
            root.localCastActive = false
            lw.visible = false
            lw.destroy()
        }
        if (root.castTvView) {
            const tv = root.castTvView
            root.castTvView = null
            tv.visible = false
            tv.destroy()
        }
        if (playerBridge && (playerBridge.cast_connected || playerBridge.cast_connecting)) {
            playerBridge.disconnect_cast()
        }
        if (!_isOverlayLaunch) {
            Theme.fullscreenRightPaneMode = fullscreenPlayer.rightPaneMode
            Theme.lyricsDrawerOpen = playerBridge.lyrics_open
            Theme.queueDrawerOpen = playerBridge.queue_open
            Theme.flushSaveNow()
            playerBridge.save_playback_state()
        }
    }
    onVisibleChanged: if (visible) bridge.configure_window()

    readonly property bool amuseicSwipeBackEnabled: scrollViewportContainer.canSwipeBack()
    readonly property real amuseicSwipeMinX: scrollViewportContainer.swipeContentLeft

    function handleNativeSwipeBack(phase, offset) {
        if (phase === 0) {
            if (scrollViewportContainer.swipeAnimating) return
            scrollViewportContainer.prepareSwipePreview()
            scrollViewportContainer.swipeActive = true
            scrollViewportContainer.swipeOffset = Math.max(0, Math.min(scrollViewportContainer.swipeContentWidth, offset))
        } else if (phase === 1) {
            if (!scrollViewportContainer.swipeActive || scrollViewportContainer.swipeAnimating) return
            scrollViewportContainer.swipeOffset = Math.max(0, Math.min(scrollViewportContainer.swipeContentWidth, offset))
        } else if (phase === 2) {
            scrollViewportContainer.finishSwipeGesture()
        }
    }

    readonly property bool fullscreenCoversMain: fullscreenPlayer.isOpen
        && fullscreenPlayer.opacity >= 0.999
        && fullscreenPlayer.slideOffsetY <= 0.5
    readonly property bool lyricsUiOpen: playerBridge.lyrics_open
        || (fullscreenPlayer.isOpen && fullscreenPlayer.rightPaneMode === "lyrics")
    onLyricsUiOpenChanged: bridge.set_keep_awake(lyricsUiOpen)

    readonly property bool isMobileLayout: Theme.isXSmall(width)
    readonly property int sidebarWidth: Theme.sidebarWidthFor(width)
    readonly property bool dockedSidePanel: !isMobileLayout && width >= 760
    readonly property int rightPanelWidth: Theme.rightPanelWidth
    readonly property bool anySidePanelOpen: playerBridge.queue_open || playerBridge.lyrics_open
    readonly property int dockedRightInsetTarget: (dockedSidePanel && anySidePanelOpen) ? rightPanelWidth : 0
    property real dockedRightInset: dockedRightInsetTarget
    Behavior on dockedRightInset {
        enabled: !Theme.reducedMotion
        SpringAnimation { spring: Theme.springSnappy; damping: Theme.dampingSnappy }
    }
    property bool mobileDrawerOpen: false

    readonly property var parsedShelves: activeEntry ? activeEntry.parsedShelves : []
    readonly property var parsedTracks: activeEntry ? activeEntry.parsedTracks : []
    readonly property var parsedSuggestions: activeEntry ? activeEntry.parsedSuggestions : []
    readonly property var parsedOfflineStats: {
        try {
            const o = JSON.parse(playerBridge.offline_stats_json)
            return (o && typeof o === "object") ? o : ({})
        } catch (e) {
            return ({})
        }
    }

    readonly property var parsedPins: safeJsonArray(authBridge.pins_json)
    readonly property var parsedPlaylists: safeJsonArray(authBridge.playlists_json)

    TextEdit {
        id: clipboardHelper
        visible: false
        function copyText(txt) {
            text = txt
            selectAll()
            copy()
        }
    }

    function deviceLocaleCode() {
        const loc = Qt.locale()
        if (loc && loc.uiLanguages && loc.uiLanguages.length > 0) return loc.uiLanguages[0]
        return (loc && loc.name) ? loc.name : "en-GB"
    }

    function storefrontForLocale(lang) {
        const map = {
            "id": "id", "ja": "jp", "ko": "kr",
            "zh-Hans-CN": "cn", "zh-Hant-HK": "hk", "zh-Hant-TW": "tw",
            "en-GB": "gb", "en-AU": "au", "fr": "fr", "fr-CA": "ca",
            "de": "de", "es-ES": "es", "es": "mx", "it": "it",
            "nl": "nl", "pt-BR": "br", "pt-PT": "pt", "ru": "ru",
            "th": "th", "vi": "vn", "tr": "tr", "uk": "ua",
            "pl": "pl", "sv": "se", "da": "dk", "fi": "fi",
            "nb": "no", "el": "gr", "hu": "hu", "cs": "cz",
            "ar": "sa", "he": "il", "hi": "in", "ms": "my"
        }
        return map[lang] || "us"
    }

    function applyAppLanguage(reloadRoute) {
        const prevLocale = bridge.active_locale
        const target = Theme.appLanguage === "auto"
            ? (Qt.platform.os === "osx" ? "auto" : root.deviceLocaleCode())
            : Theme.appLanguage
        bridge.set_app_language(target)
        const resolved = bridge.active_locale
        const targetSf = Theme.authStorefront.length > 0
            ? Theme.authStorefront
            : (authBridge.is_authenticated ? authBridge.storefront : root.storefrontForLocale(resolved))
        if (resolved && resolved.length > 0 && (authBridge.language !== resolved || authBridge.storefront !== targetSf)) {
            authBridge.set_locale(targetSf, resolved)
        }
        if (reloadRoute && resolved !== prevLocale && Router.currentPath && Router.currentPath.length > 0) {
            pageModel.load_route(Router.currentPath)
        }
    }

    AppBridge {
        id: bridge
        Component.onCompleted: {
            Strings.bridge = bridge
            Router.bridge = bridge
            Theme.loadFromBridge(bridge)
            root.restoreWindowState()
            if (!root._isOverlayLaunch) {
                if (Theme.lyricsDrawerOpen) {
                    playerBridge.queue_open = false
                    playerBridge.lyrics_open = true
                } else if (Theme.queueDrawerOpen) {
                    playerBridge.lyrics_open = false
                    playerBridge.queue_open = true
                }
            }
            Qt.callLater(() => { root._windowStateReady = true })
            root.applyAppLanguage(false)
            if (Theme.audioQuality && Theme.audioQuality !== "aac") {
                playerBridge.select_audio_quality(Theme.audioQuality)
            }
            if (Theme.singModel) {
                playerBridge.select_sing_model(Theme.singModel)
            }
            if (Theme.singBackend) {
                playerBridge.select_sing_backend(Theme.singBackend)
            }
            if (Theme.singFeatureEnabled) {
                playerBridge.enable_sing_on_the_fly()
            }
            bridge.configure_window()
            Qt.callLater(root.syncMacMenuState)
        }
        onMenu_action: (actionId) => root.handleMacMenuAction(actionId)
    }

    property bool _macMenuSyncPending: false
    property bool _eqSyncPending: false

    function syncMacMenuState() {
        if (!_macMenuSyncPending) {
            _macMenuSyncPending = true
            Qt.callLater(_flushMacMenuState)
        }
    }

    function _flushMacMenuState() {
        _macMenuSyncPending = false
        bridge.update_macos_menu_state(
            playerBridge.has_track,
            playerBridge.is_playing,
            playerBridge.is_shuffled,
            playerBridge.repeat_mode,
            playerBridge.autoplay_enabled,
            playerBridge.is_muted,
            playerBridge.lyrics_open,
            playerBridge.queue_open,
            Boolean(root.miniPlayerWindow && root.miniPlayerWindow.visible),
            playerBridge.track_is_favorited,
            (playerBridge.track_album_id || "").length > 0,
            (playerBridge.track_artist_id || "").length > 0,
            Router.canGoBack,
            Router.canGoForward,
            authBridge.is_authenticated,
            authBridge.user_display_name || ""
        )
    }

    function handleMacMenuAction(actionId) {
        if (actionId === "open_settings") {
            settingsModal.isOpen ? settingsModal.close() : settingsModal.open("")
        } else if (actionId === "open_shortcuts") {
            settingsModal.open("general")
        } else if (actionId === "open_locale") {
            localeModal.open()
        } else if (actionId === "new_playlist") {
            if (!authBridge.is_authenticated) {
                authModal.open()
            } else {
                root.newPlaylistItem = ({})
                root.newPlaylistModalOpen = true
            }
        } else if (actionId === "focus_search" || actionId === "nav_search") {
            if (!Router.currentPath.startsWith("/search")) {
                Router.navigate("/search", pageFlickable.contentY)
            }
            Qt.callLater(() => { if (root.searchPage) root.searchPage.focusInput() })
        } else if (actionId === "toggle_favorite") {
            if (!authBridge.is_authenticated) {
                authModal.open()
            } else if (playerBridge.track_id) {
                const nextFav = !playerBridge.track_is_favorited
                playerBridge.set_track_favorited(nextFav)
                pageModel.set_track_item_favorited(playerBridge.track_id, nextFav)
                authBridge.toggle_favorite(playerBridge.track_kind || "songs", playerBridge.track_id, nextFav)
            }
        } else if (actionId === "add_to_library") {
            if (!authBridge.is_authenticated) {
                authModal.open()
            } else if (playerBridge.track_id) {
                authBridge.add_to_library(playerBridge.track_kind || "songs", playerBridge.track_id)
            }
        } else if (actionId === "go_to_album") {
            root.navigateToAlbum(playerBridge.track_album_id, playerBridge.track_album, playerBridge.track_id, playerBridge.track_kind)
        } else if (actionId === "go_to_artist") {
            root.navigateToArtist(playerBridge.track_artist_id, playerBridge.track_artist)
        } else if (actionId === "nav_home") {
            Router.navigate("/home", pageFlickable.contentY)
        } else if (actionId === "nav_new") {
            Router.navigate("/new", pageFlickable.contentY)
        } else if (actionId === "nav_radio") {
            Router.navigate("/radio", pageFlickable.contentY)
        } else if (actionId === "nav_library") {
            Router.navigate("/library", pageFlickable.contentY)
        } else if (actionId === "nav_back") {
            if (Router.canGoBack) Router.goBack(pageFlickable.contentY)
        } else if (actionId === "nav_forward") {
            if (Router.canGoForward) Router.goForward(pageFlickable.contentY)
        } else if (actionId === "toggle_lyrics") {
            if (!playerBridge.lyrics_open) playerBridge.queue_open = false
            playerBridge.lyrics_open = !playerBridge.lyrics_open
        } else if (actionId === "toggle_queue") {
            if (!playerBridge.queue_open) playerBridge.lyrics_open = false
            playerBridge.queue_open = !playerBridge.queue_open
        } else if (actionId === "toggle_miniplayer") {
            root.toggleMiniPlayer()
        } else if (actionId === "open_fullscreen") {
            if (playerBridge.has_track) {
                fullscreenPlayer.open(playerBridge.queue_open ? "queue" : (lyricsBridge.has_lyrics ? "lyrics" : "clean"))
            }
        } else if (actionId === "toggle_appearance") {
            Theme.colorMode = Theme.isDark ? "light" : "dark"
        } else if (actionId === "toggle_play") {
            if (playerBridge.has_track) playerBridge.toggle_play()
        } else if (actionId === "next_track") {
            if (playerBridge.has_track) playerBridge.next_track()
        } else if (actionId === "prev_track") {
            if (playerBridge.has_track) playerBridge.previous_track()
        } else if (actionId === "volume_up") {
            playerBridge.set_volume_level(Math.min(1.0, playerBridge.volume + 0.05))
        } else if (actionId === "volume_down") {
            playerBridge.set_volume_level(Math.max(0.0, playerBridge.volume - 0.05))
        } else if (actionId === "toggle_mute") {
            playerBridge.toggle_mute()
        } else if (actionId === "toggle_shuffle") {
            playerBridge.toggle_shuffle()
        } else if (actionId === "cycle_repeat") {
            playerBridge.cycle_repeat()
        } else if (actionId === "toggle_autoplay") {
            playerBridge.toggle_autoplay()
        } else if (actionId === "toggle_auth") {
            if (authBridge.is_authenticated) authBridge.sign_out()
            else authModal.open()
        }
    }

    Connections {
        target: playerBridge
        function onHas_trackChanged() { root.syncMacMenuState() }
        function onIs_playingChanged() { root.syncMacMenuState() }
        function onIs_shuffledChanged() { root.syncMacMenuState() }
        function onRepeat_modeChanged() { root.syncMacMenuState() }
        function onAutoplay_enabledChanged() { root.syncMacMenuState() }
        function onIs_mutedChanged() { root.syncMacMenuState() }
        function onLyrics_openChanged() { root.syncMacMenuState() }
        function onQueue_openChanged() { root.syncMacMenuState() }
        function onTrack_is_favoritedChanged() { root.syncMacMenuState() }
        function onTrack_album_idChanged() { root.syncMacMenuState() }
        function onTrack_artist_idChanged() { root.syncMacMenuState() }
        function onLastfm_auth_urlChanged() {
            if (playerBridge.lastfm_auth_url && playerBridge.lastfm_auth_url.length > 0) {
                Qt.openUrlExternally(playerBridge.lastfm_auth_url)
            }
        }
        function onLastfm_session_keyChanged() {
            if (playerBridge.lastfm_session_key && playerBridge.lastfm_session_key.length > 0) {
                Theme.lastfmSessionKey = playerBridge.lastfm_session_key
                Theme.lastfmUsername = playerBridge.lastfm_username
                playerBridge.update_integrations_config(Theme.integrationsConfigJson())
            }
        }
    }
    Connections {
        target: Router
        function onCanGoBackChanged() { root.syncMacMenuState() }
        function onCanGoForwardChanged() { root.syncMacMenuState() }
    }
    Connections {
        target: authBridge
        function onIs_authenticatedChanged() { root.syncMacMenuState() }
        function onUser_display_nameChanged() { root.syncMacMenuState() }
        function onSocial_badging_jsonChanged() {
            Theme.setSocialBadgingJson(authBridge.social_badging_json)
        }
        function onSocial_revisionChanged() {
            if (root.socialEditorOpen && !authBridge.social_busy && authBridge.social_status_message === "Profile updated") {
                root.socialEditorOpen = false
            }
            if (authBridge.is_authenticated) {
                authBridge.refresh_social_badging(true)
            }
            if (root.activeEntry && root.activeEntry.model && root.activeEntry.model.route_kind === "profile") {
                root.activeEntry.model.load_route(root.activeEntry.routePath)
            }
        }
        function onSocial_profile_editor_jsonChanged() {
            try {
                const d = JSON.parse(authBridge.social_profile_editor_json || "{}")
                if (d && d.loaded) {
                    root.socialEditName = d.name || ""
                    root.socialEditHandle = d.handle || ""
                    root.socialEditPrivate = !!d.is_private
                    root.socialEditHideListening = !!d.hide_listening_to
                    root.socialEditPlaylists = Array.isArray(d.shareable_playlists) ? d.shareable_playlists : []
                }
            } catch (e) {}
        }
    }

    Connections {
        target: Theme
        function onGaplessPlaybackChanged() {
            playerBridge.set_playback_transitions(Theme.gaplessPlayback, Theme.crossfadeMode, Theme.crossfadeDurationSec)
        }
        function onCrossfadeModeChanged() {
            playerBridge.set_playback_transitions(Theme.gaplessPlayback, Theme.crossfadeMode, Theme.crossfadeDurationSec)
        }
        function onCrossfadeDurationSecChanged() {
            playerBridge.set_playback_transitions(Theme.gaplessPlayback, Theme.crossfadeMode, Theme.crossfadeDurationSec)
        }
        function _scheduleEqSync() {
            if (!root._eqSyncPending) {
                root._eqSyncPending = true
                Qt.callLater(function() {
                    root._eqSyncPending = false
                    playerBridge.set_museic_eq(Theme.eqConfigJson())
        playerBridge.update_integrations_config(Theme.integrationsConfigJson())
                })
            }
        }
        function onEqEnabledChanged() { _scheduleEqSync() }
        function onEqPresetChanged() { _scheduleEqSync() }
        function onEqBandsChanged() { _scheduleEqSync() }
        function onEqPreampDbChanged() { _scheduleEqSync() }
        function onEqSpatializerChanged() { _scheduleEqSync() }
        function onEqBassBoostChanged() { _scheduleEqSync() }
        function onEqClarityChanged() { _scheduleEqSync() }
        function onEqAutoPreampChanged() { _scheduleEqSync() }
        function onEqLimiterEnabledChanged() { _scheduleEqSync() }
        function onEqLimiterCeilingDbChanged() { _scheduleEqSync() }
        function onEqBandQChanged() { _scheduleEqSync() }
        function onEqBalanceChanged() { _scheduleEqSync() }
        function onEqMonoDownmixChanged() { _scheduleEqSync() }
        function onEqSubsonicHpfHzChanged() { _scheduleEqSync() }
        function onEqCrossfeedChanged() { _scheduleEqSync() }
        function onEqBassFreqHzChanged() { _scheduleEqSync() }
        function onEqClarityFreqHzChanged() { _scheduleEqSync() }
        function onUseListeningHistoryChanged() { playerBridge.set_listening_history(Theme.useListeningHistory) }
        function onSoundCheckChanged() { playerBridge.set_sound_check(Theme.soundCheck) }
        function onDolbyPassthroughChanged() { playerBridge.set_dolby_passthrough(Theme.dolbyPassthrough) }
        function onCastTvVisualsChanged() { playerBridge.set_cast_tv_visuals(Theme.castTvVisuals) }
        function onCastTvPresetChanged() { playerBridge.set_cast_tv_video_config(Theme.castTvWidth, Theme.castTvHeight, Theme.castTvFps, Theme.castTvBitrateKbps) }
        function onCastTvBitrateKbpsChanged() { playerBridge.set_cast_tv_video_config(Theme.castTvWidth, Theme.castTvHeight, Theme.castTvFps, Theme.castTvBitrateKbps) }
        function onAppLanguageChanged() {
            root.applyAppLanguage(true)
        }
    }

    Connections {
        target: Qt.application
        function onStateChanged() {
            if (Qt.application.state === Qt.ApplicationActive && Theme.appLanguage === "auto") {
                root.applyAppLanguage(true)
            }
        }
    }

    RouterBridge {
        id: routerBridge
    }

    PlayerBridge {
        id: playerBridge
        Component.onCompleted: {
            init_player()
            set_playback_transitions(Theme.gaplessPlayback, Theme.crossfadeMode, Theme.crossfadeDurationSec)
            set_museic_eq(Theme.eqConfigJson())
            update_integrations_config(Theme.integrationsConfigJson())
            set_listening_history(Theme.useListeningHistory)
            set_sound_check(Theme.soundCheck)
            set_dolby_passthrough(Theme.dolbyPassthrough)
            set_cast_tv_visuals(Theme.castTvVisuals)
            set_cast_tv_video_config(Theme.castTvWidth, Theme.castTvHeight, Theme.castTvFps, Theme.castTvBitrateKbps)
            set_song_cache_settings(Theme.songCacheEnabled, Theme.songCacheMaxMb)
            Theme.downloadedIds = root.parsedOfflineStats.downloaded_ids || []
            Theme.downloadingIds = root.parsedOfflineStats.downloading_ids || []
        }
        onOffline_stats_jsonChanged: {
            const st = root.parsedOfflineStats
            Theme.downloadedIds = st.downloaded_ids || []
            Theme.downloadingIds = st.downloading_ids || []
        }
        onOffline_revisionChanged: {
            if (Router.currentPath === "/library/downloaded" || Router.currentPath.indexOf("/library/downloaded/") === 0) {
                pageModel.load_route(Router.currentPath)
            }
        }
        onTrack_idChanged: {
            if (Qt.application.arguments.indexOf("--overlay=lyrics") < 0) {
                lyricsBridge.load_for_track(track_id)
            }
        }
        onPosition_msChanged: lyricsBridge.update_playback_position(position_ms)
        onLyrics_openChanged: {
            lyricsBridge.set_drawer_open(lyrics_open)
            if (root._windowStateReady && !root._isOverlayLaunch) Theme.lyricsDrawerOpen = lyrics_open
        }
        onQueue_openChanged: {
            if (root._windowStateReady && !root._isOverlayLaunch) Theme.queueDrawerOpen = queue_open
        }
        onPlayback_errorChanged: {
            if (playback_error.length > 0) {
                console.error("[amuseic][playback]", playback_error)
            }
        }
    }

    LyricsBridge {
        id: lyricsBridge
        Component.onCompleted: {
            set_offline_romanizer_enabled(Theme.lyricsOfflineRomanization)
            set_translation_enabled(Theme.lyricsShowTranslation)
            set_transliteration_enabled(Theme.lyricsShowTransliteration)
            external_lyrics_enabled = Theme.lyricsExternalEnabled
            prefer_external_lyrics = Theme.lyricsPreferExternal
            preferred_provider = Theme.lyricsPreferredProvider
            custom_kpoe_url = Theme.lyricsCustomKpoeUrl
            update_lyrics_config(Theme.lyricsConfigJson())
        }
        onShow_translationChanged: {
            if (root._windowStateReady && !root._isOverlayLaunch) Theme.lyricsShowTranslation = show_translation
        }
        onShow_transliterationChanged: {
            if (root._windowStateReady && !root._isOverlayLaunch) Theme.lyricsShowTransliteration = show_transliteration
        }
    }

    Connections {
        target: Theme
        function onLyricsOfflineRomanizationChanged() {
            lyricsBridge.set_offline_romanizer_enabled(Theme.lyricsOfflineRomanization)
        }
        function onLyricsExternalEnabledChanged() {
            lyricsBridge.external_lyrics_enabled = Theme.lyricsExternalEnabled
        }
        function onLyricsPreferExternalChanged() {
            lyricsBridge.prefer_external_lyrics = Theme.lyricsPreferExternal
        }
        function onLyricsPreferredProviderChanged() {
            lyricsBridge.preferred_provider = Theme.lyricsPreferredProvider
        }
        function onLyricsCustomKpoeUrlChanged() {
            lyricsBridge.custom_kpoe_url = Theme.lyricsCustomKpoeUrl
            lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson())
        }
        function onLyricsProviderOrderChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsSourceOrderChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsPreferUnisonVideoChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsCacheStrategyChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsTranslationProviderChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsRomanizationProviderChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsTransliterationTargetScriptChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsOverrideTranslateTargetChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsCustomTranslateTargetChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsGeminiApiKeyChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsGeminiModelChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsGeminiRomanizationModelChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsOpenRouterApiKeyChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsOpenRouterModelChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsDeepLApiKeyChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsOverrideGeminiPromptChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsCustomGeminiPromptChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsOverrideGeminiRomanizePromptChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
        function onLyricsCustomGeminiRomanizePromptChanged() { lyricsBridge.update_lyrics_config(Theme.lyricsConfigJson()) }
    }

    readonly property bool textInputFocused: root.activeFocusItem !== null
        && (root.activeFocusItem.cursorPosition !== undefined || root.activeFocusItem.selectByMouse !== undefined)
    readonly property bool playbackShortcutsEnabled: !textInputFocused
        && !authModal.visible
        && !localeModal.visible
        && !settingsModal.visible
        && !contextMenu.visible
        && !fullscreenPlayer.visible
        && !root.artistBioOpen
        && !root.socialEditorOpen

    Shortcut {
        sequence: "Space"
        enabled: root.playbackShortcutsEnabled && playerBridge.has_track
        onActivated: playerBridge.toggle_play()
    }
    Shortcut {
        sequence: "Left"
        enabled: root.playbackShortcutsEnabled && playerBridge.has_track
        onActivated: playerBridge.seek_ms(Math.max(0, playerBridge.position_ms - 10000))
    }
    Shortcut {
        sequence: "Right"
        enabled: root.playbackShortcutsEnabled && playerBridge.has_track
        onActivated: playerBridge.seek_ms(playerBridge.position_ms + 10000)
    }
    Shortcut {
        sequence: "Up"
        enabled: root.playbackShortcutsEnabled
        onActivated: playerBridge.set_volume_level(Math.min(1.0, playerBridge.volume + 0.05))
    }
    Shortcut {
        sequence: "Down"
        enabled: root.playbackShortcutsEnabled
        onActivated: playerBridge.set_volume_level(Math.max(0.0, playerBridge.volume - 0.05))
    }
    Shortcut {
        sequence: "M"
        enabled: root.playbackShortcutsEnabled
        onActivated: playerBridge.toggle_mute()
    }
    Shortcut {
        sequence: "L"
        enabled: root.playbackShortcutsEnabled && playerBridge.has_track
        onActivated: {
            if (!playerBridge.lyrics_open) playerBridge.queue_open = false
            playerBridge.lyrics_open = !playerBridge.lyrics_open
        }
    }
    Shortcut {
        sequence: "Q"
        enabled: root.playbackShortcutsEnabled
        onActivated: {
            if (!playerBridge.queue_open) playerBridge.lyrics_open = false
            playerBridge.queue_open = !playerBridge.queue_open
        }
    }
    Shortcut {
        sequence: "F"
        enabled: root.playbackShortcutsEnabled && playerBridge.has_track
        onActivated: fullscreenPlayer.open(playerBridge.queue_open ? "queue" : (lyricsBridge.has_lyrics ? "lyrics" : "clean"))
    }
    Shortcut {
        sequences: [StandardKey.Find]
        onActivated: {
            if (!Router.currentPath.startsWith("/search")) {
                Router.navigate("/search", pageFlickable.contentY)
            }
            Qt.callLater(() => { if (root.searchPage) root.searchPage.focusInput() })
        }
    }
    Shortcut {
        sequence: "Alt+Left"
        enabled: Router.canGoBack && !fullscreenPlayer.visible
        onActivated: Router.goBack(pageFlickable.contentY)
    }
    Shortcut {
        sequence: "Alt+Right"
        enabled: Router.canGoForward && !fullscreenPlayer.visible
        onActivated: Router.goForward(pageFlickable.contentY)
    }
    Shortcut {
        sequence: "Ctrl+["
        enabled: Router.canGoBack && !fullscreenPlayer.visible
        onActivated: Router.goBack(pageFlickable.contentY)
    }
    Shortcut {
        sequence: "Ctrl+]"
        enabled: Router.canGoForward && !fullscreenPlayer.visible
        onActivated: Router.goForward(pageFlickable.contentY)
    }

    property bool _hasExplicitLaunchRoute: Qt.application.arguments.length > 1 && Qt.application.arguments[1].startsWith("/")
    property bool _initialHomeRedirected: false

    AuthBridge {
        id: authBridge
        Component.onCompleted: init_session()
        onIs_authenticatedChanged: {
            if (is_authenticated) {
                authModal.close()
                if (!root._hasExplicitLaunchRoute && !root._initialHomeRedirected && Router.currentPath === "/new" && Router.backStack.length === 0) {
                    root._initialHomeRedirected = true
                    Router.replaceInitial("/home")
                    return
                }
            }
            if (!pageModel.loading && (pageModel.route_kind === "home" || pageModel.route_kind === "library" || pageModel.route_kind === "search")) {
                pageModel.load_route(Router.currentPath)
            }
        }
        onLibrary_revisionChanged: {
            if (!pageModel.loading && pageModel.route_kind === "library") {
                pageModel.load_route(Router.currentPath)
            }
        }
    }

    PageModel {
        id: fallbackPageModel
    }

    Flickable {
        id: fallbackFlickable
        visible: false
    }

    Timer {
        interval: 5000
        running: Qt.application.arguments.length > 2 && !Qt.application.arguments[2].startsWith("--")
        repeat: false
        onTriggered: pageFlickable.contentY = Math.min(
            parseInt(Qt.application.arguments[2]),
            Math.max(0, pageFlickable.contentHeight - pageFlickable.height))
    }

    property string _pendingGrabPath: ""
    property int _grabPollTicks: 0
    Timer {
        id: grabStartupTimer
        interval: 250
        running: {
            for (let i = 0; i < Qt.application.arguments.length; i++) {
                if (Qt.application.arguments[i].startsWith("--grab=")) return true
            }
            return false
        }
        repeat: true
        onTriggered: {
            root._grabPollTicks += 1
            if (root._grabPollTicks < 4) return
            if (pageModel.loading && root._grabPollTicks < 24) return
            stop()
            let overlay = ""
            for (let i = 0; i < Qt.application.arguments.length; i++) {
                const a = Qt.application.arguments[i]
                if (a.startsWith("--grab=")) root._pendingGrabPath = a.slice(7)
                if (a.startsWith("--overlay=")) overlay = a.slice(10)
            }
            if (Qt.application.arguments.length > 2 && !Qt.application.arguments[2].startsWith("--")) {
                pageFlickable.contentY = Math.min(
                    parseInt(Qt.application.arguments[2]),
                    Math.max(0, pageFlickable.contentHeight - pageFlickable.height))
            }
            if (overlay === "locale") localeModal.open()
            else if (overlay === "auth") authModal.open()
            else if (overlay === "player") {
                playerBridge.load_preview_mock()
            }
            else if (overlay === "upnext") {
                playerBridge.load_preview_mock()
                playerBridge.queue_open = true
            }
            else if (overlay === "lyrics") {
                playerBridge.load_preview_mock()
                lyricsBridge.load_mock_ttml_sample()
                lyricsBridge.update_playback_position(playerBridge.position_ms)
                playerBridge.queue_open = false
                playerBridge.lyrics_open = true
            }
            else if (overlay === "fullscreen" || overlay === "fullscreen-lyrics") {
                playerBridge.load_preview_mock()
                lyricsBridge.load_mock_ttml_sample()
                lyricsBridge.update_playback_position(playerBridge.position_ms)
                fullscreenPlayer.open("lyrics")
            }
            else if (overlay === "fullscreen-queue") {
                playerBridge.load_preview_mock()
                lyricsBridge.load_mock_ttml_sample()
                fullscreenPlayer.open("queue")
            }
            else if (overlay === "fullscreen-clean") {
                playerBridge.load_preview_mock()
                fullscreenPlayer.open("clean")
            }
            else if (overlay === "play") {
                playerBridge.play_tracks_json(pageModel.tracks_json, 0, false, pageModel.resource_id)
                playerBridge.set_volume_level(0.45)
                playerBridge.queue_open = true
                grabCaptureTimer.playWaitTicks = 0
                grabCaptureTimer.interval = 400
            }
            else if (overlay === "context") {
                contextMenu.openAt({
                    id: "l.pin1",
                    kind: "library-albums",
                    title: "Random Access Memories",
                    subtitle: "Daft Punk",
                    route_path: "/library/albums/l.pin1",
                    in_library: true,
                    is_favorited: false,
                    album_id: "1440857781",
                    artist_id: "5468295"
                }, root.x + 560, root.y + 260)
            }
            grabCaptureTimer.start()
        }
    }

    Timer {
        id: grabCaptureTimer
        interval: 2200
        repeat: false
        property int playWaitTicks: 0
        onTriggered: {
            if (Qt.application.arguments.indexOf("--overlay=play") >= 0) {
                playWaitTicks += 1
                if ((playWaitTicks < 8 || playerBridge.is_loading || (playerBridge.is_playing && playerBridge.is_video && !playerBridge.video_url) || (playerBridge.is_playing && !playerBridge.is_video && playerBridge.position_ms < 1500)) && playWaitTicks < 60) {
                    grabCaptureTimer.restart()
                    return
                }
                if (playerBridge.is_video && (!root.videoPlayer || root.videoPlayer.opacity < 0.99 || (root.videoPlayer.mediaPosMs < 1200 && !root.videoPlayer.mediaErrorStr)) && playWaitTicks < 65) {
                    grabCaptureTimer.restart()
                    return
                }
                console.log("PLAY_TELEM",
                    "playing=" + playerBridge.is_playing,
                    "loading=" + playerBridge.is_loading,
                    "is_video=" + playerBridge.is_video,
                    "video_url=" + playerBridge.video_url,
                    "vpos=" + (root.videoPlayer ? root.videoPlayer.mediaPosMs : 0),
                    "vhas=" + (root.videoPlayer ? root.videoPlayer.mediaHasVideo : false),
                    "verr=" + (root.videoPlayer ? root.videoPlayer.mediaErrorStr : ""),
                    "subs=" + (playerBridge.video_subtitles_json ? playerBridge.video_subtitles_json.length : 0),
                    "preview=" + playerBridge.is_preview,
                    "badge=" + playerBridge.audio_badge,
                    "cdm=" + playerBridge.drm_cdm_loaded,
                    "pos=" + playerBridge.position_ms,
                    "dur=" + playerBridge.duration_ms,
                    "err=" + playerBridge.playback_error)
            }
            if (Qt.application.arguments.length > 2 && !Qt.application.arguments[2].startsWith("--")) {
                const targetY = parseInt(Qt.application.arguments[2])
                if (!isNaN(targetY)) {
                    pageFlickable.contentY = Math.min(
                        targetY,
                        Math.max(0, pageFlickable.contentHeight - pageFlickable.height))
                }
            }
            const ok = mainRoot.grabToImage(function(res) {
                if (root._pendingGrabPath.length > 0) {
                    res.saveToFile(root._pendingGrabPath)
                }
                Qt.exit(0)
            })
            if (!ok) {
                console.warn("grabToImage returned false")
                Qt.exit(1)
            }
        }
    }

    Timer {
        id: suggestionTimer
        interval: 250
        repeat: false
        property string pendingTerm: ""
        onTriggered: pageModel.load_suggestions(pendingTerm)
    }

    Connections {
        target: Router
        function onStackReset(newPath) {
            if (fullscreenPlayer && fullscreenPlayer.isOpen) fullscreenPlayer.close()
            root.activeSeeAllShelf = null
            suggestionTimer.stop()
            scrollTopAnim.stop()
            scrollViewportContainer.resetStack(newPath)
        }
        function onStackPushed(newPath) {
            if (fullscreenPlayer && fullscreenPlayer.isOpen) fullscreenPlayer.close()
            root.activeSeeAllShelf = null
            suggestionTimer.stop()
            scrollTopAnim.stop()
            scrollViewportContainer.pushRoute(newPath)
        }
        function onStackPopped(targetPath) {
            if (fullscreenPlayer && fullscreenPlayer.isOpen) fullscreenPlayer.close()
            root.activeSeeAllShelf = null
            suggestionTimer.stop()
            scrollTopAnim.stop()
            scrollViewportContainer.popRoute(targetPath)
        }
        function onStackForwarded(targetPath) {
            if (fullscreenPlayer && fullscreenPlayer.isOpen) fullscreenPlayer.close()
            root.activeSeeAllShelf = null
            suggestionTimer.stop()
            scrollTopAnim.stop()
            scrollViewportContainer.forwardRoute(targetPath)
        }
        function onSameRouteClicked(path) {
            scrollTopAnim.to = 0
            scrollTopAnim.restart()
        }
    }

    NumberAnimation {
        id: scrollTopAnim
        target: pageFlickable
        property: "contentY"
        duration: 280
        easing.type: Easing.OutCubic
    }

    Shortcut {
        sequence: "Escape"
        onActivated: {
            if (contextMenu.isOpen) contextMenu.close()
            else if (playerBar.sleepTimerMenuOpen) playerBar.closeSleepTimerMenu()
            else if (root.socialEditorOpen && !authBridge.social_busy) root.socialEditorOpen = false
            else if (root.artistBioOpen) root.artistBioOpen = false
            else if (settingsModal.isOpen) settingsModal.close()
            else if (authModal.isOpen && !authBridge.auth_busy) authModal.close()
            else if (castPickerModal.isOpen) castPickerModal.close()
            else if (localeModal.isOpen) localeModal.close()
            else if (fullscreenPlayer.isOpen) fullscreenPlayer.close()
            else if (playerBridge.lyrics_open) playerBridge.lyrics_open = false
            else if (root.activeSeeAllShelf !== null) root.closeSeeAllShelf()
            else root.mobileDrawerOpen = false
        }
    }
    Shortcut {
        sequence: "Ctrl+Shift+D"
        onActivated: Theme.colorMode = Theme.isDark ? "light" : "dark"
    }
    Shortcut {
        sequences: [StandardKey.Preferences, "Ctrl+,"]
        onActivated: settingsModal.isOpen ? settingsModal.close() : settingsModal.open("")
    }

    Binding {
        target: Theme
        property: "dockedLeftInset"
        value: root.isMobileLayout ? 0 : root.sidebarWidth
    }
    Binding {
        target: Theme
        property: "dockedRightInset"
        value: root.dockedRightInset
    }

    Item {
        id: mainRoot
        anchors.fill: parent

        PointHandler {
            enabled: searchBarOverlay.visible && searchBarOverlay.inputActiveFocus
            acceptedButtons: Qt.LeftButton | Qt.RightButton
            onActiveChanged: {
                if (active && !searchBarOverlay.containsWindowPoint(point.position.x, point.position.y)) {
                    searchBarOverlay.clearFocus()
                }
            }
        }

        TopMobileHeader {
            id: mobileHeader
            visible: root.isMobileLayout && !root.fullscreenCoversMain
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            z: Theme.zWebChrome
            drawerOpen: root.mobileDrawerOpen
            canGoBack: Router.canGoBack
            hasLeftTrafficLights: root.isMacChrome
            rightWindowInset: root.topRightWindowInset
            onToggleDrawer: root.mobileDrawerOpen = !root.mobileDrawerOpen
            onGoBackRequested: Router.goBack(pageFlickable.contentY)
            onAccountRequested: authModal.open()
        }

        Item {
            id: scrollViewportContainer
            visible: !root.fullscreenCoversMain
            anchors.top: root.isMobileLayout ? mobileHeader.bottom : parent.top
            anchors.bottom: parent.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            clip: true
            z: Theme.zDefault
            layer.enabled: !Theme.increasedContrast && !root.fullscreenCoversMain && width > 0 && height > 0
            layer.smooth: false

            property var _backEntries: []
            property var _forwardEntries: []
            property var activeEntry: null
            property var peekEntry: null

            property real swipeOffset: 0
            property bool swipeActive: false
            property bool swipeAnimating: false

            readonly property real swipeContentLeft: root.isMobileLayout ? 0 : root.sidebarWidth
            readonly property real swipeContentWidth: Math.max(240, width - swipeContentLeft)
            readonly property real swipeProgress: Math.max(0, Math.min(1, swipeOffset / Math.max(1, swipeContentWidth)))
            readonly property real swipeThreshold: Math.min(160, Math.max(96, swipeContentWidth * 0.16))

            function _clearEntries(list) {
                for (let i = 0; i < list.length; i++) {
                    if (list[i]) list[i].destroy()
                }
            }

            function _createEntry(path) {
                const obj = pageStackEntryComp.createObject(scrollViewportContainer, {
                    routePath: path,
                    isActive: true,
                    isPeeking: false
                })
                if (obj) obj.initForPath(path)
                return obj
            }

            function resetStack(path) {
                swipeCancelAnim.stop()
                swipeCommitAnim.stop()
                swipeActive = false
                swipeAnimating = false
                swipeOffset = 0
                peekEntry = null
                _clearEntries(_backEntries)
                _clearEntries(_forwardEntries)
                const entry = _createEntry(path)
                _backEntries = entry ? [entry] : []
                _forwardEntries = []
                activeEntry = entry
            }

            function pushRoute(path) {
                _clearEntries(_forwardEntries)
                _forwardEntries = []
                const b = _backEntries.slice()
                if (b.length > 0 && b[b.length - 1]) {
                    b[b.length - 1].isActive = false
                    b[b.length - 1].isPeeking = false
                }
                const entry = _createEntry(path)
                if (entry) {
                    b.push(entry)
                    while (b.length > 8) {
                        const oldest = b.shift()
                        if (oldest) oldest.destroy()
                    }
                    entry.playEnterAnim()
                }
                _backEntries = b
                activeEntry = entry
            }

            function popRoute(targetPath) {
                const b = _backEntries.slice()
                if (b.length <= 1) {
                    resetStack(targetPath)
                    if (activeEntry && Router.scrollMemory && Router.scrollMemory[targetPath] > 0) {
                        activeEntry.pendingRestoreScrollY = Router.scrollMemory[targetPath]
                    }
                    return
                }
                const popped = b.pop()
                if (popped) {
                    popped.isActive = false
                    popped.isPeeking = false
                }
                const f = _forwardEntries.slice()
                if (popped) {
                    f.push(popped)
                    while (f.length > 4) {
                        const oldestFwd = f.shift()
                        if (oldestFwd) oldestFwd.destroy()
                    }
                }
                const prev = b[b.length - 1]
                if (prev) {
                    prev.isPeeking = false
                    prev.isActive = true
                }
                _backEntries = b
                _forwardEntries = f
                peekEntry = null
                activeEntry = prev || null
            }

            function forwardRoute(targetPath) {
                const f = _forwardEntries.slice()
                if (f.length === 0) {
                    pushRoute(targetPath)
                    return
                }
                const next = f.pop()
                const b = _backEntries.slice()
                if (b.length > 0 && b[b.length - 1]) {
                    b[b.length - 1].isActive = false
                    b[b.length - 1].isPeeking = false
                }
                if (next) {
                    next.isPeeking = false
                    next.isActive = true
                    b.push(next)
                }
                _backEntries = b
                _forwardEntries = f
                activeEntry = next || null
            }

            function canSwipeBack() {
                if (root.fullscreenCoversMain || settingsModal.isOpen || authModal.isOpen || localeModal.isOpen || root.artistBioOpen || root.socialEditorOpen || root.newPlaylistModalOpen || root.editPlaylistModalOpen || root.newFolderModalOpen) {
                    return false
                }
                return root.activeSeeAllShelf !== null || (Router.canGoBack && _backEntries.length >= 2)
            }

            function prepareSwipePreview() {
                if (root.activeSeeAllShelf !== null) {
                    peekEntry = null
                    return
                }
                const prev = _backEntries.length >= 2 ? _backEntries[_backEntries.length - 2] : null
                peekEntry = prev
                if (prev) prev.isPeeking = true
            }

            function finishSwipeGesture() {
                if (!swipeActive && swipeOffset <= 0.5) {
                    return
                }
                swipeActive = false
                if (swipeOffset >= swipeThreshold && canSwipeBack()) {
                    swipeAnimating = true
                    swipeCommitAnim.to = swipeContentWidth
                    swipeCommitAnim.restart()
                } else {
                    swipeAnimating = true
                    swipeCancelAnim.restart()
                }
            }

            NumberAnimation {
                id: swipeCancelAnim
                target: scrollViewportContainer
                property: "swipeOffset"
                to: 0
                duration: Theme.reducedMotion ? 0 : 200
                easing.type: Easing.OutCubic
                onFinished: {
                    if (scrollViewportContainer.peekEntry) {
                        scrollViewportContainer.peekEntry.isPeeking = false
                        scrollViewportContainer.peekEntry = null
                    }
                    scrollViewportContainer.swipeAnimating = false
                }
            }

            NumberAnimation {
                id: swipeCommitAnim
                target: scrollViewportContainer
                property: "swipeOffset"
                duration: Theme.reducedMotion ? 0 : 180
                easing.type: Easing.OutCubic
                onFinished: {
                    if (root.activeSeeAllShelf !== null) {
                        root.closeSeeAllShelf()
                    } else if (Router.canGoBack) {
                        Router.goBack(pageFlickable.contentY)
                    }
                    scrollViewportContainer.swipeOffset = 0
                    scrollViewportContainer.swipeAnimating = false
                    scrollViewportContainer.peekEntry = null
                }
            }

            Rectangle {
                visible: scrollViewportContainer.swipeOffset > 0.5
                x: scrollViewportContainer.swipeContentLeft + scrollViewportContainer.swipeOffset - 24
                y: 0
                width: 24
                height: parent.height
                z: 10
                gradient: Gradient {
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0.0; color: "#00000000" }
                    GradientStop { position: 1.0; color: Qt.rgba(0, 0, 0, 0.28 * (1.0 - scrollViewportContainer.swipeProgress * 0.5)) }
                }
            }

            Component {
                id: pageStackEntryComp

                Item {
                    id: entryHost
                    property string routePath: ""
                    property bool isActive: false
                    property bool isPeeking: false
                    property real pendingRestoreScrollY: -1
                    readonly property bool isHomeRoute: pageModel.route_kind === "home"
                    readonly property bool isCatalogRoute: pageModel.route_kind === "new" || pageModel.route_kind === "radio" || pageModel.route_kind === "concerts"
                    readonly property bool isSearchRoute: pageModel.route_kind === "search"
                    readonly property bool isDetailRoute: pageModel.route_kind === "album" || pageModel.route_kind === "playlist" || pageModel.route_kind === "station" || pageModel.route_kind === "artist" || pageModel.route_kind === "music-video" || pageModel.route_kind === "curator" || pageModel.route_kind === "profile" || pageModel.route_kind === "lyrics-snippet" || pageModel.route_kind === "credits" || pageModel.route_kind === "concert" || pageModel.route_kind === "artist-concerts"
                    readonly property bool isLibraryRoute: pageModel.route_kind === "library"
                    readonly property alias model: pageModel
                    readonly property alias flickable: pageFlickable
                    readonly property alias searchPageItem: searchPage
                    readonly property var parsedShelves: root.safeJsonArray(pageModel.shelves_json)
                    readonly property var parsedTracks: root.safeJsonArray(pageModel.tracks_json)
                    readonly property var parsedSuggestions: root.safeJsonArray(pageModel.suggestions_json)
                    readonly property string effectiveBgHex: (Theme.ambientPageTint && pageModel.bg_color.length > 0) ? Theme.adaptedPageBg(pageModel.bg_color).toString() : ""
                    readonly property bool effectiveDarkAmbient: Theme.ambientPageTint ? Theme.adaptedIsDark(pageModel.bg_color, pageModel.is_dark_ambient) : Theme.isDark
                    readonly property bool artistHeroFlush: !root.isMobileLayout && root.activeSeeAllShelf === null && !pageModel.loading && pageModel.error_message.length === 0 && pageModel.route_kind === "artist"

                    visible: isActive || isPeeking
                    enabled: isActive && !scrollViewportContainer.swipeActive && !scrollViewportContainer.swipeAnimating
                    z: isActive ? 2 : (isPeeking ? 0 : -1)
                    x: (isActive && scrollViewportContainer.swipeOffset > 0.5)
                        ? (scrollViewportContainer.swipeContentLeft + scrollViewportContainer.swipeOffset)
                        : (isPeeking ? -Math.round((1.0 - scrollViewportContainer.swipeProgress) * Math.min(84, scrollViewportContainer.swipeContentWidth * 0.12)) : 0)
                    y: 0
                    width: (isActive && scrollViewportContainer.swipeOffset > 0.5) ? scrollViewportContainer.swipeContentWidth : scrollViewportContainer.width
                    height: scrollViewportContainer.height
                    clip: (isActive && scrollViewportContainer.swipeOffset > 0.5) || isPeeking

                    function initForPath(path) {
                        routePath = path
                        pageModel.load_route(path)
                        if (path.startsWith("/search?term=")) {
                            const raw = path.slice(13)
                            const ampIdx = raw.indexOf("&")
                            const termPart = ampIdx >= 0 ? raw.slice(0, ampIdx) : raw
                            let decoded = termPart.replace(/\+/g, " ")
                            try { decoded = decodeURIComponent(decoded) } catch (e) {}
                            searchPage.setQuery(decoded)
                            searchPage.setScope(path.indexOf("scope=library") !== -1 ? "library" : "apple_music")
                        } else if (path === "/search") {
                            searchPage.setQuery("")
                            Qt.callLater(() => { if (searchPage) searchPage.focusInput() })
                        }
                    }

                    function playEnterAnim() {
                        routeTransitionAnim.restart()
                    }

                    PageModel {
                        id: pageModel
                        onResolved_route: (route) => {
                            if (route && route.length > 0) {
                                if (fullscreenPlayer && fullscreenPlayer.isOpen) fullscreenPlayer.close()
                                Router.navigate(route, pageFlickable.contentY)
                            }
                        }
                    }

                    Rectangle {
                        id: entryViewport
                        x: (entryHost.isActive && scrollViewportContainer.swipeOffset > 0.5) ? -scrollViewportContainer.swipeContentLeft : 0
                        y: 0
                        width: scrollViewportContainer.width
                        height: scrollViewportContainer.height
                        color: entryHost.effectiveBgHex.length > 0 ? entryHost.effectiveBgHex : Theme.pageBg

            Item {
                id: artistViewportBackdrop
                visible: entryHost.artistHeroFlush
                anchors.fill: parent
                clip: true

                readonly property bool hasVisual: pageModel.hero_artwork_url.length > 0 || pageModel.video_url.length > 0
                readonly property color pageBaseColor: entryHost.effectiveBgHex.length > 0 ? entryHost.effectiveBgHex : Theme.pageBg
                readonly property int heroH: root.artistHeroHeight
                readonly property real scrollP: entryHost.artistHeroFlush
                    ? Math.min(1.0, Math.max(0.0, pageFlickable.contentY / Math.max(1.0, heroH)))
                    : 0.0
                readonly property real scrollBlur: scrollP <= 0.08 ? 0.0 : Math.min(1.0, (scrollP - 0.08) / 0.55)
                readonly property real artworkOpacity: scrollP <= 0.15 ? 1.0 : Math.max(0.0, 1.0 - (scrollP - 0.15) / 0.65)
                readonly property real blurFrameOpacity: scrollP <= 0.20 ? 1.0 : Math.max(0.0, 1.0 - (scrollP - 0.20) / 0.65)
                readonly property real scrollScale: 1.0 + scrollP * 0.08
                readonly property real parallaxY: Math.min(heroH * 0.35, Math.max(0.0, pageFlickable.contentY) * 0.35)
                readonly property real scrimOpacity: artistViewportBackdrop.artworkOpacity > 0.01
                    ? Math.min(0.28, scrollP * 0.35) * artistViewportBackdrop.artworkOpacity
                    : 0.0
                readonly property bool heroLiveUpdating: !root.fullscreenCoversMain
                    && artistViewportBackdrop.visible
                    && artistViewportBackdrop.hasVisual
                    && artistViewportBackdrop.artworkOpacity > 0.01
                    && (sharedArtistHero.shouldPlay || heroStaticSettleTimer.running)

                Timer {
                    id: heroStaticSettleTimer
                    interval: 380
                    repeat: false
                    onTriggered: {
                        if (artistViewportBackdrop.visible && artistViewportBackdrop.hasVisual) {
                            leftMirrorSource.scheduleUpdate()
                            if (root.dockedRightInset > 0.5) rightMirrorSource.scheduleUpdate()
                            bottomReflectSource.scheduleUpdate()
                            heroCompositeSource.scheduleUpdate()
                        }
                    }
                }
                function _bumpHeroStaticSnapshot() {
                    if (!artistViewportBackdrop.visible || !artistViewportBackdrop.hasVisual) return
                    heroStaticSettleTimer.restart()
                }
                Component.onCompleted: _bumpHeroStaticSnapshot()
                onVisibleChanged: if (visible) _bumpHeroStaticSnapshot()
                onHasVisualChanged: if (hasVisual) _bumpHeroStaticSnapshot()
                onWidthChanged: _bumpHeroStaticSnapshot()
                onHeroHChanged: _bumpHeroStaticSnapshot()
                Connections {
                    target: root
                    function onSidebarWidthChanged() { artistViewportBackdrop._bumpHeroStaticSnapshot() }
                    function onDockedRightInsetChanged() { artistViewportBackdrop._bumpHeroStaticSnapshot() }
                }

                Item {
                    id: heroParallaxStage
                    readonly property int reflectH: Math.ceil(artistViewportBackdrop.heroH * 0.45)
                    visible: artistViewportBackdrop.hasVisual && (artistViewportBackdrop.artworkOpacity > 0.01 || artistViewportBackdrop.blurFrameOpacity > 0.01)
                    x: 0
                    y: -Math.max(0.0, pageFlickable.contentY) + artistViewportBackdrop.parallaxY
                    width: artistViewportBackdrop.width
                    height: artistViewportBackdrop.heroH + reflectH
                    transform: Scale {
                        origin.x: root.sidebarWidth + Math.max(1, artistViewportBackdrop.width - root.sidebarWidth - root.dockedRightInset) / 2
                        origin.y: artistViewportBackdrop.heroH * 0.22
                        xScale: artistViewportBackdrop.scrollScale
                        yScale: artistViewportBackdrop.scrollScale
                    }

                    Item {
                        id: heroReflections
                        anchors.fill: parent
                        opacity: artistViewportBackdrop.scrollBlur >= 0.15 ? 1.0 : artistViewportBackdrop.artworkOpacity

                        Item {
                            id: topRowWrap
                            x: 0
                            y: 0
                            width: parent.width
                            height: artistViewportBackdrop.heroH

                            ArtworkImage {
                                id: sharedArtistHero
                                x: root.sidebarWidth
                                y: 0
                                width: Math.max(100, parent.width - x - root.dockedRightInset)
                                height: artistViewportBackdrop.heroH
                                cornerRadius: 0
                                verticalAlign: 0.0
                                videoCover: true
                                paused: artistViewportBackdrop.artworkOpacity <= 0.20
                                sourceUrl: (entryHost.artistHeroFlush && artistViewportBackdrop.hasVisual) ? pageModel.hero_artwork_url : ""
                                videoUrl: (entryHost.artistHeroFlush && artistViewportBackdrop.hasVisual) ? pageModel.video_url : ""
                                videoUrlMobile: (entryHost.artistHeroFlush && artistViewportBackdrop.hasVisual) ? pageModel.video_url_mobile : ""
                                // Render animated/static hero into a single shared layer so left/right mirror
                                // ShaderEffectSources reuse this texture instead of re-grabbing VideoOutput.
                                layer.enabled: !root.fullscreenCoversMain && artistViewportBackdrop.visible && artistViewportBackdrop.hasVisual && artistViewportBackdrop.artworkOpacity > 0.01 && width > 0 && height > 0
                                layer.smooth: true
                                onImageReadyChanged: if (imageReady) artistViewportBackdrop._bumpHeroStaticSnapshot()
                                onSourceUrlChanged: artistViewportBackdrop._bumpHeroStaticSnapshot()
                                onShouldPlayChanged: artistViewportBackdrop._bumpHeroStaticSnapshot()
                            }

                            Item {
                                x: 0
                                y: 0
                                width: root.sidebarWidth
                                height: artistViewportBackdrop.heroH
                                clip: true

                                ShaderEffectSource {
                                    id: leftMirrorSource
                                    anchors.fill: parent
                                    sourceItem: sharedArtistHero
                                    smooth: true
                                    textureSize: Qt.size(Math.max(1, Math.round(width)), Math.max(1, Math.round(height)))
                                    live: artistViewportBackdrop.heroLiveUpdating
                                    sourceRect: Qt.rect(0, 0, Math.min(sharedArtistHero.width, Math.max(1, root.sidebarWidth)), artistViewportBackdrop.heroH)
                                    transform: Scale {
                                        origin.x: root.sidebarWidth / 2
                                        xScale: -1
                                    }
                                }
                            }

                            Item {
                                visible: root.dockedRightInset > 0.5
                                x: parent.width - root.dockedRightInset
                                y: 0
                                width: root.dockedRightInset
                                height: artistViewportBackdrop.heroH
                                clip: true

                                ShaderEffectSource {
                                    id: rightMirrorSource
                                    anchors.fill: parent
                                    sourceItem: sharedArtistHero
                                    smooth: true
                                    textureSize: Qt.size(Math.max(1, Math.round(width)), Math.max(1, Math.round(height)))
                                    live: artistViewportBackdrop.heroLiveUpdating && root.dockedRightInset > 0.5
                                    readonly property real sliceW: Math.min(sharedArtistHero.width, Math.max(1, root.dockedRightInset))
                                    sourceRect: Qt.rect(Math.max(0, sharedArtistHero.width - sliceW), 0, sliceW, artistViewportBackdrop.heroH)
                                    transform: Scale {
                                        origin.x: root.dockedRightInset / 2
                                        xScale: -1
                                    }
                                }
                            }
                        }

                        Item {
                            x: 0
                            y: artistViewportBackdrop.heroH
                            width: parent.width
                            height: heroParallaxStage.reflectH
                            clip: true

                            ShaderEffectSource {
                                id: bottomReflectSource
                                anchors.fill: parent
                                sourceItem: topRowWrap
                                smooth: true
                                textureSize: Qt.size(Math.max(1, Math.round(width)), Math.max(1, Math.round(height)))
                                live: artistViewportBackdrop.heroLiveUpdating
                                sourceRect: Qt.rect(0, Math.max(0, artistViewportBackdrop.heroH - heroParallaxStage.reflectH), topRowWrap.width, heroParallaxStage.reflectH)
                                transform: Scale {
                                    origin.y: heroParallaxStage.reflectH / 2
                                    yScale: -1
                                }
                            }

                            Rectangle {
                                anchors.fill: parent
                                gradient: Gradient {
                                    GradientStop { position: 0.00; color: Qt.rgba(artistViewportBackdrop.pageBaseColor.r, artistViewportBackdrop.pageBaseColor.g, artistViewportBackdrop.pageBaseColor.b, 0.0) }
                                    GradientStop { position: 0.178; color: Qt.rgba(artistViewportBackdrop.pageBaseColor.r, artistViewportBackdrop.pageBaseColor.g, artistViewportBackdrop.pageBaseColor.b, 0.72) }
                                    GradientStop { position: 0.489; color: Qt.rgba(artistViewportBackdrop.pageBaseColor.r, artistViewportBackdrop.pageBaseColor.g, artistViewportBackdrop.pageBaseColor.b, 0.94) }
                                    GradientStop { position: 0.933; color: Qt.rgba(artistViewportBackdrop.pageBaseColor.r, artistViewportBackdrop.pageBaseColor.g, artistViewportBackdrop.pageBaseColor.b, 1.0) }
                                    GradientStop { position: 1.00; color: Qt.rgba(artistViewportBackdrop.pageBaseColor.r, artistViewportBackdrop.pageBaseColor.g, artistViewportBackdrop.pageBaseColor.b, 1.0) }
                                }
                            }
                        }
                    }

                    ShaderEffectSource {
                        id: heroCompositeSource
                        anchors.fill: parent
                        visible: artistViewportBackdrop.visible && artistViewportBackdrop.hasVisual && (artistViewportBackdrop.blurFrameOpacity > 0.01 || artistViewportBackdrop.scrollBlur > 0.005)
                        opacity: 0.001
                        hideSource: artistViewportBackdrop.scrollBlur >= 0.15
                        smooth: true
                        mipmap: false
                        sourceItem: heroReflections
                        textureSize: Qt.size(Math.max(1, Math.round(width)), Math.max(1, Math.round(height)))
                        live: artistViewportBackdrop.heroLiveUpdating && (artistViewportBackdrop.blurFrameOpacity > 0.01 || artistViewportBackdrop.scrollBlur > 0.005)
                    }

                    Item {
                        id: heroScrollBlurWrap
                        anchors.fill: parent
                        clip: true
                        readonly property real blendIn: Math.min(1.0, artistViewportBackdrop.scrollBlur / 0.15)
                        visible: artistViewportBackdrop.scrollBlur > 0.005 && artistViewportBackdrop.artworkOpacity > 0.01
                        opacity: artistViewportBackdrop.artworkOpacity * blendIn

                        DualKawaseRhiBackdrop {
                            id: heroScrollBlurPass
                            anchors.fill: parent
                            textureSource: heroCompositeSource
                            blurStrength: Math.max(0.08, artistViewportBackdrop.scrollBlur * 0.90)
                            saturation: 1.05
                            iterations: 4
                            cornerRadius: 0.0
                        }
                    }

                    Canvas {
                        id: progressiveBlurMask
                        anchors.fill: parent
                        readonly property int sbW: root.sidebarWidth
                        readonly property real rInset: root.dockedRightInset
                        readonly property int heroHRef: artistViewportBackdrop.heroH
                        readonly property bool backdropVisible: artistViewportBackdrop.visible && artistViewportBackdrop.hasVisual
                        onWidthChanged: if (backdropVisible) requestPaint()
                        onHeightChanged: if (backdropVisible) requestPaint()
                        onSbWChanged: if (backdropVisible) requestPaint()
                        onRInsetChanged: if (backdropVisible) requestPaint()
                        onHeroHRefChanged: if (backdropVisible) requestPaint()
                        onBackdropVisibleChanged: if (backdropVisible) requestPaint()
                        onPaint: {
                            if (!backdropVisible || width <= 0 || height <= 0) return
                            const ctx = getContext("2d")
                            ctx.clearRect(0, 0, width, height)

                            const mainW = Math.max(100, width - sbW - rInset)
                            const cx = sbW + mainW * 0.5
                            const cy = 0
                            const rx = mainW * 1.12
                            const ry = heroHRef * 1.08

                            ctx.save()
                            ctx.translate(cx, cy)
                            ctx.scale(rx, ry)
                            const rg = ctx.createRadialGradient(0, 0, 0, 0, 0, 1)
                            rg.addColorStop(0.00, "rgba(0, 0, 0, 0)")
                            rg.addColorStop(0.52, "rgba(0, 0, 0, 0)")
                            rg.addColorStop(0.66, "rgba(0, 0, 0, 0.30)")
                            rg.addColorStop(0.78, "rgba(0, 0, 0, 0.74)")
                            rg.addColorStop(0.88, "rgba(0, 0, 0, 0.96)")
                            rg.addColorStop(1.00, "rgba(0, 0, 0, 1)")
                            ctx.fillStyle = rg
                            ctx.fillRect(-cx / rx - 1, -cy / ry - 1, (width / rx) + 2, (height / ry) + 2)
                            ctx.restore()

                            if (sbW > 0) {
                                const lg = ctx.createLinearGradient(Math.max(0, sbW - 16), 0, sbW + 32, 0)
                                lg.addColorStop(0.0, "rgba(0, 0, 0, 0.92)")
                                lg.addColorStop(0.45, "rgba(0, 0, 0, 0.45)")
                                lg.addColorStop(1.0, "rgba(0, 0, 0, 0)")
                                ctx.fillStyle = lg
                                ctx.fillRect(0, 0, sbW + 34, height)
                            }
                            progressiveBlurMaskSource.scheduleUpdate()
                        }
                    }

                    ShaderEffectSource {
                        id: progressiveBlurMaskSource
                        anchors.fill: parent
                        visible: false
                        sourceItem: progressiveBlurMask
                        hideSource: true
                        live: false
                    }

                    Item {
                        id: heroProgBlurWrap
                        anchors.fill: parent
                        clip: true
                        readonly property real effOpacity: artistViewportBackdrop.blurFrameOpacity * Math.max(0.0, 1.0 - artistViewportBackdrop.scrollBlur * 2.0)
                        visible: effOpacity > 0.01 && artistViewportBackdrop.artworkOpacity > 0.01
                        opacity: effOpacity

                        MultiEffect {
                            id: heroProgBlurPass
                            anchors.fill: parent
                            smooth: true
                            source: heroCompositeSource
                            autoPaddingEnabled: false
                            blurEnabled: true
                            blur: 1.0
                            blurMax: 32
                            blurMultiplier: 0.5
                            saturation: 1.08
                            maskEnabled: true
                            maskSource: progressiveBlurMaskSource
                            maskThresholdMin: 0.35
                            maskSpreadAtMin: 0.65
                        }
                    }

                    Canvas {
                        id: artworkTintCanvas
                        anchors.fill: parent
                        visible: (entryHost.isActive || entryHost.isPeeking) && (artistViewportBackdrop.artworkOpacity > 0.01 || artistViewportBackdrop.blurFrameOpacity > 0.01)
                        readonly property color tintColor: artistViewportBackdrop.pageBaseColor
                        readonly property int sbW: root.sidebarWidth
                        readonly property real rInset: root.dockedRightInset
                        readonly property int heroHRef: artistViewportBackdrop.heroH
                        readonly property bool backdropVisible: artistViewportBackdrop.visible && artistViewportBackdrop.hasVisual
                        onTintColorChanged: if (backdropVisible) requestPaint()
                        onWidthChanged: if (backdropVisible) requestPaint()
                        onHeightChanged: if (backdropVisible) requestPaint()
                        onSbWChanged: if (backdropVisible) requestPaint()
                        onRInsetChanged: if (backdropVisible) requestPaint()
                        onHeroHRefChanged: if (backdropVisible) requestPaint()
                        onBackdropVisibleChanged: if (backdropVisible) requestPaint()
                        onPaint: {
                            if (!backdropVisible || width <= 0 || height <= 0) return
                            const ctx = getContext("2d")
                            ctx.clearRect(0, 0, width, height)

                            const r = Math.round(tintColor.r * 255)
                            const g = Math.round(tintColor.g * 255)
                            const b = Math.round(tintColor.b * 255)
                            const mainW = Math.max(100, width - sbW - rInset)
                            const cx = sbW + mainW * 0.5
                            const cy = 0
                            const rx = mainW * 1.14
                            const ry = heroHRef * 1.18

                            ctx.save()
                            ctx.translate(cx, cy)
                            ctx.scale(rx, ry)
                            const rg = ctx.createRadialGradient(0, 0, 0, 0, 0, 1)
                            rg.addColorStop(0.00, `rgba(${r}, ${g}, ${b}, 0)`)
                            rg.addColorStop(0.62, `rgba(${r}, ${g}, ${b}, 0)`)
                            rg.addColorStop(0.74, `rgba(${r}, ${g}, ${b}, 0.32)`)
                            rg.addColorStop(0.86, `rgba(${r}, ${g}, ${b}, 0.80)`)
                            rg.addColorStop(0.94, `rgba(${r}, ${g}, ${b}, 0.97)`)
                            rg.addColorStop(1.00, `rgba(${r}, ${g}, ${b}, 1)`)
                            ctx.fillStyle = rg
                            ctx.fillRect(-cx / rx - 1, -cy / ry - 1, (width / rx) + 2, (height / ry) + 2)
                            ctx.restore()
                        }
                    }
                }

                Rectangle {
                    anchors.fill: parent
                    visible: artistViewportBackdrop.hasVisual && artistViewportBackdrop.scrimOpacity > 0.005
                    color: "#000000"
                    opacity: artistViewportBackdrop.scrimOpacity
                }

                Image {
                    id: artistNoHeroSource
                    width: 256
                    height: 256
                    visible: !artistViewportBackdrop.hasVisual && status === Image.Ready
                    opacity: 0.001
                    source: (entryHost.artistHeroFlush && !artistViewportBackdrop.hasVisual) ? pageModel.artwork_url : ""
                    sourceSize: Qt.size(256, 256)
                    fillMode: Image.PreserveAspectCrop
                    asynchronous: true
                }
                Item {
                    id: artistNoHeroBlurWrap
                    visible: !artistViewportBackdrop.hasVisual && artistNoHeroSource.status === Image.Ready
                    x: 0
                    y: -pageFlickable.contentY
                    width: parent.width
                    height: 620
                    clip: true
                    opacity: (entryHost.effectiveDarkAmbient ? 0.56 : 0.34) * (1.0 - artistViewportBackdrop.scrollP * 0.75)

                    DualKawaseRhiBackdrop {
                        id: artistNoHeroBlurPass
                        anchors.fill: parent
                        textureSource: artistNoHeroSource
                        blurStrength: 0.95
                        saturation: 1.2
                        iterations: 4
                        cornerRadius: 0.0
                    }
                }

                Rectangle {
                    visible: !artistViewportBackdrop.hasVisual
                    x: 0
                    y: -pageFlickable.contentY
                    width: parent.width
                    height: 620
                    gradient: Gradient {
                        GradientStop { position: 0.0; color: "transparent" }
                        GradientStop { position: 0.28; color: Qt.rgba(artistViewportBackdrop.pageBaseColor.r, artistViewportBackdrop.pageBaseColor.g, artistViewportBackdrop.pageBaseColor.b, 0.38) }
                        GradientStop { position: 0.88; color: Qt.rgba(artistViewportBackdrop.pageBaseColor.r, artistViewportBackdrop.pageBaseColor.g, artistViewportBackdrop.pageBaseColor.b, 1.0) }
                        GradientStop { position: 1.0; color: artistViewportBackdrop.pageBaseColor }
                    }
                }
            }

            Flickable {
                id: pageFlickable
                anchors.fill: parent
                contentWidth: width
                contentHeight: pageContent.isArtistsSplitRoute ? height : Math.max(pageContent.implicitHeight + 112, height)
                onContentHeightChanged: {
                    if (entryHost.pendingRestoreScrollY >= 0 && !pageModel.loading && contentHeight > height) {
                        const maxY = Math.max(0, contentHeight - height)
                        contentY = Math.min(entryHost.pendingRestoreScrollY, maxY)
                        entryHost.pendingRestoreScrollY = -1
                    }
                }
                interactive: !pageContent.isArtistsSplitRoute
                boundsBehavior: pageContent.isArtistsSplitRoute ? Flickable.StopAtBounds : Flickable.DragAndOvershootBounds
                clip: true


                ScrollBar.vertical: ScrollBar {
                    id: mainVScrollBar
                    policy: pageContent.isArtistsSplitRoute ? ScrollBar.AlwaysOff : ScrollBar.AsNeeded
                    topPadding: 6
                    bottomPadding: 88
                    rightPadding: root.dockedRightInset + 3
                    readonly property bool sbDark: entryHost.effectiveBgHex.length > 0 ? entryHost.effectiveDarkAmbient : Theme.isDark
                    hoverEnabled: true
                    padding: 2
                    background: Item {}
                    contentItem: Rectangle {
                        implicitWidth: (mainVScrollBar.hovered || mainVScrollBar.pressed) ? 8 : 6
                        implicitHeight: 40
                        radius: width * 0.5
                        color: mainVScrollBar.sbDark
                            ? (mainVScrollBar.pressed ? "#a6ffffff" : (mainVScrollBar.hovered ? "#7affffff" : "#52ffffff"))
                            : (mainVScrollBar.pressed ? "#8c000000" : (mainVScrollBar.hovered ? "#66000000" : "#40000000"))
                        opacity: (mainVScrollBar.active || mainVScrollBar.hovered || mainVScrollBar.pressed) ? 1.0 : 0.0
                        Behavior on opacity { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                        Behavior on implicitWidth { NumberAnimation { duration: 120 } }
                    }
                }

                ColumnLayout {
                    id: pageContent
                    readonly property bool isArtistsSplitRoute: entryHost.routePath === "/library/artist/all" || entryHost.routePath === "/library/artists" || entryHost.routePath === "/library/artists/"
                    onIsArtistsSplitRouteChanged: if (isArtistsSplitRoute) pageFlickable.contentY = 0
                    x: root.isMobileLayout ? 0 : root.sidebarWidth
                    y: 0
                    width: Math.max(240, pageFlickable.width - x - root.dockedRightInset)
                    spacing: isArtistsSplitRoute ? 0 : 20

                    property real routeSlideOffset: 0
                    transform: Translate { x: pageContent.routeSlideOffset }

                    ParallelAnimation {
                        id: routeTransitionAnim
                        NumberAnimation {
                            target: pageContent
                            property: "opacity"
                            from: Theme.reducedMotion ? 1.0 : 0.0
                            to: 1.0
                            duration: Theme.reducedMotion ? 0 : Theme.animFadeMs
                            easing.type: Easing.BezierSpline
                            easing.bezierCurve: Theme.bezierStandardDecelerate
                        }
                        NumberAnimation {
                            target: pageContent
                            property: "routeSlideOffset"
                            from: Theme.reducedMotion ? 0 : 28
                            to: 0
                            duration: Theme.reducedMotion ? 0 : Theme.animSlideMs
                            easing.type: Easing.BezierSpline
                            easing.bezierCurve: Theme.bezierEmphasizedDecelerate
                        }
                    }



                    Item {
                        Layout.fillWidth: true
                        Layout.preferredHeight: entryHost.artistHeroFlush ? 0 : (pageModel.route_kind === "search" ? (root.isMobileLayout && (Router.canGoBack || Router.canGoForward) ? 36 : 0) : 44)
                        Layout.leftMargin: Theme.bodyGutterFor(root.width)
                        Layout.rightMargin: Theme.bodyGutterFor(root.width)
                        Layout.topMargin: entryHost.artistHeroFlush ? 0 : (root.isMobileLayout ? 12 : 16)
                        visible: !entryHost.artistHeroFlush && Layout.preferredHeight > 0

                        RowLayout {
                            anchors.fill: parent
                            spacing: 0

                            RowLayout {
                                visible: root.isMobileLayout && (Router.canGoBack || Router.canGoForward)
                                Layout.rightMargin: 12
                                spacing: 6

                                Rectangle {
                                    width: 28
                                    height: 28
                                    radius: 14
                                    color: Router.canGoBack ? Theme.systemQuinary : "transparent"
                                    opacity: Router.canGoBack ? 1.0 : 0.35

                                    SvgIcon {
                                        anchors.centerIn: parent
                                        width: 12
                                        height: 12
                                        iconWidth: 11
                                        iconHeight: 7
                                        rotation: 90
                                        source: "qrc:/icons/chevron.svg"
                                        iconColor: Theme.systemPrimary
                                    }

                                    MouseArea {
                                        anchors.fill: parent
                                        enabled: Router.canGoBack
                                        onClicked: Router.goBack(pageFlickable.contentY)
                                    }
                                }

                                Rectangle {
                                    width: 28
                                    height: 28
                                    radius: 14
                                    color: Router.canGoForward ? Theme.systemQuinary : "transparent"
                                    opacity: Router.canGoForward ? 1.0 : 0.35

                                    SvgIcon {
                                        anchors.centerIn: parent
                                        width: 12
                                        height: 12
                                        iconWidth: 11
                                        iconHeight: 7
                                        rotation: -90
                                        source: "qrc:/icons/chevron.svg"
                                        iconColor: Theme.systemPrimary
                                    }

                                    MouseArea {
                                        anchors.fill: parent
                                        enabled: Router.canGoForward
                                        onClicked: Router.goForward(pageFlickable.contentY)
                                    }
                                }
                            }

                            Text {
                                Layout.fillWidth: true
                                visible: pageModel.route_kind !== "album" && pageModel.route_kind !== "playlist" && pageModel.route_kind !== "artist" && pageModel.route_kind !== "search" && pageModel.route_kind !== "music-video" && entryHost.routePath !== "/library/artist/all" && entryHost.routePath !== "/library/artists"
                                text: pageModel.title.length > 0 ? pageModel.title : routeTitleFor(entryHost.routePath)
                                font.family: Typography.fontFamily
                                font.pixelSize: Typography.largeTitleSize
                                font.weight: Font.Bold
                                color: Theme.systemPrimary
                                elide: Text.ElideRight

                                DragHandler {
                                    target: null
                                    onActiveChanged: if (active) root.startSystemMove()
                                }
                            }
                        }
                    }

                    BusyIndicator {
                        Layout.alignment: Qt.AlignHCenter
                        Layout.topMargin: 40
                        running: pageModel.loading && pageModel.route_kind !== "search"
                        visible: running
                    }

                    Rectangle {
                        visible: !pageModel.loading && pageModel.error_message.length > 0
                        Layout.fillWidth: true
                        Layout.leftMargin: Theme.bodyGutterFor(root.width)
                        Layout.rightMargin: Theme.bodyGutterFor(root.width)
                        Layout.preferredHeight: 140
                        radius: 10
                        color: Theme.shelfBg
                        border.width: 1
                        border.color: Theme.navigationBorderColor

                        ColumnLayout {
                            anchors.centerIn: parent
                            spacing: 8

                            Text {
                                Layout.alignment: Qt.AlignHCenter
                                text: Strings.t("FUSE.Error.GenericDataError")
                                font.family: Typography.fontFamily
                                font.pixelSize: Typography.title3Size
                                font.weight: Font.DemiBold
                                color: Theme.systemPrimary
                            }

                            Rectangle {
                                Layout.alignment: Qt.AlignHCenter
                                width: 96
                                height: 28
                                radius: 6
                                color: Theme.systemRed

                                Text {
                                    anchors.centerIn: parent
                                    text: Strings.t("ASE.Web.Music.Error.TryAgain")
                                    font.family: Typography.fontFamily
                                    font.pixelSize: Typography.calloutSize
                                    font.weight: Font.DemiBold
                                    color: "#ffffff"
                                }

                                MouseArea {
                                    anchors.fill: parent
                                    onClicked: pageModel.load_route(entryHost.routePath)
                                }
                            }
                        }
                    }

                    HomePage {
                        id: homePage
                        Layout.fillWidth: true
                        visible: root.activeSeeAllShelf === null && !pageModel.loading && pageModel.error_message.length === 0
                                 && pageModel.route_kind === "home"
                        isAuthenticated: authBridge.is_authenticated
                        subtitle: pageModel.subtitle
                        editorialNotes: pageModel.editorial_notes
                        heroArtworkUrl: pageModel.hero_artwork_url
                        shelves: entryHost.isHomeRoute ? entryHost.parsedShelves : []
                        tracks: entryHost.isHomeRoute ? entryHost.parsedTracks : []
                        gutter: Theme.bodyGutterFor(root.width)
                        scrollY: pageFlickable.contentY
                        viewportHeight: pageFlickable.height
                        onItemActivated: (path) => Router.navigate(path, pageFlickable.contentY)
                        onSignInRequested: authModal.open()
                        onPlayRequested: (payload) => playerBridge.play_payload_json(JSON.stringify(payload), false)
                        onPlayTrackListRequested: (tracks, startIndex) => playerBridge.play_tracks_json(JSON.stringify(tracks), startIndex, false, "")
                        onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
                        onSeeAllRequested: (shelfPayload) => root.openSeeAllShelf(shelfPayload)
                    }

                    CatalogPage {
                        id: catalogPage
                        Layout.fillWidth: true
                        visible: root.activeSeeAllShelf === null && !pageModel.loading && pageModel.error_message.length === 0
                                 && (pageModel.route_kind === "new" || pageModel.route_kind === "radio" || pageModel.route_kind === "concerts")
                        routeKind: pageModel.route_kind
                        concertGeoHash: pageModel.concert_geo_hash
                        concertDatePreset: pageModel.concert_date_preset
                        onConcertFilterChanged: (geoHash, datePreset) => {
                            const parts = []
                            if (geoHash && geoHash.length > 0) parts.push("geo=" + encodeURIComponent(geoHash))
                            if (datePreset && datePreset.length > 0 && datePreset !== "all") parts.push("date=" + encodeURIComponent(datePreset))
                            const target = parts.length > 0 ? ("/concerts?" + parts.join("&")) : "/concerts"
                            Router.navigate(target, 0)
                        }
                        shelves: entryHost.isCatalogRoute ? entryHost.parsedShelves : []
                        tracks: entryHost.isCatalogRoute ? entryHost.parsedTracks : []
                        gutter: Theme.bodyGutterFor(root.width)
                        scrollY: pageFlickable.contentY
                        viewportHeight: pageFlickable.height
                        onItemActivated: (path) => Router.navigate(path, pageFlickable.contentY)
                        onPlayRequested: (payload) => playerBridge.play_payload_json(JSON.stringify(payload), false)
                        onPlayTrackListRequested: (tracks, startIndex) => playerBridge.play_tracks_json(JSON.stringify(tracks), startIndex, false, "")
                        onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
                        onSeeAllRequested: (shelfPayload) => root.openSeeAllShelf(shelfPayload)
                    }

                    SearchPage {
                        id: searchPage
                        Layout.fillWidth: true
                        visible: root.activeSeeAllShelf === null && pageModel.error_message.length === 0
                                 && pageModel.route_kind === "search"
                        loading: pageModel.loading
                        isAuthenticated: authBridge.is_authenticated
                        appBridge: bridge
                        isActiveEntry: entryHost.isActive
                        hasActiveQuery: entryHost.routePath.startsWith("/search?term=")
                        shelves: entryHost.isSearchRoute ? entryHost.parsedShelves : []
                        tracks: entryHost.isSearchRoute ? entryHost.parsedTracks : []
                        suggestions: visible ? entryHost.parsedSuggestions : []
                        gutter: Theme.bodyGutterFor(root.width)
                        scrollY: pageFlickable.contentY
                        onItemActivated: (path) => Router.navigate(path, pageFlickable.contentY)
                        onSuggestionClicked: (term) => {
                            suggestionTimer.stop()
                            pageModel.clear_suggestions()
                            const suffix = searchPage.searchScope === "library" ? "&scope=library" : ""
                            Router.navigate("/search?term=" + encodeURIComponent(term) + suffix, pageFlickable.contentY)
                        }
                        onSearchEdited: (term) => {
                            const clean = term.trim()
                            if (clean.length === 0) {
                                suggestionTimer.stop()
                                pageModel.clear_suggestions()
                                return
                            }
                            suggestionTimer.pendingTerm = clean
                            suggestionTimer.restart()
                        }
                        onSearchSubmitted: (term) => {
                            suggestionTimer.stop()
                            pageModel.clear_suggestions()
                            if (term.length > 0) {
                                const suffix = searchPage.searchScope === "library" ? "&scope=library" : ""
                                Router.navigate("/search?term=" + encodeURIComponent(term) + suffix, pageFlickable.contentY)
                            }
                        }
                        onSearchCleared: {
                            suggestionTimer.stop()
                            pageModel.clear_suggestions()
                            if (entryHost.routePath !== "/search") {
                                Router.navigate("/search", 0)
                            }
                        }
                        onScopeChanged: (scope, term) => {
                            suggestionTimer.stop()
                            pageModel.clear_suggestions()
                            if (term.length > 0) {
                                const suffix = scope === "library" ? "&scope=library" : ""
                                Router.navigate("/search?term=" + encodeURIComponent(term) + suffix, pageFlickable.contentY)
                            } else if (entryHost.routePath !== "/search") {
                                Router.navigate("/search", 0)
                            }
                        }
                        onSignInRequested: authModal.open()
                        onPlayRequested: (payload) => playerBridge.play_payload_json(JSON.stringify(payload), false)
                        onPlayTrackListRequested: (tracks, startIndex) => playerBridge.play_tracks_json(JSON.stringify(tracks), startIndex, false, "")
                        onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
                        onSeeAllRequested: (shelfPayload) => root.openSeeAllShelf(shelfPayload)
                    }

                    DetailPage {
                        Layout.fillWidth: true
                        visible: root.activeSeeAllShelf === null && !pageModel.loading && pageModel.error_message.length === 0
                                 && (pageModel.route_kind === "album" || pageModel.route_kind === "playlist" || pageModel.route_kind === "station" || pageModel.route_kind === "artist" || pageModel.route_kind === "music-video" || pageModel.route_kind === "curator" || pageModel.route_kind === "profile" || pageModel.route_kind === "lyrics-snippet" || pageModel.route_kind === "credits" || pageModel.route_kind === "concert" || pageModel.route_kind === "artist-concerts")
                        externalHeroBackdrop: entryHost.artistHeroFlush
                        heroBackdropSource: sharedArtistHero
                        heroHeight: root.artistHeroHeight
                        routeKind: pageModel.route_kind
                        title: pageModel.title
                        subtitle: pageModel.subtitle
                        artistId: pageModel.artist_id
                        artworkUrl: pageModel.artwork_url
                        heroArtworkUrl: pageModel.hero_artwork_url
                        logoArtworkUrl: pageModel.logo_artwork_url
                        videoUrl: pageModel.video_url
                        videoUrlMobile: pageModel.video_url_mobile
                        bgColor: entryHost.effectiveBgHex
                        keyColor: pageModel.key_color
                        isDarkAmbient: entryHost.effectiveDarkAmbient
                        editorialNotes: pageModel.editorial_notes
                        genre: pageModel.genre
                        releaseDate: pageModel.release_date
                        copyright: pageModel.copyright
                        resourceId: pageModel.resource_id
                        resourceKind: pageModel.resource_kind
                        catalogId: pageModel.catalog_id
                        shareUrl: pageModel.share_url
                        inLibrary: pageModel.in_library
                        isFavorited: pageModel.is_favorited
                        canEdit: pageModel.can_edit
                        isPublic: pageModel.is_public
                        followState: pageModel.follow_state
                        isOwnProfile: pageModel.is_own_profile
                        isPrivateProfile: pageModel.is_private_profile
                        isVerifiedProfile: pageModel.is_verified_profile
                        pendingFollowersCount: pageModel.pending_followers_count
                        concertStartIso: pageModel.concert_start_iso
                        concertTimezone: pageModel.concert_timezone
                        concertVenueName: pageModel.concert_venue_name
                        concertVenueAddress: pageModel.concert_venue_address
                        concertTicketUrl: pageModel.concert_ticket_url
                        concertTicketProvider: pageModel.concert_ticket_provider
                        concertTicketsJson: pageModel.concert_tickets_json
                        shelves: entryHost.isDetailRoute ? entryHost.parsedShelves : []
                        tracks: entryHost.isDetailRoute ? entryHost.parsedTracks : []
                        activeTrackId: playerBridge.track_id
                        highlightedTrackId: root.highlightedTrackId
                        isPlaying: playerBridge.is_playing
                        isArtist: pageModel.route_kind === "artist"
                        gutter: Theme.bodyGutterFor(root.width)
                        scrollY: pageFlickable.contentY
                        viewportHeight: pageFlickable.height
                        onItemActivated: (path) => Router.navigate(path, pageFlickable.contentY)
                        onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
                        onPlayRequested: (payload, shuffled) => {
                            if (payload && payload.id && payload.id === pageModel.resource_id && entryHost.parsedTracks.length > 0) {
                                playerBridge.play_tracks_json(pageModel.tracks_json, 0, shuffled, pageModel.resource_id)
                            } else {
                                playerBridge.play_payload_json(JSON.stringify(payload), shuffled)
                            }
                        }
                        onPlayTrackListRequested: (tracks, startIndex) => playerBridge.play_tracks_json(JSON.stringify(tracks), startIndex, false, pageModel.resource_id)
                        onToggleFavoriteRequested: (payload) => handleContextAction(payload && payload.is_favorited ? "unfavorite" : "favorite", payload, null)
                        onAddToLibraryRequested: (payload) => handleContextAction("add_library", payload, null)
                        onRemoveFromLibraryRequested: (payload) => handleContextAction("delete_library", payload, null)
                        onDownloadTracksRequested: (tracks) => playerBridge.download_tracks_json(JSON.stringify(tracks))
                        onRemoveTracksDownloadRequested: (ids) => playerBridge.remove_tracks_offline_json(JSON.stringify(ids))
                        onSeeAllRequested: (shelfPayload) => root.openSeeAllShelf(shelfPayload)
                        onArtistClicked: (aid, aname) => root.navigateToArtist(aid, aname)
                        onAlbumClicked: (albid, albname, tid, tkind) => root.navigateToAlbum(albid, albname, tid, tkind)
                        onFollowProfileRequested: (pid, follow) => {
                            if (!authBridge.is_authenticated) {
                                authModal.open()
                                return
                            }
                            pageModel.set_header_follow_state(follow ? (pageModel.is_private_profile ? "requested" : "following") : "notFollowing")
                            authBridge.follow_social_profile(pid, follow)
                        }
                        onCancelFollowRequestRequested: (pid) => {
                            if (!authBridge.is_authenticated) {
                                authModal.open()
                                return
                            }
                            pageModel.set_header_follow_state("notFollowing")
                            authBridge.cancel_follow_request(pid)
                        }
                        onBlockProfileRequested: (pid, block) => {
                            if (!authBridge.is_authenticated) {
                                authModal.open()
                                return
                            }
                            pageModel.set_header_follow_state(block ? "blocked" : "notFollowing")
                            authBridge.block_social_profile(pid, block)
                        }
                        onAcceptFollowRequestRequested: (pid) => {
                            if (authBridge.is_authenticated) authBridge.accept_follow_request(pid)
                        }
                        onRejectFollowRequestRequested: (pid) => {
                            if (authBridge.is_authenticated) authBridge.reject_follow_request(pid)
                        }
                        onRemoveFollowerRequested: (pid) => {
                            if (authBridge.is_authenticated) authBridge.remove_follower(pid)
                        }
                        onAddSuggestedTrackRequested: (pid, td) => {
                            if (!authBridge.is_authenticated) {
                                authModal.open()
                                return
                            }
                            const tid = (td && (td.catalog_id || td.id)) ? String(td.catalog_id || td.id) : ""
                            const tkind = (td && td.kind) ? String(td.kind) : "songs"
                            if (pid && tid) {
                                authBridge.add_to_playlist(pid, tid, tkind)
                                pageModel.refresh_playlist_suggestions(pid)
                            }
                        }
                        onRefreshSuggestionsRequested: (pid) => {
                            if (pid) pageModel.refresh_playlist_suggestions(pid)
                        }
                        onEditPlaylistRequested: () => {
                            if (!authBridge.is_authenticated) {
                                authModal.open()
                                return
                            }
                            root.openEditPlaylistModal({
                                id: pageModel.resource_id,
                                title: pageModel.title,
                                description: pageModel.editorial_notes,
                                is_public: pageModel.is_public
                            })
                        }
                        onEditProfileRequested: () => {
                            if (!authBridge.is_authenticated) {
                                authModal.open()
                                return
                            }
                            root.socialEditorOpen = true
                            authBridge.load_social_profile_editor()
                        }
                        onArtistBioRequested: (bioTitle, bioNotes, bioArt) => {
                            root.artistBioTitle = bioTitle
                            root.artistBioNotes = bioNotes
                            root.artistBioArtwork = bioArt
                            root.artistBioOpen = true
                        }
                    }

                    LibraryPage {
                        id: libraryPage
                        Layout.fillWidth: true
                        visible: root.activeSeeAllShelf === null && !pageModel.loading && pageModel.error_message.length === 0
                                 && pageModel.route_kind === "library"
                        isAuthenticated: authBridge.is_authenticated
                        currentPath: entryHost.routePath
                        title: pageModel.title
                        subtitle: pageModel.subtitle
                        shelves: entryHost.isLibraryRoute ? entryHost.parsedShelves : []
                        tracks: entryHost.isLibraryRoute ? entryHost.parsedTracks : []
                        gutter: Theme.bodyGutterFor(root.width)
                        scrollY: pageFlickable.contentY
                        viewportHeight: pageFlickable.height
                        activeTrackId: playerBridge.track_id
                        highlightedTrackId: root.highlightedTrackId
                        isPlaying: playerBridge.is_playing
                        selectedArtistJson: pageModel.selected_artist_json
                        selectedArtistLoading: pageModel.selected_artist_loading
                        onSelectLibraryArtistRequested: (aid) => pageModel.load_library_artist_detail(aid)
                        onItemActivated: (path) => Router.navigate(path, pageFlickable.contentY)
                        onSignInRequested: authModal.open()
                        onPlayRequested: (payload) => playerBridge.play_payload_json(JSON.stringify(payload), false)
                        onPlayShuffledRequested: (payload) => playerBridge.play_payload_json(JSON.stringify(payload), true)
                        onPlayTrackListRequested: (tracks, startIndex) => playerBridge.play_tracks_json(JSON.stringify(tracks), startIndex, false, "")
                        onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
                        onArtistClicked: (aid, aname) => root.navigateToArtist(aid, aname)
                        onAlbumClicked: (albid, albname, tid, tkind) => root.navigateToAlbum(albid, albname, tid, tkind)
                        onToggleFavoriteRequested: (payload) => handleContextAction(payload && payload.is_favorited ? "unfavorite" : "favorite", payload, null)
                    }

                    ColumnLayout {
                        id: seeAllCol
                        visible: root.activeSeeAllShelf !== null
                        Layout.fillWidth: true
                        Layout.leftMargin: Theme.bodyGutterFor(root.width)
                        Layout.rightMargin: Theme.bodyGutterFor(root.width)
                        spacing: 16

                        readonly property var shelfItems: (root.activeSeeAllShelf && root.activeSeeAllShelf.items) ? root.activeSeeAllShelf.items : []
                        readonly property var shelfTracks: (root.activeSeeAllShelf && root.activeSeeAllShelf.tracks) ? root.activeSeeAllShelf.tracks : []
                        readonly property bool isWideGrid: shelfItems.length > 0 && ((root.activeSeeAllShelf.kind || "") === "wide" || (shelfItems[0].aspect_ratio || "") === "wide")
                        readonly property color seeAllFg: entryHost.effectiveBgHex.length > 0 ? (entryHost.effectiveDarkAmbient ? "#ebffffff" : "#e0000000") : Theme.systemPrimary

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 12

                            Rectangle {
                                width: backRow.implicitWidth + 20
                                height: 30
                                radius: 15
                                color: seeAllBackMouse.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary

                                RowLayout {
                                    id: backRow
                                    anchors.centerIn: parent
                                    spacing: 6

                                    SvgIcon {
                                        width: 10
                                        height: 10
                                        iconWidth: 9
                                        iconHeight: 6
                                        rotation: 90
                                        source: "qrc:/icons/chevron.svg"
                                        iconColor: seeAllCol.seeAllFg
                                    }

                                    Text {
                                        text: Strings.t("Back")
                                        font.family: Typography.fontFamily
                                        font.pixelSize: 13
                                        font.weight: Font.DemiBold
                                        color: seeAllCol.seeAllFg
                                    }
                                }

                                MouseArea {
                                    id: seeAllBackMouse
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    onClicked: root.closeSeeAllShelf()
                                }
                            }

                            Text {
                                Layout.fillWidth: true
                                text: root.activeSeeAllShelf ? (root.activeSeeAllShelf.title || "") : ""
                                elide: Text.ElideRight
                                font.family: Typography.fontFamily
                                font.pixelSize: Typography.title1Size
                                font.weight: Font.Bold
                                color: seeAllCol.seeAllFg
                            }
                        }

                        Item {
                            visible: seeAllCol.shelfItems.length > 0
                            Layout.fillWidth: true
                            Layout.preferredHeight: seeAllFlow.implicitHeight

                            Flow {
                                id: seeAllFlow
                                width: parent.width
                                spacing: 20
                                readonly property int cols: {
                                    const w = Math.max(300, width)
                                    if (seeAllCol.isWideGrid) return w >= 900 ? 4 : (w >= 560 ? 3 : 2)
                                    if (w >= 1100) return 5
                                    if (w >= 820) return 4
                                    if (w >= 540) return 3
                                    return 2
                                }
                                readonly property int cardW: Math.max(156, Math.floor((width - (cols - 1) * spacing) / cols))

                                Repeater {
                                    model: seeAllCol.shelfItems
                                    delegate: LockupCard {
                                        required property var modelData
                                        itemData: modelData
                                        cardWidth: seeAllFlow.cardW
                                        hasAmbientBg: entryHost.effectiveBgHex.length > 0
                                        isDarkAmbient: entryHost.effectiveDarkAmbient
                                        onActivated: (path) => {
                                            root.activeSeeAllShelf = null
                                            Router.navigate(path, root._savedSeeAllScrollY)
                                        }
                                        onPlayRequested: (payload) => playerBridge.play_payload_json(JSON.stringify(payload), false)
                                        onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
                                    }
                                }
                            }
                        }

                        ColumnLayout {
                            visible: seeAllCol.shelfTracks.length > 0
                            Layout.fillWidth: true
                            spacing: 2

                            Repeater {
                                model: seeAllCol.shelfTracks
                                delegate: TrackRow {
                                    required property var modelData
                                    required property int index
                                    Layout.fillWidth: true
                                    trackData: modelData
                                    rowIndex: index
                                    showNumber: true
                                    showArtwork: true
                                    hasAmbientBg: entryHost.effectiveBgHex.length > 0
                                    isDarkAmbient: entryHost.effectiveDarkAmbient
                                    activeTrackId: playerBridge.track_id
                                    isPlaying: playerBridge.is_playing
                                    onPlayRequested: (td, idx) => playerBridge.play_tracks_json(JSON.stringify(seeAllCol.shelfTracks), idx, false, pageModel.resource_id)
                                    onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
                                    onToggleFavoriteRequested: (payload) => handleContextAction(payload && payload.is_favorited ? "unfavorite" : "favorite", payload, null)
                                    onArtistClicked: (aid, aname) => root.navigateToArtist(aid, aname)
                                    onAlbumClicked: (albid, albname, tid, tkind) => root.navigateToAlbum(albid, albname, tid, tkind)
                                }
                            }
                        }
                    }
                }

            }

                    }

                    Rectangle {
                        visible: entryHost.isPeeking
                        anchors.fill: parent
                        color: "#000000"
                        opacity: 0.24 * (1.0 - scrollViewportContainer.swipeProgress)
                        z: 50
                    }
                }
            }

            Component.onCompleted: {
                const args = Qt.application.arguments
                if (args.indexOf("--fullscreen") !== -1) {
                    Qt.callLater(() => fullscreenPlayer.open("lyrics"))
                }
                if (args.length > 1 && args[1].startsWith("/")) {
                    Qt.callLater(() => Router.replaceInitial(args[1]))
                } else if (authBridge.is_authenticated && !root._initialHomeRedirected && Router.currentPath === "/new" && Router.backStack.length === 0) {
                    root._initialHomeRedirected = true
                    Router.replaceInitial("/home")
                } else {
                    resetStack(Router.currentPath)
                }
            }

        RowLayout {
            visible: root.isMobileLayout && root.artistHeroFlush && (Router.canGoBack || Router.canGoForward)
            x: root.sidebarWidth + Theme.bodyGutterFor(root.width)
            y: 14
            spacing: 6
            z: Theme.zWebChrome

            Rectangle {
                width: 28
                height: 28
                radius: 14
                color: Router.canGoBack ? "#33000000" : "transparent"
                opacity: Router.canGoBack ? 1.0 : 0.35

                SvgIcon {
                    anchors.centerIn: parent
                    width: 12
                    height: 12
                    iconWidth: 11
                    iconHeight: 7
                    rotation: 90
                    source: "qrc:/icons/chevron.svg"
                    iconColor: "#ffffff"
                }

                MouseArea {
                    anchors.fill: parent
                    enabled: Router.canGoBack
                    onClicked: Router.goBack(pageFlickable.contentY)
                }
            }

            Rectangle {
                width: 28
                height: 28
                radius: 14
                color: Router.canGoForward ? "#33000000" : "transparent"
                opacity: Router.canGoForward ? 1.0 : 0.35

                SvgIcon {
                    anchors.centerIn: parent
                    width: 12
                    height: 12
                    iconWidth: 11
                    iconHeight: 7
                    rotation: -90
                    source: "qrc:/icons/chevron.svg"
                    iconColor: "#ffffff"
                }

                MouseArea {
                    anchors.fill: parent
                    enabled: Router.canGoForward
                    onClicked: Router.goForward(pageFlickable.contentY)
                }
            }
        }
        }

        Item {
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.rightMargin: root.topRightWindowInset
            height: root.isLinuxCsdChrome ? 36 : 16
            z: Theme.zWebChrome - 1

            DragHandler {
                target: null
                onActiveChanged: if (active) root.startSystemMove()
            }

            TapHandler {
                enabled: root.isLinuxCsdChrome
                onDoubleTapped: {
                    if (root.visibility === Window.Maximized) root.showNormal()
                    else root.showMaximized()
                }
            }
        }

        // Linux CSD top-right window controls (shown on stacking DEs; hidden on tiling WMs & macOS/Windows)
        Row {
            id: linuxWindowControls
            visible: root.isLinuxCsdChrome && root.visibility !== Window.FullScreen
            anchors.top: parent.top
            anchors.right: parent.right
            anchors.topMargin: 8
            anchors.rightMargin: 10
            spacing: 6
            z: Theme.zWebChrome + 20

            readonly property color iconColor: (root.effectiveDarkAmbient || Theme.isDark) ? "#e6ffffff" : "#d9141417"
            readonly property color hoverBg: (root.effectiveDarkAmbient || Theme.isDark) ? "#26ffffff" : "#1a000000"

            Rectangle {
                width: 28
                height: 28
                radius: 14
                color: minArea.containsMouse ? linuxWindowControls.hoverBg : "transparent"

                Rectangle {
                    anchors.centerIn: parent
                    width: 10
                    height: 1.5
                    radius: 1
                    color: linuxWindowControls.iconColor
                }

                MouseArea {
                    id: minArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.showMinimized()
                }
            }

            Rectangle {
                width: 28
                height: 28
                radius: 14
                color: maxArea.containsMouse ? linuxWindowControls.hoverBg : "transparent"

                Rectangle {
                    anchors.centerIn: parent
                    width: 9
                    height: 9
                    radius: 1.5
                    color: "transparent"
                    border.width: 1.5
                    border.color: linuxWindowControls.iconColor
                }

                MouseArea {
                    id: maxArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: {
                        if (root.visibility === Window.Maximized) root.showNormal()
                        else root.showMaximized()
                    }
                }
            }

            Rectangle {
                width: 28
                height: 28
                radius: 14
                color: closeArea.containsMouse ? "#e8fa233b" : "transparent"

                Item {
                    anchors.centerIn: parent
                    width: 10
                    height: 10
                    Rectangle {
                        anchors.centerIn: parent
                        width: 11
                        height: 1.5
                        radius: 1
                        rotation: 45
                        color: closeArea.containsMouse ? "#ffffff" : linuxWindowControls.iconColor
                    }
                    Rectangle {
                        anchors.centerIn: parent
                        width: 11
                        height: 1.5
                        radius: 1
                        rotation: -45
                        color: closeArea.containsMouse ? "#ffffff" : linuxWindowControls.iconColor
                    }
                }

                MouseArea {
                    id: closeArea
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.close()
                }
            }
        }

        // Linux CSD edge & corner system resize handles
        Item {
            visible: root.isLinuxCsdChrome && root.visibility === Window.Windowed
            anchors.fill: parent
            z: Theme.zWebChrome + 25
            readonly property int edgeSize: 5
            readonly property int cornerSize: 10

            MouseArea { anchors.top: parent.top; anchors.left: parent.left; anchors.right: parent.right; anchors.leftMargin: parent.cornerSize; anchors.rightMargin: parent.cornerSize; height: parent.edgeSize; cursorShape: Qt.SizeVerCursor; onPressed: root.startSystemResize(Qt.TopEdge) }
            MouseArea { anchors.bottom: parent.bottom; anchors.left: parent.left; anchors.right: parent.right; anchors.leftMargin: parent.cornerSize; anchors.rightMargin: parent.cornerSize; height: parent.edgeSize; cursorShape: Qt.SizeVerCursor; onPressed: root.startSystemResize(Qt.BottomEdge) }
            MouseArea { anchors.left: parent.left; anchors.top: parent.top; anchors.bottom: parent.bottom; anchors.topMargin: parent.cornerSize; anchors.bottomMargin: parent.cornerSize; width: parent.edgeSize; cursorShape: Qt.SizeHorCursor; onPressed: root.startSystemResize(Qt.LeftEdge) }
            MouseArea { anchors.right: parent.right; anchors.top: parent.top; anchors.bottom: parent.bottom; anchors.topMargin: parent.cornerSize; anchors.bottomMargin: parent.cornerSize; width: parent.edgeSize; cursorShape: Qt.SizeHorCursor; onPressed: root.startSystemResize(Qt.RightEdge) }
            MouseArea { anchors.top: parent.top; anchors.left: parent.left; width: parent.cornerSize; height: parent.cornerSize; cursorShape: Qt.SizeFDiagCursor; onPressed: root.startSystemResize(Qt.TopEdge | Qt.LeftEdge) }
            MouseArea { anchors.top: parent.top; anchors.right: parent.right; width: parent.cornerSize; height: parent.cornerSize; cursorShape: Qt.SizeBDiagCursor; onPressed: root.startSystemResize(Qt.TopEdge | Qt.RightEdge) }
            MouseArea { anchors.bottom: parent.bottom; anchors.left: parent.left; width: parent.cornerSize; height: parent.cornerSize; cursorShape: Qt.SizeBDiagCursor; onPressed: root.startSystemResize(Qt.BottomEdge | Qt.LeftEdge) }
            MouseArea { anchors.bottom: parent.bottom; anchors.right: parent.right; width: parent.cornerSize; height: parent.cornerSize; cursorShape: Qt.SizeFDiagCursor; onPressed: root.startSystemResize(Qt.BottomEdge | Qt.RightEdge) }
        }

        Rectangle {
            visible: root.isMobileLayout && root.mobileDrawerOpen
            anchors.top: mobileHeader.bottom
            anchors.bottom: parent.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            color: Theme.modalScrimColor
            z: Theme.zContextualMenus

            MouseArea {
                anchors.fill: parent
                onClicked: root.mobileDrawerOpen = false
            }

            NavigationSidebar {
                width: Math.min(280, parent.width * 0.82)
                anchors.top: parent.top
                anchors.bottom: parent.bottom
                anchors.left: parent.left
                mobileDrawerMode: true
                isAuthenticated: authBridge.is_authenticated
                userDisplayName: authBridge.user_display_name
                userAvatarUrl: authBridge.user_avatar_url
                storefront: authBridge.storefront
                pinsList: root.parsedPins
                playlistsList: root.parsedPlaylists
                activeDownloads: root.parsedOfflineStats.active_downloads || []
                currentScrollY: pageFlickable.contentY
                onItemActivated: root.mobileDrawerOpen = false
                onSearchEdited: (term) => {
                    suggestionTimer.pendingTerm = term
                    suggestionTimer.restart()
                }
                onSignInRequested: {
                    root.mobileDrawerOpen = false
                    authModal.open()
                }
                onSignOutRequested: {
                    root.mobileDrawerOpen = false
                    authBridge.sign_out()
                }
                onSettingsRequested: {
                    root.mobileDrawerOpen = false
                    settingsModal.open("")
                }
                onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
            }
        }

        SearchBarOverlay {
            id: searchBarOverlay
            visible: !root.fullscreenCoversMain
                     && root.activeSeeAllShelf === null
                     && root.pageModel.error_message.length === 0
                     && root.pageModel.route_kind === "search"
                     && root.searchPage !== null
                     && scrollViewportContainer.swipeOffset <= 0.5
            anchors.top: root.isMobileLayout ? mobileHeader.bottom : parent.top
            anchors.topMargin: root.isMobileLayout && (Router.canGoBack || Router.canGoForward) ? 62 : 14
            anchors.left: root.isMobileLayout ? parent.left : sidebar.right
            anchors.right: parent.right
            anchors.rightMargin: root.dockedRightInset
            z: Theme.zPlayerBar
            gutter: Theme.bodyGutterFor(root.width)
            backdropSource: scrollViewportContainer
            searchPage: root.searchPage
            isAuthenticated: authBridge.is_authenticated
            loading: root.pageModel.loading
            suggestions: root.searchPage ? root.searchPage.suggestions : []
            scrollY: root.pageFlickable ? root.pageFlickable.contentY : 0
            onSignInRequested: authModal.open()
        }

        PlayerBar {
            id: playerBar
            visible: !root.fullscreenCoversMain || playerBar.sleepTimerMenuOpen
            fullscreen: root.fullscreenCoversMain
            playerBridge: playerBridge
            lyricsAvailable: lyricsBridge.has_lyrics
            darkAmbient: root.effectiveBgHex.length > 0 && root.effectiveDarkAmbient
            backdropSource: scrollViewportContainer
            anchors.bottom: parent.bottom
            anchors.bottomMargin: root.isMobileLayout ? 8 : 20
            anchors.left: root.isMobileLayout ? parent.left : sidebar.right
            anchors.right: parent.right
            anchors.rightMargin: root.dockedRightInset
            z: root.fullscreenCoversMain && playerBar.sleepTimerMenuOpen ? Theme.zContextualMenus + 1 : Theme.zPlayerBar
            onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy, true)
            onExpandRequested: if (playerBridge.has_track) fullscreenPlayer.open(playerBridge.queue_open ? "queue" : Theme.fullscreenRightPaneMode)
            onArtistClicked: (aid, aname) => root.navigateToArtist(aid, aname)
            onAlbumClicked: (albid, albname) => root.navigateToAlbum(albid, albname, playerBridge.track_id, playerBridge.track_kind)
            onFavoriteRequested: {
                if (!authBridge.is_authenticated) {
                    authModal.open()
                } else if (playerBridge.track_id) {
                    const nextFav = !playerBridge.track_is_favorited
                    playerBridge.set_track_favorited(nextFav)
                    pageModel.set_track_item_favorited(playerBridge.track_id, nextFav)
                    authBridge.toggle_favorite(playerBridge.track_kind || "songs", playerBridge.track_id, nextFav)
                }
            }
        }

        UpNextDrawer {
            id: upNextDrawer
            readonly property bool isOpen: playerBridge.queue_open
            opacity: isOpen ? 1.0 : 0.0
            visible: opacity > 0.01 && !root.fullscreenCoversMain
            enabled: isOpen
            transform: Translate {
                x: upNextDrawer.isOpen ? 0 : 40
                Behavior on x {
                    enabled: !Theme.reducedMotion
                    NumberAnimation {
                        duration: Theme.animSideSheetMs
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Theme.bezierEmphasized
                    }
                }
            }
            Behavior on opacity {
                NumberAnimation {
                    duration: Theme.reducedMotion ? 0 : Theme.animFadeMs
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Theme.bezierStandardDecelerate
                }
            }
            docked: root.dockedSidePanel
            topWindowInset: root.topWindowControlsHeight
            playerBridge: playerBridge
            backdropSource: scrollViewportContainer
            ambientBgColor: root.effectiveBgHex
            ambientIsDark: root.effectiveDarkAmbient
            width: root.dockedSidePanel ? root.rightPanelWidth : Math.min(340, parent.width - 24)
            anchors.right: parent.right
            anchors.rightMargin: root.dockedSidePanel ? 0 : (root.isMobileLayout ? 12 : 24)
            anchors.top: parent.top
            anchors.topMargin: root.dockedSidePanel ? 0 : (root.isMobileLayout ? 60 : 20)
            anchors.bottom: root.dockedSidePanel ? parent.bottom : playerBar.top
            anchors.bottomMargin: root.dockedSidePanel ? 0 : 12
            z: root.dockedSidePanel ? Theme.zWebChrome : Theme.zWebChrome + 1
            onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
        }

        NavigationSidebar {
            id: sidebar
            visible: !root.isMobileLayout && !root.fullscreenCoversMain
            width: root.sidebarWidth
            anchors.top: parent.top
            anchors.bottom: parent.bottom
            anchors.left: parent.left
            z: Theme.zWebChrome
            currentScrollY: pageFlickable.contentY
            isAuthenticated: authBridge.is_authenticated
            userDisplayName: authBridge.user_display_name
            userAvatarUrl: authBridge.user_avatar_url
            storefront: authBridge.storefront
            pinsList: root.parsedPins
            playlistsList: root.parsedPlaylists
            activeDownloads: root.parsedOfflineStats.active_downloads || []
            ambientBgColor: root.effectiveBgHex
            ambientIsDark: root.effectiveDarkAmbient
            canGoBack: Router.canGoBack
            canGoForward: Router.canGoForward
            hasLeftTrafficLights: root.isMacChrome
            backdropSource: scrollViewportContainer
            onGoBackRequested: Router.goBack(pageFlickable.contentY)
            onGoForwardRequested: Router.goForward(pageFlickable.contentY)
            onSearchEdited: (term) => {
                suggestionTimer.pendingTerm = term
                suggestionTimer.restart()
            }
            onSignInRequested: authModal.open()
            onSignOutRequested: authBridge.sign_out()
            onOpenMyProfileRequested: Router.navigate("/profile/me", pageFlickable.contentY)
            onSettingsRequested: settingsModal.open("")
            onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy)
        }

        LyricsDrawer {
            id: lyricsDrawer
            readonly property bool isOpen: playerBridge.lyrics_open
            opacity: isOpen ? 1.0 : 0.0
            visible: opacity > 0.01 && !root.fullscreenCoversMain
            enabled: isOpen
            transform: Translate {
                x: lyricsDrawer.isOpen ? 0 : 40
                Behavior on x {
                    enabled: !Theme.reducedMotion
                    NumberAnimation {
                        duration: Theme.animSideSheetMs
                        easing.type: Easing.BezierSpline
                        easing.bezierCurve: Theme.bezierEmphasized
                    }
                }
            }
            Behavior on opacity {
                NumberAnimation {
                    duration: Theme.reducedMotion ? 0 : Theme.animFadeMs
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Theme.bezierStandardDecelerate
                }
            }
            docked: root.dockedSidePanel
            playerBridge: playerBridge
            lyricsBridge: lyricsBridge
            backdropSource: scrollViewportContainer
            ambientBgColor: root.effectiveBgHex
            ambientIsDark: root.effectiveDarkAmbient
            width: root.dockedSidePanel ? root.rightPanelWidth : Math.min(390, parent.width - 24)
            anchors.right: parent.right
            anchors.rightMargin: root.dockedSidePanel ? 0 : (root.isMobileLayout ? 12 : 24)
            anchors.top: parent.top
            anchors.topMargin: root.dockedSidePanel ? 0 : (root.isMobileLayout ? 60 : 20)
            anchors.bottom: root.dockedSidePanel ? parent.bottom : playerBar.top
            anchors.bottomMargin: root.dockedSidePanel ? 0 : 12
            z: root.dockedSidePanel ? Theme.zWebChrome : Theme.zWebChrome + 1
            onCloseRequested: playerBridge.lyrics_open = false
        }

        Component {
            id: miniPlayerWindowComponent
            MiniPlayerWindow {
                id: miniPlayerInstance
                visible: false
                isAuthenticated: authBridge.is_authenticated
                userPlaylists: root.parsedPlaylists
                pinsList: root.parsedPins
                downloadedIds: root.parsedOfflineStats.downloaded_ids || []
                downloadingIds: root.parsedOfflineStats.downloading_ids || []
                onVisibleChanged: {
                    root.syncMacMenuState()
                    if (!visible && root.miniPlayerWindow === miniPlayerInstance) {
                        Qt.callLater(root.closeMiniPlayer)
                    }
                }
                onContextActionTriggered: (actionId, item, extra) => handleContextAction(actionId, item, extra)
                onRestoreMainRequested: {
                    if (root.visibility === Window.Minimized) root.showNormal()
                    else if (!root.visible) root.show()
                    root.raise()
                    root.requestActivate()
                }
            }
        }

        Shortcut {
            sequence: "Ctrl+Shift+M"
            onActivated: root.toggleMiniPlayer()
        }

        FullscreenPlayer {
            id: fullscreenPlayer
            backdropCaptureActive: root.fullscreenCoversMain && (contextMenu.visible || castPickerModal.visible || settingsModal.visible)
            playerBridge: playerBridge
            lyricsBridge: lyricsBridge
            onRightPaneModeChanged: {
                if (root._windowStateReady && !root._isOverlayLaunch) Theme.fullscreenRightPaneMode = rightPaneMode
            }
            onMiniPlayerRequested: root.openMiniPlayer()
            onOpenAudioSettingsRequested: settingsModal.open("audio")
            onCastRequested: castPickerModal.open()
            onFavoriteRequested: {
                if (!authBridge.is_authenticated) {
                    authModal.open()
                } else if (playerBridge.track_id) {
                    const nextFav = !playerBridge.track_is_favorited
                    playerBridge.set_track_favorited(nextFav)
                    pageModel.set_track_item_favorited(playerBridge.track_id, nextFav)
                    authBridge.toggle_favorite(playerBridge.track_kind || "songs", playerBridge.track_id, nextFav)
                }
            }
            onContextMenuRequested: (payload, gx, gy) => contextMenu.openAt(payload, gx, gy, true)
            onArtistClicked: (aid, aname) => root.navigateToArtist(aid, aname)
            onAlbumClicked: (albid, albname) => root.navigateToAlbum(albid, albname, playerBridge.track_id, playerBridge.track_kind)
        }

        Component {
            id: castTvViewComponent
            CastTvView {}
        }

        Component {
            id: castLocalWindowComponent
            CastLocalWindow {}
        }

        Component {
            id: videoPlayerComponent
            VideoPlayer {}
        }

        Binding {
            target: Theme
            property: "fullScreenModalOpen"
            value: fullscreenPlayer.isOpen || authModal.isOpen || localeModal.isOpen || settingsModal.isOpen || root.artistBioOpen || root.socialEditorOpen
        }

        ContextMenu {
            id: contextMenu
            backdropSource: root.fullscreenCoversMain ? fullscreenPlayer : scrollViewportContainer
            isAuthenticated: authBridge.is_authenticated
            userPlaylists: root.parsedPlaylists
            pinsList: root.parsedPins
            downloadedIds: root.parsedOfflineStats.downloaded_ids || []
            downloadingIds: root.parsedOfflineStats.downloading_ids || []
            onActionTriggered: (actionId, item, extra) => handleContextAction(actionId, item, extra)
        }

        AuthOAuthModal {
            id: authModal
            busy: authBridge.auth_busy
            errorText: authBridge.auth_error
            currentStorefront: authBridge.storefront
            wvdLoaded: playerBridge.drm_cdm_loaded
            wvdInfo: playerBridge.drm_device_info
            onOauthRequested: authBridge.launch_oauth_sign_in()
            onManualImportRequested: (tok, sf) => authBridge.import_user_token(tok, sf)
            onImportWvdRequested: (p) => playerBridge.import_wvd_path(p)
            onClearWvdRequested: playerBridge.clear_wvd()
        }

        SettingsModal {
            id: settingsModal
            onNotificationSettingsChanged: (artistsAndShows, friends) => authBridge.update_notification_settings(artistsAndShows, friends)
            backdropSource: root.fullscreenCoversMain ? fullscreenPlayer : scrollViewportContainer
            currentStorefront: authBridge.storefront
            currentLanguage: authBridge.language
            isAuthenticated: authBridge.is_authenticated
            userDisplayName: authBridge.user_display_name
            drmLoaded: playerBridge.drm_cdm_loaded
            audioQuality: playerBridge.audio_quality
            castFfmpegAvailable: playerBridge.cast_ffmpeg_available
            singAvailable: playerBridge.sing_available
            singDownloading: playerBridge.sing_downloading
            singDownloadProgress: playerBridge.sing_download_progress
            singStatus: playerBridge.sing_status
            singBackend: playerBridge.sing_backend
            singModel: playerBridge.sing_model
            discordRpcStatus: playerBridge.discord_rpc_status
            lastfmStatus: playerBridge.lastfm_status
            wrapperStatus: playerBridge.wrapper_status
            lastfmPendingToken: playerBridge.lastfm_pending_token
            currentTrackTitle: playerBridge.track_title
            currentTrackArtist: playerBridge.track_artist
            currentTrackAlbum: playerBridge.track_album
            currentTrackArtwork: playerBridge.track_artwork_url
            onIntegrationsChanged: playerBridge.update_integrations_config(Theme.integrationsConfigJson())
            onStartLastfmAuthRequested: (k, s) => playerBridge.start_lastfm_auth(k, s)
            onCompleteLastfmAuthRequested: (k, s, tok) => playerBridge.complete_lastfm_auth(k, s, tok)
            onDisconnectLastfmRequested: {
                Theme.lastfmSessionKey = ""
                Theme.lastfmUsername = ""
                playerBridge.disconnect_lastfm()
                playerBridge.update_integrations_config(Theme.integrationsConfigJson())
            }
            onOpenLocaleRequested: localeModal.open()
            onOpenAccountRequested: authModal.open()
            offlineStats: root.parsedOfflineStats
            offlineStatusMessage: playerBridge.offline_status_message
            onIsOpenChanged: if (isOpen) playerBridge.refresh_offline_stats()
            onClearLyricsCacheRequested: lyricsBridge.clear_lyrics_cache()
            onClearCacheRequested: bridge.clear_cache()
            onSongCacheSettingsChanged: function(en, mb) {
                Theme.songCacheEnabled = en
                Theme.songCacheMaxMb = mb
                playerBridge.set_song_cache_settings(en, mb)
            }
            onClearSongCacheRequested: playerBridge.clear_song_cache()
            onClearAllOfflineDownloadsRequested: playerBridge.clear_all_offline_downloads()
            onVerifyOfflineLeaseRequested: playerBridge.verify_offline_lease()
            onAudioQualitySelected: function(q) {
                Theme.audioQuality = q
                playerBridge.select_audio_quality(q)
            }
            onEnableSingRequested: {
                Theme.singFeatureEnabled = true
                playerBridge.enable_sing_on_the_fly()
            }
            onDisableSingRequested: function(del) {
                Theme.singFeatureEnabled = false
                playerBridge.disable_sing_on_the_fly(del)
            }
            onSingBackendSelected: function(b) {
                Theme.singBackend = b
                playerBridge.select_sing_backend(b)
            }
            onSingModelSelected: function(m) {
                Theme.singModel = m
                playerBridge.select_sing_model(m)
            }
        }

        CastPickerModal {
            id: castPickerModal
            playerBridge: playerBridge
            backdropSource: root.fullscreenCoversMain ? fullscreenPlayer : scrollViewportContainer
            localCastActive: root.localCastActive
            onToggleLocalCastRequested: root.localCastActive = !root.localCastActive
        }

        LocaleSwitcherModal {
            id: localeModal
            currentStorefront: authBridge.storefront
            currentLanguage: authBridge.language
            onLocaleSelected: (sf, lang) => {
                Theme.authStorefront = sf
                authBridge.set_locale(sf, lang)
                if (lang && lang.length > 0 && Theme.appLanguage !== lang) {
                    Theme.appLanguage = lang
                } else {
                    pageModel.load_route(Router.currentPath)
                }
            }
        }

        Rectangle {
            visible: root.socialEditorOpen
            anchors.fill: parent
            color: Theme.modalScrimColor
            z: Theme.zModal

            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.AllButtons
                hoverEnabled: true
                onClicked: if (!authBridge.social_busy) root.socialEditorOpen = false
            }
            WheelHandler {
                acceptedDevices: PointerDevice.AllDevices
                onWheel: (wheel) => { wheel.accepted = true }
            }

            Rectangle {
                anchors.centerIn: parent
                width: Math.min(500, parent.width - 48)
                height: Math.min(parent.height - 96, socialEditCol.implicitHeight + 48)
                radius: 16
                color: Theme.isDark ? "#f21e1e20" : "#f7ffffff"
                border.width: 1
                border.color: Theme.glassMaterialInnerStroke

                MouseArea {
                    anchors.fill: parent
                    acceptedButtons: Qt.AllButtons
                    hoverEnabled: true
                }

                ColumnLayout {
                    id: socialEditCol
                    anchors.fill: parent
                    anchors.margins: 24
                    spacing: 14

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12

                        Text {
                            Layout.fillWidth: true
                            text: Strings.t("ASE.Web.Platform.Shared.AccountMenu.ProfileSettings")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.title2Size
                            font.weight: Font.Bold
                            color: Theme.systemPrimary
                        }

                        Rectangle {
                            width: 28
                            height: 28
                            radius: 14
                            color: socialEditCloseMouse.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary

                            SvgIcon {
                                anchors.centerIn: parent
                                width: 11
                                height: 11
                                iconWidth: 11
                                iconHeight: 11
                                source: "qrc:/icons/close.svg"
                                iconColor: Theme.systemPrimary
                            }

                            MouseArea {
                                id: socialEditCloseMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: if (!authBridge.social_busy) root.socialEditorOpen = false
                            }
                        }
                    }

                    Text {
                        Layout.fillWidth: true
                        text: Strings.t("FUSE.Social.Profile.Intro.Description")
                        wrapMode: Text.WordWrap
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.subheadSize
                        color: Theme.systemSecondary
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 6

                        Text {
                            text: "Display Name"
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.subheadSize
                            font.weight: Font.DemiBold
                            color: Theme.systemSecondary
                        }

                        Basic.TextField {
                            id: socialNameField
                            Layout.fillWidth: true
                            text: root.socialEditName
                            onTextEdited: root.socialEditName = text
                            placeholderText: "Your name"
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            color: Theme.systemPrimary
                            background: Rectangle {
                                radius: 8
                                color: Theme.systemQuinary
                                border.width: 1
                                border.color: socialNameField.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                            }
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 6

                        Text {
                            text: "Username"
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.subheadSize
                            font.weight: Font.DemiBold
                            color: Theme.systemSecondary
                        }

                        Basic.TextField {
                            id: socialHandleField
                            Layout.fillWidth: true
                            text: root.socialEditHandle
                            onTextEdited: root.socialEditHandle = text
                            placeholderText: "username"
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            color: Theme.systemPrimary
                            background: Rectangle {
                                radius: 8
                                color: Theme.systemQuinary
                                border.width: 1
                                border.color: socialHandleField.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                            }
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 6

                        Text {
                            text: Strings.t("FUSE.Social.DT.Profile.ShareWith.Header")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.subheadSize
                            font.weight: Font.DemiBold
                            color: Theme.systemSecondary
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 8

                            Rectangle {
                                Layout.fillWidth: true
                                height: 34
                                radius: 8
                                color: !root.socialEditPrivate ? Theme.accentColor : Theme.systemQuinary

                                Text {
                                    anchors.centerIn: parent
                                    text: Strings.t("FUSE.Social.Profile.ShareWith.Everyone.Header")
                                    font.family: Typography.fontFamily
                                    font.pixelSize: Typography.bodySize
                                    font.weight: Font.DemiBold
                                    color: !root.socialEditPrivate ? "#ffffff" : Theme.systemPrimary
                                }

                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: root.socialEditPrivate = false
                                }
                            }

                            Rectangle {
                                Layout.fillWidth: true
                                height: 34
                                radius: 8
                                color: root.socialEditPrivate ? Theme.accentColor : Theme.systemQuinary

                                Text {
                                    anchors.centerIn: parent
                                    text: "People You Approve"
                                    font.family: Typography.fontFamily
                                    font.pixelSize: Typography.bodySize
                                    font.weight: Font.DemiBold
                                    color: root.socialEditPrivate ? "#ffffff" : Theme.systemPrimary
                                }

                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: root.socialEditPrivate = true
                                }
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Text {
                            Layout.fillWidth: true
                            text: "Show Listening To on Profile"
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            color: Theme.systemPrimary
                        }

                        Switch {
                            checked: !root.socialEditHideListening
                            onToggled: root.socialEditHideListening = !checked
                        }
                    }

                    ColumnLayout {
                        visible: root.socialEditPlaylists.length > 0
                        Layout.fillWidth: true
                        spacing: 6

                        Text {
                            text: Strings.t("FUSE.Social.DT.Profile.SharePlaylist.Header")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.subheadSize
                            font.weight: Font.DemiBold
                            color: Theme.systemSecondary
                        }

                        Flickable {
                            Layout.fillWidth: true
                            Layout.preferredHeight: Math.min(160, socialPlaylistsCol.implicitHeight)
                            contentHeight: socialPlaylistsCol.implicitHeight
                            clip: true

                            ColumnLayout {
                                id: socialPlaylistsCol
                                width: parent.width
                                spacing: 4

                                Repeater {
                                    model: root.socialEditPlaylists
                                    delegate: Rectangle {
                                        required property var modelData
                                        required property int index
                                        Layout.fillWidth: true
                                        height: 36
                                        radius: 8
                                        color: plRowMouse.containsMouse ? Theme.systemQuinary : "transparent"

                                        RowLayout {
                                            anchors.fill: parent
                                            anchors.leftMargin: 8
                                            anchors.rightMargin: 8
                                            spacing: 8

                                            Rectangle {
                                                width: 18
                                                height: 18
                                                radius: 4
                                                color: modelData.is_public ? Theme.accentColor : "transparent"
                                                border.width: 1.5
                                                border.color: modelData.is_public ? Theme.accentColor : Theme.systemSecondary

                                                SvgIcon {
                                                    visible: !!modelData.is_public
                                                    anchors.centerIn: parent
                                                    width: 12
                                                    height: 12
                                                    iconWidth: 12
                                                    iconHeight: 12
                                                    source: "qrc:/icons/checkmark.svg"
                                                    iconColor: "#ffffff"
                                                }
                                            }

                                            Text {
                                                Layout.fillWidth: true
                                                text: modelData.name || ""
                                                elide: Text.ElideRight
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.bodySize
                                                color: Theme.systemPrimary
                                            }
                                        }

                                        MouseArea {
                                            id: plRowMouse
                                            anchors.fill: parent
                                            hoverEnabled: true
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: {
                                                const copy = root.socialEditPlaylists.slice()
                                                copy[index] = Object.assign({}, copy[index], { is_public: !copy[index].is_public })
                                                root.socialEditPlaylists = copy
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    Text {
                        visible: authBridge.social_status_message.length > 0
                        Layout.fillWidth: true
                        text: authBridge.social_status_message
                        wrapMode: Text.WordWrap
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.subheadSize
                        color: authBridge.social_status_message === "Profile updated" ? Theme.accentColor : Theme.destructiveColor
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Item { Layout.fillWidth: true }

                        Rectangle {
                            width: 92
                            height: 34
                            radius: 17
                            color: socialCancelMouse.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary

                            Text {
                                anchors.centerIn: parent
                                text: Strings.t("ASE.Web.Music.Cancel")
                                font.family: Typography.fontFamily
                                font.pixelSize: Typography.bodySize
                                font.weight: Font.Medium
                                color: Theme.systemPrimary
                            }

                            MouseArea {
                                id: socialCancelMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: if (!authBridge.social_busy) root.socialEditorOpen = false
                            }
                        }

                        Rectangle {
                            width: 104
                            height: 34
                            radius: 17
                            opacity: authBridge.social_busy ? 0.6 : 1.0
                            color: Theme.accentColor

                            Text {
                                anchors.centerIn: parent
                                text: authBridge.social_busy ? "Saving..." : "Save"
                                font.family: Typography.fontFamily
                                font.pixelSize: Typography.bodySize
                                font.weight: Font.DemiBold
                                color: "#ffffff"
                            }

                            MouseArea {
                                anchors.fill: parent
                                enabled: !authBridge.social_busy
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    const ids = []
                                    for (let i = 0; i < root.socialEditPlaylists.length; ++i) {
                                        if (root.socialEditPlaylists[i].is_public && root.socialEditPlaylists[i].id) {
                                            ids.push(root.socialEditPlaylists[i].id)
                                        }
                                    }
                                    authBridge.save_social_profile(
                                        root.socialEditName,
                                        root.socialEditHandle,
                                        root.socialEditPrivate,
                                        root.socialEditHideListening,
                                        JSON.stringify(ids)
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }

        Rectangle {
            visible: root.artistBioOpen
            anchors.fill: parent
            color: Theme.modalScrimColor
            z: Theme.zModal

            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.AllButtons
                hoverEnabled: true
                onClicked: root.artistBioOpen = false
            }
            WheelHandler {
                acceptedDevices: PointerDevice.AllDevices
                onWheel: (wheel) => { wheel.accepted = true }
            }

            Rectangle {
                anchors.centerIn: parent
                width: Math.min(540, parent.width - 48)
                height: Math.min(parent.height - 96, bioModalCol.implicitHeight + 48)
                radius: 16
                color: Theme.isDark ? "#f21e1e20" : "#f7ffffff"
                border.width: 1
                border.color: Theme.glassMaterialInnerStroke

                MouseArea {
                    anchors.fill: parent
                    acceptedButtons: Qt.AllButtons
                    hoverEnabled: true
                }

                ColumnLayout {
                    id: bioModalCol
                    anchors.fill: parent
                    anchors.margins: 24
                    spacing: 14

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12

                        ArtworkImage {
                            visible: root.artistBioArtwork.length > 0
                            Layout.preferredWidth: 44
                            Layout.preferredHeight: 44
                            circular: true
                            sourceUrl: root.artistBioArtwork
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2

                            Text {
                                text: Strings.t("FUSE.Bio.About")
                                font.family: Typography.fontFamily
                                font.pixelSize: 11
                                font.weight: Font.DemiBold
                                color: Theme.systemSecondary
                            }

                            Text {
                                Layout.fillWidth: true
                                text: root.artistBioTitle
                                elide: Text.ElideRight
                                font.family: Typography.fontFamily
                                font.pixelSize: Typography.title2Size
                                font.weight: Font.Bold
                                color: Theme.systemPrimary
                            }
                        }

                        Rectangle {
                            width: 28
                            height: 28
                            radius: 14
                            color: bioCloseMouse.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary

                            SvgIcon {
                                anchors.centerIn: parent
                                width: 11
                                height: 11
                                iconWidth: 11
                                iconHeight: 11
                                source: "qrc:/icons/close.svg"
                                iconColor: Theme.systemPrimary
                            }

                            MouseArea {
                                id: bioCloseMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: root.artistBioOpen = false
                            }
                        }
                    }

                    Flickable {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Layout.preferredHeight: Math.min(360, bioText.implicitHeight + 8)
                        contentHeight: bioText.implicitHeight
                        clip: true

                        Text {
                            id: bioText
                            width: parent.width
                            text: root.artistBioNotes
                            wrapMode: Text.WordWrap
                            font.family: Typography.fontFamily
                            font.pixelSize: 14
                            lineHeight: 1.45
                            color: Theme.systemPrimary
                        }
                    }
                }
            }
        }

        Rectangle {
            visible: authBridge.max_pins_reached
            anchors.fill: parent
            color: Theme.modalScrimColor
            z: Theme.zModal

            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.AllButtons
                hoverEnabled: true
                onClicked: authBridge.clear_max_pins_warning()
            }
            WheelHandler {
                acceptedDevices: PointerDevice.AllDevices
                onWheel: (wheel) => { wheel.accepted = true }
            }

            Rectangle {
                anchors.centerIn: parent
                width: 340
                height: maxPinsCol.implicitHeight + 40
                radius: 14
                color: Theme.pageBg
                border.width: 1
                border.color: Theme.glassMaterialInnerStroke

                MouseArea {
                    anchors.fill: parent
                    acceptedButtons: Qt.AllButtons
                    hoverEnabled: true
                }

                ColumnLayout {
                    id: maxPinsCol
                    anchors.fill: parent
                    anchors.margins: 20
                    spacing: 10

                    Text {
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignHCenter
                        text: Strings.t("ASE.Web.Music.Pins.MaxPinsWarning.Header")
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.title3Size
                        font.weight: Font.Bold
                        color: Theme.systemPrimary
                    }

                    Text {
                        Layout.fillWidth: true
                        horizontalAlignment: Text.AlignHCenter
                        wrapMode: Text.WordWrap
                        text: Strings.t("ASE.Web.Music.Pins.MaxPinsWarning.Body")
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemSecondary
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.topMargin: 6
                        Layout.preferredHeight: 34
                        radius: 8
                        color: Theme.systemRed

                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.OK")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            font.weight: Font.DemiBold
                            color: "#ffffff"
                        }

                        MouseArea {
                            anchors.fill: parent
                            onClicked: authBridge.clear_max_pins_warning()
                        }
                    }
                }
            }
        }

    }

    Item {
        visible: root.newPlaylistModalOpen
        anchors.fill: parent
        z: Theme.zModal + 3

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
            onClicked: root.newPlaylistModalOpen = false
        }

        Rectangle {
            anchors.fill: parent
            color: "#66000000"
        }

        Rectangle {
            anchors.centerIn: parent
            width: Math.min(380, parent.width - 48)
            height: newPlCol.implicitHeight + 40
            radius: 14
            color: Theme.isDark ? "#f2242428" : "#f7ffffff"
            border.width: 1
            border.color: Theme.navigationBorderColor

            MouseArea { anchors.fill: parent }

            ColumnLayout {
                id: newPlCol
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.margins: 20
                spacing: 12

                Text {
                    Layout.fillWidth: true
                    text: Strings.t("ASE.Web.Music.ContextualMenu.NewPlaylist")
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.title2Size
                    font.weight: Font.Bold
                    color: Theme.systemPrimary
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 36
                    radius: 8
                    color: Theme.systemQuinary
                    border.width: 1
                    border.color: newPlNameInput.activeFocus ? Theme.systemRed : Theme.navigationBorderColor

                    TextInput {
                        id: newPlNameInput
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        verticalAlignment: TextInput.AlignVCenter
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemPrimary
                        clip: true
                        onAccepted: {
                            if (text.trim().length > 0) {
                                authBridge.create_playlist_with_item(text.trim(), newPlDescInput.text.trim(), root.newPlaylistItem.id || "", root.newPlaylistItem.kind || "songs")
                                text = ""
                                newPlDescInput.text = ""
                                root.newPlaylistModalOpen = false
                            }
                        }
                    }

                    Text {
                        visible: newPlNameInput.text.length === 0
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        text: Strings.t("ASE.Web.Music.Library.PlaylistCreation.TitlePlaceholder")
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemTertiary
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 36
                    radius: 8
                    color: Theme.systemQuinary
                    border.width: 1
                    border.color: newPlDescInput.activeFocus ? Theme.systemRed : Theme.navigationBorderColor

                    TextInput {
                        id: newPlDescInput
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        verticalAlignment: TextInput.AlignVCenter
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemPrimary
                        clip: true
                    }

                    Text {
                        visible: newPlDescInput.text.length === 0
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        text: Strings.t("ASE.Web.Music.Library.PlaylistCreation.DescriptionPlaceholder")
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemTertiary
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Item { Layout.fillWidth: true }

                    Rectangle {
                        width: 84
                        height: 32
                        radius: 8
                        color: Theme.systemQuinary
                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.Cancel")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            color: Theme.systemPrimary
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.newPlaylistModalOpen = false
                        }
                    }

                    Rectangle {
                        width: 84
                        height: 32
                        radius: 8
                        color: newPlNameInput.text.trim().length > 0 ? Theme.systemRed : Theme.systemQuaternary
                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.Library.PlaylistCreation.Create")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            font.weight: Font.DemiBold
                            color: "#ffffff"
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            enabled: newPlNameInput.text.trim().length > 0
                            onClicked: {
                                authBridge.create_playlist_with_item(newPlNameInput.text.trim(), newPlDescInput.text.trim(), root.newPlaylistItem.id || "", root.newPlaylistItem.kind || "songs")
                                newPlNameInput.text = ""
                                newPlDescInput.text = ""
                                root.newPlaylistModalOpen = false
                            }
                        }
                    }
                }
            }
        }
    }

    Item {
        visible: root.editPlaylistModalOpen
        anchors.fill: parent
        z: Theme.zModal + 3

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
            onClicked: root.editPlaylistModalOpen = false
        }

        Rectangle {
            anchors.fill: parent
            color: "#66000000"
        }

        Rectangle {
            anchors.centerIn: parent
            width: Math.min(400, parent.width - 48)
            height: editPlCol.implicitHeight + 40
            radius: 14
            color: Theme.isDark ? "#f2242428" : "#f7ffffff"
            border.width: 1
            border.color: Theme.navigationBorderColor

            MouseArea { anchors.fill: parent }

            ColumnLayout {
                id: editPlCol
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.margins: 20
                spacing: 12

                Text {
                    Layout.fillWidth: true
                    text: Strings.t("ASE.Web.Music.Library.PlaylistEdition.Header")
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.title2Size
                    font.weight: Font.Bold
                    color: Theme.systemPrimary
                }

                Text {
                    Layout.fillWidth: true
                    text: Strings.t("ASE.Web.Music.Library.PlaylistCreation.TitleLabel")
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.caption1Size
                    font.weight: Font.DemiBold
                    color: Theme.systemSecondary
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 36
                    radius: 8
                    color: Theme.systemQuinary
                    border.width: 1
                    border.color: editPlNameInput.activeFocus ? Theme.systemRed : Theme.navigationBorderColor

                    TextInput {
                        id: editPlNameInput
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        verticalAlignment: TextInput.AlignVCenter
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemPrimary
                        clip: true
                        onAccepted: {
                            const newTitle = text.trim()
                            if (newTitle.length > 0 && root.editPlaylistId.length > 0) {
                                const newDesc = editPlDescInput.text.trim()
                                authBridge.update_playlist(root.editPlaylistId, newTitle, newDesc, root.editPlaylistIsPublic)
                                if (pageModel.resource_id === root.editPlaylistId) {
                                    pageModel.apply_playlist_header_update(newTitle, newDesc, root.editPlaylistIsPublic)
                                }
                                root.editPlaylistModalOpen = false
                            }
                        }
                    }

                    Text {
                        visible: editPlNameInput.text.length === 0
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        text: Strings.t("ASE.Web.Music.Library.PlaylistCreation.TitlePlaceholder")
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemTertiary
                    }
                }

                Text {
                    Layout.fillWidth: true
                    text: Strings.t("ASE.Web.Music.Library.PlaylistCreation.DescriptionLabel")
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.caption1Size
                    font.weight: Font.DemiBold
                    color: Theme.systemSecondary
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 68
                    radius: 8
                    color: Theme.systemQuinary
                    border.width: 1
                    border.color: editPlDescInput.activeFocus ? Theme.systemRed : Theme.navigationBorderColor

                    TextEdit {
                        id: editPlDescInput
                        anchors.fill: parent
                        anchors.margins: 10
                        wrapMode: TextEdit.Wrap
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemPrimary
                        clip: true
                    }

                    Text {
                        visible: editPlDescInput.text.length === 0
                        anchors.top: parent.top
                        anchors.left: parent.left
                        anchors.margins: 10
                        text: Strings.t("ASE.Web.Music.Library.PlaylistCreation.DescriptionPlaceholder")
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemTertiary
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10

                    Rectangle {
                        width: 18
                        height: 18
                        radius: 5
                        color: root.editPlaylistIsPublic ? Theme.systemRed : Theme.systemQuinary
                        border.width: 1
                        border.color: root.editPlaylistIsPublic ? Theme.systemRed : Theme.navigationBorderColor

                        SvgIcon {
                            visible: root.editPlaylistIsPublic
                            anchors.centerIn: parent
                            width: 11
                            height: 11
                            iconWidth: 11
                            iconHeight: 11
                            source: "qrc:/icons/checkmark.svg"
                            iconColor: "#ffffff"
                        }

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.editPlaylistIsPublic = !root.editPlaylistIsPublic
                        }
                    }

                    Text {
                        Layout.fillWidth: true
                        text: Strings.t("ASE.Web.Music.Library.PlaylistCreation.MakePublic")
                        wrapMode: Text.WordWrap
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemPrimary

                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.editPlaylistIsPublic = !root.editPlaylistIsPublic
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: 4
                    spacing: 10
                    Item { Layout.fillWidth: true }

                    Rectangle {
                        width: 84
                        height: 32
                        radius: 8
                        color: Theme.systemQuinary
                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.Cancel")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            color: Theme.systemPrimary
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.editPlaylistModalOpen = false
                        }
                    }

                    Rectangle {
                        width: 84
                        height: 32
                        radius: 8
                        color: editPlNameInput.text.trim().length > 0 ? Theme.systemRed : Theme.systemQuaternary
                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.Library.PlaylistEdition.Submit")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            font.weight: Font.DemiBold
                            color: "#ffffff"
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            enabled: editPlNameInput.text.trim().length > 0
                            onClicked: {
                                const newTitle = editPlNameInput.text.trim()
                                const newDesc = editPlDescInput.text.trim()
                                if (newTitle.length > 0 && root.editPlaylistId.length > 0) {
                                    authBridge.update_playlist(root.editPlaylistId, newTitle, newDesc, root.editPlaylistIsPublic)
                                    if (pageModel.resource_id === root.editPlaylistId) {
                                        pageModel.apply_playlist_header_update(newTitle, newDesc, root.editPlaylistIsPublic)
                                    }
                                    root.editPlaylistModalOpen = false
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Item {
        visible: root.newFolderModalOpen
        anchors.fill: parent
        z: Theme.zModal + 3

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
            onClicked: root.newFolderModalOpen = false
        }

        Rectangle {
            anchors.fill: parent
            color: "#66000000"
        }

        Rectangle {
            anchors.centerIn: parent
            width: Math.min(360, parent.width - 48)
            height: newFolderCol.implicitHeight + 40
            radius: 14
            color: Theme.isDark ? "#f2242428" : "#f7ffffff"
            border.width: 1
            border.color: Theme.navigationBorderColor

            MouseArea { anchors.fill: parent }

            ColumnLayout {
                id: newFolderCol
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: parent.top
                anchors.margins: 20
                spacing: 12

                Text {
                    Layout.fillWidth: true
                    text: Strings.t("Amuseic.Playlist.NewFolder")
                    font.family: Typography.fontFamily
                    font.pixelSize: Typography.title2Size
                    font.weight: Font.Bold
                    color: Theme.systemPrimary
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 36
                    radius: 8
                    color: Theme.systemQuinary
                    border.width: 1
                    border.color: newFolderNameInput.activeFocus ? Theme.systemRed : Theme.navigationBorderColor

                    TextInput {
                        id: newFolderNameInput
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        verticalAlignment: TextInput.AlignVCenter
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemPrimary
                        clip: true
                        onAccepted: {
                            const nm = text.trim()
                            if (nm.length > 0) {
                                authBridge.create_playlist_folder(nm)
                                text = ""
                                root.newFolderModalOpen = false
                            }
                        }
                    }

                    Text {
                        visible: newFolderNameInput.text.length === 0
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        text: Strings.t("Amuseic.Playlist.FolderNamePlaceholder")
                        font.family: Typography.fontFamily
                        font.pixelSize: Typography.bodySize
                        color: Theme.systemTertiary
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Item { Layout.fillWidth: true }

                    Rectangle {
                        width: 84
                        height: 32
                        radius: 8
                        color: Theme.systemQuinary
                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.Cancel")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            color: Theme.systemPrimary
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.newFolderModalOpen = false
                        }
                    }

                    Rectangle {
                        width: 84
                        height: 32
                        radius: 8
                        color: newFolderNameInput.text.trim().length > 0 ? Theme.systemRed : Theme.systemQuaternary
                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.Library.PlaylistCreation.Create")
                            font.family: Typography.fontFamily
                            font.pixelSize: Typography.bodySize
                            font.weight: Font.DemiBold
                            color: "#ffffff"
                        }
                        MouseArea {
                            anchors.fill: parent
                            cursorShape: Qt.PointingHandCursor
                            enabled: newFolderNameInput.text.trim().length > 0
                            onClicked: {
                                const nm = newFolderNameInput.text.trim()
                                if (nm.length > 0) {
                                    authBridge.create_playlist_folder(nm)
                                    newFolderNameInput.text = ""
                                    root.newFolderModalOpen = false
                                }
                            }
                        }
                    }
                }
            }
        }
    }


    function handleContextAction(actionId, item, extra) {
        const it = item || ({})
        const id = it.id || ""
        const kind = it.kind || "songs"

        if (actionId === "cast_to_device") {
            castPickerModal.open()
            return
        }
        if (actionId === "sleep_timer") {
            playerBar.openSleepTimerMenu()
            return
        }
        if (actionId === "play_item") {
            playerBridge.play_payload_json(JSON.stringify(it), false)
            return
        }
        if (actionId === "shuffle_item") {
            playerBridge.play_payload_json(JSON.stringify(it), true)
            return
        }
        if (actionId === "create_station" && id) {
            playerBridge.create_station(id, kind)
            return
        }
        if (actionId === "download_offline" && id) {
            playerBridge.download_track_json(JSON.stringify(it))
            return
        }
        if (actionId === "remove_download" && id) {
            playerBridge.remove_offline_download(it.catalog_id || id)
            return
        }
        if (actionId === "download_container" && id) {
            playerBridge.download_container_json(JSON.stringify(it))
            return
        }
        if (actionId === "remove_album_download" && id) {
            playerBridge.remove_album_offline_downloads(id)
            return
        }
        if (actionId === "downloading_offline_noop") {
            return
        }
        if (actionId === "view_credits" && id) {
            Router.navigate("/credits/" + id, pageFlickable.contentY)
            return
        }
        if (actionId === "view_profile") {
            if (it.route_path && it.route_path.length > 0) {
                Router.navigate(it.route_path, pageFlickable.contentY)
            } else if (id) {
                Router.navigate("/profile/" + id, pageFlickable.contentY)
            }
            return
        }
        if (actionId === "follow_profile" && id) {
            if (!authBridge.is_authenticated) { authModal.open(); return }
            authBridge.follow_social_profile(id, true)
            return
        }
        if (actionId === "unfollow_profile" && id) {
            if (!authBridge.is_authenticated) { authModal.open(); return }
            authBridge.follow_social_profile(id, false)
            return
        }
        if (actionId === "remove_follower" && id) {
            if (!authBridge.is_authenticated) { authModal.open(); return }
            authBridge.remove_follower(id)
            return
        }
        if (actionId === "block_profile" && id) {
            if (!authBridge.is_authenticated) { authModal.open(); return }
            authBridge.block_social_profile(id, true)
            return
        }
        if (actionId === "copy_link" || actionId === "share") {
            const url = (it.share_url && it.share_url.length > 0)
                ? it.share_url
                : ("https://music.apple.com/" + authBridge.storefront + (it.route_path || ""))
            clipboardHelper.copyText(url)
            console.log("[amuseic][share] Copied link:", url)
            return
        }
        if (actionId === "copy_embed") {
            const rawUrl = (it.share_url && it.share_url.length > 0)
                ? it.share_url
                : ("https://music.apple.com/" + authBridge.storefront + (it.route_path || ""))
            const embedUrl = rawUrl.replace("https://music.apple.com/", "https://embed.music.apple.com/")
            const embedHeight = (kind === "songs" || kind === "library-songs") ? "175" : "450"
            const iframe = '<iframe allow="autoplay *; encrypted-media *; fullscreen *; clipboard-write" frameborder="0" height="' + embedHeight + '" style="width:100%;max-width:660px;overflow:hidden;border-radius:10px;" sandbox="allow-forms allow-popups allow-same-origin allow-scripts allow-storage-access-by-user-activation allow-top-navigation-by-user-activation" src="' + embedUrl + '"></iframe>'
            clipboardHelper.copyText(iframe)
            console.log("[amuseic][share] Copied embed code:", embedUrl)
            return
        }
        if (actionId === "go_album" && it.album_id) {
            root.highlightedTrackId = it.id || ""
            const albRoute = it.album_id.startsWith("l.")
                ? ("/library/albums/" + it.album_id)
                : ("/album/" + it.album_id)
            Router.navigate(albRoute, pageFlickable.contentY)
            return
        }
        if (actionId === "go_artist" && it.artist_id) {
            const artRoute = it.artist_id.startsWith("r.")
                ? ("/library/artist/" + it.artist_id)
                : ("/artist/" + it.artist_id)
            Router.navigate(artRoute, pageFlickable.contentY)
            return
        }
        if (actionId === "play_next") {
            playerBridge.play_next_json(JSON.stringify(it))
            console.log("[amuseic][queue] Queued to Play Next:", id)
            return
        }
        if (actionId === "play_later") {
            playerBridge.play_later_json(JSON.stringify(it))
            console.log("[amuseic][queue] Queued to Play Last:", id)
            return
        }

        if (!authBridge.is_authenticated) {
            authModal.open()
            return
        }

        if (actionId === "add_library" && id) {
            if (id === pageModel.resource_id) pageModel.set_header_in_library(true)
            authBridge.add_to_library(kind, id)
        }
        else if (actionId === "delete_library" && id) {
            if (id === pageModel.resource_id) pageModel.set_header_in_library(false)
            authBridge.delete_from_library(kind, id)
        }
        else if (actionId === "favorite" && id) {
            if (id === pageModel.resource_id) pageModel.set_header_favorited(true)
            if (id === playerBridge.track_id) playerBridge.set_track_favorited(true)
            pageModel.set_track_item_favorited(id, true)
            authBridge.toggle_favorite(kind, id, true)
        }
        else if (actionId === "unfavorite" && id) {
            if (id === pageModel.resource_id) pageModel.set_header_favorited(false)
            if (id === playerBridge.track_id) playerBridge.set_track_favorited(false)
            pageModel.set_track_item_favorited(id, false)
            authBridge.toggle_favorite(kind, id, false)
        }
        else if (actionId === "suggest_less" && id) authBridge.suggest_less(kind, id)
        else if (actionId === "undo_suggest_less" && id) authBridge.undo_suggest_less(kind, id)
        else if (actionId === "pin" && id) authBridge.pin_item(id)
        else if (actionId === "unpin" && id) authBridge.unpin_item(id)
        else if (actionId === "move_pin_top" && id) authBridge.move_pin(id, "top")
        else if (actionId === "pin_action_play" && id) authBridge.update_pin_action(id, "play")
        else if (actionId === "pin_action_shuffle" && id) authBridge.update_pin_action(id, "shuffle")
        else if (actionId === "move_to_folder" && id && extra && extra.id) authBridge.move_playlist_to_folder(id, extra.id)
        else if (actionId === "new_playlist") {
            root.newPlaylistItem = it
            root.newPlaylistModalOpen = true
        }
        else if (actionId === "edit_playlist" && id) {
            root.openEditPlaylistModal(it)
        }
        else if ((actionId === "move_track_up" || actionId === "move_track_down") && it.playlist_id && typeof it.track_index === "number") {
            const fromIdx = it.track_index
            const toIdx = actionId === "move_track_up" ? fromIdx - 1 : fromIdx + 1
            if (toIdx >= 0 && pageModel.resource_id === it.playlist_id) {
                const list = safeJsonArray(pageModel.tracks_json).slice()
                if (fromIdx >= 0 && fromIdx < list.length && toIdx < list.length) {
                    const moved = list.splice(fromIdx, 1)[0]
                    list.splice(toIdx, 0, moved)
                    pageModel.apply_playlist_tracks_json(JSON.stringify(list))
                }
            }
            authBridge.reorder_playlist_tracks(it.playlist_id, fromIdx, toIdx)
        }
        else if (actionId === "remove_from_playlist" && id && it.playlist_id) {
            if (pageModel.resource_id === it.playlist_id) {
                const list = safeJsonArray(pageModel.tracks_json).filter(t => (t.id || "") !== id)
                pageModel.apply_playlist_tracks_json(JSON.stringify(list))
            }
            authBridge.remove_from_playlist(it.playlist_id, id)
        }
        else if (actionId === "remove_from_queue" && typeof it.queue_index === "number" && it.queue_index >= 0) {
            playerBridge.remove_queue_item(it.queue_index)
        }
        else if (actionId === "add_to_playlist" && id && extra && extra.id) {
            authBridge.add_to_playlist(extra.id, id, kind)
        }
    }

    function safeJsonArray(str) {
        if (!str || str.length === 0) return []
        try {
            const parsed = JSON.parse(str)
            return Array.isArray(parsed) ? parsed : []
        } catch (e) {
            return []
        }
    }

    function routeTitleFor(path) {
        if (path === "/home") return Strings.t("ASE.Web.Music.Home.Pageheader")
        if (path === "/new") return Strings.t("ASE.Web.Music.New.Pageheader")
        if (path === "/radio") return Strings.t("ASE.Web.Music.Radio.Pageheader")
        if (path.startsWith("/search")) return Strings.t("ASE.Web.Music.Search.Pageheader")
        if (path === "/library/recently-added") return Strings.t("ASE.Web.Music.SideBar.RecentlyAdded")
        if (path.startsWith("/library/artist")) return Strings.t("ASE.Web.Music.SideBar.Artists")
        if (path.startsWith("/library/albums")) return Strings.t("ASE.Web.Music.SideBar.Album")
        if (path === "/library/songs") return Strings.t("ASE.Web.Music.SideBar.Songs")
        if (path === "/library/music-videos") return Strings.t("ASE.Web.Music.SideBar.MusicVideos")
        if (path.startsWith("/library/made-for-you")) return Strings.t("ASE.Web.Music.MadeForYou")
        if (path.startsWith("/library/all-playlists")) return Strings.t("ASE.Web.Music.AllPlaylists.Pageheader")
        if (path.startsWith("/library-mix/favorite-songs")) return Strings.t("Amuseic.Routes.FavoriteSongs")
        if (path.startsWith("/charts") || path.startsWith("/top-charts")) return Strings.t("FUSE.TopCharts.SectionTitle")
        if (path.startsWith("/concerts")) return Strings.t("Amuseic.Routes.Concerts")
        if (path.startsWith("/profile")) return Strings.t("Amuseic.Routes.Profile")
        if (path.startsWith("/curator")) return Strings.t("ASE.Web.Music.IXDisplayableKind.brand.one")
        if (path.startsWith("/lyrics")) return Strings.t("ASE.Web.Music.MediaComponents.Lyrics.Header")
        if (path.startsWith("/credits")) return Strings.t("Amuseic.Routes.Credits")
        return "AMuseic"
    }
}
