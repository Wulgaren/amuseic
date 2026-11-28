import QtQuick
import QtQuick.Layouts
import QtQuick.Effects
import QtQuick.Window
import "../singletons"
import "../components"

Item {
    id: root
    implicitWidth: Theme.rightPanelWidth
    width: Theme.rightPanelWidth
    property var playerBridge: null
    property Item backdropSource: null
    property bool docked: false
    property int topWindowInset: 0
    property string ambientBgColor: ""
    property bool ambientIsDark: false
    property int activeTab: 0

    readonly property bool effectiveDark: (root.docked && root.ambientBgColor.length > 0) ? root.ambientIsDark : Theme.isDark
    readonly property color fgPrimary: effectiveDark ? "#f2ffffff" : "#e8141417"
    readonly property color fgSecondary: effectiveDark ? "#a3ffffff" : "#8f141417"
    readonly property color subtleBg: effectiveDark ? "#1affffff" : "#0e000000"
    readonly property color pillActiveBg: effectiveDark ? "#38ffffff" : "#ffffff"
    readonly property color hoverBg: effectiveDark ? "#18ffffff" : "#0c000000"
    readonly property color borderCol: effectiveDark ? "#22ffffff" : "#18000000"

    signal closeRequested()
    signal contextMenuRequested(var payload, real gx, real gy)

    readonly property var allQueueItems: {
        const raw = playerBridge ? (playerBridge.queue_json || "[]") : "[]"
        try {
            const arr = JSON.parse(raw)
            return Array.isArray(arr) ? arr : []
        } catch (e) {
            return []
        }
    }
    readonly property int curIdx: playerBridge ? playerBridge.current_index : -1
    readonly property var upcomingEntries: {
        const out = []
        const start = root.curIdx >= 0 ? root.curIdx + 1 : 0
        for (let i = start; i < root.allQueueItems.length; i++) {
            out.push({ queueIndex: i, item: root.allQueueItems[i] })
        }
        return out
    }
    readonly property var historyEntries: {
        const raw = playerBridge ? (playerBridge.history_json || "[]") : "[]"
        try {
            const arr = JSON.parse(raw)
            return Array.isArray(arr) ? arr.slice().reverse() : []
        } catch (e) {
            return []
        }
    }

    Rectangle {
        id: drawerMask
        anchors.fill: parent
        radius: root.docked ? 0 : Theme.radiusLg
        visible: false
        layer.enabled: !root.docked && root.visible && !Theme.increasedContrast
    }

    GlassBackdrop {
        anchors.fill: parent
        visible: !Theme.increasedContrast && root.backdropSource !== null
        sourceItem: root.backdropSource
        live: root.visible && !Theme.increasedContrast && root.backdropSource !== null
        blurStrength: Theme.glassBlurStrength
        saturation: Theme.glassSaturation
        downscale: 4.0
        layer.enabled: visible && !root.docked
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: drawerMask
        }
        sourceRect: {
            if (!root.backdropSource) return Qt.rect(0, 0, 1, 1)
            const bw = root.backdropSource.width
            const bh = root.backdropSource.height
            if (bw <= 0 || bh <= 0) return Qt.rect(0, 0, 1, 1)
            const srcOffsetY = root.backdropSource.parent ? root.backdropSource.parent.y : 0
            const rx = Math.max(0, Math.min(bw - 1, root.x))
            const ry = Math.max(0, Math.min(bh - 1, root.y - srcOffsetY))
            return Qt.rect(rx, ry, Math.max(1, root.width), Math.max(1, root.height))
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: root.docked ? 0 : Theme.radiusLg
        color: root.docked
            ? Theme.sidebarGlassTint(root.ambientBgColor.length > 0, root.ambientIsDark)
            : (Theme.isDark ? "#eb202024" : "#f0ffffff")
        border.width: root.docked ? 0 : 1
        border.color: Theme.glassMaterialInnerStroke

        Rectangle {
            visible: root.docked
            anchors.left: parent.left
            anchors.top: parent.top
            anchors.bottom: parent.bottom
            width: 1
            color: root.borderCol
        }
    }

    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.AllButtons
        hoverEnabled: true
    }
    WheelHandler {
        acceptedDevices: PointerDevice.AllDevices
        onWheel: (wheel) => { wheel.accepted = true }
    }

    Item {
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        height: 44
        visible: root.docked

        DragHandler {
            enabled: root.docked
            target: null
            onActiveChanged: if (active && root.Window.window) root.Window.window.startSystemMove()
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        anchors.bottomMargin: 16
        anchors.topMargin: 16 + (root.docked ? root.topWindowInset : 0)
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Rectangle {
                id: segBar
                Layout.fillWidth: true
                height: 32
                radius: Theme.radiusSm + 2
                color: root.subtleBg

                Rectangle {
                    id: segThumb
                    y: 2
                    height: parent.height - 4
                    width: (parent.width - 6) / 2
                    x: root.activeTab === 0 ? 2 : (parent.width - width - 2)
                    radius: Theme.radiusSm
                    color: root.pillActiveBg
                    Behavior on x {
                        enabled: !Theme.reducedMotion
                        SpringAnimation { spring: Theme.springSnappy; damping: Theme.dampingSnappy }
                    }
                }

                RowLayout {
                    anchors.fill: parent
                    anchors.margins: 2
                    spacing: 2

                    Item {
                        Layout.fillWidth: true
                        Layout.fillHeight: true

                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("ASE.Web.Music.PlayingNext")
                            font.family: Typography.fontFamily
                            font.pixelSize: 12
                            font.weight: root.activeTab === 0 ? Font.DemiBold : Font.Medium
                            color: root.activeTab === 0 ? root.fgPrimary : root.fgSecondary
                        }

                        MouseArea {
                            anchors.fill: parent
                            onClicked: root.activeTab = 0
                        }
                    }

                    Item {
                        Layout.fillWidth: true
                        Layout.fillHeight: true

                        Text {
                            anchors.centerIn: parent
                            text: Strings.t("Amuseic.UpNext.History")
                            font.family: Typography.fontFamily
                            font.pixelSize: 12
                            font.weight: root.activeTab === 1 ? Font.DemiBold : Font.Medium
                            color: root.activeTab === 1 ? root.fgPrimary : root.fgSecondary
                        }

                        MouseArea {
                            anchors.fill: parent
                            onClicked: root.activeTab = 1
                        }
                    }
                }
            }

            Rectangle {
                width: 48
                height: 28
                radius: 8
                visible: root.activeTab === 0 && root.upcomingEntries.length > 0
                color: clearMouse.containsMouse ? root.subtleBg : "transparent"

                Text {
                    anchors.centerIn: parent
                    text: Strings.t("ASE.Web.Music.UpNext.Clear")
                    font.family: Typography.fontFamily
                    font.pixelSize: 12
                    font.weight: Font.Medium
                    color: Theme.destructiveColor
                }

                MouseArea {
                    id: clearMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: if (root.playerBridge) root.playerBridge.clear_queue()
                }
            }
        }

        RowLayout {
            visible: root.activeTab === 0
            Layout.fillWidth: true
            spacing: 8

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 1

                Text {
                    text: Strings.t("ASE.Web.Music.UpNext.Autoplay.Heading")
                    font.family: Typography.fontFamily
                    font.pixelSize: 13
                    font.weight: Font.DemiBold
                    color: root.fgPrimary
                }

                Text {
                    text: Strings.t("ASE.Web.Music.UpNext.Autoplay.Description")
                    font.family: Typography.fontFamily
                    font.pixelSize: 11
                    color: root.fgSecondary
                }
            }

            Rectangle {
                width: 34
                height: 24
                radius: 12
                color: (root.playerBridge && root.playerBridge.autoplay_enabled) ? Theme.systemRed : root.subtleBg

                SvgIcon {
                    anchors.centerIn: parent
                    width: 16
                    height: 16
                    iconWidth: 16
                    iconHeight: 16
                    source: "qrc:/icons/autoplay.svg"
                    iconColor: (root.playerBridge && root.playerBridge.autoplay_enabled) ? "#ffffff" : root.fgSecondary
                }

                MouseArea {
                    anchors.fill: parent
                    onClicked: if (root.playerBridge) root.playerBridge.toggle_autoplay()
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            height: 1
            color: root.borderCol
        }

        ListView {
            visible: root.activeTab === 0
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 4
            model: root.upcomingEntries

            delegate: Rectangle {
                id: queueRow
                required property var modelData
                required property int index
                width: ListView.view.width
                height: 50
                radius: 8
                color: qMouse.containsMouse ? root.hoverBg : "transparent"

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 6
                    anchors.rightMargin: 6
                    spacing: 10

                    ArtworkImage {
                        Layout.preferredWidth: 36
                        Layout.preferredHeight: 36
                        cornerRadius: 6
                        sourceUrl: modelData.item.artwork_url || ""
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1

                        Text {
                            Layout.fillWidth: true
                            text: modelData.item.title || ""
                            elide: Text.ElideRight
                            font.family: Typography.fontFamily
                            font.pixelSize: 13
                            font.weight: Font.Medium
                            color: root.fgPrimary
                        }

                        Text {
                            Layout.fillWidth: true
                            text: modelData.item.artist_name || ""
                            elide: Text.ElideRight
                            font.family: Typography.fontFamily
                            font.pixelSize: 11
                            color: root.fgSecondary
                        }
                    }

                    RowLayout {
                        visible: qMouse.containsMouse || upMouse.containsMouse || downMouse.containsMouse || rmMouse.containsMouse
                        spacing: 2

                        Rectangle {
                            width: 20
                            height: 20
                            radius: 6
                            visible: index > 0
                            color: upMouse.containsMouse ? root.subtleBg : "transparent"

                            SvgIcon {
                                anchors.centerIn: parent
                                width: 10
                                height: 10
                                iconWidth: 10
                                iconHeight: 6
                                rotation: 180
                                source: "qrc:/icons/chevron.svg"
                                iconColor: upMouse.containsMouse ? root.fgPrimary : root.fgSecondary
                            }

                            MouseArea {
                                id: upMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: {
                                    if (root.playerBridge) {
                                        root.playerBridge.move_queue_item(modelData.queueIndex, modelData.queueIndex - 1)
                                    }
                                }
                            }
                        }

                        Rectangle {
                            width: 20
                            height: 20
                            radius: 6
                            visible: index + 1 < root.upcomingEntries.length
                            color: downMouse.containsMouse ? root.subtleBg : "transparent"

                            SvgIcon {
                                anchors.centerIn: parent
                                width: 10
                                height: 10
                                iconWidth: 10
                                iconHeight: 6
                                source: "qrc:/icons/chevron.svg"
                                iconColor: downMouse.containsMouse ? root.fgPrimary : root.fgSecondary
                            }

                            MouseArea {
                                id: downMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: {
                                    if (root.playerBridge) {
                                        root.playerBridge.move_queue_item(modelData.queueIndex, modelData.queueIndex + 1)
                                    }
                                }
                            }
                        }

                        Rectangle {
                            width: 20
                            height: 20
                            radius: 6
                            color: rmMouse.containsMouse ? root.subtleBg : "transparent"

                            SvgIcon {
                                anchors.centerIn: parent
                                width: 10
                                height: 10
                                iconWidth: 10
                                iconHeight: 10
                                source: "qrc:/icons/close.svg"
                                iconColor: Theme.systemRed
                            }

                            MouseArea {
                                id: rmMouse
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: {
                                    if (root.playerBridge) {
                                        root.playerBridge.remove_queue_item(modelData.queueIndex)
                                    }
                                }
                            }
                        }
                    }
                }

                MouseArea {
                    id: qMouse
                    anchors.fill: parent
                    anchors.rightMargin: 64
                    hoverEnabled: true
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onClicked: (mouse) => {
                        if (mouse.button === Qt.RightButton) {
                            const pt = qMouse.mapToGlobal(mouse.x, mouse.y)
                            root.contextMenuRequested(modelData.item, pt.x, pt.y)
                            return
                        }
                        if (root.playerBridge) {
                            root.playerBridge.play_queue_index(modelData.queueIndex)
                        }
                    }
                }
            }

            Text {
                anchors.centerIn: parent
                visible: root.upcomingEntries.length === 0
                text: Strings.t("ASE.Web.Music.UpNext.Empty")
                font.family: Typography.fontFamily
                font.pixelSize: 13
                color: root.fgSecondary
            }
        }

        ListView {
            visible: root.activeTab === 1
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 4
            model: root.historyEntries

            delegate: Rectangle {
                required property var modelData
                width: ListView.view.width
                height: 48
                radius: 8
                color: histMouse.containsMouse ? root.hoverBg : "transparent"

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 6
                    anchors.rightMargin: 6
                    spacing: 10

                    ArtworkImage {
                        Layout.preferredWidth: 34
                        Layout.preferredHeight: 34
                        cornerRadius: 6
                        sourceUrl: modelData.artwork_url || ""
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1

                        Text {
                            Layout.fillWidth: true
                            text: modelData.title || ""
                            elide: Text.ElideRight
                            font.family: Typography.fontFamily
                            font.pixelSize: 13
                            font.weight: Font.Medium
                            color: root.fgPrimary
                        }

                        Text {
                            Layout.fillWidth: true
                            text: modelData.artist_name || ""
                            elide: Text.ElideRight
                            font.family: Typography.fontFamily
                            font.pixelSize: 11
                            color: root.fgSecondary
                        }
                    }
                }

                MouseArea {
                    id: histMouse
                    anchors.fill: parent
                    hoverEnabled: true
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    onClicked: (mouse) => {
                        if (mouse.button === Qt.RightButton) {
                            const pt = histMouse.mapToGlobal(mouse.x, mouse.y)
                            root.contextMenuRequested(modelData, pt.x, pt.y)
                            return
                        }
                        if (root.playerBridge) {
                            root.playerBridge.play_payload_json(JSON.stringify(modelData), false)
                        }
                    }
                }
            }

            Text {
                anchors.centerIn: parent
                visible: root.historyEntries.length === 0
                text: Strings.t("Amuseic.UpNext.HistoryEmpty")
                font.family: Typography.fontFamily
                font.pixelSize: 13
                color: root.fgSecondary
            }
        }
    }
}
