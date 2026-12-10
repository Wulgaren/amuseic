pragma Singleton
import QtQuick

QtObject {
    readonly property string fontFamily: Theme.layoutFontFamily.length > 0 ? Theme.layoutFontFamily : Qt.application.font.family
    readonly property real fontScale: Theme.layoutFontScale

    readonly property int largeTitleSize: Math.round(30 * fontScale)
    readonly property real largeTitleLineHeight: 1.2

    readonly property int title1Size: Math.round(24 * fontScale)
    readonly property real title1LineHeight: 1.18

    readonly property int title2Size: Math.round(19 * fontScale)
    readonly property real title2LineHeight: 1.26

    readonly property int title3Size: Math.round(17 * fontScale)
    readonly property real title3LineHeight: 1.29

    readonly property int headlineSize: Math.round(15 * fontScale)
    readonly property real letterSpacing: Theme.styleNum("Typography", "letterSpacing", 0.0)
    readonly property real wordSpacing: Theme.styleNum("Typography", "wordSpacing", 0.0)
    readonly property int bodyWeight: Theme.styleFontWeight("Typography", Font.Normal)
    readonly property int headlineWeight: Theme.styleFontWeight("Typography", Font.Bold)

    readonly property int bodySize: Math.round(14 * fontScale)
    readonly property real bodyLineHeight: Theme.styleNum("Typography", "lineHeight", 1.25)
    readonly property int bodyReducedSize: Math.round(15 * fontScale)

    readonly property int calloutSize: Math.round(13 * fontScale)
    readonly property real calloutLineHeight: 1.25

    readonly property int subheadSize: Math.round(12 * fontScale)
    readonly property real subheadLineHeight: 1.27

    readonly property int caption1Size: Math.round(11 * fontScale)
    readonly property int caption2Size: Math.round(11 * fontScale)
}
