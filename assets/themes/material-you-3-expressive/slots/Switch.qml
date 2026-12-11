import QtQuick

Rectangle {
    id: slotRoot
    property bool checked: false
    property bool pressed: false
    property bool hovered: false
    property color checkedTrackColor: "#ffb596"
    property color uncheckedTrackColor: "#433733"
    property color uncheckedBorderColor: "#9e8a80"
    property color checkedThumbColor: "#572008"
    property color checkedThumbHoverColor: "#ffdbcb"
    property color uncheckedThumbColor: "#9e8a80"
    property color uncheckedThumbHoverColor: "#d5bfb5"
    property color checkIconColor: "#ffb596"
    property bool reducedMotion: false

    implicitWidth: 52
    implicitHeight: 32
    width: 52
    height: 32
    radius: height / 2
    color: checked ? checkedTrackColor : uncheckedTrackColor
    border.width: checked ? 0 : 2
    border.color: checked ? "transparent" : uncheckedBorderColor

    Behavior on color { ColorAnimation { duration: 180 } }
    Behavior on border.color { ColorAnimation { duration: 180 } }

    readonly property bool engaged: hovered || pressed
    readonly property int thumbOffSize: 16
    readonly property int thumbOnSize: 24
    readonly property int thumbPressedSize: 28
    readonly property int curThumbSize: pressed ? thumbPressedSize : (checked ? thumbOnSize : thumbOffSize)
    readonly property int centerX: checked ? (width - 16) : 16

    Rectangle {
        id: stateHalo
        width: 40
        height: 40
        radius: 20
        x: thumb.x + thumb.width / 2 - width / 2
        y: thumb.y + thumb.height / 2 - height / 2
        color: slotRoot.checked ? slotRoot.checkedTrackColor : slotRoot.uncheckedThumbColor
        opacity: slotRoot.pressed ? 0.12 : (slotRoot.hovered ? 0.08 : 0.0)
        Behavior on opacity { NumberAnimation { duration: 150 } }
    }

    Rectangle {
        id: thumb
        width: slotRoot.curThumbSize
        height: slotRoot.curThumbSize
        radius: width / 2
        y: Math.round((slotRoot.height - height) / 2)
        x: Math.max(2, Math.min(slotRoot.width - width - 2, slotRoot.centerX - Math.round(width / 2)))
        color: slotRoot.checked
            ? (slotRoot.engaged ? slotRoot.checkedThumbHoverColor : slotRoot.checkedThumbColor)
            : (slotRoot.engaged ? slotRoot.uncheckedThumbHoverColor : slotRoot.uncheckedThumbColor)

        Behavior on x {
            enabled: !slotRoot.reducedMotion
            SpringAnimation { spring: 6.0; damping: 0.45 }
        }
        Behavior on width {
            enabled: !slotRoot.reducedMotion
            SpringAnimation { spring: 6.0; damping: 0.45 }
        }
        Behavior on height {
            enabled: !slotRoot.reducedMotion
            SpringAnimation { spring: 6.0; damping: 0.45 }
        }
        Behavior on color { ColorAnimation { duration: 150 } }

        Canvas {
            id: checkCanvas
            visible: slotRoot.checked
            anchors.centerIn: parent
            width: 14
            height: 14
            property color strokeCol: slotRoot.checkIconColor
            onStrokeColChanged: requestPaint()
            onVisibleChanged: if (visible) requestPaint()
            onPaint: {
                const ctx = getContext("2d")
                ctx.clearRect(0, 0, width, height)
                ctx.strokeStyle = strokeCol
                ctx.lineWidth = 2.2
                ctx.lineCap = "round"
                ctx.lineJoin = "round"
                ctx.beginPath()
                ctx.moveTo(2.4, 7.2)
                ctx.lineTo(5.6, 10.4)
                ctx.lineTo(11.6, 3.8)
                ctx.stroke()
            }
        }
    }
}
