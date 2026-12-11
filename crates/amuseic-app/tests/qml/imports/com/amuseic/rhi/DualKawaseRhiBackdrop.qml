import QtQuick

Item {
    property Item textureSource: null
    property rect sourceRect: Qt.rect(0, 0, 1, 1)
    property real blurStrength: 0.9
    property real saturation: 1.8
    property int iterations: 4
    property real cornerRadius: 0.0
}
