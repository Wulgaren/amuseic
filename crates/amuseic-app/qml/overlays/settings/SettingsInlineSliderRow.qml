import QtQuick
import QtQuick.Layouts
import "../../singletons"

RowLayout {
    id: sRow
    property string title: ""
    property string valueText: ""
    property real from: 0
    property real to: 1
    property real stepSize: 0.05
    property real value: 0.5
    signal movedValue(real val)
    Layout.fillWidth: true
    Layout.leftMargin: 14
    Layout.rightMargin: 14
    Layout.topMargin: 8
    Layout.bottomMargin: 8
    spacing: 12

    Text {
        Layout.fillWidth: true
        text: sRow.title
        font.family: Typography.fontFamily
        font.pixelSize: 13
        color: Theme.systemPrimary
    }

    Item {
        id: ctrl
        Layout.preferredWidth: 136
        Layout.preferredHeight: 20
        readonly property real frac: (sRow.to > sRow.from)
            ? Math.max(0.0, Math.min(1.0, (sRow.value - sRow.from) / (sRow.to - sRow.from)))
            : 0.0

        Rectangle {
            anchors.verticalCenter: parent.verticalCenter
            anchors.left: parent.left
            anchors.right: parent.right
            height: 3
            radius: 2
            color: Theme.isDark ? "#28ffffff" : "#20000000"

            Rectangle {
                width: ctrl.frac * parent.width
                height: parent.height
                radius: 2
                color: Theme.accentColor
            }
        }

        Rectangle {
            x: ctrl.frac * (parent.width - width)
            anchors.verticalCenter: parent.verticalCenter
            width: 14
            height: 14
            radius: 7
            color: "#ffffff"
            border.width: 1
            border.color: "#33000000"
        }

        MouseArea {
            anchors.fill: parent
            cursorShape: Qt.PointingHandCursor
            function updateFromX(mx) {
                const f = Math.max(0.0, Math.min(1.0, mx / Math.max(1, width)))
                let raw = sRow.from + f * (sRow.to - sRow.from)
                if (sRow.stepSize > 0) {
                    raw = Math.round(raw / sRow.stepSize) * sRow.stepSize
                }
                sRow.movedValue(Math.max(sRow.from, Math.min(sRow.to, raw)))
            }
            onPressed: (mouse) => updateFromX(mouse.x)
            onPositionChanged: (mouse) => { if (pressed) updateFromX(mouse.x) }
        }
    }

    Text {
        Layout.preferredWidth: 44
        horizontalAlignment: Text.AlignRight
        text: sRow.valueText
        font.family: Typography.fontFamily
        font.pixelSize: 12
        color: Theme.systemSecondary
    }
}
