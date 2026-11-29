pragma Singleton
import QtQuick

QtObject {
    property var bridge: null
    property string currentPath: "/new"
    property var backStack: []
    property var forwardStack: []
    property var scrollMemory: ({})

    readonly property bool canGoBack: backStack.length > 0
    readonly property bool canGoForward: forwardStack.length > 0

    signal beforeNavigate(string fromPath)
    signal routeChanged(string newPath, real restoredScrollY)
    signal sameRouteClicked(string path)
    signal historyReset()

    function replaceInitial(rawPath) {
        const resolved = bridge ? bridge.resolve_route(rawPath) : rawPath
        backStack = []
        forwardStack = []
        currentPath = resolved
        routeChanged(resolved, 0)
    }

    function switchRoot(rawPath) {
        const resolved = bridge ? bridge.resolve_route(rawPath) : rawPath
        backStack = []
        forwardStack = []
        historyReset()
        if (resolved === currentPath) {
            sameRouteClicked(resolved)
            return
        }
        currentPath = resolved
        routeChanged(resolved, 0)
    }

    function navigate(rawPath, currentScrollY) {
        const resolved = bridge ? bridge.resolve_route(rawPath) : rawPath
        if (resolved === currentPath) {
            sameRouteClicked(resolved)
            return
        }
        beforeNavigate(currentPath)
        const mem = Object.assign({}, scrollMemory)
        mem[currentPath] = currentScrollY || 0
        scrollMemory = mem

        const b = backStack.slice()
        b.push(currentPath)
        backStack = b
        forwardStack = []
        currentPath = resolved
        routeChanged(resolved, mem[resolved] || 0)
    }

    function goBack(currentScrollY) {
        if (backStack.length === 0) return
        const mem = Object.assign({}, scrollMemory)
        mem[currentPath] = currentScrollY || 0
        scrollMemory = mem

        const b = backStack.slice()
        const prev = b.pop()
        backStack = b

        const f = forwardStack.slice()
        f.push(currentPath)
        forwardStack = f

        currentPath = prev
        routeChanged(prev, mem[prev] || 0)
    }

    function goForward(currentScrollY) {
        if (forwardStack.length === 0) return
        const mem = Object.assign({}, scrollMemory)
        mem[currentPath] = currentScrollY || 0
        scrollMemory = mem

        const f = forwardStack.slice()
        const next = f.pop()
        forwardStack = f

        const b = backStack.slice()
        b.push(currentPath)
        backStack = b

        currentPath = next
        routeChanged(next, mem[next] || 0)
    }
}
