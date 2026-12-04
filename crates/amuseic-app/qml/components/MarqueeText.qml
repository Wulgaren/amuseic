import QtQuick
import "../singletons"

Item {
    id: root
    property string text: ""
    property color textColor: Theme.systemPrimary
    property int fontSize: Typography.bodySize
    property int fontWeight: Font.Normal
    property int horizontalAlignment: Text.AlignHCenter
    property real gapPx: 36
    property real fadePx: 24

    implicitWidth: label.implicitWidth
    implicitHeight: label.implicitHeight

    readonly property real dpr: (Window.window && Window.window.devicePixelRatio > 0) ? Window.window.devicePixelRatio : Screen.devicePixelRatio
    readonly property bool overflows: label.implicitWidth > root.width + 2
    readonly property real loopSpan: label.implicitWidth + root.gapPx
    readonly property real fadeStop: Math.min(0.22, root.fadePx / Math.max(1, root.width))
    readonly property real leftFadeStrength: !overflows ? 0.0 : Math.min(
        Math.min(1.0, Math.max(0.0, -marqueeTrack.x / root.fadePx)),
        Math.min(1.0, Math.max(0.0, (loopSpan + marqueeTrack.x) / root.fadePx))
    )

    Item {
        id: marqueeViewport
        anchors.fill: parent
        clip: true
        layer.enabled: root.visible && root.overflows
        layer.smooth: true
        layer.textureSize: Qt.size(Math.max(1, Math.round(width * root.dpr)), Math.max(1, Math.round(height * root.dpr)))
        layer.effect: ShaderEffect {
            property real uFadeStop: root.fadeStop
            property real uLeftStrength: root.leftFadeStrength
            property real uRightStrength: 1.0
            fragmentShader: "qrc:/shaders/marquee_fade.frag.qsb"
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
                    to: -root.loopSpan
                    duration: Math.max(2500, Math.round(root.loopSpan * 28))
                    easing.type: Easing.Linear
                }
                PropertyAction { value: 0 }
            }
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
