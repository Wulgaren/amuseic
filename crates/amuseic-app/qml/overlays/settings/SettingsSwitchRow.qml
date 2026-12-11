import QtQuick
import QtQuick.Layouts
import "../../singletons"

RowLayout {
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

    // @slot Switch id=customSwitchLoader selector="SettingsModal Switch" checked=checked pressed=swMouse.pressed hovered=swMouse.containsMouse slotWidth=customSwitchLoader.implicitWidth slotHeight=customSwitchLoader.implicitHeight
    Item {
        Layout.preferredWidth: 34
        Layout.preferredHeight: 20

        // @style "SettingsModal Switch" selected=checked radius-cap selected-border
        Rectangle {
            anchors.fill: parent
            radius: 10
            color: checked ? Theme.accentColor : (Theme.isDark ? "#2dffffff" : "#24000000")
            border.width: 0
            border.color: "transparent"
            Behavior on color { ColorAnimation { duration: 130 } }

            // @style "SettingsModal Switch::thumb" selected=checked keep-radius
            Rectangle {
                width: parent.height - 4
                height: parent.height - 4
                radius: width / 2
                y: 2
                x: checked ? (parent.width - width - 2) : 2
                color: "#ffffff"
                Behavior on x {
                    enabled: !Theme.reducedMotion
                    NumberAnimation { duration: 130; easing.type: Easing.OutCubic }
                }
            }
        }

        MouseArea {
            id: swMouse
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: toggled(!checked)
        }
    }
}
