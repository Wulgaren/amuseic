import QtQuick
import QtQuick.Effects

Item {
    id: root
    property url source: ""
    property color iconColor: "#ffffff"
    property int iconWidth: 22
    property int iconHeight: 22

    implicitWidth: iconWidth
    implicitHeight: iconHeight

    Image {
        id: img
        anchors.centerIn: parent
        width: root.iconWidth
        height: root.iconHeight
        source: root.source
        sourceSize.width: Math.max(1, root.iconWidth * 2)
        sourceSize.height: Math.max(1, root.iconHeight * 2)
        fillMode: Image.PreserveAspectFit
        horizontalAlignment: Image.AlignHCenter
        verticalAlignment: Image.AlignVCenter
        smooth: true
        visible: false
    }

    MultiEffect {
        anchors.fill: img
        source: img
        colorization: 1.0
        colorizationColor: root.iconColor
    }
}
