import QtQuick

// Windows a long list of rows inside a page that an outer Flickable scrolls.
// Put a Repeater over slotCount inside it, give each delegate `rowAt(index)` as its row and
// `rowTop(row)` as its y. Delegates are reused for other rows as the page scrolls, and one
// whose row is -1 has nothing to show.
Item {
    id: root
    property int count: 0
    property real rowHeight: 56
    property real spacing: 2
    property bool active: true
    // The visible part of the page, in this item's coordinates.
    property real viewTop: 0
    property real viewHeight: 0
    // Optional row => pixels that row needs on top of rowHeight.
    property var extraHeight: null
    // extraAbove[i] is the total extra height before row i.
    readonly property var extraAbove: {
        if (!extraHeight) return []
        const totals = [0]
        for (let i = 0; i < count; i++) totals.push(totals[i] + extraHeight(i))
        return totals
    }
    // This row keeps its delegate however far the page scrolls, for a row being dragged.
    property int pinnedRow: -1

    readonly property real rowStep: rowHeight + spacing
    // Rounded so resizing the window does not rebuild the pool on every pixel.
    readonly property real windowHeight: Math.ceil(Math.max(800, viewHeight) * 2 / 400) * 400
    // Sized for the shortest row there is: rowHeight usually comes from the pool itself.
    readonly property int poolSize: active ? Math.min(count, Math.ceil(windowHeight / 44)) : 0
    // One spare, which stands in for the slot a pinned row occupies.
    readonly property int slotCount: poolSize > 0 ? poolSize + 1 : 0
    readonly property int firstRow: {
        const top = viewTop - (windowHeight - viewHeight) / 2
        const last = Math.max(0, count - poolSize)
        let row = Math.max(0, Math.min(last, Math.floor(top / rowStep)))
        while (row > 0 && rowTop(row) > top) row--
        return row
    }

    function rowAt(index) {
        const pinnedSlot = pinnedRow >= 0 ? pinnedRow % poolSize : -1
        if (index === pinnedSlot) return pinnedRow
        const slot = index === poolSize ? pinnedSlot : index
        if (slot < 0) return -1
        const offset = (slot - firstRow) % poolSize
        const row = firstRow + (offset < 0 ? offset + poolSize : offset)
        return row === pinnedRow ? -1 : row
    }
    function rowTop(row) {
        return row * rowStep + (extraAbove[row] || 0)
    }

    implicitHeight: count > 0 ? rowTop(count) - spacing : 0
}
