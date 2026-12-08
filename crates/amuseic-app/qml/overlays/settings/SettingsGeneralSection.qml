import QtQuick
import QtQuick.Layouts
import "../../singletons"

ColumnLayout {
    required property var modal
    visible: modal.activeSection === "general"
    Layout.fillWidth: true
    spacing: 10

    SettingsSectionTitle { text: Strings.t("Amuseic.Settings.General.AccountAndRegion") }

    SettingsInsetGroup {
        SettingsButtonRow {
            title: Strings.t("Amuseic.Settings.General.AppleAccountAndDrm")
            subtitle: modal.isAuthenticated
                ? ((modal.userDisplayName.length > 0 ? modal.userDisplayName : Strings.t("Amuseic.Settings.General.SignedIn")) + (modal.drmLoaded ? (" · " + Strings.t("Amuseic.Settings.General.WidevineReady")) : ""))
                : Strings.t("Amuseic.Settings.General.NotSignedIn")
            buttonText: Strings.t("Amuseic.Settings.General.Manage")
            onTriggered: {
                modal.close()
                modal.openAccountRequested()
            }
        }
        SettingsRowSep {}
        SettingsButtonRow {
            title: Strings.t("Amuseic.Settings.General.StorefrontAndRegion")
            subtitle: modal.currentStorefront.toUpperCase() + " · " + modal.currentLanguage
            buttonText: Strings.t("Amuseic.Settings.General.Change")
            onTriggered: {
                modal.close()
                modal.openLocaleRequested()
            }
        }
        SettingsRowSep {}
        SettingsPopupSelectRow {
            title: Strings.t("Amuseic.Settings.General.Language")
            currentValue: Theme.appLanguage
            options: Strings.availableLanguages()
            onOptionSelected: (val) => Theme.appLanguage = val
        }
    }

    SettingsSectionTitle { text: Strings.t("Amuseic.Settings.General.LibraryAndHistory"); topGap: 6 }

    SettingsInsetGroup {
        SettingsSwitchRow {
            title: Strings.t("Amuseic.Settings.General.UseListeningHistory")
            subtitle: Strings.t("Amuseic.Settings.General.UseListeningHistoryDesc")
            checked: Theme.useListeningHistory
            onToggled: (v) => Theme.useListeningHistory = v
        }
    }

    SettingsSectionTitle {
        visible: modal.isAuthenticated
        text: Strings.t("Amuseic.Settings.Notifications.SettingsSectionTitle")
        topGap: 6
    }

    SettingsInsetGroup {
        visible: modal.isAuthenticated
        SettingsSwitchRow {
            title: Strings.t("Amuseic.Settings.Notifications.ArtistsAndShows")
            subtitle: Strings.t("Amuseic.Settings.Notifications.ArtistsAndShowsDesc")
            checked: Theme.notifyArtistsAndShows
            onToggled: (v) => {
                Theme.notifyArtistsAndShows = v
                modal.notificationSettingsChanged(Theme.notifyArtistsAndShows, Theme.notifyFriends)
            }
        }
        SettingsRowSep {}
        SettingsSwitchRow {
            title: Strings.t("Amuseic.Settings.Notifications.Friends")
            subtitle: Strings.t("Amuseic.Settings.Notifications.FriendsDesc")
            checked: Theme.notifyFriends
            onToggled: (v) => {
                Theme.notifyFriends = v
                modal.notificationSettingsChanged(Theme.notifyArtistsAndShows, Theme.notifyFriends)
            }
        }
    }

    SettingsSectionTitle { text: Strings.t("Amuseic.Settings.General.WindowAndAccessibility"); topGap: 6 }

    SettingsInsetGroup {
        SettingsSwitchRow {
            title: Strings.t("Amuseic.Settings.General.MiniPlayerOnTop")
            checked: Theme.miniPlayerOnTop
            onToggled: (v) => Theme.miniPlayerOnTop = v
        }
    }

    SettingsSectionTitle { text: Strings.t("Amuseic.Settings.General.CastingAndTv"); topGap: 6 }

    SettingsInsetGroup {
        SettingsSwitchRow {
            enabled: modal.castFfmpegAvailable
            opacity: modal.castFfmpegAvailable ? 1.0 : 0.52
            title: Strings.t("Amuseic.Settings.General.CastTvVisuals")
            subtitle: Strings.t(modal.castFfmpegAvailable
                ? "Amuseic.Settings.General.CastTvVisualsDesc"
                : "Amuseic.Settings.General.CastTvVisualsRequiresFfmpeg")
            checked: modal.castFfmpegAvailable && Theme.castTvVisuals
            onToggled: (v) => { if (modal.castFfmpegAvailable) Theme.castTvVisuals = v }
        }
        SettingsRowSep { visible: modal.castFfmpegAvailable && Theme.castTvVisuals }
        SettingsPopupSelectRow {
            visible: modal.castFfmpegAvailable && Theme.castTvVisuals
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
        SettingsRowSep { visible: modal.castFfmpegAvailable && Theme.castTvVisuals }
        SettingsInlineSliderRow {
            visible: modal.castFfmpegAvailable && Theme.castTvVisuals
            title: Strings.t("Amuseic.Settings.General.CastTvBitrate")
            value: Theme.castTvBitrateKbps
            from: 2500
            to: 16000
            stepSize: 500
            valueText: Strings.t("Amuseic.Settings.General.CastTvBitrateValue", { mbps: (Theme.castTvBitrateKbps / 1000.0).toFixed(1) })
            onMovedValue: (v) => Theme.castTvBitrateKbps = Math.max(2500, Math.min(16000, Math.round(v / 500) * 500))
        }
        SettingsRowSep {}
        SettingsSwitchRow {
            title: Strings.t("Amuseic.Settings.General.CastLocalScreen")
            subtitle: Strings.t("Amuseic.Settings.General.CastLocalScreenDesc")
            checked: Theme.castLocalScreen
            onToggled: (v) => Theme.castLocalScreen = v
        }
    }

    SettingsSectionTitle { text: Strings.t("Amuseic.Settings.General.KeyboardShortcuts"); topGap: 6 }

    SettingsInsetGroup {
        ShortcutRow { label: Strings.t("Amuseic.Settings.General.ShortcutPlayPause"); keys: "Space" }
        SettingsRowSep {}
        ShortcutRow { label: Strings.t("Amuseic.Settings.General.ShortcutLyrics"); keys: "L" }
        SettingsRowSep {}
        ShortcutRow { label: Strings.t("Amuseic.Settings.General.ShortcutQueue"); keys: "Q" }
        SettingsRowSep {}
        ShortcutRow { label: Strings.t("Amuseic.Settings.General.ShortcutFullscreen"); keys: "F" }
        SettingsRowSep {}
        ShortcutRow { label: Strings.t("ASE.Web.Platform.Shared.AccountMenu.Settings"); keys: "⌘ ," }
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
            border.color: Theme.isDark ? "#16ffffff" : "#12000000"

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
