import QtQuick
import QtQuick.Layouts
import "../../singletons"

Text {
    property real topGap: 0
    font.family: Typography.fontFamily
    font.pixelSize: 12
    font.weight: Font.DemiBold
    color: Theme.systemSecondary
    Layout.leftMargin: 4
    Layout.topMargin: topGap
}
