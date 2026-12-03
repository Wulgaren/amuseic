import QtQuick
import QtQuick.Window
import com.amuseic.rhi 1.0
import "../singletons"

Item {
    id: root
    clip: true

    property Item sourceItem: null
    property rect sourceRect: Qt.rect(0, 0, 1, 1)
    property bool live: true
    property real blurStrength: Theme.glassBlurStrength
    property real saturation: Theme.glassSaturation
    property real downscale: 2.0
    property int iterations: 4
    property real cornerRadius: 0.0

    readonly property bool activeCapture: root.visible && root.live && root.sourceItem !== null && root.width > 0 && root.height > 0
    readonly property real dpr: (Window.window && Window.window.devicePixelRatio > 0)
        ? Window.window.devicePixelRatio
        : (Screen.devicePixelRatio > 0 ? Screen.devicePixelRatio : 1.0)
    readonly property real effectiveDownscale: Math.max(1.0, Math.min(2.0, root.downscale))
    readonly property int captureWidth: Math.max(8, Math.round((root.width * dpr) / effectiveDownscale) & ~1)
    readonly property int captureHeight: Math.max(8, Math.round((root.height * dpr) / effectiveDownscale) & ~1)

    ShaderEffectSource {
        id: captureSource
        width: 1
        height: 1
        visible: root.activeCapture
        opacity: 0.001
        smooth: true
        mipmap: true
        sourceItem: root.sourceItem
        sourceRect: root.sourceRect
        live: root.activeCapture
        textureSize: Qt.size(root.captureWidth, root.captureHeight)
    }

    DualKawaseRhiBackdrop {
        id: kawaseRhi
        anchors.fill: parent
        visible: root.visible && root.sourceItem !== null
        textureSource: captureSource
        blurStrength: root.blurStrength
        saturation: root.saturation
        iterations: root.iterations
        cornerRadius: root.cornerRadius
    }
}
