import QtQuick
import QtQuick.Layouts
import "../../singletons"

// @style "SettingsModal > .divider" height=raw
Rectangle {
    Layout.fillWidth: true
    Layout.leftMargin: 14
    Layout.preferredHeight: 1
    color: Theme.isDark ? "#12ffffff" : "#0e000000"
}
