pragma Singleton
import QtQuick

QtObject {
    readonly property string fontFamily: Qt.platform.os === "osx" ? ".AppleSystemUIFont" : "SF Pro"

    readonly property int largeTitleSize: 30
    readonly property real largeTitleLineHeight: 1.2

    readonly property int title1Size: 24
    readonly property real title1LineHeight: 1.18

    readonly property int title2Size: 19
    readonly property real title2LineHeight: 1.26

    readonly property int title3Size: 17
    readonly property real title3LineHeight: 1.29

    readonly property int headlineSize: 15
    readonly property int headlineWeight: Font.Bold

    readonly property int bodySize: 14
    readonly property real bodyLineHeight: 1.25
    readonly property int bodyReducedSize: 15

    readonly property int calloutSize: 13
    readonly property real calloutLineHeight: 1.25

    readonly property int subheadSize: 12
    readonly property real subheadLineHeight: 1.27

    readonly property int caption1Size: 11
    readonly property int caption2Size: 11
}
