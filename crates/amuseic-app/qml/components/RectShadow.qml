import QtQuick
import "../singletons"

ShaderEffect {
    id: root

    property real radius: 0
    property real blur: 20
    property real spread: 0
    property real offsetX: 0
    property real offsetY: 8
    property color color: "#33000000"
    property bool hollow: false

    readonly property real pad: Math.ceil(Math.max(0, blur) * 1.5 + Math.max(0, spread) + Math.max(Math.abs(offsetX), Math.abs(offsetY))) + 2

    anchors.fill: parent
    anchors.margins: -pad
    visible: !Theme.increasedContrast && parent !== null && parent.width > 0 && parent.height > 0 && color.a > 0

    property color uColor: root.color
    property vector2d uSize: Qt.vector2d(Math.max(1, width), Math.max(1, height))
    property vector2d uBoxSize: Qt.vector2d(Math.max(1, parent ? parent.width : 1), Math.max(1, parent ? parent.height : 1))
    property vector2d uOffset: Qt.vector2d(root.offsetX, root.offsetY)
    property real uRadius: root.radius
    property real uBlur: root.blur
    property real uSpread: root.spread
    property real uHollow: root.hollow ? 1.0 : 0.0

    fragmentShader: "qrc:/shaders/rect_shadow.frag.qsb"
}
