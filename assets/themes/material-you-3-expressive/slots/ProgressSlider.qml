import QtQuick
import QtQuick.Shapes

Item {
    id: slotRoot
    property real fraction: 0.0
    property bool isPlaying: false
    property bool isScrubbing: false
    property bool pressed: false
    property int durationMs: 0
    property int trackHeight: 6
    property int handleHeight: 18
    property var themeConfig: ({})
    property color activeColor: "#ffb596"
    property color inactiveColor: "#54432a"
    property color thumbColor: "#ffb596"
    property bool reducedMotion: false
    property bool windowActive: true

    readonly property bool wavyEnabled: !(themeConfig && (themeConfig.wavy_progress === false || themeConfig.wavy_progress === "false"))
    readonly property bool isWavyActive: wavyEnabled && isPlaying && !isScrubbing && durationMs > 0
    readonly property real handleW: (pressed || isScrubbing) ? 2.0 : 4.0
    readonly property real handleGap: 6.0
    readonly property real frac: durationMs > 0 ? Math.max(0.0, Math.min(1.0, fraction)) : 1.0
    readonly property real handleCenterX: Math.max(handleW / 2, Math.min(width - handleW / 2, frac * width))
    readonly property real activeLen: Math.max(0, handleCenterX - handleW / 2 - handleGap)
    readonly property real inactiveStart: Math.min(width, handleCenterX + handleW / 2 + handleGap)
    readonly property real inactiveLen: Math.max(0, width - inactiveStart)
    readonly property real effTrackH: Math.max(4, Math.min(trackHeight, Math.max(4, height - 6)))
    readonly property real effHandleH: Math.min(height, Math.max(14, handleHeight))
    readonly property real strokeW: effTrackH >= 12 ? 4.0 : 3.5
    readonly property real waveLen: 28.0
    readonly property real waveK: (Math.PI * 2.0) / waveLen
    readonly property real waveSpan: Math.max(waveLen * 2.0, width + waveLen * 2.0)

    property real waveShift: 0.0
    NumberAnimation on waveShift {
        from: 0.0
        to: slotRoot.waveLen
        duration: 1000
        loops: Animation.Infinite
        running: slotRoot.isWavyActive && slotRoot.visible && !slotRoot.reducedMotion && slotRoot.windowActive && slotRoot.activeLen > 0
    }

    property real waveAmp: isWavyActive ? 3.0 : 0.0
    readonly property real effectiveAmp: waveAmp < 0.08 ? 0.0 : waveAmp
    Behavior on waveAmp {
        enabled: !slotRoot.reducedMotion
        NumberAnimation { duration: 240; easing.type: Easing.OutCubic }
    }

    Rectangle {
        visible: !slotRoot.wavyEnabled && slotRoot.activeLen > 0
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

    Item {
        id: waveClip
        anchors.verticalCenter: parent.verticalCenter
        x: slotRoot.strokeW / 2.0
        width: Math.max(0, slotRoot.activeLen - slotRoot.strokeW)
        height: Math.min(slotRoot.height, Math.max(16, slotRoot.strokeW + 10))
        clip: true
        visible: slotRoot.wavyEnabled && slotRoot.activeLen >= slotRoot.strokeW

        Shape {
            id: waveShape
            x: -slotRoot.waveShift
            y: 0
            width: slotRoot.waveSpan
            height: waveClip.height
            preferredRendererType: Shape.CurveRenderer

            ShapePath {
                strokeColor: slotRoot.activeColor
                strokeWidth: slotRoot.strokeW
                fillColor: "transparent"
                capStyle: ShapePath.FlatCap
                joinStyle: ShapePath.RoundJoin

                PathPolyline {
                    path: {
                        const midY = waveShape.height / 2.0
                        const span = slotRoot.waveSpan
                        const amp = slotRoot.effectiveAmp
                        if (amp === 0.0) {
                            return [Qt.point(0, midY), Qt.point(span, midY)]
                        }
                        const pts = []
                        const step = 2.0
                        const k = slotRoot.waveK
                        for (let px = 0; px < span; px += step) {
                            pts.push(Qt.point(px, midY + Math.sin(px * k) * amp))
                        }
                        pts.push(Qt.point(span, midY + Math.sin(span * k) * amp))
                        return pts
                    }
                }
            }
        }
    }

    Rectangle {
        visible: slotRoot.wavyEnabled && slotRoot.activeLen >= slotRoot.strokeW
        width: slotRoot.strokeW
        height: slotRoot.strokeW
        radius: width / 2.0
        x: waveClip.x - width / 2.0
        y: waveClip.y + waveClip.height / 2.0 + Math.sin(slotRoot.waveShift * slotRoot.waveK) * slotRoot.effectiveAmp - height / 2.0
        color: slotRoot.activeColor
    }

    Rectangle {
        visible: slotRoot.wavyEnabled && slotRoot.activeLen >= slotRoot.strokeW
        width: slotRoot.strokeW
        height: slotRoot.strokeW
        radius: width / 2.0
        x: waveClip.x + waveClip.width - width / 2.0
        y: waveClip.y + waveClip.height / 2.0 + Math.sin((waveClip.width + slotRoot.waveShift) * slotRoot.waveK) * slotRoot.effectiveAmp - height / 2.0
        color: slotRoot.activeColor
    }

    Rectangle {
        visible: slotRoot.wavyEnabled && slotRoot.activeLen > 0 && slotRoot.activeLen < slotRoot.strokeW
        anchors.verticalCenter: parent.verticalCenter
        x: 0
        width: slotRoot.activeLen
        height: slotRoot.strokeW
        radius: width / 2
        color: slotRoot.activeColor
    }

    Rectangle {
        visible: slotRoot.inactiveLen > 0
        anchors.verticalCenter: parent.verticalCenter
        x: slotRoot.inactiveStart
        width: slotRoot.inactiveLen
        height: slotRoot.wavyEnabled ? Math.max(4, slotRoot.strokeW) : slotRoot.effTrackH
        topLeftRadius: 2
        bottomLeftRadius: 2
        topRightRadius: height / 2
        bottomRightRadius: height / 2
        color: slotRoot.inactiveColor

        Rectangle {
            visible: slotRoot.durationMs > 0 && slotRoot.frac < 0.96 && parent.width >= 10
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
        visible: slotRoot.durationMs > 0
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
