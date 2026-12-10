import QtQuick
import QtQuick.Layouts
import "../../singletons"

Rectangle {
    default property alias groupContent: innerCol.data
    Layout.fillWidth: true
    implicitHeight: innerCol.implicitHeight
    radius: Theme.styleInt("Modal", "borderRadius", 10)
    color: Theme.styleColor("Modal", "groupBackground", Theme.isDark ? "#0dffffff" : "#ffffff")
    border.width: 1
    border.color: Theme.styleColor("Modal", "borderColor", Theme.isDark ? "#16ffffff" : "#12000000")

    ColumnLayout {
        id: innerCol
        anchors.left: parent.left
        anchors.right: parent.right
        spacing: 0
    }
}
