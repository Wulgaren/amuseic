import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../singletons"

RowLayout {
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

    // @style "SettingsModal Button" hover=popM.containsMouse pressed=popM.pressed radius-cap height=min:26,max:36 morph morph-ms=160
    Rectangle {
        id: popBtn
        Layout.preferredWidth: popLbl.implicitWidth + 30
        Layout.preferredHeight: 26
        radius: 6
        color: popM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary
        border.width: 1
        border.color: Theme.isDark ? "#16ffffff" : "#12000000"

        // @style "SettingsModal Button" kind=text hover=popM.containsMouse hover-fallback-base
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

        // @style "SettingsModal Button" kind=text hover=popM.containsMouse hover-fallback-base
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
