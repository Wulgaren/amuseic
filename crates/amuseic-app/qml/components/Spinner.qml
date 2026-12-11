import QtQuick
import "../singletons"

// Simple arc spinner. Qt Quick Controls' macOS BusyIndicator needs an animated
// image this deployment does not ship, so it renders nothing.
Item {
    id: root
    property int size: 18
    property color color: Theme.systemSecondary
    width: size
    height: size
    RotationAnimator on rotation {
        from: 0
        to: 360
        duration: 900
        loops: Animation.Infinite
        running: root.visible
    }
    Canvas {
        id: canvas
        anchors.fill: parent
        onPaint: {
            const ctx = getContext("2d");
            const r = root.size / 2 - root.size / 8;
            ctx.clearRect(0, 0, width, height);
            ctx.strokeStyle = root.color;
            ctx.lineWidth = root.size / 8;
            ctx.lineCap = "round";
            ctx.beginPath();
            ctx.arc(root.size / 2, root.size / 2, r, 0, Math.PI * 1.4);
            ctx.stroke();
        }
        onWidthChanged: requestPaint()
    }
}
