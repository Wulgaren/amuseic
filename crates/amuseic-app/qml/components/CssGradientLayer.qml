import QtQuick

Canvas {
    id: root
    property var gradientSpec: null
    property real cornerRadius: 0

    visible: gradientSpec !== null && gradientSpec !== undefined && Array.isArray(gradientSpec.stops) && gradientSpec.stops.length >= 2

    onGradientSpecChanged: requestPaint()
    onCornerRadiusChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    onVisibleChanged: if (visible) requestPaint()

    onPaint: {
        const ctx = getContext("2d")
        ctx.reset()
        if (!visible || width <= 0 || height <= 0) return

        const stops = gradientSpec.stops
        const angleDeg = typeof gradientSpec.angle === "number" ? gradientSpec.angle : 180
        const rad = (angleDeg - 90) * Math.PI / 180.0
        const cx = width * 0.5
        const cy = height * 0.5
        const dx = Math.cos(rad)
        const dy = Math.sin(rad)
        const halfLen = (Math.abs(width * dx) + Math.abs(height * dy)) * 0.5
        const x0 = cx - dx * halfLen
        const y0 = cy - dy * halfLen
        const x1 = cx + dx * halfLen
        const y1 = cy + dy * halfLen

        const grad = ctx.createLinearGradient(x0, y0, x1, y1)
        for (let i = 0; i < stops.length; i++) {
            const st = stops[i]
            const pos = Math.max(0.0, Math.min(1.0, Number(st.pos) || 0))
            grad.addColorStop(pos, st.color || "#00000000")
        }

        const r = Math.max(0, Math.min(cornerRadius, width * 0.5, height * 0.5))
        ctx.beginPath()
        if (r > 0.5) {
            ctx.moveTo(r, 0)
            ctx.lineTo(width - r, 0)
            ctx.arcTo(width, 0, width, r, r)
            ctx.lineTo(width, height - r)
            ctx.arcTo(width, height, width - r, height, r)
            ctx.lineTo(r, height)
            ctx.arcTo(0, height, 0, height - r, r)
            ctx.lineTo(0, r)
            ctx.arcTo(0, 0, r, 0, r)
        } else {
            ctx.rect(0, 0, width, height)
        }
        ctx.closePath()
        ctx.fillStyle = grad
        ctx.fill()
    }
}
