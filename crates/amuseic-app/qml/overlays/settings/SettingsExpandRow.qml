import QtQuick
import QtQuick.Layouts
import "../../singletons"
import "../../components"

// @slot SettingsExpandRow title=title expanded=expanded
Rectangle {
    property string title: ""
    property bool expanded: false
    signal toggled()
    Layout.fillWidth: true
    Layout.preferredHeight: 36
    // @style-prop SettingsExpandRow background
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

        SvgIcon {
            Layout.preferredWidth: 10
            Layout.preferredHeight: 10
            iconWidth: 10
            iconHeight: 6
            rotation: expanded ? 0 : -90
            source: "qrc:/icons/ui/chevron-down.svg"
            iconColor: Theme.systemTertiary
        }
    }

    MouseArea {
        id: expMouse
        anchors.fill: parent
        hoverEnabled: true
        onClicked: toggled()
    }
}
