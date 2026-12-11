import QtQuick
import QtQuick.Layouts
import "../../singletons"

RowLayout {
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

    // @style "SettingsModal Button" hover=actM.containsMouse pressed=actM.pressed radius-cap height=min:26,max:36 morph morph-ms=160
    Rectangle {
        Layout.preferredWidth: btnLbl.implicitWidth + 20
        Layout.preferredHeight: 26
        radius: 6
        color: actM.containsMouse ? Theme.systemQuaternary : Theme.systemQuinary
        border.width: 1
        border.color: Theme.isDark ? "#16ffffff" : "#12000000"

        // @style "SettingsModal Button" kind=text hover=actM.containsMouse hover-fallback-base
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
