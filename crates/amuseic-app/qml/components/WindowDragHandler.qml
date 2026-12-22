import QtQuick

// Lets the user drag the window by the parent item. Controls that share the space go above or inside it.
DragHandler {
    id: handler
    // macos_window.mm looks handlers up by this name: AppKit itself drags windows that have a title bar.
    objectName: "windowDragHandler"
    target: null

    readonly property var hostWindow: parent ? parent.Window.window : null
    readonly property bool followsPointer: Qt.platform.os === "osx" && Boolean(hostWindow && (hostWindow.flags & Qt.FramelessWindowHint))

    onActiveChanged: if (active && hostWindow && Qt.platform.os !== "osx") hostWindow.startSystemMove()
    onCentroidChanged: {
        if (!active || !followsPointer) return
        hostWindow.x += Math.round(centroid.scenePosition.x - centroid.scenePressPosition.x)
        hostWindow.y += Math.round(centroid.scenePosition.y - centroid.scenePressPosition.y)
    }
}
