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
