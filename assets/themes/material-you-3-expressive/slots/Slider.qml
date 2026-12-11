import QtQuick

Item {
    id: slotRoot
    property real fraction: 0.0
    property bool pressed: false
    property bool hovered: false
    property int trackHeight: 16
    property int handleHeight: 24
    property color activeColor: "#ffb596"
    property color inactiveColor: "#54432a"
    property color thumbColor: "#ffb596"
    property bool reducedMotion: false

    readonly property real handleW: pressed ? 2.0 : 4.0
    readonly property real handleGap: 6.0
    readonly property real effTrackH: Math.max(4, Math.min(trackHeight, Math.max(4, height - 6)))
    readonly property real effHandleH: Math.min(height, Math.max(effTrackH + 6, handleHeight))
    readonly property real frac: Math.max(0.0, Math.min(1.0, fraction))
    readonly property real handleCenterX: Math.max(handleW / 2, Math.min(width - handleW / 2, frac * width))
    readonly property real activeLen: Math.max(0, handleCenterX - handleW / 2 - handleGap)
    readonly property real inactiveStart: Math.min(width, handleCenterX + handleW / 2 + handleGap)
    readonly property real inactiveLen: Math.max(0, width - inactiveStart)

    Rectangle {
        visible: slotRoot.activeLen > 0
        anchors.verticalCenter: parent.verticalCenter
        x: 0
        width: slotRoot.activeLen
        height: slotRoot.effTrackH
        topLeftRadius: height / 2
        bottomLeftRadius: height / 2
        topRightRadius: 2
        bottomRightRadius: 2
        color: slotRoot.activeColor
    }

    Rectangle {
        visible: slotRoot.inactiveLen > 0
        anchors.verticalCenter: parent.verticalCenter
        x: slotRoot.inactiveStart
        width: slotRoot.inactiveLen
        height: slotRoot.effTrackH
        topLeftRadius: 2
        bottomLeftRadius: 2
        topRightRadius: height / 2
        bottomRightRadius: height / 2
        color: slotRoot.inactiveColor

        Rectangle {
            visible: slotRoot.frac < 0.95 && parent.width >= 10
            anchors.verticalCenter: parent.verticalCenter
            anchors.right: parent.right
            anchors.rightMargin: Math.max(2, Math.round((parent.height - 4) / 2))
            width: 4
            height: 4
            radius: 2
            color: slotRoot.activeColor
        }
    }

    Rectangle {
        x: slotRoot.handleCenterX - width / 2
        anchors.verticalCenter: parent.verticalCenter
        width: slotRoot.handleW
        height: slotRoot.effHandleH
        radius: width / 2
        color: slotRoot.thumbColor

        Behavior on width {
            enabled: !slotRoot.reducedMotion
            SpringAnimation { spring: 6.0; damping: 0.45 }
        }
    }
}
