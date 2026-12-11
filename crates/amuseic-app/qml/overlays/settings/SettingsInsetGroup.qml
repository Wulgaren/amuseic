import QtQuick
import QtQuick.Layouts
import "../../singletons"

// @style "SettingsModal > .group" radius-fallback=SettingsModal
Rectangle {
    default property alias groupContent: innerCol.data
    Layout.fillWidth: true
    implicitHeight: innerCol.implicitHeight
    radius: 10
    color: Theme.isDark ? "#0dffffff" : "#ffffff"
    border.width: 1
    border.color: Theme.isDark ? "#16ffffff" : "#12000000"

    ColumnLayout {
        id: innerCol
        anchors.left: parent.left
        anchors.right: parent.right
        spacing: 0
    }
}
