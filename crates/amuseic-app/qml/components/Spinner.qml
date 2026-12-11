import QtQuick

Item {
    id: root
    property bool running: true
    property color color: "#8e8e93"

    implicitWidth: 24
    implicitHeight: 24
    opacity: running ? 1 : 0

    Item {
        id: wheel
        anchors.fill: parent

        Repeater {
            model: 8

            Rectangle {
                required property int index
                readonly property real dotSize: Math.max(2, Math.round(Math.min(wheel.width, wheel.height) / 7))
                readonly property real dotRadius: Math.min(wheel.width, wheel.height) / 2 - dotSize
                readonly property real angle: index * Math.PI / 4

                width: dotSize
                height: dotSize
                radius: dotSize / 2
                color: root.color
                opacity: 0.25 + 0.75 * index / 7
                x: wheel.width / 2 + dotRadius * Math.cos(angle) - dotSize / 2
                y: wheel.height / 2 + dotRadius * Math.sin(angle) - dotSize / 2
            }
        }

        RotationAnimator on rotation {
            from: 0
            to: 360
            duration: 900
            loops: Animation.Infinite
            running: root.running
        }
    }
}
