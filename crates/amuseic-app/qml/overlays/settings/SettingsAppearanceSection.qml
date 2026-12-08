import QtQuick
import QtQuick.Layouts
import "../../singletons"

ColumnLayout {
    required property var modal
    visible: modal.activeSection === "appearance"
    Layout.fillWidth: true
    spacing: 10

    SettingsSectionTitle { text: Strings.t("Amuseic.Settings.Appearance.ThemeSection") }

    SettingsInsetGroup {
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

        SettingsRowSep {}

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

    SettingsSectionTitle { text: Strings.t("Amuseic.Settings.Appearance.VisualEffectsSection"); topGap: 6 }

    SettingsInsetGroup {
        SettingsSwitchRow {
            title: Strings.t("Amuseic.Settings.Appearance.AmbientTint")
            subtitle: Strings.t("Amuseic.Settings.Appearance.AmbientTintDesc")
            checked: Theme.ambientPageTint
            onToggled: (v) => Theme.ambientPageTint = v
        }
        SettingsRowSep {}
        SettingsSwitchRow {
            title: Strings.t("Amuseic.Settings.General.AnimatedArt")
            subtitle: Strings.t("Amuseic.Settings.General.AnimatedArtDesc")
            checked: Theme.animatedArt
            onToggled: (v) => Theme.animatedArt = v
        }
    }

    SettingsSectionTitle { text: Strings.t("Amuseic.Settings.Appearance.AccessibilitySection"); topGap: 6 }

    SettingsInsetGroup {
        SettingsSwitchRow {
            title: Strings.t("Amuseic.Settings.Appearance.IncreaseContrast")
            subtitle: Strings.t("Amuseic.Settings.Appearance.IncreaseContrastDesc")
            checked: Theme.increasedContrast
            onToggled: (v) => Theme.increasedContrast = v
        }
        SettingsRowSep {}
        SettingsSwitchRow {
            title: Strings.t("Amuseic.Settings.Appearance.ReduceMotion")
            subtitle: Strings.t("Amuseic.Settings.Appearance.ReduceMotionDesc")
            checked: Theme.reducedMotion
            onToggled: (v) => Theme.reducedMotion = v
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
}
