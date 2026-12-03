import QtQuick
import QtQuick.Effects
import "../singletons"

Item {
    id: root
    property string text: ""
    property color textColor: Theme.systemPrimary
    property int fontSize: Typography.bodySize
    property int fontWeight: Font.Normal
    property int horizontalAlignment: Text.AlignHCenter
    property real gapPx: 36

    implicitWidth: label.implicitWidth
    implicitHeight: label.implicitHeight

    readonly property bool overflows: label.implicitWidth > root.width + 2
    readonly property bool scrolling: overflows && marqueeTrack.x < -1

    Item {
        id: marqueeViewport
        anchors.fill: parent
        clip: true
        layer.enabled: root.visible && root.overflows
        layer.smooth: true
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: marqueeFadeMask
            maskThresholdMin: 0.0
            maskSpreadAtMin: 1.0
        }

        Row {
            id: marqueeTrack
            x: root.overflows ? 0 : (root.horizontalAlignment === Text.AlignHCenter ? Math.max(0, (marqueeViewport.width - label.implicitWidth) / 2) : 0)
            y: (marqueeViewport.height - label.implicitHeight) / 2
            spacing: root.gapPx

            Text {
                id: label
                text: root.text
                color: root.textColor
                font.family: Typography.fontFamily
                font.pixelSize: root.fontSize
                font.weight: root.fontWeight
            }

            Text {
                visible: root.overflows
                text: root.text
                color: root.textColor
                font.family: Typography.fontFamily
                font.pixelSize: root.fontSize
                font.weight: root.fontWeight
            }

            SequentialAnimation on x {
                running: root.visible && root.overflows && !Theme.reducedMotion && !hoverArea.containsMouse
                    && root.Window.window !== null && root.Window.window.visibility !== Window.Minimized
                loops: Animation.Infinite
                PauseAnimation { duration: 1500 }
                NumberAnimation {
                    from: 0
                    to: -(label.implicitWidth + root.gapPx)
                    duration: Math.max(2500, Math.round((label.implicitWidth + root.gapPx) * 28))
                    easing.type: Easing.Linear
                }
                PropertyAction { value: 0 }
            }
        }
    }

    Rectangle {
        id: marqueeFadeMask
        anchors.fill: parent
        visible: false
        layer.enabled: root.visible && root.overflows
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0.00; color: root.scrolling ? "#00ffffff" : "#ffffffff" }
            GradientStop { position: 0.08; color: "#ffffffff" }
            GradientStop { position: 0.92; color: "#ffffffff" }
            GradientStop { position: 1.00; color: "#00ffffff" }
        }
    }

    function _resetTrackX() {
        marqueeTrack.x = Qt.binding(function() {
            return root.overflows ? 0 : (root.horizontalAlignment === Text.AlignHCenter ? Math.max(0, (marqueeViewport.width - label.implicitWidth) / 2) : 0)
        })
    }
    onTextChanged: _resetTrackX()
    onOverflowsChanged: if (!overflows) _resetTrackX()

    MouseArea {
        id: hoverArea
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.NoButton
    }
}
