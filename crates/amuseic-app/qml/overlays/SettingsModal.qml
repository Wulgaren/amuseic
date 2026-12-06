import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Basic as Basic
import QtQuick.Layouts
import QtQuick.Effects
import "../singletons"
import "../components"

Item {
    id: root
    anchors.fill: parent
    z: Theme.zModal
    visible: opacity > 0.01
    opacity: isOpen ? 1.0 : 0.0

    property bool isOpen: false
    property Item backdropSource: null
    property string currentStorefront: "us"
    property string currentLanguage: "en-GB"
    property bool isAuthenticated: false
    property string userDisplayName: ""
    property bool drmLoaded: false
    property string audioQuality: "aac"
    property bool castFfmpegAvailable: false
    property bool singAvailable: false
    property bool singDownloading: false
    property real singDownloadProgress: 0.0
    property string singStatus: Strings.t("Amuseic.Settings.Audio.SingDefaultStatus")
    property string singBackend: "onnx_gpu"
    property string singModel: "htdemucs"
    property string discordRpcStatus: "Disabled"
    property string lastfmStatus: "Disabled"
    property string wrapperStatus: "Not configured"
    property string lastfmPendingToken: ""
    property string currentTrackTitle: ""
    property string currentTrackArtist: ""
    property string currentTrackAlbum: ""
    property string currentTrackArtwork: ""
    property string activeSection: "general"
    property string cacheFeedback: ""
    property var offlineStats: ({})
    property string offlineStatusMessage: ""
    property bool singTechnicalExpanded: false
    property bool discordAdvancedExpanded: false
    property bool lyricsPromptsExpanded: false
    property bool showGeminiKey: false
    property bool showOpenRouterKey: false
    property bool showDeepLKey: false
    property string lyricsCacheFeedback: ""

    signal closeRequested()
    signal openLocaleRequested()
    signal notificationSettingsChanged(bool artistsAndShows, bool friends)
    signal openAccountRequested()
    signal integrationsChanged()
    signal startLastfmAuthRequested(string apiKey, string apiSecret)
    signal completeLastfmAuthRequested(string apiKey, string apiSecret, string token)
    signal disconnectLastfmRequested()
    signal audioQualitySelected(string quality)
    signal enableSingRequested()
    signal disableSingRequested(bool deleteCache)
    signal singBackendSelected(string backend)
    signal singModelSelected(string model)
    signal clearLyricsCacheRequested()
    signal clearCacheRequested()
    signal songCacheSettingsChanged(bool enabled, int maxMb)
    signal clearSongCacheRequested()
    signal clearAllOfflineDownloadsRequested()
    signal verifyOfflineLeaseRequested()

    function formatBytes(bytes) {
        const n = Number(bytes) || 0
        if (n < 1024) return n + " B"
        if (n < 1024 * 1024) return (n / 1024).toFixed(1) + " KB"
        if (n < 1024 * 1024 * 1024) return (n / (1024 * 1024)).toFixed(1) + " MB"
        return (n / (1024 * 1024 * 1024)).toFixed(2) + " GB"
    }

    readonly property color sheetBg: Theme.increasedContrast
        ? (Theme.isDark ? "#242428" : "#f5f5f7")
        : (Theme.isDark ? "#e6242428" : "#f2f5f5f7")
    readonly property color railBg: Theme.increasedContrast
        ? (Theme.isDark ? "#1d1d21" : "#ececf0")
        : (Theme.isDark ? "#eb1d1d21" : "#f2ececf0")
    readonly property color groupBg: Theme.isDark ? "#0dffffff" : "#ffffff"
    readonly property color groupBorder: Theme.isDark ? "#16ffffff" : "#12000000"
    readonly property color rowDivider: Theme.isDark ? "#12ffffff" : "#0e000000"

    function open(section) {
        if (section && section.length > 0) activeSection = section
        isOpen = true
    }

    function close() {
        isOpen = false
        closeRequested()
    }

    Behavior on opacity {
        NumberAnimation { duration: Theme.reducedMotion ? 0 : 150; easing.type: Easing.OutQuad }
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.isDark ? "#88000000" : "#44000000"

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.AllButtons
            hoverEnabled: true
            onClicked: root.close()
        }
        WheelHandler {
            acceptedDevices: PointerDevice.AllDevices
            onWheel: (wheel) => { wheel.accepted = true }
        }
    }

    Item {
        id: sheet
        anchors.centerIn: parent
        width: Math.min(680, parent.width - 40)
        height: Math.min(520, parent.height - 64)
        scale: root.isOpen ? 1.0 : 0.97

        Behavior on scale {
            enabled: !Theme.reducedMotion
            SpringAnimation { spring: Theme.springFast; damping: Theme.dampingFast }
        }

        Rectangle {
            id: sheetMask
            anchors.fill: parent
            radius: 12
            visible: false
            layer.enabled: root.visible
        }

        RectShadow {
            radius: 12
            offsetY: 10
            blur: 40
            color: "#66000000"
            hollow: true
        }

        GlassBackdrop {
            anchors.fill: parent
            visible: !Theme.increasedContrast && root.backdropSource !== null
            sourceItem: root.backdropSource
            live: root.visible && !Theme.increasedContrast && root.backdropSource !== null
            blurStrength: 0.95
            saturation: 1.15
            downscale: 2.0
            cornerRadius: 12
            sourceRect: {
                if (!root.backdropSource) return Qt.rect(0, 0, 1, 1)
                const bw = root.backdropSource.width
                const bh = root.backdropSource.height
                if (bw <= 0 || bh <= 0) return Qt.rect(0, 0, 1, 1)
                const srcOffsetY = root.backdropSource.parent ? root.backdropSource.parent.y : 0
                return Qt.rect(
                    Math.max(0, Math.min(bw - 1, sheet.x)),
                    Math.max(0, Math.min(bh - 1, sheet.y - srcOffsetY)),
                    Math.max(1, sheet.width),
                    Math.max(1, sheet.height)
                )
            }
        }

        Item {
            anchors.fill: parent
            layer.enabled: root.visible
            layer.effect: MultiEffect {
                maskEnabled: true
                maskSource: sheetMask
            }

            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.AllButtons
                hoverEnabled: true
            }

            RowLayout {
                anchors.fill: parent
                spacing: 0

                Rectangle {
                    Layout.preferredWidth: sheet.width < 520 ? 144 : 180
                    Layout.fillHeight: true
                    color: root.railBg

                    ColumnLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 10
                        anchors.topMargin: 14
                        anchors.bottomMargin: 12
                        spacing: 2

                        Text {
                            text: Strings.t("ASE.Web.Platform.Shared.AccountMenu.Settings")
                            font.family: Typography.fontFamily
                            font.pixelSize: 13
                            font.weight: Font.DemiBold
                            color: Theme.systemTertiary
                            Layout.leftMargin: 8
                            Layout.bottomMargin: 6
                        }

                        NavTab { label: Strings.t("Amuseic.Settings.Nav.General"); sectionId: "general"; iconSource: "qrc:/icons/settings.svg" }
                        NavTab { label: Strings.t("Amuseic.Settings.Nav.Playback"); sectionId: "audio"; iconSource: "qrc:/icons/play.svg" }
                        NavTab { label: Strings.t("Amuseic.Settings.Nav.Equalizer"); sectionId: "eq"; iconSource: "qrc:/icons/volume.svg" }
                        NavTab { label: Strings.t("ASE.Web.Music.MediaComponents.Lyrics.Header"); sectionId: "lyrics"; iconSource: "qrc:/icons/lyrics.svg" }
                        NavTab { label: Strings.t("Amuseic.Settings.Nav.Appearance"); sectionId: "appearance"; iconSource: "qrc:/icons/app-icon.svg" }
                        NavTab { label: Strings.t("Amuseic.Settings.Nav.Integrations"); sectionId: "integrations"; iconSource: "qrc:/icons/link.svg" }
                        NavTab { label: Strings.t("Amuseic.Settings.Nav.Advanced"); sectionId: "advanced"; iconSource: "qrc:/icons/folder.svg" }

                        Item { Layout.fillHeight: true }

                        Item {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 26

                            Text {
                                anchors.left: parent.left
                                anchors.leftMargin: 8
                                anchors.verticalCenter: parent.verticalCenter
                                text: Strings.t("Amuseic.Settings.ResetToDefaults")
                                font.family: Typography.fontFamily
                                font.pixelSize: 12
                                color: resetMouse.containsMouse ? Theme.systemPrimary : Theme.systemTertiary
                            }

                            MouseArea {
                                id: resetMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: Theme.resetDefaults()
                            }
                        }
                    }

                    Rectangle {
                        anchors.top: parent.top
                        anchors.bottom: parent.bottom
                        anchors.right: parent.right
                        width: 1
                        color: root.rowDivider
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    color: root.sheetBg

                    ColumnLayout {
                        anchors.fill: parent
                        spacing: 0

                        Item {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 46

                            Text {
                                anchors.left: parent.left
                                anchors.leftMargin: 20
                                anchors.verticalCenter: parent.verticalCenter
                                text: {
                                    if (root.activeSection === "audio") return Strings.t("Amuseic.Settings.Nav.Playback")
                                    if (root.activeSection === "eq") return Strings.t("Amuseic.Settings.Nav.Equalizer")
                                    if (root.activeSection === "lyrics") return Strings.t("ASE.Web.Music.MediaComponents.Lyrics.Header")
                                    if (root.activeSection === "appearance") return Strings.t("Amuseic.Settings.Nav.Appearance")
                                    if (root.activeSection === "integrations") return Strings.t("Amuseic.Settings.Nav.Integrations")
                                    if (root.activeSection === "advanced") return Strings.t("Amuseic.Settings.Nav.Advanced")
                                    return Strings.t("Amuseic.Settings.Nav.General")
                                }
                                font.family: Typography.fontFamily
                                font.pixelSize: 15
                                font.weight: Font.DemiBold
                                color: Theme.systemPrimary
                            }

                            Rectangle {
                                anchors.right: parent.right
                                anchors.rightMargin: 14
                                anchors.verticalCenter: parent.verticalCenter
                                width: 24
                                height: 24
                                radius: 12
                                color: closeMouse.containsMouse ? Theme.systemQuaternary : "transparent"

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
                                    id: closeMouse
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: root.close()
                                }
                            }

                            Rectangle {
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.bottom: parent.bottom
                                height: 1
                                color: root.rowDivider
                            }
                        }

                        Flickable {
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            contentWidth: width
                            contentHeight: bodyCol.implicitHeight + 36
                            clip: true

                            ScrollBar.vertical: ScrollBar {
                                id: settingsVScrollBar
                                policy: ScrollBar.AsNeeded
                                hoverEnabled: true
                                topPadding: 8
                                bottomPadding: 12
                                rightPadding: 4
                                leftPadding: 2
                                background: Item {}
                                contentItem: Rectangle {
                                    implicitWidth: (settingsVScrollBar.hovered || settingsVScrollBar.pressed) ? 7 : 5
                                    implicitHeight: 36
                                    radius: width * 0.5
                                    color: Theme.isDark
                                        ? (settingsVScrollBar.pressed ? "#a6ffffff" : (settingsVScrollBar.hovered ? "#7affffff" : "#4dffffff"))
                                        : (settingsVScrollBar.pressed ? "#8c000000" : (settingsVScrollBar.hovered ? "#66000000" : "#38000000"))
                                    opacity: (settingsVScrollBar.active || settingsVScrollBar.hovered || settingsVScrollBar.pressed) ? 1.0 : 0.0
                                    Behavior on opacity { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
                                    Behavior on implicitWidth { NumberAnimation { duration: 120 } }
                                }
                            }

                            ColumnLayout {
                                id: bodyCol
                                x: 20
                                y: 16
                                width: parent.width - 40
                                spacing: 12

                                // 1. GENERAL (Account & Region, Library & History, Window, Keyboard Shortcuts)
                                ColumnLayout {
                                    visible: root.activeSection === "general"
                                    Layout.fillWidth: true
                                    spacing: 10

                                    SectionTitle { text: Strings.t("Amuseic.Settings.General.AccountAndRegion") }

                                    InsetGroup {
                                        ButtonRow {
                                            title: Strings.t("Amuseic.Settings.General.AppleAccountAndDrm")
                                            subtitle: root.isAuthenticated
                                                ? ((root.userDisplayName.length > 0 ? root.userDisplayName : Strings.t("Amuseic.Settings.General.SignedIn")) + (root.drmLoaded ? (" · " + Strings.t("Amuseic.Settings.General.WidevineReady")) : ""))
                                                : Strings.t("Amuseic.Settings.General.NotSignedIn")
                                            buttonText: Strings.t("Amuseic.Settings.General.Manage")
                                            onTriggered: {
                                                root.close()
                                                root.openAccountRequested()
                                            }
                                        }
                                        RowSep {}
                                        ButtonRow {
                                            title: Strings.t("Amuseic.Settings.General.StorefrontAndRegion")
                                            subtitle: root.currentStorefront.toUpperCase() + " · " + root.currentLanguage
                                            buttonText: Strings.t("Amuseic.Settings.General.Change")
                                            onTriggered: {
                                                root.close()
                                                root.openLocaleRequested()
                                            }
                                        }
                                        RowSep {}
                                        PopupSelectRow {
                                            title: Strings.t("Amuseic.Settings.General.Language")
                                            currentValue: Theme.appLanguage
                                            options: Strings.availableLanguages()
                                            onOptionSelected: (val) => Theme.appLanguage = val
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.General.LibraryAndHistory"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.General.UseListeningHistory")
                                            subtitle: Strings.t("Amuseic.Settings.General.UseListeningHistoryDesc")
                                            checked: Theme.useListeningHistory
                                            onToggled: (v) => Theme.useListeningHistory = v
                                        }
                                    }

                                    SectionTitle {
                                        visible: root.isAuthenticated
                                        text: Strings.t("Amuseic.Settings.Notifications.SectionTitle")
                                        topGap: 6
                                    }

                                    InsetGroup {
                                        visible: root.isAuthenticated
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Notifications.ArtistsAndShows")
                                            subtitle: Strings.t("Amuseic.Settings.Notifications.ArtistsAndShowsDesc")
                                            checked: Theme.notifyArtistsAndShows
                                            onToggled: (v) => {
                                                Theme.notifyArtistsAndShows = v
                                                root.notificationSettingsChanged(Theme.notifyArtistsAndShows, Theme.notifyFriends)
                                            }
                                        }
                                        RowSep {}
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Notifications.Friends")
                                            subtitle: Strings.t("Amuseic.Settings.Notifications.FriendsDesc")
                                            checked: Theme.notifyFriends
                                            onToggled: (v) => {
                                                Theme.notifyFriends = v
                                                root.notificationSettingsChanged(Theme.notifyArtistsAndShows, Theme.notifyFriends)
                                            }
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.General.WindowAndAccessibility"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.General.MiniPlayerOnTop")
                                            checked: Theme.miniPlayerOnTop
                                            onToggled: (v) => Theme.miniPlayerOnTop = v
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.General.CastingAndTv"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            enabled: root.castFfmpegAvailable
                                            opacity: root.castFfmpegAvailable ? 1.0 : 0.52
                                            title: Strings.t("Amuseic.Settings.General.CastTvVisuals")
                                            subtitle: Strings.t(root.castFfmpegAvailable
                                                ? "Amuseic.Settings.General.CastTvVisualsDesc"
                                                : "Amuseic.Settings.General.CastTvVisualsRequiresFfmpeg")
                                            checked: root.castFfmpegAvailable && Theme.castTvVisuals
                                            onToggled: (v) => { if (root.castFfmpegAvailable) Theme.castTvVisuals = v }
                                        }
                                        RowSep { visible: root.castFfmpegAvailable && Theme.castTvVisuals }
                                        PopupSelectRow {
                                            visible: root.castFfmpegAvailable && Theme.castTvVisuals
                                            title: Strings.t("Amuseic.Settings.General.CastTvQuality")
                                            subtitle: Strings.t("Amuseic.Settings.General.CastTvQualityDesc")
                                            currentValue: Theme.castTvPreset
                                            options: [
                                                { value: "1080p60", label: Strings.t("Amuseic.Settings.General.CastTvQuality1080p60") },
                                                { value: "1080p30", label: Strings.t("Amuseic.Settings.General.CastTvQuality1080p30") },
                                                { value: "720p60", label: Strings.t("Amuseic.Settings.General.CastTvQuality720p60") },
                                                { value: "720p30", label: Strings.t("Amuseic.Settings.General.CastTvQuality720p30") }
                                            ]
                                            onOptionSelected: (val) => Theme.castTvPreset = val
                                        }
                                        RowSep { visible: root.castFfmpegAvailable && Theme.castTvVisuals }
                                        InlineSliderRow {
                                            visible: root.castFfmpegAvailable && Theme.castTvVisuals
                                            title: Strings.t("Amuseic.Settings.General.CastTvBitrate")
                                            value: Theme.castTvBitrateKbps
                                            from: 2500
                                            to: 16000
                                            stepSize: 500
                                            valueText: Strings.t("Amuseic.Settings.General.CastTvBitrateValue", { mbps: (Theme.castTvBitrateKbps / 1000.0).toFixed(1) })
                                            onMovedValue: (v) => Theme.castTvBitrateKbps = Math.max(2500, Math.min(16000, Math.round(v / 500) * 500))
                                        }
                                        RowSep {}
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.General.CastLocalScreen")
                                            subtitle: Strings.t("Amuseic.Settings.General.CastLocalScreenDesc")
                                            checked: Theme.castLocalScreen
                                            onToggled: (v) => Theme.castLocalScreen = v
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.General.KeyboardShortcuts"); topGap: 6 }

                                    InsetGroup {
                                        ShortcutRow { label: Strings.t("Amuseic.Settings.General.ShortcutPlayPause"); keys: "Space" }
                                        RowSep {}
                                        ShortcutRow { label: Strings.t("Amuseic.Settings.General.ShortcutLyrics"); keys: "L" }
                                        RowSep {}
                                        ShortcutRow { label: Strings.t("Amuseic.Settings.General.ShortcutQueue"); keys: "Q" }
                                        RowSep {}
                                        ShortcutRow { label: Strings.t("Amuseic.Settings.General.ShortcutFullscreen"); keys: "F" }
                                        RowSep {}
                                        ShortcutRow { label: Strings.t("ASE.Web.Platform.Shared.AccountMenu.Settings"); keys: "⌘ ," }
                                    }
                                }

                                // 2. PLAYBACK (Audio Quality, Playback Transitions, Sing Mode)
                                ColumnLayout {
                                    visible: root.activeSection === "audio"
                                    Layout.fillWidth: true
                                    spacing: 10

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Audio.SectionTitle") }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Audio.EnableLossless")
                                            subtitle: Strings.t("Amuseic.Settings.Audio.EnableLosslessDesc")
                                            checked: root.audioQuality === "lossless" || root.audioQuality === "hires_lossless"
                                            onToggled: (v) => root.audioQualitySelected(v ? "lossless" : "aac")
                                        }

                                        RowSep {
                                            visible: root.audioQuality === "lossless" || root.audioQuality === "hires_lossless"
                                        }

                                        PopupSelectRow {
                                            visible: root.audioQuality === "lossless" || root.audioQuality === "hires_lossless"
                                            title: Strings.t("Amuseic.Settings.Audio.StreamingQuality")
                                            currentValue: root.audioQuality
                                            options: [
                                                { value: "lossless", label: Strings.t("Amuseic.Settings.Audio.LosslessLabel") },
                                                { value: "hires_lossless", label: Strings.t("Amuseic.Settings.Audio.HiResLabel") }
                                            ]
                                            onOptionSelected: (val) => root.audioQualitySelected(val)
                                        }

                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Audio.SpatialAudioSection"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Audio.DolbyAtmos")
                                            subtitle: Strings.t("Amuseic.Settings.Audio.DolbyAtmosDesc")
                                            checked: root.audioQuality === "atmos"
                                            onToggled: (v) => root.audioQualitySelected(v ? "atmos" : "aac")
                                        }

                                        RowSep { visible: root.audioQuality === "atmos" }

                                        SwitchRow {
                                            visible: root.audioQuality === "atmos"
                                            title: Strings.t("Amuseic.Settings.Audio.DolbyPassthrough")
                                            subtitle: Strings.t("Amuseic.Settings.Audio.DolbyPassthroughDesc")
                                            checked: Theme.dolbyPassthrough
                                            onToggled: (v) => Theme.dolbyPassthrough = v
                                        }

                                    }

                                    Text {
                                        text: root.audioQuality === "aac"
                                            ? Strings.t("Amuseic.Settings.Audio.FootnoteAac")
                                            : (root.audioQuality === "atmos"
                                                ? Strings.t("Amuseic.Settings.Audio.FootnoteAtmos")
                                                : Strings.t("Amuseic.Settings.Audio.FootnoteLossless"))
                                        font.family: Typography.fontFamily
                                        font.pixelSize: 11
                                        color: Theme.systemTertiary
                                        wrapMode: Text.WordWrap
                                        Layout.fillWidth: true
                                        Layout.leftMargin: 4
                                        Layout.rightMargin: 4
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Audio.TransitionsSection"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Audio.SoundCheck")
                                            subtitle: Strings.t("Amuseic.Settings.Audio.SoundCheckDesc")
                                            checked: Theme.soundCheck
                                            onToggled: (v) => Theme.soundCheck = v
                                        }

                                        RowSep {}

                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Audio.Gapless")
                                            subtitle: Strings.t("Amuseic.Settings.Audio.GaplessDesc")
                                            checked: Theme.gaplessPlayback
                                            onToggled: (v) => Theme.gaplessPlayback = v
                                        }

                                        RowSep {}

                                        ColumnLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 10
                                            Layout.bottomMargin: 10
                                            spacing: 10

                                            ColumnLayout {
                                                Layout.fillWidth: true
                                                spacing: 2

                                                Text {
                                                    text: Strings.t("Amuseic.Settings.Audio.Crossfade")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: 13
                                                    color: Theme.systemPrimary
                                                }

                                                Text {
                                                    text: Theme.crossfadeMode === "automatic"
                                                        ? Strings.t("Amuseic.Settings.Audio.CrossfadeAutoDesc")
                                                        : (Theme.crossfadeMode === "manual"
                                                            ? Strings.t("Amuseic.Settings.Audio.CrossfadeManualDesc")
                                                            : Strings.t("Amuseic.Settings.Audio.CrossfadeOffDesc"))
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: 11
                                                    color: Theme.systemTertiary
                                                    wrapMode: Text.WordWrap
                                                    Layout.fillWidth: true
                                                }
                                            }

                                            RowLayout {
                                                Layout.fillWidth: true
                                                spacing: 8

                                                Repeater {
                                                    model: [
                                                        { id: "off", label: Strings.t("ASE.Web.IPod.Settings.Value.Off") },
                                                        { id: "automatic", label: Strings.t("Amuseic.Settings.Audio.CrossfadeAutomatic") },
                                                        { id: "manual", label: Strings.t("Amuseic.Settings.Audio.CrossfadeManual") }
                                                    ]
                                                    delegate: Rectangle {
                                                        required property var modelData
                                                        readonly property bool selected: Theme.crossfadeMode === modelData.id
                                                        Layout.fillWidth: true
                                                        height: 30
                                                        radius: 8
                                                        color: selected
                                                            ? Qt.rgba(Theme.accentColor.r, Theme.accentColor.g, Theme.accentColor.b, 0.18)
                                                            : (cfMouse.containsMouse ? Theme.systemQuinary : "transparent")
                                                        border.width: 1
                                                        border.color: selected ? Theme.accentColor : Theme.navigationBorderColor

                                                        Text {
                                                            anchors.centerIn: parent
                                                            text: modelData.label
                                                            font.family: Typography.fontFamily
                                                            font.pixelSize: 12
                                                            font.weight: selected ? Font.DemiBold : Font.Normal
                                                            color: selected ? Theme.accentColor : Theme.systemPrimary
                                                        }

                                                        MouseArea {
                                                            id: cfMouse
                                                            anchors.fill: parent
                                                            hoverEnabled: true
                                                            cursorShape: Qt.PointingHandCursor
                                                            onClicked: Theme.crossfadeMode = modelData.id
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        RowSep { visible: Theme.crossfadeMode === "manual" }

                                        InlineSliderRow {
                                            visible: Theme.crossfadeMode === "manual"
                                            title: Strings.t("Amuseic.Settings.Audio.CrossfadeDuration")
                                            value: Theme.crossfadeDurationSec
                                            from: 1
                                            to: 12
                                            stepSize: 1
                                            valueText: Theme.crossfadeDurationSec + "s"
                                            onMovedValue: (v) => Theme.crossfadeDurationSec = Math.round(v)
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Audio.SingMode"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Audio.EnableSingMode")
                                            subtitle: root.singDownloading
                                                ? root.singStatus
                                                : Strings.t("Amuseic.Settings.Audio.SingModeDesc", { status: root.singStatus })
                                            checked: root.singAvailable || root.singDownloading
                                            enabled: !root.singDownloading
                                            opacity: root.singDownloading ? 0.6 : 1.0
                                            onToggled: (v) => {
                                                if (v) root.enableSingRequested()
                                                else root.disableSingRequested(false)
                                            }
                                        }

                                        Rectangle {
                                            visible: root.singDownloading
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.bottomMargin: 10
                                            height: 4
                                            radius: 2
                                            color: Theme.isDark ? "#22ffffff" : "#18000000"

                                            Rectangle {
                                                width: parent.width * Math.max(0.02, Math.min(1.0, root.singDownloadProgress))
                                                height: parent.height
                                                radius: 2
                                                color: Theme.systemRed
                                            }
                                        }

                                        RowSep {}

                                        ColumnLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 10
                                            Layout.bottomMargin: 10
                                            spacing: 8
                                            enabled: !root.singDownloading
                                            opacity: root.singDownloading ? 0.6 : 1.0

                                            Text {
                                                text: Strings.t("Amuseic.Settings.Audio.SingStyle")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 13
                                                color: Theme.systemPrimary
                                            }

                                            RowLayout {
                                                Layout.fillWidth: true
                                                spacing: 6

                                                Repeater {
                                                    model: [
                                                        { id: "htdemucs", label: Strings.t("Amuseic.Settings.Audio.SingStyleStudio") },
                                                        { id: "uvr", label: Strings.t("Amuseic.Settings.Audio.SingStyleFast") }
                                                    ]
                                                    delegate: Rectangle {
                                                        required property var modelData
                                                        readonly property bool selected: root.singModel === modelData.id
                                                        Layout.fillWidth: true
                                                        height: 28
                                                        radius: 6
                                                        color: selected
                                                            ? Theme.accentColor
                                                            : (Theme.isDark ? "#18ffffff" : "#10000000")
                                                        border.width: 1
                                                        border.color: selected ? "transparent" : root.groupBorder

                                                        Text {
                                                            anchors.centerIn: parent
                                                            text: modelData.label
                                                            font.family: Typography.fontFamily
                                                            font.pixelSize: 11
                                                            font.weight: selected ? Font.DemiBold : Font.Normal
                                                            color: selected ? "#ffffff" : Theme.systemPrimary
                                                        }

                                                        MouseArea {
                                                            anchors.fill: parent
                                                            cursorShape: Qt.PointingHandCursor
                                                            onClicked: root.singModelSelected(modelData.id)
                                                        }
                                                    }
                                                }
                                            }

                                            Text {
                                                Layout.fillWidth: true
                                                text: root.singModel === "uvr"
                                                    ? Strings.t("Amuseic.Settings.Audio.SingStyleFastHint")
                                                    : Strings.t("Amuseic.Settings.Audio.SingStyleStudioHint")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 11
                                                color: Theme.systemTertiary
                                                wrapMode: Text.WordWrap
                                            }
                                        }

                                        RowSep {}

                                        ExpandRow {
                                            title: Strings.t("Amuseic.Settings.Audio.SingTechnicalOptions")
                                            expanded: root.singTechnicalExpanded
                                            onToggled: root.singTechnicalExpanded = !root.singTechnicalExpanded
                                        }

                                        RowSep { visible: root.singTechnicalExpanded }

                                        ColumnLayout {
                                            visible: root.singTechnicalExpanded
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 10
                                            Layout.bottomMargin: 10
                                            spacing: 8
                                            enabled: !root.singDownloading
                                            opacity: root.singDownloading ? 0.6 : 1.0

                                            Text {
                                                text: Strings.t("Amuseic.Settings.Audio.ComputeBackend")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 13
                                                color: Theme.systemPrimary
                                            }

                                            RowLayout {
                                                Layout.fillWidth: true
                                                spacing: 6

                                                Repeater {
                                                    model: Qt.platform.os === "osx"
                                                        ? [
                                                            { id: "onnx_gpu", label: Strings.t("Amuseic.Settings.Audio.BackendOnnxGpu") },
                                                            { id: "onnx_cpu", label: Strings.t("Amuseic.Settings.Audio.BackendOnnxCpu") },
                                                            { id: "ane", label: Strings.t("Amuseic.Settings.Audio.BackendAne") }
                                                        ]
                                                        : [
                                                            { id: "onnx_gpu", label: Strings.t("Amuseic.Settings.Audio.BackendOnnxGpu") },
                                                            { id: "onnx_cpu", label: Strings.t("Amuseic.Settings.Audio.BackendOnnxCpu") }
                                                        ]
                                                    delegate: Rectangle {
                                                        required property var modelData
                                                        readonly property bool selected: root.singBackend === modelData.id
                                                        Layout.fillWidth: true
                                                        height: 28
                                                        radius: 6
                                                        color: selected
                                                            ? Theme.accentColor
                                                            : (Theme.isDark ? "#18ffffff" : "#10000000")
                                                        border.width: 1
                                                        border.color: selected ? "transparent" : root.groupBorder

                                                        Text {
                                                            anchors.centerIn: parent
                                                            text: modelData.label
                                                            font.family: Typography.fontFamily
                                                            font.pixelSize: 11
                                                            font.weight: selected ? Font.DemiBold : Font.Normal
                                                            color: selected ? "#ffffff" : Theme.systemPrimary
                                                        }

                                                        MouseArea {
                                                            anchors.fill: parent
                                                            cursorShape: Qt.PointingHandCursor
                                                            onClicked: root.singBackendSelected(modelData.id)
                                                        }
                                                    }
                                                }
                                            }

                                            Text {
                                                Layout.fillWidth: true
                                                text: Strings.t("Amuseic.Settings.Audio.ComputeBackendHint")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 11
                                                color: Theme.systemTertiary
                                                wrapMode: Text.WordWrap
                                            }
                                        }

                                        Rectangle {
                                            visible: root.singTechnicalExpanded && root.singAvailable && !root.singDownloading
                                            Layout.fillWidth: true
                                            height: 36
                                            color: "transparent"

                                            RowSep { anchors.top: parent.top; anchors.left: parent.left; anchors.right: parent.right }

                                            Text {
                                                anchors.left: parent.left
                                                anchors.leftMargin: 14
                                                anchors.verticalCenter: parent.verticalCenter
                                                text: Strings.t("Amuseic.Settings.Audio.RemoveCachedModel")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 12
                                                color: Theme.systemRed
                                            }

                                            MouseArea {
                                                anchors.fill: parent
                                                cursorShape: Qt.PointingHandCursor
                                                onClicked: root.disableSingRequested(true)
                                            }
                                        }
                                    }
                                }

                                // 3. EQUALIZER (Master Toggle, Presets, Audio Enhancements, 10-Band EQ)
                                ColumnLayout {
                                    id: eqSection
                                    visible: root.activeSection === "eq"
                                    Layout.fillWidth: true
                                    spacing: 10

                                    readonly property var eqPresets: [
                                        { name: "Flat",           bands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                                        { name: "Acoustic",       bands: [4.5, 4.5, 3.5, 1.0, 2.0, 2.0, 3.5, 4.0, 3.5, 2.0] },
                                        { name: "Bass Booster",   bands: [6.0, 5.0, 4.0, 2.5, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
                                        { name: "Bass Reducer",   bands: [-6.0, -5.0, -4.0, -2.5, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
                                        { name: "Classical",      bands: [4.5, 3.5, 2.5, 2.0, -1.5, -1.5, 0.0, 2.0, 3.5, 4.0] },
                                        { name: "Dance",          bands: [4.0, 6.5, 5.0, 0.0, 2.0, 3.5, 5.0, 4.5, 3.5, 0.0] },
                                        { name: "Deep",           bands: [5.0, 4.0, 2.0, 1.0, 2.5, 2.0, 1.5, -2.0, -3.5, -4.5] },
                                        { name: "Electronic",     bands: [4.5, 4.0, 1.5, 0.0, -2.0, 2.0, 1.0, 1.5, 4.0, 5.0] },
                                        { name: "Hip-Hop",        bands: [5.0, 4.5, 1.5, 3.0, -1.0, -1.0, 1.5, -1.0, 2.0, 3.0] },
                                        { name: "Jazz",           bands: [4.0, 3.0, 1.5, 2.0, -1.5, -1.5, 0.0, 1.5, 3.0, 4.0] },
                                        { name: "Latin",          bands: [4.5, 3.0, 0.0, 0.0, -1.5, -1.5, -1.5, 0.0, 3.0, 4.5] },
                                        { name: "Loudness",       bands: [6.0, 4.0, 0.0, 0.0, -2.0, 0.0, -1.0, -5.0, 5.0, 1.0] },
                                        { name: "Lounge",         bands: [-3.0, -1.5, -0.5, 1.5, 4.0, 2.5, 0.0, -1.5, 2.0, 1.0] },
                                        { name: "Piano",          bands: [3.0, 2.0, 0.0, 2.5, 3.0, 1.5, 3.5, 4.5, 3.0, 3.5] },
                                        { name: "Pop",            bands: [-1.5, -1.0, 0.0, 2.0, 4.5, 4.5, 2.0, 0.0, -1.0, -1.5] },
                                        { name: "R&B",            bands: [3.0, 6.5, 5.5, 1.5, -2.0, -1.5, 2.5, 3.0, 2.5, 3.5] },
                                        { name: "Rock",           bands: [5.0, 4.0, 3.0, 1.5, -0.5, -1.0, 0.5, 2.5, 3.5, 4.5] },
                                        { name: "Small Speakers", bands: [5.5, 4.5, 3.5, 2.5, 1.5, 0.0, -1.0, -2.0, -3.0, -4.0] },
                                        { name: "Spoken Word",    bands: [-3.5, -2.5, 0.0, 1.0, 4.0, 5.0, 4.5, 2.0, 0.0, -2.5] },
                                        { name: "Treble Booster", bands: [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.5, 4.0, 5.0, 6.0] },
                                        { name: "Vocal Booster",  bands: [-1.5, -2.5, -2.5, 1.0, 4.0, 4.5, 4.0, 2.5, 0.0, -1.5] }
                                    ]
                                    readonly property var bandLabels: ["32", "64", "125", "250", "500", "1K", "2K", "4K", "8K", "16K"]

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Eq.Enable")
                                            subtitle: Strings.t("Amuseic.Settings.Eq.EnableDesc")
                                            checked: Theme.eqEnabled
                                            onToggled: (v) => Theme.eqEnabled = v
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Eq.Presets"); topGap: 4 }

                                    InsetGroup {
                                        Flow {
                                            Layout.fillWidth: true
                                            Layout.margins: 12
                                            spacing: 6

                                            Repeater {
                                                model: eqSection.eqPresets
                                                delegate: Rectangle {
                                                    required property var modelData
                                                    readonly property bool selected: Theme.eqPreset === modelData.name
                                                    width: presetTxt.implicitWidth + 18
                                                    height: 26
                                                    radius: 13
                                                    color: selected
                                                        ? Theme.accentColor
                                                        : (pMouse.containsMouse ? Theme.systemQuinary : (Theme.isDark ? "#1affffff" : "#0c000000"))

                                                    Text {
                                                        id: presetTxt
                                                        anchors.centerIn: parent
                                                        text: modelData.name
                                                        font.family: Typography.fontFamily
                                                        font.pixelSize: 11
                                                        font.weight: selected ? Font.DemiBold : Font.Normal
                                                        color: selected ? "#ffffff" : Theme.systemPrimary
                                                    }

                                                    MouseArea {
                                                        id: pMouse
                                                        anchors.fill: parent
                                                        hoverEnabled: true
                                                        cursorShape: Qt.PointingHandCursor
                                                        onClicked: {
                                                            Theme.eqPreset = modelData.name
                                                            Theme.eqBands = modelData.bands.slice()
                                                            if (!Theme.eqEnabled) Theme.eqEnabled = true
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    RowLayout {
                                        Layout.fillWidth: true
                                        Layout.leftMargin: 4
                                        Layout.rightMargin: 4
                                        Layout.topMargin: 4

                                        Text {
                                            text: Strings.t("Amuseic.Settings.Eq.GraphicEq")
                                            font.family: Typography.fontFamily
                                            font.pixelSize: 12
                                            font.weight: Font.DemiBold
                                            color: Theme.systemSecondary
                                        }

                                        Item { Layout.fillWidth: true }

                                        Text {
                                            readonly property real maxBoost: {
                                                let m = 0
                                                const b = Theme.eqBands || []
                                                for (let i = 0; i < b.length; i++) if (b[i] > m) m = b[i]
                                                if (Theme.eqBassBoost > 0.01) m = Math.max(m, (b[0] || 0) + Theme.eqBassBoost * 6.0)
                                                if (Theme.eqClarity > 0.01) m = Math.max(m, (b[7] || 0) + Theme.eqClarity * 4.5)
                                                return m
                                            }
                                            visible: Theme.eqEnabled && Theme.eqAutoPreamp && maxBoost > 0.1
                                            text: Strings.t("Amuseic.Settings.Eq.AutoHeadroomReadout", { db: maxBoost.toFixed(1) })
                                            font.family: Typography.fontFamily
                                            font.pixelSize: 10
                                            font.weight: Font.Medium
                                            color: Theme.systemTertiary
                                        }

                                        Text {
                                            text: Theme.eqPreset === "Custom" ? Strings.t("Amuseic.Settings.Eq.Custom") : Theme.eqPreset
                                            font.family: Typography.fontFamily
                                            font.pixelSize: 11
                                            font.weight: Font.DemiBold
                                            color: Theme.accentColor
                                        }
                                    }

                                    InsetGroup {
                                        Canvas {
                                            id: eqCurveCanvas
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 12
                                            Layout.preferredHeight: 68
                                            opacity: Theme.eqEnabled ? 1.0 : 0.45

                                            readonly property var bandsRef: Theme.eqBands
                                            readonly property real bassRef: Theme.eqBassBoost
                                            readonly property real clarityRef: Theme.eqClarity
                                            readonly property real qRef: Theme.eqBandQ
                                            readonly property color accentRef: Theme.accentColor
                                            readonly property bool darkRef: Theme.isDark
                                            onBandsRefChanged: requestPaint()
                                            onBassRefChanged: requestPaint()
                                            onClarityRefChanged: requestPaint()
                                            onQRefChanged: requestPaint()
                                            onAccentRefChanged: requestPaint()
                                            onDarkRefChanged: requestPaint()
                                            onWidthChanged: requestPaint()

                                            onPaint: {
                                                const ctx = getContext("2d")
                                                ctx.clearRect(0, 0, width, height)
                                                if (width <= 8 || height <= 8) return
                                                const padY = 6
                                                const usableH = height - padY * 2
                                                const midY = padY + usableH * 0.5

                                                ctx.strokeStyle = darkRef ? "rgba(255,255,255,0.08)" : "rgba(0,0,0,0.07)"
                                                ctx.lineWidth = 1
                                                for (let g = -1; g <= 1; g++) {
                                                    const gy = Math.round(midY + g * usableH * 0.25) + 0.5
                                                    ctx.beginPath()
                                                    ctx.moveTo(0, gy)
                                                    ctx.lineTo(width, gy)
                                                    ctx.stroke()
                                                }

                                                const b = (bandsRef && bandsRef.length === 10) ? bandsRef : [0,0,0,0,0,0,0,0,0,0]
                                                const pts = []
                                                for (let i = 0; i < 10; i++) {
                                                    let db = b[i]
                                                    if (i <= 1) db += bassRef * (i === 0 ? 5.5 : 4.0)
                                                    if (i >= 7) db += clarityRef * (i === 7 ? 3.0 : 4.2)
                                                    db = Math.max(-12, Math.min(12, db))
                                                    const px = (i + 0.5) / 10.0 * width
                                                    const py = midY - (db / 12.0) * (usableH * 0.5)
                                                    pts.push({ x: px, y: py })
                                                }

                                                ctx.beginPath()
                                                ctx.moveTo(0, pts[0].y)
                                                ctx.lineTo(pts[0].x, pts[0].y)
                                                for (let i = 0; i < pts.length - 1; i++) {
                                                    const cx = (pts[i].x + pts[i + 1].x) * 0.5
                                                    ctx.bezierCurveTo(cx, pts[i].y, cx, pts[i + 1].y, pts[i + 1].x, pts[i + 1].y)
                                                }
                                                ctx.lineTo(width, pts[pts.length - 1].y)

                                                ctx.save()
                                                ctx.lineTo(width, midY)
                                                ctx.lineTo(0, midY)
                                                ctx.closePath()
                                                const grad = ctx.createLinearGradient(0, padY, 0, height - padY)
                                                grad.addColorStop(0.0, Qt.rgba(accentRef.r, accentRef.g, accentRef.b, 0.28))
                                                grad.addColorStop(0.5, Qt.rgba(accentRef.r, accentRef.g, accentRef.b, 0.06))
                                                grad.addColorStop(1.0, Qt.rgba(accentRef.r, accentRef.g, accentRef.b, 0.22))
                                                ctx.fillStyle = grad
                                                ctx.fill()
                                                ctx.restore()

                                                ctx.beginPath()
                                                ctx.moveTo(0, pts[0].y)
                                                ctx.lineTo(pts[0].x, pts[0].y)
                                                for (let i = 0; i < pts.length - 1; i++) {
                                                    const cx = (pts[i].x + pts[i + 1].x) * 0.5
                                                    ctx.bezierCurveTo(cx, pts[i].y, cx, pts[i + 1].y, pts[i + 1].x, pts[i + 1].y)
                                                }
                                                ctx.lineTo(width, pts[pts.length - 1].y)
                                                ctx.strokeStyle = accentRef
                                                ctx.lineWidth = 2.0
                                                ctx.stroke()
                                            }
                                        }

                                        RowLayout {
                                            Layout.fillWidth: true
                                            Layout.margins: 14
                                            Layout.topMargin: 6
                                            Layout.preferredHeight: 158
                                            spacing: 4
                                            opacity: Theme.eqEnabled ? 1.0 : 0.45

                                            Repeater {
                                                model: 10
                                                delegate: ColumnLayout {
                                                    required property int index
                                                    readonly property real bandVal: (Theme.eqBands && Theme.eqBands.length === 10) ? Theme.eqBands[index] : 0
                                                    Layout.fillWidth: true
                                                    Layout.fillHeight: true
                                                    spacing: 4

                                                    Text {
                                                        Layout.alignment: Qt.AlignHCenter
                                                        text: (bandVal > 0 ? "+" : "") + bandVal.toFixed(1)
                                                        font.family: Typography.fontFamily
                                                        font.pixelSize: 9
                                                        font.features: ({ "tnum": 1 })
                                                        color: Theme.systemSecondary
                                                    }

                                                    Item {
                                                        id: eqTrack
                                                        Layout.fillWidth: true
                                                        Layout.fillHeight: true

                                                        Rectangle {
                                                            anchors.verticalCenter: parent.verticalCenter
                                                            anchors.horizontalCenter: parent.horizontalCenter
                                                            width: 14
                                                            height: 1
                                                            color: Theme.navigationBorderColor
                                                        }

                                                        Rectangle {
                                                            anchors.horizontalCenter: parent.horizontalCenter
                                                            anchors.top: parent.top
                                                            anchors.bottom: parent.bottom
                                                            anchors.topMargin: 6
                                                            anchors.bottomMargin: 6
                                                            width: 4
                                                            radius: 2
                                                            color: Theme.systemQuinary

                                                            Rectangle {
                                                                readonly property real norm: (bandVal + 12.0) / 24.0
                                                                readonly property real midY: parent.height * 0.5
                                                                readonly property real targetY: parent.height * (1.0 - norm)
                                                                width: parent.width
                                                                y: Math.min(midY, targetY)
                                                                height: Math.abs(targetY - midY)
                                                                radius: 2
                                                                color: Theme.accentColor
                                                            }
                                                        }

                                                        Rectangle {
                                                            readonly property real norm: (bandVal + 12.0) / 24.0
                                                            width: 14
                                                            height: 14
                                                            radius: 7
                                                            anchors.horizontalCenter: parent.horizontalCenter
                                                            y: 6 + (parent.height - 12 - height) * (1.0 - norm)
                                                            color: "#ffffff"
                                                            border.width: 1
                                                            border.color: Theme.isDark ? "#44ffffff" : "#33000000"
                                                        }

                                                        MouseArea {
                                                            anchors.fill: parent
                                                            cursorShape: Qt.PointingHandCursor
                                                            function updateFromY(my) {
                                                                const usable = Math.max(1, height - 12)
                                                                const frac = 1.0 - Math.max(0.0, Math.min(1.0, (my - 6) / usable))
                                                                const db = Math.round((frac * 24.0 - 12.0) * 2.0) / 2.0
                                                                const copy = Theme.eqBands.slice()
                                                                copy[index] = db
                                                                Theme.eqPreset = "Custom"
                                                                Theme.eqBands = copy
                                                                if (!Theme.eqEnabled) Theme.eqEnabled = true
                                                            }
                                                            onPressed: (m) => updateFromY(m.y)
                                                            onPositionChanged: (m) => { if (pressed) updateFromY(m.y) }
                                                            onDoubleClicked: {
                                                                const copy = Theme.eqBands.slice()
                                                                copy[index] = 0.0
                                                                Theme.eqPreset = "Custom"
                                                                Theme.eqBands = copy
                                                            }
                                                        }
                                                    }

                                                    Text {
                                                        Layout.alignment: Qt.AlignHCenter
                                                        text: eqSection.bandLabels[index]
                                                        font.family: Typography.fontFamily
                                                        font.pixelSize: 10
                                                        font.weight: Font.Medium
                                                        color: Theme.systemTertiary
                                                    }
                                                }
                                            }
                                        }

                                        RowSep {}

                                        ButtonRow {
                                            title: Strings.t("Amuseic.Settings.Eq.ResetFlat")
                                            buttonText: Strings.t("Reset")
                                            onTriggered: {
                                                Theme.eqPreset = "Flat"
                                                Theme.eqBands = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
                                                Theme.eqPreampDb = 0.0
                                                Theme.eqSpatializer = 0.0
                                                Theme.eqBassBoost = 0.0
                                                Theme.eqClarity = 0.0
                                                Theme.eqBandQ = 1.41
                                                Theme.eqBalance = 0.0
                                                Theme.eqMonoDownmix = false
                                                Theme.eqSubsonicHpfHz = 0.0
                                                Theme.eqCrossfeed = 0.0
                                                Theme.eqBassFreqHz = 85.0
                                                Theme.eqClarityFreqHz = 3500.0
                                                Theme.eqAutoPreamp = true
                                                Theme.eqLimiterEnabled = true
                                                Theme.eqLimiterCeilingDb = -0.5
                                            }
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Eq.ProtectionSection"); topGap: 4 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Eq.AutoPreamp")
                                            subtitle: Strings.t("Amuseic.Settings.Eq.AutoPreampDesc")
                                            checked: Theme.eqAutoPreamp
                                            onToggled: (v) => Theme.eqAutoPreamp = v
                                        }

                                        RowSep {}

                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Eq.TruePeakLimiter")
                                            subtitle: Strings.t("Amuseic.Settings.Eq.TruePeakLimiterDesc")
                                            checked: Theme.eqLimiterEnabled
                                            onToggled: (v) => Theme.eqLimiterEnabled = v
                                        }

                                        RowSep { visible: Theme.eqLimiterEnabled }

                                        InlineSliderRow {
                                            visible: Theme.eqLimiterEnabled
                                            title: Strings.t("Amuseic.Settings.Eq.LimiterCeiling")
                                            value: Theme.eqLimiterCeilingDb
                                            from: -3.0
                                            to: -0.1
                                            stepSize: 0.1
                                            valueText: Theme.eqLimiterCeilingDb.toFixed(1) + " dBFS"
                                            onMovedValue: (v) => { Theme.eqLimiterCeilingDb = Math.round(v * 10) / 10 }
                                        }

                                        RowSep {}

                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Eq.Preamp")
                                            value: Theme.eqPreampDb
                                            from: -12
                                            to: 6
                                            stepSize: 0.5
                                            valueText: (Theme.eqPreampDb > 0 ? "+" : "") + Theme.eqPreampDb.toFixed(1) + " dB"
                                            onMovedValue: (v) => { Theme.eqPreampDb = Math.round(v * 2) / 2; if (!Theme.eqEnabled) Theme.eqEnabled = true }
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Eq.ToneFilterSection"); topGap: 4 }

                                    InsetGroup {
                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Eq.BandQ")
                                            value: Theme.eqBandQ
                                            from: 0.5
                                            to: 3.5
                                            stepSize: 0.05
                                            valueText: Theme.eqBandQ.toFixed(2) + (Theme.eqBandQ < 1.0 ? (" " + Strings.t("Amuseic.Settings.Eq.BandQWide")) : (Theme.eqBandQ > 2.0 ? (" " + Strings.t("Amuseic.Settings.Eq.BandQNarrow")) : ""))
                                            onMovedValue: (v) => { Theme.eqBandQ = Math.round(v * 20) / 20; if (!Theme.eqEnabled) Theme.eqEnabled = true }
                                        }

                                        RowSep {}

                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Eq.BassBoost")
                                            value: Theme.eqBassBoost
                                            from: 0
                                            to: 1
                                            stepSize: 0.05
                                            valueText: Math.round(Theme.eqBassBoost * 100) + "%"
                                            onMovedValue: (v) => { Theme.eqBassBoost = v; if (!Theme.eqEnabled) Theme.eqEnabled = true }
                                        }

                                        RowSep { visible: Theme.eqBassBoost > 0.01 }

                                        InlineSliderRow {
                                            visible: Theme.eqBassBoost > 0.01
                                            title: Strings.t("Amuseic.Settings.Eq.BassShelfCutoff")
                                            value: Theme.eqBassFreqHz
                                            from: 50
                                            to: 160
                                            stepSize: 5
                                            valueText: Math.round(Theme.eqBassFreqHz) + " Hz"
                                            onMovedValue: (v) => { Theme.eqBassFreqHz = Math.round(v / 5) * 5 }
                                        }

                                        RowSep {}

                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Eq.Clarity")
                                            value: Theme.eqClarity
                                            from: 0
                                            to: 1
                                            stepSize: 0.05
                                            valueText: Math.round(Theme.eqClarity * 100) + "%"
                                            onMovedValue: (v) => { Theme.eqClarity = v; if (!Theme.eqEnabled) Theme.eqEnabled = true }
                                        }

                                        RowSep { visible: Theme.eqClarity > 0.01 }

                                        InlineSliderRow {
                                            visible: Theme.eqClarity > 0.01
                                            title: Strings.t("Amuseic.Settings.Eq.ClarityShelfCutoff")
                                            value: Theme.eqClarityFreqHz
                                            from: 2000
                                            to: 8000
                                            stepSize: 250
                                            valueText: (Theme.eqClarityFreqHz / 1000.0).toFixed(2) + " kHz"
                                            onMovedValue: (v) => { Theme.eqClarityFreqHz = Math.round(v / 250) * 250 }
                                        }

                                        RowSep {}

                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Eq.SubsonicHpf")
                                            value: Theme.eqSubsonicHpfHz
                                            from: 0
                                            to: 60
                                            stepSize: 5
                                            valueText: Theme.eqSubsonicHpfHz < 15 ? Strings.t("Amuseic.Settings.Eq.Off") : (Math.round(Theme.eqSubsonicHpfHz) + " Hz")
                                            onMovedValue: (v) => { Theme.eqSubsonicHpfHz = v < 15 ? 0 : Math.round(v / 5) * 5; if (!Theme.eqEnabled && v >= 15) Theme.eqEnabled = true }
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Eq.StereoStageSection"); topGap: 4 }

                                    InsetGroup {
                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Eq.Spatializer")
                                            value: Theme.eqSpatializer
                                            from: 0
                                            to: 1
                                            stepSize: 0.05
                                            valueText: Math.round(Theme.eqSpatializer * 100) + "%"
                                            onMovedValue: (v) => { Theme.eqSpatializer = v; if (!Theme.eqEnabled) Theme.eqEnabled = true }
                                        }

                                        RowSep {}

                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Eq.HeadphoneCrossfeed")
                                            value: Theme.eqCrossfeed
                                            from: 0
                                            to: 1
                                            stepSize: 0.05
                                            valueText: Math.round(Theme.eqCrossfeed * 100) + "%"
                                            onMovedValue: (v) => { Theme.eqCrossfeed = v; if (!Theme.eqEnabled) Theme.eqEnabled = true }
                                        }

                                        RowSep {}

                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Eq.StereoBalance")
                                            value: Theme.eqBalance
                                            from: -1.0
                                            to: 1.0
                                            stepSize: 0.05
                                            valueText: Math.abs(Theme.eqBalance) < 0.03 ? Strings.t("Amuseic.Settings.Eq.BalanceCenter") : (Theme.eqBalance < 0 ? Strings.t("Amuseic.Settings.Eq.BalanceLeft", { pct: Math.round(-Theme.eqBalance * 100) }) : Strings.t("Amuseic.Settings.Eq.BalanceRight", { pct: Math.round(Theme.eqBalance * 100) }))
                                            onMovedValue: (v) => { Theme.eqBalance = Math.abs(v) < 0.03 ? 0.0 : Math.round(v * 20) / 20; if (!Theme.eqEnabled) Theme.eqEnabled = true }
                                        }

                                        RowSep {}

                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Eq.MonoDownmix")
                                            subtitle: Strings.t("Amuseic.Settings.Eq.MonoDownmixDesc")
                                            checked: Theme.eqMonoDownmix
                                            onToggled: (v) => { Theme.eqMonoDownmix = v; if (v && !Theme.eqEnabled) Theme.eqEnabled = true }
                                        }

                                        RowSep {}

                                        ButtonRow {
                                            title: Strings.t("Amuseic.Settings.Eq.ResetEffects")
                                            subtitle: Strings.t("Amuseic.Settings.Eq.ResetEffectsDesc")
                                            buttonText: Strings.t("Reset")
                                            onTriggered: {
                                                Theme.eqAutoPreamp = true
                                                Theme.eqLimiterEnabled = true
                                                Theme.eqLimiterCeilingDb = -0.5
                                                Theme.eqPreampDb = 0.0
                                                Theme.eqBandQ = 1.41
                                                Theme.eqBassBoost = 0.0
                                                Theme.eqBassFreqHz = 85.0
                                                Theme.eqClarity = 0.0
                                                Theme.eqClarityFreqHz = 3500.0
                                                Theme.eqSubsonicHpfHz = 0.0
                                                Theme.eqSpatializer = 0.0
                                                Theme.eqCrossfeed = 0.0
                                                Theme.eqBalance = 0.0
                                                Theme.eqMonoDownmix = false
                                            }
                                        }
                                    }
                                }

                                // 4. LYRICS (Text Size, Display & Pronunciation, External Lyrics)
                                ColumnLayout {
                                    visible: root.activeSection === "lyrics"
                                    Layout.fillWidth: true
                                    spacing: 10

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Lyrics.TextSizeSection") }

                                    InsetGroup {
                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.SidebarFontSize")
                                            valueText: Theme.lyricsFontSize + " px"
                                            from: 18
                                            to: 36
                                            stepSize: 1
                                            value: Theme.lyricsFontSize
                                            onMovedValue: (v) => Theme.lyricsFontSize = Math.round(v)
                                        }
                                        RowSep {}
                                        InlineSliderRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.FullscreenFontSize")
                                            valueText: Theme.fullscreenLyricsFontSize + " px"
                                            from: 28
                                            to: 56
                                            stepSize: 1
                                            value: Theme.fullscreenLyricsFontSize
                                            onMovedValue: (v) => Theme.fullscreenLyricsFontSize = Math.round(v)
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Lyrics.ReadingSection"); topGap: 6 }

                                    InsetGroup {
                                        RowLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 10
                                            Layout.bottomMargin: 10
                                            spacing: 12

                                            ColumnLayout {
                                                Layout.fillWidth: true
                                                spacing: 2

                                                Text {
                                                    Layout.fillWidth: true
                                                    text: Strings.t("Amuseic.Settings.Lyrics.Renderer")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: 13
                                                    color: Theme.systemPrimary
                                                }

                                                Text {
                                                    Layout.fillWidth: true
                                                    text: Strings.t("Amuseic.Settings.Lyrics.RendererDesc")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: 11
                                                    color: Theme.systemTertiary
                                                    wrapMode: Text.WordWrap
                                                }
                                            }

                                            Rectangle {
                                                Layout.preferredWidth: 196
                                                Layout.preferredHeight: 26
                                                radius: 7
                                                color: Theme.isDark ? "#1affffff" : "#12000000"

                                                RowLayout {
                                                    anchors.fill: parent
                                                    anchors.margins: 2
                                                    spacing: 2

                                                    Repeater {
                                                        model: [
                                                            { label: "yourLyrics", value: "yourLyrics" },
                                                            { label: "YouLyPlus", value: "youly" }
                                                        ]
                                                        Rectangle {
                                                            required property var modelData
                                                            readonly property bool selected: Theme.lyricsRenderer === modelData.value
                                                            Layout.fillWidth: true
                                                            Layout.fillHeight: true
                                                            radius: 5
                                                            color: selected ? (Theme.isDark ? "#40ffffff" : "#ffffff") : "transparent"

                                                            Text {
                                                                anchors.centerIn: parent
                                                                text: modelData.label
                                                                font.family: Typography.fontFamily
                                                                font.pixelSize: 11
                                                                font.weight: selected ? Font.DemiBold : Font.Normal
                                                                color: Theme.systemPrimary
                                                            }

                                                            MouseArea {
                                                                anchors.fill: parent
                                                                cursorShape: Qt.PointingHandCursor
                                                                onClicked: Theme.lyricsRenderer = modelData.value
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        RowSep {}
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.BlurInactive")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.BlurInactiveDesc")
                                            checked: Theme.lyricsBlurInactive
                                            onToggled: (v) => Theme.lyricsBlurInactive = v
                                        }
                                        RowSep {}
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.RelaxedScroll")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.RelaxedScrollDesc")
                                            checked: Theme.lyricsRelaxScroll
                                            onToggled: (v) => Theme.lyricsRelaxScroll = v
                                        }
                                        RowSep {}
                                        RowLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 10
                                            Layout.bottomMargin: 10
                                            spacing: 12

                                            ColumnLayout {
                                                Layout.fillWidth: true
                                                spacing: 2

                                                Text {
                                                    Layout.fillWidth: true
                                                    text: Strings.t("Amuseic.Settings.Lyrics.LargerText")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: 13
                                                    color: Theme.systemPrimary
                                                }

                                                Text {
                                                    Layout.fillWidth: true
                                                    text: Strings.t("Amuseic.Settings.Lyrics.LargerTextDesc")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: 11
                                                    color: Theme.systemTertiary
                                                    wrapMode: Text.WordWrap
                                                }
                                            }

                                            Rectangle {
                                                Layout.preferredWidth: 196
                                                Layout.preferredHeight: 26
                                                radius: 7
                                                color: Theme.isDark ? "#1affffff" : "#12000000"

                                                RowLayout {
                                                    anchors.fill: parent
                                                    anchors.margins: 2
                                                    spacing: 2

                                                    Repeater {
                                                        model: [
                                                            { label: Strings.t("Amuseic.Settings.Lyrics.Original"), value: "lyrics" },
                                                            { label: Strings.t("Amuseic.Settings.Lyrics.Romanization"), value: "romanization" }
                                                        ]
                                                        Rectangle {
                                                            required property var modelData
                                                            readonly property bool selected: Theme.lyricsLargerTextMode === modelData.value
                                                            Layout.fillWidth: true
                                                            Layout.fillHeight: true
                                                            radius: 5
                                                            color: selected ? (Theme.isDark ? "#40ffffff" : "#ffffff") : "transparent"

                                                            Text {
                                                                anchors.centerIn: parent
                                                                text: modelData.label
                                                                font.family: Typography.fontFamily
                                                                font.pixelSize: 11
                                                                font.weight: selected ? Font.DemiBold : Font.Normal
                                                                color: Theme.systemPrimary
                                                            }

                                                            MouseArea {
                                                                anchors.fill: parent
                                                                cursorShape: Qt.PointingHandCursor
                                                                onClicked: Theme.lyricsLargerTextMode = modelData.value
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        RowSep {}
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.OfflineRomanization")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.OfflineRomanizationDesc")
                                            checked: Theme.lyricsOfflineRomanization
                                            onToggled: (v) => Theme.lyricsOfflineRomanization = v
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Lyrics.SourcesSection"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.ExternalLyrics")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.ExternalLyricsDesc")
                                            checked: Theme.lyricsExternalEnabled
                                            onToggled: (v) => Theme.lyricsExternalEnabled = v
                                        }
                                        RowSep { visible: Theme.lyricsExternalEnabled }
                                        SwitchRow {
                                            visible: Theme.lyricsExternalEnabled
                                            title: Strings.t("Amuseic.Settings.Lyrics.PreferExternal")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.PreferExternalDesc")
                                            checked: Theme.lyricsPreferExternal
                                            onToggled: (v) => Theme.lyricsPreferExternal = v
                                        }
                                        RowSep { visible: Theme.lyricsExternalEnabled }
                                        SortableListRow {
                                            visible: Theme.lyricsExternalEnabled
                                            title: Strings.t("Amuseic.Settings.Lyrics.ProviderOrder")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.ProviderOrderDesc")
                                            addButtonText: Strings.t("Amuseic.Settings.Lyrics.AddProvider")
                                            csvOrder: Theme.lyricsProviderOrder
                                            allItems: [
                                                { value: "kpoe", label: "Lyrics+ (KPoe)" },
                                                { value: "customKpoe", label: "Custom KPoe" },
                                                { value: "lrcred", label: "lrc.red" },
                                                { value: "unison", label: "Unison" },
                                                { value: "lrclib", label: "LRCLIB" }
                                            ]
                                            onOrderUpdated: (csv) => Theme.lyricsProviderOrder = csv
                                        }
                                        RowSep {
                                            visible: Theme.lyricsExternalEnabled
                                                && (Theme.lyricsProviderOrder.indexOf("customKpoe") !== -1 || Theme.lyricsCustomKpoeUrl.length > 0)
                                        }
                                        ColumnLayout {
                                            visible: Theme.lyricsExternalEnabled
                                                && (Theme.lyricsProviderOrder.indexOf("customKpoe") !== -1 || Theme.lyricsCustomKpoeUrl.length > 0)
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 9
                                            Layout.bottomMargin: 9
                                            spacing: 4
                                            Text {
                                                text: Strings.t("Amuseic.Settings.Lyrics.CustomKpoeUrl")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 13
                                                color: Theme.systemPrimary
                                            }
                                            Text {
                                                Layout.fillWidth: true
                                                text: Strings.t("Amuseic.Settings.Lyrics.CustomKpoeUrlDesc")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 11
                                                color: Theme.systemTertiary
                                                wrapMode: Text.WordWrap
                                            }
                                            Basic.TextField {
                                                Layout.fillWidth: true
                                                text: Theme.lyricsCustomKpoeUrl
                                                placeholderText: "https://example.com/api"
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.calloutSize
                                                color: Theme.systemPrimary
                                                onTextEdited: Theme.lyricsCustomKpoeUrl = text
                                                background: Rectangle {
                                                    radius: 7
                                                    color: Theme.systemQuinary
                                                    border.width: 1
                                                    border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                }
                                            }
                                        }
                                        RowSep { visible: Theme.lyricsExternalEnabled }
                                        SwitchRow {
                                            visible: Theme.lyricsExternalEnabled
                                            title: Strings.t("Amuseic.Settings.Lyrics.PreferUnisonVideo")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.PreferUnisonVideoDesc")
                                            checked: Theme.lyricsPreferUnisonVideo
                                            onToggled: (v) => Theme.lyricsPreferUnisonVideo = v
                                        }
                                        RowSep { visible: Theme.lyricsExternalEnabled }
                                        SortableListRow {
                                            visible: Theme.lyricsExternalEnabled
                                            title: Strings.t("Amuseic.Settings.Lyrics.KpoeSourceOrder")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.KpoeSourceOrderDesc")
                                            addButtonText: Strings.t("Amuseic.Settings.Lyrics.AddSource")
                                            csvOrder: Theme.lyricsSourceOrder
                                            allItems: [
                                                { value: "lyricsplus", label: "Lyrics+" },
                                                { value: "qq", label: "QQ Music" }
                                            ]
                                            onOrderUpdated: (csv) => Theme.lyricsSourceOrder = csv
                                        }
                                        RowSep { visible: Theme.lyricsExternalEnabled }
                                        PopupSelectRow {
                                            visible: Theme.lyricsExternalEnabled
                                            title: Strings.t("Amuseic.Settings.Lyrics.CacheStrategy")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.CacheStrategyDesc")
                                            currentValue: Theme.lyricsCacheStrategy
                                            options: [
                                                { value: "aggressive", label: Strings.t("Amuseic.Settings.Lyrics.CacheAggressive") },
                                                { value: "moderate", label: Strings.t("Amuseic.Settings.Lyrics.CacheModerate") },
                                                { value: "none", label: Strings.t("Amuseic.Settings.Lyrics.CacheNone") }
                                            ]
                                            onOptionSelected: (v) => Theme.lyricsCacheStrategy = v
                                        }
                                        RowSep { visible: Theme.lyricsExternalEnabled }
                                        ButtonRow {
                                            visible: Theme.lyricsExternalEnabled
                                            title: Strings.t("Amuseic.Settings.Lyrics.ClearLyricsCache")
                                            subtitle: root.lyricsCacheFeedback.length > 0
                                                ? root.lyricsCacheFeedback
                                                : Strings.t("Amuseic.Settings.Lyrics.ClearLyricsCacheDesc")
                                            buttonText: Strings.t("Amuseic.Settings.Lyrics.Clear")
                                            onTriggered: {
                                                root.clearLyricsCacheRequested()
                                                root.lyricsCacheFeedback = Strings.t("Amuseic.Settings.Lyrics.CacheCleared")
                                            }
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Lyrics.TranslationSection"); topGap: 6 }

                                    InsetGroup {
                                        PopupSelectRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.TranslationProvider")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.TranslationProviderDesc")
                                            currentValue: Theme.lyricsTranslationProvider
                                            options: [
                                                { value: "google", label: "Google Translate" },
                                                { value: "gemini", label: "Gemini AI" },
                                                { value: "openrouter", label: "OpenRouter (LLM)" },
                                                { value: "deepl", label: "DeepL" },
                                                { value: "deepl-keyless", label: "DeepL (Keyless)" }
                                            ]
                                            onOptionSelected: (v) => Theme.lyricsTranslationProvider = v
                                        }
                                        RowSep {}
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.OverrideTranslateTarget")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.OverrideTranslateTargetDesc")
                                            checked: Theme.lyricsOverrideTranslateTarget
                                            onToggled: (v) => Theme.lyricsOverrideTranslateTarget = v
                                        }
                                        RowSep { visible: Theme.lyricsOverrideTranslateTarget }
                                        PopupSelectRow {
                                            visible: Theme.lyricsOverrideTranslateTarget
                                            title: Strings.t("Amuseic.Settings.Lyrics.TargetLanguage")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.TargetLanguageDesc")
                                            currentValue: Theme.lyricsCustomTranslateTarget.length > 0 ? Theme.lyricsCustomTranslateTarget : "auto"
                                            options: [
                                                { value: "auto", label: Strings.t("Amuseic.Settings.Appearance.Auto") },
                                                { value: "en", label: "English (en)" },
                                                { value: "id", label: "Indonesian (id)" },
                                                { value: "ja", label: "Japanese (ja)" },
                                                { value: "ko", label: "Korean (ko)" },
                                                { value: "zh-CN", label: "Chinese Simplified (zh-CN)" },
                                                { value: "zh-TW", label: "Chinese Traditional (zh-TW)" },
                                                { value: "es", label: "Spanish (es)" },
                                                { value: "fr", label: "French (fr)" },
                                                { value: "de", label: "German (de)" },
                                                { value: "pt-BR", label: "Portuguese Brazil (pt-BR)" },
                                                { value: "ru", label: "Russian (ru)" },
                                                { value: "ar", label: "Arabic (ar)" },
                                                { value: "hi", label: "Hindi (hi)" },
                                                { value: "th", label: "Thai (th)" },
                                                { value: "vi", label: "Vietnamese (vi)" },
                                                { value: "tr", label: "Turkish (tr)" },
                                                { value: "it", label: "Italian (it)" },
                                                { value: "nl", label: "Dutch (nl)" },
                                                { value: "pl", label: "Polish (pl)" },
                                                { value: "uk", label: "Ukrainian (uk)" },
                                                { value: "ms", label: "Malay (ms)" }
                                            ]
                                            onOptionSelected: (v) => Theme.lyricsCustomTranslateTarget = (v === "auto" ? "" : v)
                                        }
                                        RowSep {}
                                        PopupSelectRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.RomanizationProvider")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.RomanizationProviderDesc")
                                            currentValue: Theme.lyricsRomanizationProvider
                                            options: [
                                                { value: "offline", label: Strings.t("Amuseic.Settings.Lyrics.OfflineRomanizer") },
                                                { value: "google", label: "Google Translate" },
                                                { value: "gemini", label: "Gemini AI" },
                                                { value: "openrouter", label: "OpenRouter (LLM)" }
                                            ]
                                            onOptionSelected: (v) => Theme.lyricsRomanizationProvider = v
                                        }
                                        RowSep {}
                                        PopupSelectRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.TransliterationTargetScript")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.TransliterationTargetScriptDesc")
                                            currentValue: Theme.lyricsTransliterationTargetScript
                                            options: [
                                                { value: "latin", label: "Latin (Romaji / Phonetic)" },
                                                { value: "japanese", label: "Japanese (Katakana)" },
                                                { value: "korean", label: "Korean (Hangul)" },
                                                { value: "cyrillic", label: "Cyrillic" },
                                                { value: "devanagari", label: "Devanagari" },
                                                { value: "arabic", label: "Arabic" },
                                                { value: "hebrew", label: "Hebrew" },
                                                { value: "greek", label: "Greek" },
                                                { value: "thai", label: "Thai" }
                                            ]
                                            onOptionSelected: (v) => Theme.lyricsTransliterationTargetScript = v
                                        }
                                    }

                                    SectionTitle {
                                        visible: Theme.lyricsTranslationProvider === "gemini"
                                            || Theme.lyricsRomanizationProvider === "gemini"
                                            || Theme.lyricsTransliterationTargetScript !== "latin"
                                        text: Strings.t("Amuseic.Settings.Lyrics.GeminiSection")
                                        topGap: 6
                                    }

                                    InsetGroup {
                                        visible: Theme.lyricsTranslationProvider === "gemini"
                                            || Theme.lyricsRomanizationProvider === "gemini"
                                            || Theme.lyricsTransliterationTargetScript !== "latin"

                                        ColumnLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 9
                                            Layout.bottomMargin: 9
                                            spacing: 4
                                            Text {
                                                text: Strings.t("Amuseic.Settings.Lyrics.GeminiApiKey")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 13
                                                color: Theme.systemPrimary
                                            }
                                            RowLayout {
                                                Layout.fillWidth: true
                                                spacing: 6
                                                Basic.TextField {
                                                    Layout.fillWidth: true
                                                    text: Theme.lyricsGeminiApiKey
                                                    echoMode: root.showGeminiKey ? TextInput.Normal : TextInput.Password
                                                    placeholderText: "AIza..."
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.calloutSize
                                                    color: Theme.systemPrimary
                                                    onTextEdited: Theme.lyricsGeminiApiKey = text
                                                    background: Rectangle {
                                                        radius: 7
                                                        color: Theme.systemQuinary
                                                        border.width: 1
                                                        border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                    }
                                                }
                                                Rectangle {
                                                    Layout.preferredWidth: 54
                                                    Layout.preferredHeight: 28
                                                    radius: 6
                                                    color: gEyeM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary
                                                    border.width: 1
                                                    border.color: root.groupBorder
                                                    Text {
                                                        anchors.centerIn: parent
                                                        text: root.showGeminiKey ? Strings.t("Amuseic.Settings.Lyrics.Hide") : Strings.t("Amuseic.Settings.Lyrics.Show")
                                                        font.family: Typography.fontFamily
                                                        font.pixelSize: 11
                                                        color: Theme.systemPrimary
                                                    }
                                                    MouseArea {
                                                        id: gEyeM
                                                        anchors.fill: parent
                                                        hoverEnabled: true
                                                        cursorShape: Qt.PointingHandCursor
                                                        onClicked: root.showGeminiKey = !root.showGeminiKey
                                                    }
                                                }
                                            }
                                        }
                                        RowSep {}
                                        PopupSelectRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.GeminiModel")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.GeminiModelDesc")
                                            currentValue: Theme.lyricsGeminiModel
                                            options: [
                                                { value: "gemini-flash-latest", label: "Gemini Flash Latest" },
                                                { value: "gemini-flash-lite-latest", label: "Gemini Flash-Lite Latest" },
                                                { value: "gemini-3.1-pro-preview", label: "Gemini 3.1 Pro Preview" },
                                                { value: "gemini-3.1-flash-lite", label: "Gemini 3.1 Flash-Lite" },
                                                { value: "gemini-3-flash-preview", label: "Gemini 3 Flash Preview" },
                                                { value: "gemini-2.5-flash", label: "Gemini 2.5 Flash" },
                                                { value: "gemini-2.5-pro", label: "Gemini 2.5 Pro" },
                                                { value: "gemini-2.5-flash-lite", label: "Gemini 2.5 Flash-Lite" },
                                                { value: "gemini-2.0-flash", label: "Gemini 2.0 Flash" },
                                                { value: "gemini-2.0-flash-lite", label: "Gemini 2.0 Flash-Lite" },
                                                { value: "gemma-4-31b-it", label: "Gemma 4-31B" },
                                                { value: "gemma-4-26b-a4b-it", label: "Gemma 4-26B MoE" }
                                            ]
                                            onOptionSelected: (v) => Theme.lyricsGeminiModel = v
                                        }
                                        RowSep {}
                                        PopupSelectRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.GeminiRomanizationModel")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.GeminiRomanizationModelDesc")
                                            currentValue: Theme.lyricsGeminiRomanizationModel
                                            options: [
                                                { value: "gemini-flash-latest", label: "Gemini Flash Latest" },
                                                { value: "gemini-flash-lite-latest", label: "Gemini Flash-Lite Latest" },
                                                { value: "gemini-3-flash-preview", label: "Gemini 3 Flash Preview" },
                                                { value: "gemini-3-pro-preview", label: "Gemini 3 Pro Preview" },
                                                { value: "gemini-2.5-flash", label: "Gemini 2.5 Flash" },
                                                { value: "gemini-2.5-pro", label: "Gemini 2.5 Pro" },
                                                { value: "gemini-2.5-flash-lite", label: "Gemini 2.5 Flash-Lite" },
                                                { value: "gemini-2.0-flash", label: "Gemini 2.0 Flash" },
                                                { value: "gemini-2.0-flash-lite", label: "Gemini 2.0 Flash-Lite" },
                                                { value: "gemma-4-31b-it", label: "Gemma 4-31B" },
                                                { value: "gemma-4-26b-a4b-it", label: "Gemma 4-26B MoE" }
                                            ]
                                            onOptionSelected: (v) => Theme.lyricsGeminiRomanizationModel = v
                                        }
                                    }

                                    SectionTitle {
                                        visible: Theme.lyricsTranslationProvider === "openrouter"
                                            || Theme.lyricsRomanizationProvider === "openrouter"
                                            || Theme.lyricsTransliterationTargetScript !== "latin"
                                        text: Strings.t("Amuseic.Settings.Lyrics.OpenRouterSection")
                                        topGap: 6
                                    }

                                    InsetGroup {
                                        visible: Theme.lyricsTranslationProvider === "openrouter"
                                            || Theme.lyricsRomanizationProvider === "openrouter"
                                            || Theme.lyricsTransliterationTargetScript !== "latin"

                                        ColumnLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 9
                                            Layout.bottomMargin: 9
                                            spacing: 4
                                            Text {
                                                text: Strings.t("Amuseic.Settings.Lyrics.OpenRouterApiKey")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 13
                                                color: Theme.systemPrimary
                                            }
                                            RowLayout {
                                                Layout.fillWidth: true
                                                spacing: 6
                                                Basic.TextField {
                                                    Layout.fillWidth: true
                                                    text: Theme.lyricsOpenRouterApiKey
                                                    echoMode: root.showOpenRouterKey ? TextInput.Normal : TextInput.Password
                                                    placeholderText: "sk-or-..."
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.calloutSize
                                                    color: Theme.systemPrimary
                                                    onTextEdited: Theme.lyricsOpenRouterApiKey = text
                                                    background: Rectangle {
                                                        radius: 7
                                                        color: Theme.systemQuinary
                                                        border.width: 1
                                                        border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                    }
                                                }
                                                Rectangle {
                                                    Layout.preferredWidth: 54
                                                    Layout.preferredHeight: 28
                                                    radius: 6
                                                    color: orEyeM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary
                                                    border.width: 1
                                                    border.color: root.groupBorder
                                                    Text {
                                                        anchors.centerIn: parent
                                                        text: root.showOpenRouterKey ? Strings.t("Amuseic.Settings.Lyrics.Hide") : Strings.t("Amuseic.Settings.Lyrics.Show")
                                                        font.family: Typography.fontFamily
                                                        font.pixelSize: 11
                                                        color: Theme.systemPrimary
                                                    }
                                                    MouseArea {
                                                        id: orEyeM
                                                        anchors.fill: parent
                                                        hoverEnabled: true
                                                        cursorShape: Qt.PointingHandCursor
                                                        onClicked: root.showOpenRouterKey = !root.showOpenRouterKey
                                                    }
                                                }
                                            }
                                        }
                                        RowSep {}
                                        ColumnLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 9
                                            Layout.bottomMargin: 9
                                            spacing: 4
                                            Text {
                                                text: Strings.t("Amuseic.Settings.Lyrics.OpenRouterModel")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 13
                                                color: Theme.systemPrimary
                                            }
                                            Basic.TextField {
                                                Layout.fillWidth: true
                                                text: Theme.lyricsOpenRouterModel
                                                placeholderText: "google/gemini-2.0-flash-001"
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.calloutSize
                                                color: Theme.systemPrimary
                                                onTextEdited: Theme.lyricsOpenRouterModel = text
                                                background: Rectangle {
                                                    radius: 7
                                                    color: Theme.systemQuinary
                                                    border.width: 1
                                                    border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                }
                                            }
                                        }
                                    }

                                    SectionTitle {
                                        visible: Theme.lyricsTranslationProvider === "deepl"
                                        text: Strings.t("Amuseic.Settings.Lyrics.DeepLSection")
                                        topGap: 6
                                    }

                                    InsetGroup {
                                        visible: Theme.lyricsTranslationProvider === "deepl"

                                        ColumnLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 9
                                            Layout.bottomMargin: 9
                                            spacing: 4
                                            Text {
                                                text: Strings.t("Amuseic.Settings.Lyrics.DeepLApiKey")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 13
                                                color: Theme.systemPrimary
                                            }
                                            RowLayout {
                                                Layout.fillWidth: true
                                                spacing: 6
                                                Basic.TextField {
                                                    Layout.fillWidth: true
                                                    text: Theme.lyricsDeepLApiKey
                                                    echoMode: root.showDeepLKey ? TextInput.Normal : TextInput.Password
                                                    placeholderText: "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx:fx"
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.calloutSize
                                                    color: Theme.systemPrimary
                                                    onTextEdited: Theme.lyricsDeepLApiKey = text
                                                    background: Rectangle {
                                                        radius: 7
                                                        color: Theme.systemQuinary
                                                        border.width: 1
                                                        border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                    }
                                                }
                                                Rectangle {
                                                    Layout.preferredWidth: 54
                                                    Layout.preferredHeight: 28
                                                    radius: 6
                                                    color: dlEyeM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary
                                                    border.width: 1
                                                    border.color: root.groupBorder
                                                    Text {
                                                        anchors.centerIn: parent
                                                        text: root.showDeepLKey ? Strings.t("Amuseic.Settings.Lyrics.Hide") : Strings.t("Amuseic.Settings.Lyrics.Show")
                                                        font.family: Typography.fontFamily
                                                        font.pixelSize: 11
                                                        color: Theme.systemPrimary
                                                    }
                                                    MouseArea {
                                                        id: dlEyeM
                                                        anchors.fill: parent
                                                        hoverEnabled: true
                                                        cursorShape: Qt.PointingHandCursor
                                                        onClicked: root.showDeepLKey = !root.showDeepLKey
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    InsetGroup {
                                        visible: Theme.lyricsTranslationProvider === "gemini"
                                            || Theme.lyricsTranslationProvider === "openrouter"
                                            || Theme.lyricsRomanizationProvider === "gemini"
                                            || Theme.lyricsRomanizationProvider === "openrouter"

                                        ExpandRow {
                                            title: Strings.t("Amuseic.Settings.Lyrics.AdvancedPrompts")
                                            expanded: root.lyricsPromptsExpanded
                                            onToggled: root.lyricsPromptsExpanded = !root.lyricsPromptsExpanded
                                        }
                                        RowSep { visible: root.lyricsPromptsExpanded }
                                        SwitchRow {
                                            visible: root.lyricsPromptsExpanded
                                            title: Strings.t("Amuseic.Settings.Lyrics.OverrideAiPrompt")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.OverrideAiPromptDesc")
                                            checked: Theme.lyricsOverrideGeminiPrompt
                                            onToggled: (v) => Theme.lyricsOverrideGeminiPrompt = v
                                        }
                                        ColumnLayout {
                                            visible: root.lyricsPromptsExpanded && Theme.lyricsOverrideGeminiPrompt
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.bottomMargin: 9
                                            spacing: 4
                                            Basic.TextField {
                                                Layout.fillWidth: true
                                                text: Theme.lyricsCustomGeminiPrompt
                                                placeholderText: Strings.t("Amuseic.Settings.Lyrics.CustomPromptPlaceholder")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.calloutSize
                                                color: Theme.systemPrimary
                                                onTextEdited: Theme.lyricsCustomGeminiPrompt = text
                                                background: Rectangle {
                                                    radius: 7
                                                    color: Theme.systemQuinary
                                                    border.width: 1
                                                    border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                }
                                            }
                                        }
                                        RowSep { visible: root.lyricsPromptsExpanded }
                                        SwitchRow {
                                            visible: root.lyricsPromptsExpanded
                                            title: Strings.t("Amuseic.Settings.Lyrics.OverrideAiRomanizePrompt")
                                            subtitle: Strings.t("Amuseic.Settings.Lyrics.OverrideAiRomanizePromptDesc")
                                            checked: Theme.lyricsOverrideGeminiRomanizePrompt
                                            onToggled: (v) => Theme.lyricsOverrideGeminiRomanizePrompt = v
                                        }
                                        ColumnLayout {
                                            visible: root.lyricsPromptsExpanded && Theme.lyricsOverrideGeminiRomanizePrompt
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.bottomMargin: 9
                                            spacing: 4
                                            Basic.TextField {
                                                Layout.fillWidth: true
                                                text: Theme.lyricsCustomGeminiRomanizePrompt
                                                placeholderText: Strings.t("Amuseic.Settings.Lyrics.CustomRomanizePromptPlaceholder")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.calloutSize
                                                color: Theme.systemPrimary
                                                onTextEdited: Theme.lyricsCustomGeminiRomanizePrompt = text
                                                background: Rectangle {
                                                    radius: 7
                                                    color: Theme.systemQuinary
                                                    border.width: 1
                                                    border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                }
                                            }
                                        }
                                    }
                                }

                                // 5. APPEARANCE (Theme & Accent, Visual Effects, Accessibility)
                                ColumnLayout {
                                    visible: root.activeSection === "appearance"
                                    Layout.fillWidth: true
                                    spacing: 10

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Appearance.ThemeSection") }

                                    InsetGroup {
                                        RowLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 10
                                            Layout.bottomMargin: 10
                                            spacing: 12

                                            Text {
                                                Layout.fillWidth: true
                                                text: Strings.t("Amuseic.Settings.Appearance.ThemeMode")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 13
                                                color: Theme.systemPrimary
                                            }

                                            Rectangle {
                                                Layout.preferredWidth: 186
                                                Layout.preferredHeight: 26
                                                radius: 7
                                                color: Theme.isDark ? "#1affffff" : "#12000000"

                                                RowLayout {
                                                    anchors.fill: parent
                                                    anchors.margins: 2
                                                    spacing: 2

                                                    SegmentBtn { label: Strings.t("Amuseic.Settings.Appearance.Auto"); value: "auto" }
                                                    SegmentBtn { label: Strings.t("Amuseic.Settings.Appearance.Light"); value: "light" }
                                                    SegmentBtn { label: Strings.t("Amuseic.Settings.Appearance.Dark"); value: "dark" }
                                                }
                                            }
                                        }

                                        RowSep {}

                                        RowLayout {
                                            Layout.fillWidth: true
                                            Layout.leftMargin: 14
                                            Layout.rightMargin: 14
                                            Layout.topMargin: 10
                                            Layout.bottomMargin: 10
                                            spacing: 12

                                            Text {
                                                Layout.fillWidth: true
                                                text: Strings.t("Amuseic.Settings.Appearance.AccentColor")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: 13
                                                color: Theme.systemPrimary
                                            }

                                            RowLayout {
                                                spacing: 8
                                                SwatchDot { preset: "blue"; dotColor: "#0a84ff" }
                                                SwatchDot { preset: "pink"; dotColor: "#fa233b" }
                                                SwatchDot { preset: "purple"; dotColor: "#af52de" }
                                                SwatchDot { preset: "orange"; dotColor: "#ff9500" }
                                                SwatchDot { preset: "green"; dotColor: "#34c759" }
                                                SwatchDot { preset: "teal"; dotColor: "#30b0c7" }
                                            }
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Appearance.VisualEffectsSection"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Appearance.AmbientTint")
                                            subtitle: Strings.t("Amuseic.Settings.Appearance.AmbientTintDesc")
                                            checked: Theme.ambientPageTint
                                            onToggled: (v) => Theme.ambientPageTint = v
                                        }
                                        RowSep {}
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.General.AnimatedArt")
                                            subtitle: Strings.t("Amuseic.Settings.General.AnimatedArtDesc")
                                            checked: Theme.animatedArt
                                            onToggled: (v) => Theme.animatedArt = v
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Appearance.AccessibilitySection"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Appearance.IncreaseContrast")
                                            subtitle: Strings.t("Amuseic.Settings.Appearance.IncreaseContrastDesc")
                                            checked: Theme.increasedContrast
                                            onToggled: (v) => Theme.increasedContrast = v
                                        }
                                        RowSep {}
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Appearance.ReduceMotion")
                                            subtitle: Strings.t("Amuseic.Settings.Appearance.ReduceMotionDesc")
                                            checked: Theme.reducedMotion
                                            onToggled: (v) => Theme.reducedMotion = v
                                        }
                                    }
                                }

                                // 6. INTEGRATIONS (Discord Rich Presence, Last.fm Scrobbling, Android Client Wrapper)
                                ColumnLayout {
                                    id: integrationsCol
                                    visible: root.activeSection === "integrations"
                                    Layout.fillWidth: true
                                    spacing: 10

                                    function previewLine(tpl) {
                                        const t = root.currentTrackTitle.length > 0 ? root.currentTrackTitle : "Blinding Lights"
                                        const a = root.currentTrackArtist.length > 0 ? root.currentTrackArtist : "The Weeknd"
                                        const alb = root.currentTrackAlbum.length > 0 ? root.currentTrackAlbum : "After Hours"
                                        return (tpl || "").replace(/\{title\}/g, t).replace(/\{artist\}/g, a).replace(/\{album\}/g, alb)
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Integrations.DiscordSection") }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Integrations.DiscordEnable")
                                            subtitle: Strings.t("Amuseic.Settings.Integrations.StatusLabel", { status: root.discordRpcStatus })
                                            checked: Theme.discordRpcEnabled
                                            onToggled: (v) => {
                                                Theme.discordRpcEnabled = v
                                                root.integrationsChanged()
                                            }
                                        }

                                        RowSep { visible: Theme.discordRpcEnabled }

                                        // Live Discord RPC Preview Card
                                        Item {
                                            visible: Theme.discordRpcEnabled
                                            Layout.fillWidth: true
                                            implicitHeight: rpcPreviewBox.implicitHeight + 20

                                            Rectangle {
                                                id: rpcPreviewBox
                                                anchors.fill: parent
                                                anchors.margins: 10
                                                implicitHeight: rpcPrevRow.implicitHeight + 20
                                                radius: 10
                                                color: Theme.isDark ? "#232428" : "#f2f3f5"
                                                border.width: 1
                                                border.color: Theme.glassMaterialInnerStroke

                                                RowLayout {
                                                    id: rpcPrevRow
                                                    anchors.fill: parent
                                                    anchors.margins: 10
                                                    spacing: 12

                                                    ArtworkImage {
                                                        visible: Theme.discordShowArtwork
                                                        Layout.preferredWidth: 52
                                                        Layout.preferredHeight: 52
                                                        cornerRadius: 8
                                                        sourceUrl: root.currentTrackArtwork
                                                    }

                                                    ColumnLayout {
                                                        Layout.fillWidth: true
                                                        spacing: 2

                                                        Text {
                                                            text: (Theme.discordActivityType === 0 ? "PLAYING " : "LISTENING TO ") + "AMuseic"
                                                            font.family: Typography.fontFamily
                                                            font.pixelSize: 10
                                                            font.weight: Font.Bold
                                                            color: Theme.systemSecondary
                                                        }

                                                        Text {
                                                            Layout.fillWidth: true
                                                            text: integrationsCol.previewLine(Theme.discordDetailsFormat)
                                                            elide: Text.ElideRight
                                                            font.family: Typography.fontFamily
                                                            font.pixelSize: Typography.bodySize
                                                            font.weight: Font.DemiBold
                                                            color: Theme.systemPrimary
                                                        }

                                                        Text {
                                                            Layout.fillWidth: true
                                                            text: integrationsCol.previewLine(Theme.discordStateFormat)
                                                            elide: Text.ElideRight
                                                            font.family: Typography.fontFamily
                                                            font.pixelSize: Typography.subheadSize
                                                            color: Theme.systemSecondary
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        RowSep { visible: Theme.discordRpcEnabled }

                                        SwitchRow {
                                            visible: Theme.discordRpcEnabled
                                            title: Strings.t("Amuseic.Settings.Integrations.DiscordShowArtwork")
                                            checked: Theme.discordShowArtwork
                                            onToggled: (v) => { Theme.discordShowArtwork = v; root.integrationsChanged() }
                                        }
                                        RowSep { visible: Theme.discordRpcEnabled }
                                        SwitchRow {
                                            visible: Theme.discordRpcEnabled
                                            title: Strings.t("Amuseic.Settings.Integrations.DiscordShowTimestamps")
                                            checked: Theme.discordShowTimestamps
                                            onToggled: (v) => { Theme.discordShowTimestamps = v; root.integrationsChanged() }
                                        }
                                        RowSep { visible: Theme.discordRpcEnabled }
                                        SwitchRow {
                                            visible: Theme.discordRpcEnabled
                                            title: Strings.t("Amuseic.Settings.Integrations.DiscordShowButton")
                                            checked: Theme.discordShowButton
                                            onToggled: (v) => { Theme.discordShowButton = v; root.integrationsChanged() }
                                        }
                                        RowSep { visible: Theme.discordRpcEnabled }
                                        SwitchRow {
                                            visible: Theme.discordRpcEnabled
                                            title: Strings.t("Amuseic.Settings.Integrations.DiscordShowWhenPaused")
                                            checked: Theme.discordShowWhenPaused
                                            onToggled: (v) => { Theme.discordShowWhenPaused = v; root.integrationsChanged() }
                                        }

                                        RowSep { visible: Theme.discordRpcEnabled }

                                        ExpandRow {
                                            visible: Theme.discordRpcEnabled
                                            title: Strings.t("Amuseic.Settings.Integrations.DiscordCustomizeSection")
                                            expanded: root.discordAdvancedExpanded
                                            onToggled: root.discordAdvancedExpanded = !root.discordAdvancedExpanded
                                        }

                                        RowSep { visible: Theme.discordRpcEnabled && root.discordAdvancedExpanded }

                                        ColumnLayout {
                                            visible: Theme.discordRpcEnabled && root.discordAdvancedExpanded
                                            Layout.fillWidth: true
                                            Layout.margins: 14
                                            spacing: 10

                                            Text {
                                                text: Strings.t("Amuseic.Settings.Integrations.DiscordVariablesHint")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.caption1Size
                                                color: Theme.systemTertiary
                                            }

                                            ColumnLayout {
                                                Layout.fillWidth: true
                                                spacing: 4
                                                Text {
                                                    text: Strings.t("Amuseic.Settings.Integrations.DiscordDetailsLine")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.subheadSize
                                                    font.weight: Font.Medium
                                                    color: Theme.systemSecondary
                                                }
                                                Basic.TextField {
                                                    Layout.fillWidth: true
                                                    text: Theme.discordDetailsFormat
                                                    placeholderText: "{title}"
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.calloutSize
                                                    color: Theme.systemPrimary
                                                    onTextEdited: {
                                                        Theme.discordDetailsFormat = text
                                                        root.integrationsChanged()
                                                    }
                                                    background: Rectangle {
                                                        radius: 7
                                                        color: Theme.systemQuinary
                                                        border.width: 1
                                                        border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                    }
                                                }
                                            }

                                            ColumnLayout {
                                                Layout.fillWidth: true
                                                spacing: 4
                                                Text {
                                                    text: Strings.t("Amuseic.Settings.Integrations.DiscordStateLine")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.subheadSize
                                                    font.weight: Font.Medium
                                                    color: Theme.systemSecondary
                                                }
                                                Basic.TextField {
                                                    Layout.fillWidth: true
                                                    text: Theme.discordStateFormat
                                                    placeholderText: "{artist} — {album}"
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.calloutSize
                                                    color: Theme.systemPrimary
                                                    onTextEdited: {
                                                        Theme.discordStateFormat = text
                                                        root.integrationsChanged()
                                                    }
                                                    background: Rectangle {
                                                        radius: 7
                                                        color: Theme.systemQuinary
                                                        border.width: 1
                                                        border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                    }
                                                }
                                            }

                                            ColumnLayout {
                                                Layout.fillWidth: true
                                                spacing: 4
                                                Text {
                                                    text: Strings.t("Amuseic.Settings.Integrations.DiscordArtworkTooltip")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.subheadSize
                                                    font.weight: Font.Medium
                                                    color: Theme.systemSecondary
                                                }
                                                Basic.TextField {
                                                    Layout.fillWidth: true
                                                    text: Theme.discordLargeTextFormat
                                                    placeholderText: "{album}"
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.calloutSize
                                                    color: Theme.systemPrimary
                                                    onTextEdited: {
                                                        Theme.discordLargeTextFormat = text
                                                        root.integrationsChanged()
                                                    }
                                                    background: Rectangle {
                                                        radius: 7
                                                        color: Theme.systemQuinary
                                                        border.width: 1
                                                        border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                    }
                                                }
                                            }

                                            RowLayout {
                                                Layout.fillWidth: true
                                                spacing: 8
                                                Text {
                                                    Layout.fillWidth: true
                                                    text: Strings.t("Amuseic.Settings.Integrations.DiscordActivityType")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.bodySize
                                                    color: Theme.systemPrimary
                                                }
                                                Repeater {
                                                    model: [
                                                        { id: 2, label: Strings.t("Amuseic.Settings.Integrations.DiscordListening") },
                                                        { id: 0, label: Strings.t("Amuseic.Settings.Integrations.DiscordPlaying") }
                                                    ]
                                                    delegate: Rectangle {
                                                        required property var modelData
                                                        readonly property bool sel: Theme.discordActivityType === modelData.id
                                                        width: actTxt.implicitWidth + 20
                                                        height: 26
                                                        radius: 13
                                                        color: sel ? Theme.accentColor : Theme.systemQuinary
                                                        Text {
                                                            id: actTxt
                                                            anchors.centerIn: parent
                                                            text: modelData.label
                                                            font.family: Typography.fontFamily
                                                            font.pixelSize: Typography.subheadSize
                                                            font.weight: sel ? Font.DemiBold : Font.Medium
                                                            color: sel ? "#ffffff" : Theme.systemPrimary
                                                        }
                                                        MouseArea {
                                                            anchors.fill: parent
                                                            cursorShape: Qt.PointingHandCursor
                                                            onClicked: {
                                                                Theme.discordActivityType = modelData.id
                                                                root.integrationsChanged()
                                                            }
                                                        }
                                                    }
                                                }
                                            }

                                            ColumnLayout {
                                                Layout.fillWidth: true
                                                spacing: 4
                                                Text {
                                                    text: Strings.t("Amuseic.Settings.Integrations.DiscordCustomAppId")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.subheadSize
                                                    font.weight: Font.Medium
                                                    color: Theme.systemSecondary
                                                }
                                                Basic.TextField {
                                                    Layout.fillWidth: true
                                                    text: Theme.discordClientId
                                                    placeholderText: Strings.t("Amuseic.Settings.Integrations.DiscordCustomAppIdPlaceholder")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.calloutSize
                                                    color: Theme.systemPrimary
                                                    onTextEdited: {
                                                        Theme.discordClientId = text
                                                        root.integrationsChanged()
                                                    }
                                                    background: Rectangle {
                                                        radius: 7
                                                        color: Theme.systemQuinary
                                                        border.width: 1
                                                        border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Integrations.LastfmSection"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Integrations.LastfmEnable")
                                            subtitle: Strings.t("Amuseic.Settings.Integrations.StatusLabel", { status: root.lastfmStatus })
                                            checked: Theme.lastfmEnabled
                                            onToggled: (v) => {
                                                Theme.lastfmEnabled = v
                                                root.integrationsChanged()
                                            }
                                        }

                                        RowSep { visible: Theme.lastfmEnabled }

                                        ColumnLayout {
                                            visible: Theme.lastfmEnabled
                                            Layout.fillWidth: true
                                            Layout.margins: 14
                                            spacing: 10

                                            ColumnLayout {
                                                Layout.fillWidth: true
                                                spacing: 4
                                                Text {
                                                    text: Strings.t("Amuseic.Settings.Integrations.LastfmApiKey")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.subheadSize
                                                    font.weight: Font.Medium
                                                    color: Theme.systemSecondary
                                                }
                                                Basic.TextField {
                                                    Layout.fillWidth: true
                                                    text: Theme.lastfmApiKey
                                                    placeholderText: Strings.t("Amuseic.Settings.Integrations.LastfmApiKeyPlaceholder")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.calloutSize
                                                    color: Theme.systemPrimary
                                                    onTextEdited: {
                                                        Theme.lastfmApiKey = text
                                                        root.integrationsChanged()
                                                    }
                                                    background: Rectangle {
                                                        radius: 7
                                                        color: Theme.systemQuinary
                                                        border.width: 1
                                                        border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                    }
                                                }
                                            }

                                            ColumnLayout {
                                                Layout.fillWidth: true
                                                spacing: 4
                                                Text {
                                                    text: Strings.t("Amuseic.Settings.Integrations.LastfmSharedSecret")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.subheadSize
                                                    font.weight: Font.Medium
                                                    color: Theme.systemSecondary
                                                }
                                                Basic.TextField {
                                                    Layout.fillWidth: true
                                                    text: Theme.lastfmApiSecret
                                                    echoMode: TextInput.Password
                                                    placeholderText: Strings.t("Amuseic.Settings.Integrations.LastfmSharedSecretPlaceholder")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.calloutSize
                                                    color: Theme.systemPrimary
                                                    onTextEdited: {
                                                        Theme.lastfmApiSecret = text
                                                        root.integrationsChanged()
                                                    }
                                                    background: Rectangle {
                                                        radius: 7
                                                        color: Theme.systemQuinary
                                                        border.width: 1
                                                        border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                    }
                                                }
                                            }

                                            RowLayout {
                                                Layout.fillWidth: true
                                                spacing: 8

                                                Rectangle {
                                                    visible: Theme.lastfmSessionKey.length === 0
                                                    width: lfmConnTxt.implicitWidth + 24
                                                    height: 30
                                                    radius: 15
                                                    color: Theme.systemRed
                                                    Text {
                                                        id: lfmConnTxt
                                                        anchors.centerIn: parent
                                                        text: Strings.t("Amuseic.Settings.Integrations.LastfmConnect")
                                                        font.family: Typography.fontFamily
                                                        font.pixelSize: Typography.subheadSize
                                                        font.weight: Font.DemiBold
                                                        color: "#ffffff"
                                                    }
                                                    MouseArea {
                                                        anchors.fill: parent
                                                        cursorShape: Qt.PointingHandCursor
                                                        onClicked: root.startLastfmAuthRequested(Theme.lastfmApiKey, Theme.lastfmApiSecret)
                                                    }
                                                }

                                                Rectangle {
                                                    visible: root.lastfmPendingToken.length > 0 && Theme.lastfmSessionKey.length === 0
                                                    width: lfmDoneTxt.implicitWidth + 24
                                                    height: 30
                                                    radius: 15
                                                    color: Theme.accentColor
                                                    Text {
                                                        id: lfmDoneTxt
                                                        anchors.centerIn: parent
                                                        text: Strings.t("Amuseic.Settings.Integrations.LastfmCompleteAuth")
                                                        font.family: Typography.fontFamily
                                                        font.pixelSize: Typography.subheadSize
                                                        font.weight: Font.DemiBold
                                                        color: "#ffffff"
                                                    }
                                                    MouseArea {
                                                        anchors.fill: parent
                                                        cursorShape: Qt.PointingHandCursor
                                                        onClicked: root.completeLastfmAuthRequested(Theme.lastfmApiKey, Theme.lastfmApiSecret, root.lastfmPendingToken)
                                                    }
                                                }

                                                Rectangle {
                                                    visible: Theme.lastfmSessionKey.length > 0
                                                    width: lfmDiscTxt.implicitWidth + 24
                                                    height: 30
                                                    radius: 15
                                                    color: Theme.systemQuinary
                                                    Text {
                                                        id: lfmDiscTxt
                                                        anchors.centerIn: parent
                                                        text: Strings.t("Amuseic.Settings.Integrations.LastfmDisconnect") + (Theme.lastfmUsername.length > 0 ? (" (" + Theme.lastfmUsername + ")") : "")
                                                        font.family: Typography.fontFamily
                                                        font.pixelSize: Typography.subheadSize
                                                        font.weight: Font.Medium
                                                        color: Theme.destructiveColor
                                                    }
                                                    MouseArea {
                                                        anchors.fill: parent
                                                        cursorShape: Qt.PointingHandCursor
                                                        onClicked: root.disconnectLastfmRequested()
                                                    }
                                                }

                                                Item { Layout.fillWidth: true }
                                            }

                                            RowLayout {
                                                Layout.fillWidth: true
                                                spacing: 8
                                                Text {
                                                    Layout.fillWidth: true
                                                    text: Strings.t("Amuseic.Settings.Integrations.LastfmThreshold")
                                                    font.family: Typography.fontFamily
                                                    font.pixelSize: Typography.bodySize
                                                    color: Theme.systemPrimary
                                                }
                                                Repeater {
                                                    model: [50, 75, 90]
                                                    delegate: Rectangle {
                                                        required property int modelData
                                                        readonly property bool sel: Theme.lastfmScrobblePercent === modelData
                                                        width: 48
                                                        height: 26
                                                        radius: 13
                                                        color: sel ? Theme.accentColor : Theme.systemQuinary
                                                        Text {
                                                            anchors.centerIn: parent
                                                            text: modelData + "%"
                                                            font.family: Typography.fontFamily
                                                            font.pixelSize: Typography.subheadSize
                                                            font.weight: sel ? Font.DemiBold : Font.Medium
                                                            color: sel ? "#ffffff" : Theme.systemPrimary
                                                        }
                                                        MouseArea {
                                                            anchors.fill: parent
                                                            cursorShape: Qt.PointingHandCursor
                                                            onClicked: {
                                                                Theme.lastfmScrobblePercent = modelData
                                                                root.integrationsChanged()
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Integrations.WrapperSection"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Integrations.WrapperEnable")
                                            subtitle: Strings.t("Amuseic.Settings.Integrations.StatusLabel", {
                                                status: Theme.wrapperEnabled
                                                    ? root.wrapperStatus
                                                    : Strings.t("Amuseic.Settings.Integrations.WrapperDisabled")
                                            })
                                            checked: Theme.wrapperEnabled
                                            onToggled: (v) => {
                                                Theme.wrapperEnabled = v
                                                root.integrationsChanged()
                                            }
                                        }

                                        RowSep { visible: Theme.wrapperEnabled }

                                        ColumnLayout {
                                            visible: Theme.wrapperEnabled
                                            Layout.fillWidth: true
                                            Layout.margins: 14
                                            spacing: 8

                                            Text {
                                                Layout.fillWidth: true
                                                text: Strings.t("Amuseic.Settings.Integrations.WrapperDescription")
                                                wrapMode: Text.Wrap
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.caption1Size
                                                color: Theme.systemTertiary
                                            }

                                            Text {
                                                text: Strings.t("Amuseic.Settings.Integrations.WrapperUrl")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.subheadSize
                                                font.weight: Font.Medium
                                                color: Theme.systemSecondary
                                            }

                                            Basic.TextField {
                                                Layout.fillWidth: true
                                                text: Theme.wrapperUrl
                                                placeholderText: Strings.t("Amuseic.Settings.Integrations.WrapperUrlPlaceholder")
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.calloutSize
                                                color: Theme.systemPrimary
                                                onTextEdited: {
                                                    Theme.wrapperUrl = text
                                                    root.integrationsChanged()
                                                }
                                                background: Rectangle {
                                                    radius: 7
                                                    color: Theme.systemQuinary
                                                    border.width: 1
                                                    border.color: parent.activeFocus ? Theme.accentColor : Theme.glassMaterialInnerStroke
                                                }
                                            }

                                            Text {
                                                Layout.fillWidth: true
                                                text: Strings.t("Amuseic.Settings.Integrations.WrapperUrlHint")
                                                wrapMode: Text.Wrap
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.caption1Size
                                                color: Theme.systemTertiary
                                            }

                                            Text {
                                                visible: root.wrapperStatus.startsWith("Configuration error")
                                                Layout.fillWidth: true
                                                text: root.wrapperStatus
                                                wrapMode: Text.Wrap
                                                font.family: Typography.fontFamily
                                                font.pixelSize: Typography.caption1Size
                                                color: Theme.destructiveColor
                                            }
                                        }
                                    }
                                }

                                // 7. ADVANCED (Storage & Cache, Reset)
                                ColumnLayout {
                                    visible: root.activeSection === "advanced"
                                    Layout.fillWidth: true
                                    spacing: 10

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Advanced.StorageAndCache") }

                                    InsetGroup {
                                        ButtonRow {
                                            title: Strings.t("Amuseic.Settings.Advanced.ResetArtworkCache")
                                            subtitle: root.cacheFeedback.length > 0
                                                ? root.cacheFeedback
                                                : Strings.t("Amuseic.Settings.Advanced.ResetArtworkCacheDesc")
                                            buttonText: Strings.t("Amuseic.Settings.Advanced.ResetCache")
                                            onTriggered: {
                                                root.clearCacheRequested()
                                                root.cacheFeedback = Strings.t("Amuseic.Settings.Advanced.ArtworkCacheCleared")
                                            }
                                        }
                                        RowSep { visible: root.singAvailable }
                                        ButtonRow {
                                            visible: root.singAvailable
                                            title: Strings.t("Amuseic.Settings.Advanced.SingModelCache")
                                            subtitle: Strings.t("Amuseic.Settings.Advanced.SingModelCacheDesc")
                                            buttonText: Strings.t("Amuseic.Settings.Advanced.RemoveCache")
                                            onTriggered: root.disableSingRequested(true)
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Advanced.SongCacheSection"); topGap: 6 }

                                    InsetGroup {
                                        SwitchRow {
                                            title: Strings.t("Amuseic.Settings.Advanced.SongCacheEnable")
                                            subtitle: Strings.t("Amuseic.Settings.Advanced.SongCacheEnableDesc")
                                            checked: Theme.songCacheEnabled
                                            onToggled: (v) => root.songCacheSettingsChanged(v, Theme.songCacheMaxMb)
                                        }
                                        RowSep {}
                                        PopupSelectRow {
                                            title: Strings.t("Amuseic.Settings.Advanced.SongCacheLimit")
                                            subtitle: Strings.t("Amuseic.Settings.Advanced.SongCacheLimitDesc")
                                            currentValue: String(Theme.songCacheMaxMb)
                                            options: [
                                                { value: "256", label: "256 MB" },
                                                { value: "512", label: "512 MB" },
                                                { value: "1024", label: "1 GB" },
                                                { value: "2048", label: "2 GB" },
                                                { value: "5120", label: "5 GB" }
                                            ]
                                            onOptionSelected: (v) => root.songCacheSettingsChanged(Theme.songCacheEnabled, parseInt(v) || 512)
                                        }
                                        RowSep {}
                                        ButtonRow {
                                            title: Strings.t("Amuseic.Settings.Advanced.ClearSongCache")
                                            subtitle: (root.offlineStats.cache_track_count || 0) + " " + Strings.t("Amuseic.Offline.SongsUnit") + " · " + root.formatBytes(root.offlineStats.cache_used_bytes || 0)
                                            buttonText: Strings.t("Amuseic.Settings.Advanced.ClearCacheBtn")
                                            onTriggered: root.clearSongCacheRequested()
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Amuseic.Settings.Advanced.OfflineDownloadsSection"); topGap: 6 }

                                    InsetGroup {
                                        ButtonRow {
                                            title: Strings.t("Amuseic.Settings.Advanced.OfflineStatusTitle")
                                            subtitle: {
                                                const count = root.offlineStats.offline_track_count || 0
                                                const used = root.formatBytes(root.offlineStats.offline_used_bytes || 0)
                                                const days = (typeof root.offlineStats.days_remaining === "number") ? root.offlineStats.days_remaining : 30
                                                const base = count + " " + Strings.t("Amuseic.Offline.SongsUnit") + " · " + used + " · " + days + "d / 30d"
                                                return root.offlineStatusMessage.length > 0 ? (base + " — " + root.offlineStatusMessage) : base
                                            }
                                            buttonText: Strings.t("Amuseic.Settings.Advanced.VerifyOnlineBtn")
                                            onTriggered: root.verifyOfflineLeaseRequested()
                                        }
                                        RowSep { visible: (root.offlineStats.offline_track_count || 0) > 0 }
                                        ButtonRow {
                                            visible: (root.offlineStats.offline_track_count || 0) > 0
                                            title: Strings.t("Amuseic.Settings.Advanced.RemoveAllDownloads")
                                            subtitle: Strings.t("Amuseic.Settings.Advanced.RemoveAllDownloadsDesc")
                                            buttonText: Strings.t("Amuseic.Settings.Advanced.RemoveAllBtn")
                                            onTriggered: root.clearAllOfflineDownloadsRequested()
                                        }
                                    }

                                    SectionTitle { text: Strings.t("Reset"); topGap: 6 }

                                    InsetGroup {
                                        ButtonRow {
                                            title: Strings.t("Amuseic.Settings.Advanced.ResetAllPreferences")
                                            subtitle: Strings.t("Amuseic.Settings.Advanced.ResetAllPreferencesDesc")
                                            buttonText: Strings.t("Amuseic.Settings.Advanced.ResetDefaults")
                                            onTriggered: Theme.resetDefaults()
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Rectangle {
            anchors.fill: parent
            radius: 12
            color: "transparent"
            border.width: 1
            border.color: Theme.isDark ? "#26ffffff" : "#1f000000"
        }
    }


    component InsetGroup: Rectangle {
        default property alias groupContent: innerCol.data
        Layout.fillWidth: true
        implicitHeight: innerCol.implicitHeight
        radius: 10
        color: root.groupBg
        border.width: 1
        border.color: root.groupBorder

        ColumnLayout {
            id: innerCol
            anchors.left: parent.left
            anchors.right: parent.right
            spacing: 0
        }
    }

    component RowSep: Rectangle {
        Layout.fillWidth: true
        Layout.leftMargin: 14
        Layout.preferredHeight: 1
        color: root.rowDivider
    }

    component SectionTitle: Text {
        property real topGap: 0
        font.family: Typography.fontFamily
        font.pixelSize: 12
        font.weight: Font.DemiBold
        color: Theme.systemSecondary
        Layout.leftMargin: 4
        Layout.topMargin: topGap
    }

    component ExpandRow: Rectangle {
        property string title: ""
        property bool expanded: false
        signal toggled()
        Layout.fillWidth: true
        Layout.preferredHeight: 36
        color: expMouse.containsMouse ? (Theme.isDark ? "#0affffff" : "#06000000") : "transparent"

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 14
            anchors.rightMargin: 14
            spacing: 8

            Text {
                Layout.fillWidth: true
                text: title
                font.family: Typography.fontFamily
                font.pixelSize: 12
                font.weight: Font.Medium
                color: Theme.systemSecondary
            }

            Text {
                text: expanded ? "⌄" : "›"
                font.family: Typography.fontFamily
                font.pixelSize: 14
                font.weight: Font.Medium
                color: Theme.systemTertiary
            }
        }

        MouseArea {
            id: expMouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: toggled()
        }
    }

    component NavTab: Rectangle {
        property string label: ""
        property string sectionId: ""
        property string iconSource: ""
        readonly property bool selected: root.activeSection === sectionId
        Layout.fillWidth: true
        Layout.preferredHeight: 30
        radius: 6
        color: selected
            ? (Theme.isDark ? "#24ffffff" : "#14000000")
            : (tabM.containsMouse ? (Theme.isDark ? "#10ffffff" : "#08000000") : "transparent")

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 10
            anchors.rightMargin: 8
            spacing: 8

            SvgIcon {
                visible: iconSource.length > 0
                width: 15
                height: 15
                iconWidth: 15
                iconHeight: 15
                source: iconSource
                iconColor: selected ? Theme.accentColor : Theme.systemSecondary
            }

            Text {
                Layout.fillWidth: true
                text: label
                font.family: Typography.fontFamily
                font.pixelSize: 13
                font.weight: selected ? Font.DemiBold : Font.Normal
                color: selected ? Theme.systemPrimary : Theme.systemSecondary
                elide: Text.ElideRight
            }
        }

        MouseArea {
            id: tabM
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: root.activeSection = sectionId
        }
    }

    component SortableListRow: ColumnLayout {
        id: sortRow
        property string title: ""
        property string subtitle: ""
        property string addButtonText: "Add"
        property string csvOrder: ""
        property var allItems: []
        signal orderUpdated(string csv)
        Layout.fillWidth: true
        Layout.leftMargin: 14
        Layout.rightMargin: 14
        Layout.topMargin: 9
        Layout.bottomMargin: 9
        spacing: 8

        readonly property var activeList: {
            const raw = (csvOrder || "").split(",").map(x => x.trim()).filter(x => x.length > 0)
            const out = []
            for (let i = 0; i < raw.length; i++) {
                const v = raw[i]
                if (out.indexOf(v) === -1) out.push(v)
            }
            return out
        }

        readonly property var availableToAdd: {
            const act = activeList
            const out = []
            for (let i = 0; i < allItems.length; i++) {
                if (act.indexOf(allItems[i].value) === -1) out.push(allItems[i])
            }
            return out
        }

        function labelFor(val) {
            for (let i = 0; i < allItems.length; i++) {
                if (allItems[i].value === val) return allItems[i].label
            }
            return val
        }

        function moveItem(idx, delta) {
            const arr = activeList.slice()
            const target = idx + delta
            if (target < 0 || target >= arr.length) return
            const tmp = arr[idx]
            arr[idx] = arr[target]
            arr[target] = tmp
            orderUpdated(arr.join(","))
        }

        function removeItem(idx) {
            const arr = activeList.slice()
            if (arr.length <= 1) return
            arr.splice(idx, 1)
            orderUpdated(arr.join(","))
        }

        function addItem(val) {
            const arr = activeList.slice()
            if (arr.indexOf(val) === -1) {
                arr.push(val)
                orderUpdated(arr.join(","))
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2
                Text {
                    Layout.fillWidth: true
                    text: sortRow.title
                    font.family: Typography.fontFamily
                    font.pixelSize: 13
                    color: Theme.systemPrimary
                }
                Text {
                    visible: sortRow.subtitle.length > 0
                    Layout.fillWidth: true
                    text: sortRow.subtitle
                    wrapMode: Text.WordWrap
                    font.family: Typography.fontFamily
                    font.pixelSize: 11
                    color: Theme.systemTertiary
                }
            }

            Rectangle {
                id: addBtn
                visible: sortRow.availableToAdd.length > 0
                Layout.preferredWidth: addLbl.implicitWidth + 18
                Layout.preferredHeight: 24
                radius: 6
                color: addM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary
                border.width: 1
                border.color: root.groupBorder

                Text {
                    id: addLbl
                    anchors.centerIn: parent
                    text: "+ " + sortRow.addButtonText
                    font.family: Typography.fontFamily
                    font.pixelSize: 11
                    font.weight: Font.Medium
                    color: Theme.systemPrimary
                }

                MouseArea {
                    id: addM
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: addMenu.open()
                }

                Menu {
                    id: addMenu
                    y: addBtn.height + 4
                    Repeater {
                        model: sortRow.availableToAdd
                        MenuItem {
                            required property var modelData
                            text: modelData.label
                            onTriggered: sortRow.addItem(modelData.value)
                        }
                    }
                }
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 4

            Repeater {
                model: sortRow.activeList
                Rectangle {
                    required property string modelData
                    required property int index
                    Layout.fillWidth: true
                    height: 30
                    radius: 6
                    color: Theme.isDark ? "#12ffffff" : "#0a000000"
                    border.width: 1
                    border.color: root.groupBorder

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 10
                        anchors.rightMargin: 6
                        spacing: 6

                        Text {
                            text: (index + 1) + "."
                            font.family: Typography.fontFamily
                            font.pixelSize: 11
                            font.weight: Font.DemiBold
                            color: Theme.systemTertiary
                        }

                        Text {
                            Layout.fillWidth: true
                            text: sortRow.labelFor(modelData)
                            font.family: Typography.fontFamily
                            font.pixelSize: 12
                            color: Theme.systemPrimary
                            elide: Text.ElideRight
                        }

                        Rectangle {
                            width: 22
                            height: 22
                            radius: 4
                            opacity: index > 0 ? 1.0 : 0.3
                            color: upM.containsMouse && index > 0 ? Theme.systemQuaternary : "transparent"
                            Text {
                                anchors.centerIn: parent
                                text: "↑"
                                font.pixelSize: 12
                                color: Theme.systemPrimary
                            }
                            MouseArea {
                                id: upM
                                anchors.fill: parent
                                enabled: index > 0
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: sortRow.moveItem(index, -1)
                            }
                        }

                        Rectangle {
                            width: 22
                            height: 22
                            radius: 4
                            opacity: index < sortRow.activeList.length - 1 ? 1.0 : 0.3
                            color: dnM.containsMouse && index < sortRow.activeList.length - 1 ? Theme.systemQuaternary : "transparent"
                            Text {
                                anchors.centerIn: parent
                                text: "↓"
                                font.pixelSize: 12
                                color: Theme.systemPrimary
                            }
                            MouseArea {
                                id: dnM
                                anchors.fill: parent
                                enabled: index < sortRow.activeList.length - 1
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: sortRow.moveItem(index, 1)
                            }
                        }

                        Rectangle {
                            width: 22
                            height: 22
                            radius: 4
                            opacity: sortRow.activeList.length > 1 ? 1.0 : 0.3
                            color: rmM.containsMouse && sortRow.activeList.length > 1 ? Theme.systemQuaternary : "transparent"
                            Text {
                                anchors.centerIn: parent
                                text: "×"
                                font.pixelSize: 13
                                color: Theme.systemSecondary
                            }
                            MouseArea {
                                id: rmM
                                anchors.fill: parent
                                enabled: sortRow.activeList.length > 1
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: sortRow.removeItem(index)
                            }
                        }
                    }
                }
            }
        }
    }

    component PopupSelectRow: RowLayout {
        id: popRow
        property string title: ""
        property string subtitle: ""
        property string currentValue: ""
        property var options: []
        signal optionSelected(string value)
        Layout.fillWidth: true
        Layout.leftMargin: 14
        Layout.rightMargin: 14
        Layout.topMargin: 9
        Layout.bottomMargin: 9
        spacing: 12

        readonly property string currentLabel: {
            for (let i = 0; i < options.length; i++) {
                if (options[i].value === currentValue) return options[i].label
            }
            return options.length > 0 ? options[0].label : ""
        }

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Text {
                Layout.fillWidth: true
                text: popRow.title
                font.family: Typography.fontFamily
                font.pixelSize: 13
                color: Theme.systemPrimary
            }

            Text {
                visible: popRow.subtitle.length > 0
                Layout.fillWidth: true
                text: popRow.subtitle
                wrapMode: Text.WordWrap
                font.family: Typography.fontFamily
                font.pixelSize: 11
                color: Theme.systemTertiary
            }
        }

        Rectangle {
            id: popBtn
            Layout.preferredWidth: popLbl.implicitWidth + 30
            Layout.preferredHeight: 26
            radius: 6
            color: popM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary
            border.width: 1
            border.color: root.groupBorder

            Text {
                id: popLbl
                anchors.left: parent.left
                anchors.leftMargin: 10
                anchors.verticalCenter: parent.verticalCenter
                text: popRow.currentLabel
                font.family: Typography.fontFamily
                font.pixelSize: 12
                color: Theme.systemPrimary
            }

            Text {
                anchors.right: parent.right
                anchors.rightMargin: 8
                anchors.verticalCenter: parent.verticalCenter
                text: "⌄"
                font.family: Typography.fontFamily
                font.pixelSize: 11
                color: Theme.systemSecondary
            }

            MouseArea {
                id: popM
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: popMenu.open()
            }

            Menu {
                id: popMenu
                y: popBtn.height + 4
                height: Math.min(implicitHeight, 320)

                Repeater {
                    model: popRow.options
                    MenuItem {
                        required property var modelData
                        text: modelData.label
                        onTriggered: popRow.optionSelected(modelData.value)
                    }
                }
            }
        }
    }

    component SegmentBtn: Rectangle {
        property string label: ""
        property string value: ""
        readonly property bool selected: Theme.colorMode === value
        Layout.fillWidth: true
        Layout.fillHeight: true
        radius: 5
        color: selected ? (Theme.isDark ? "#3c3c42" : "#ffffff") : "transparent"
        border.width: selected ? 1 : 0
        border.color: Theme.isDark ? "#22ffffff" : "#14000000"

        Text {
            anchors.centerIn: parent
            text: label
            font.family: Typography.fontFamily
            font.pixelSize: 12
            font.weight: selected ? Font.DemiBold : Font.Normal
            color: selected ? Theme.systemPrimary : Theme.systemSecondary
        }

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: Theme.colorMode = value
        }
    }

    component SwatchDot: Item {
        property string preset: ""
        property color dotColor: "#0a84ff"
        readonly property bool selected: Theme.accentPreset === preset
        Layout.preferredWidth: 20
        Layout.preferredHeight: 20

        Rectangle {
            anchors.centerIn: parent
            width: 20
            height: 20
            radius: 10
            color: "transparent"
            border.width: selected ? 2 : 0
            border.color: dotColor
        }

        Rectangle {
            anchors.centerIn: parent
            width: selected ? 14 : 16
            height: selected ? 14 : 16
            radius: 8
            color: dotColor
            border.width: 1
            border.color: "#22000000"
        }

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            onClicked: Theme.accentPreset = preset
        }
    }

    component SwitchRow: RowLayout {
        property string title: ""
        property string subtitle: ""
        property bool checked: false
        signal toggled(bool value)
        Layout.fillWidth: true
        Layout.leftMargin: 14
        Layout.rightMargin: 14
        Layout.topMargin: 10
        Layout.bottomMargin: 10
        spacing: 12

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2

            Text {
                Layout.fillWidth: true
                text: title
                font.family: Typography.fontFamily
                font.pixelSize: 13
                color: Theme.systemPrimary
            }

            Text {
                visible: subtitle.length > 0
                Layout.fillWidth: true
                text: subtitle
                wrapMode: Text.WordWrap
                font.family: Typography.fontFamily
                font.pixelSize: 11
                color: Theme.systemTertiary
            }
        }

        Rectangle {
            Layout.preferredWidth: 34
            Layout.preferredHeight: 20
            radius: 10
            color: checked ? Theme.accentColor : (Theme.isDark ? "#2dffffff" : "#24000000")
            Behavior on color { ColorAnimation { duration: 130 } }

            Rectangle {
                width: 16
                height: 16
                radius: 8
                y: 2
                x: checked ? 16 : 2
                color: "#ffffff"
                Behavior on x {
                    enabled: !Theme.reducedMotion
                    NumberAnimation { duration: 130; easing.type: Easing.OutCubic }
                }
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: toggled(!checked)
            }
        }
    }

    component InlineSliderRow: RowLayout {
        id: sRow
        property string title: ""
        property string valueText: ""
        property real from: 0
        property real to: 1
        property real stepSize: 0.05
        property real value: 0.5
        signal movedValue(real val)
        Layout.fillWidth: true
        Layout.leftMargin: 14
        Layout.rightMargin: 14
        Layout.topMargin: 8
        Layout.bottomMargin: 8
        spacing: 12

        Text {
            Layout.fillWidth: true
            text: sRow.title
            font.family: Typography.fontFamily
            font.pixelSize: 13
            color: Theme.systemPrimary
        }

        Item {
            id: ctrl
            Layout.preferredWidth: 136
            Layout.preferredHeight: 20
            readonly property real frac: (sRow.to > sRow.from)
                ? Math.max(0.0, Math.min(1.0, (sRow.value - sRow.from) / (sRow.to - sRow.from)))
                : 0.0

            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                anchors.left: parent.left
                anchors.right: parent.right
                height: 3
                radius: 2
                color: Theme.isDark ? "#28ffffff" : "#20000000"

                Rectangle {
                    width: ctrl.frac * parent.width
                    height: parent.height
                    radius: 2
                    color: Theme.accentColor
                }
            }

            Rectangle {
                x: ctrl.frac * (parent.width - width)
                anchors.verticalCenter: parent.verticalCenter
                width: 14
                height: 14
                radius: 7
                color: "#ffffff"
                border.width: 1
                border.color: "#33000000"
            }

            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                function updateFromX(mx) {
                    const f = Math.max(0.0, Math.min(1.0, mx / Math.max(1, width)))
                    let raw = sRow.from + f * (sRow.to - sRow.from)
                    if (sRow.stepSize > 0) {
                        raw = Math.round(raw / sRow.stepSize) * sRow.stepSize
                    }
                    sRow.movedValue(Math.max(sRow.from, Math.min(sRow.to, raw)))
                }
                onPressed: (mouse) => updateFromX(mouse.x)
                onPositionChanged: (mouse) => { if (pressed) updateFromX(mouse.x) }
            }
        }

        Text {
            Layout.preferredWidth: 44
            horizontalAlignment: Text.AlignRight
            text: sRow.valueText
            font.family: Typography.fontFamily
            font.pixelSize: 12
            color: Theme.systemSecondary
        }
    }

    component ButtonRow: RowLayout {
        property string title: ""
        property string subtitle: ""
        property string buttonText: Strings.t("Amuseic.Settings.Button.Open")
        signal triggered()
        Layout.fillWidth: true
        Layout.leftMargin: 14
        Layout.rightMargin: 14
        Layout.topMargin: 10
        Layout.bottomMargin: 10
        spacing: 12

        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2
            Text {
                text: title
                font.family: Typography.fontFamily
                font.pixelSize: 13
                color: Theme.systemPrimary
            }
            Text {
                text: subtitle
                font.family: Typography.fontFamily
                font.pixelSize: 11
                color: Theme.systemTertiary
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }

        Rectangle {
            Layout.preferredWidth: btnLbl.implicitWidth + 20
            Layout.preferredHeight: 26
            radius: 6
            color: actM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary
            border.width: 1
            border.color: root.groupBorder

            Text {
                id: btnLbl
                anchors.centerIn: parent
                text: buttonText
                font.family: Typography.fontFamily
                font.pixelSize: 12
                font.weight: Font.Medium
                color: Theme.systemPrimary
            }

            MouseArea {
                id: actM
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: triggered()
            }
        }
    }

    component ShortcutRow: RowLayout {
        property string label: ""
        property string keys: ""
        Layout.fillWidth: true
        Layout.leftMargin: 14
        Layout.rightMargin: 14
        Layout.topMargin: 8
        Layout.bottomMargin: 8

        Text {
            Layout.fillWidth: true
            text: label
            font.family: Typography.fontFamily
            font.pixelSize: 13
            color: Theme.systemPrimary
        }

        Rectangle {
            Layout.preferredWidth: Math.max(26, keyTxt.implicitWidth + 14)
            Layout.preferredHeight: 22
            radius: 5
            color: Theme.isDark ? "#18ffffff" : "#0e000000"
            border.width: 1
            border.color: root.groupBorder

            Text {
                id: keyTxt
                anchors.centerIn: parent
                text: keys
                font.family: Typography.fontFamily
                font.pixelSize: 11
                font.weight: Font.Medium
                color: Theme.systemSecondary
            }
        }
    }
}
