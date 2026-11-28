import QtQuick
import QtQuick.Window
import QtMultimedia
import com.amuseic.rhi 1.0
import "../singletons"

Item {
    id: root
    property string sourceUrl: ""
    property string videoUrl: ""
    property string videoUrlMobile: ""
    readonly property string effectiveVideoUrl: ((root.height > root.width * 1.15 || (Window.window && Theme.isXSmall(Window.window.width))) && root.videoUrlMobile.length > 0)
        ? root.videoUrlMobile
        : root.videoUrl
    property int cornerRadius: Theme.artworkRadius
    property bool circular: false
    property real verticalAlign: 0.5
    property bool videoCover: false
    property bool paused: false
    property bool forceAnimation: false
    property bool pauseForFullScreenModal: true
    property real viewportThreshold: 0.6

    readonly property real effectiveVerticalAlign: root.videoCover ? 0.0 : root.verticalAlign

    readonly property real dpr: (Window.window && Window.window.devicePixelRatio > 0)
        ? Window.window.devicePixelRatio
        : Screen.devicePixelRatio

    // Ratchet-bucketed dimensions so resizing never shrinks/reloads or re-fetches on every 64px step.
    property int _lockedW: 0
    property int _lockedH: 0
    property bool lazyLoad: true
    property bool _imageRequested: false

    function _bucketPx(px) {
        const buckets = [128, 256, 384, 512, 768, 1024, 1536, 2048]
        for (let i = 0; i < buckets.length; i++) {
            if (px <= buckets[i]) return buckets[i]
        }
        return 2048
    }

    function _updateBucket() {
        if (root.width <= 0 || root.height <= 0) return
        const scaleDpr = Math.max(1.0, root.dpr)
        const bw = _bucketPx(root.width * scaleDpr)
        const bh = _bucketPx(root.height * scaleDpr)
        if (bw > root._lockedW) root._lockedW = bw
        if (bh > root._lockedH) root._lockedH = bh
    }

    onSourceUrlChanged: {
        _lockedW = 0
        _lockedH = 0
        _imageRequested = nearViewport || !lazyLoad || forceAnimation
        _updateBucket()
        _attachWatchers()
        scheduleViewportCheck()
    }
    onDprChanged: _updateBucket()

    readonly property string resolvedSourceUrl: {
        const raw = root.sourceUrl || ""
        if (raw.length === 0) return ""
        if (raw.indexOf("mzstatic.com") < 0) return raw
        if (raw.indexOf("/image/thumb/gen/") >= 0 || raw.indexOf("signature=") >= 0 || raw.indexOf("X-Amz-Signature=") >= 0) {
            return raw
        }
        if (root._lockedW <= 0 || root._lockedH <= 0) {
            return raw
        }
        const qIdx = raw.indexOf("?")
        const base = qIdx >= 0 ? raw.slice(0, qIdx) : raw
        const query = qIdx >= 0 ? raw.slice(qIdx) : ""
        const targetW = root._lockedW
        const targetH = root._lockedH
        if (base.indexOf("{w}") >= 0 || base.indexOf("{h}") >= 0) {
            return base
                .replace(/\{w\}/g, String(targetW))
                .replace(/\{h\}/g, String(targetH))
                .replace(/\{c\}/g, "bb")
                .replace(/\{f\}/g, "jpg") + query
        }
        const m = base.match(/^(.*\/)(\d+)x(\d+)([^/]*\.\w+)$/)
        if (!m) return raw
        const curW = parseInt(m[2], 10)
        const curH = parseInt(m[3], 10)
        if (isNaN(curW) || isNaN(curH) || curW <= 0 || curH <= 0) {
            return raw
        }
        const scale = Math.max(targetW / curW, targetH / curH)
        if (scale <= 1.0) {
            return raw
        }
        const newW = Math.max(1, Math.round(curW * scale))
        const newH = Math.max(1, Math.round(curH * scale))
        return m[1] + String(newW) + "x" + String(newH) + m[4] + query
    }

    readonly property int effectiveRadius: circular ? Math.min(width, height) / 2 : cornerRadius

    property bool inViewport: false
    property bool nearViewport: false
    property var _watchedFlickables: []
    property var _watchedAncestors: []
    property var _watchedWindow: null

    readonly property bool windowActive: Window.window !== null
        && Window.window.visible
        && Window.window.visibility !== Window.Hidden
        && Window.window.visibility !== Window.Minimized
        && Window.window.active

    readonly property bool shouldPlay: root.effectiveVideoUrl.length > 0
        && root.visible
        && !root.paused
        && (root.forceAnimation || (
            Theme.animatedArt
            && !Theme.reducedMotion
            && root.windowActive
            && (!root.pauseForFullScreenModal || !Theme.fullScreenModalOpen)
            && root.inViewport
        ))

    function _disconnectWatchers() {
        for (let i = 0; i < _watchedFlickables.length; i++) {
            const f = _watchedFlickables[i]
            if (!f) continue
            try {
                f.contentXChanged.disconnect(scheduleViewportCheck)
                f.contentYChanged.disconnect(scheduleViewportCheck)
                f.widthChanged.disconnect(scheduleViewportCheck)
                f.heightChanged.disconnect(scheduleViewportCheck)
            } catch (e) {}
        }
        _watchedFlickables = []

        for (let i = 0; i < _watchedAncestors.length; i++) {
            const a = _watchedAncestors[i]
            if (!a) continue
            try {
                a.opacityChanged.disconnect(scheduleViewportCheck)
                a.visibleChanged.disconnect(scheduleViewportCheck)
            } catch (e) {}
        }
        _watchedAncestors = []

        if (_watchedWindow) {
            try {
                _watchedWindow.widthChanged.disconnect(scheduleViewportCheck)
                _watchedWindow.heightChanged.disconnect(scheduleViewportCheck)
                _watchedWindow.activeChanged.disconnect(scheduleViewportCheck)
            } catch (e) {}
            _watchedWindow = null
        }
    }

    function _needsViewportTracking() {
        return root.effectiveVideoUrl.length > 0 || (root.lazyLoad && !root._imageRequested && !root.forceAnimation)
    }

    function _attachWatchers() {
        _disconnectWatchers()
        if ((root.effectiveVideoUrl.length === 0 && root.sourceUrl.length === 0) || !root._needsViewportTracking()) return

        const flickList = []
        const ancList = []
        let p = root.parent
        while (p) {
            if ("contentX" in p && "contentY" in p) {
                try {
                    p.contentXChanged.connect(scheduleViewportCheck)
                    p.contentYChanged.connect(scheduleViewportCheck)
                    p.widthChanged.connect(scheduleViewportCheck)
                    p.heightChanged.connect(scheduleViewportCheck)
                    flickList.push(p)
                } catch (e) {}
            }
            if ("opacity" in p && "visible" in p) {
                try {
                    p.opacityChanged.connect(scheduleViewportCheck)
                    p.visibleChanged.connect(scheduleViewportCheck)
                    ancList.push(p)
                } catch (e) {}
            }
            p = p.parent
        }
        _watchedFlickables = flickList
        _watchedAncestors = ancList

        const w = root.Window.window
        if (w) {
            try {
                w.widthChanged.connect(scheduleViewportCheck)
                w.heightChanged.connect(scheduleViewportCheck)
                w.activeChanged.connect(scheduleViewportCheck)
                _watchedWindow = w
            } catch (e) {}
        }
    }

    function scheduleViewportCheck() {
        if (!root) return
        if ((root.effectiveVideoUrl.length === 0 && root.sourceUrl.length === 0) || !root._needsViewportTracking()) return
        if (!viewportCheckTimer.running) {
            viewportCheckTimer.start()
        }
    }

    function updateViewportVisibility() {
        if (!root) return
        if ((root.effectiveVideoUrl.length === 0 && root.sourceUrl.length === 0) || !root.visible || root.width <= 0 || root.height <= 0) {
            root.inViewport = false
            root.nearViewport = false
            return
        }
        const win = root.Window.window
        if (!win || !win.contentItem) {
            root.inViewport = false
            root.nearViewport = false
            return
        }
        const wc = win.contentItem
        const winW = wc.width
        const winH = wc.height
        if (winW <= 0 || winH <= 0) {
            root.inViewport = false
            root.nearViewport = false
            return
        }

        const clippers = []
        let p = root.parent
        while (p && p !== wc) {
            if (!p.visible || p.opacity <= 0.01) {
                root.inViewport = false
                root.nearViewport = false
                return
            }
            if (p.clip || ("contentX" in p && "contentY" in p)) {
                clippers.push(p)
            }
            p = p.parent
        }

        const tl = root.mapToItem(wc, 0, 0)
        const br = root.mapToItem(wc, root.width, root.height)
        const rx1 = Math.min(tl.x, br.x)
        const ry1 = Math.min(tl.y, br.y)
        const rx2 = Math.max(tl.x, br.x)
        const ry2 = Math.max(tl.y, br.y)
        const totalArea = (rx2 - rx1) * (ry2 - ry1)
        if (totalArea <= 0) {
            root.inViewport = false
            root.nearViewport = false
            return
        }

        const padX = 32
        const padY = winH * 0.25
        let near = rx2 > -padX && rx1 < (winW + padX) && ry2 > -padY && ry1 < (winH + padY)

        let ix1 = Math.max(0, rx1)
        let iy1 = Math.max(0, ry1)
        let ix2 = Math.min(winW, rx2)
        let iy2 = Math.min(winH, ry2)

        for (let i = 0; i < clippers.length; i++) {
            const c = clippers[i]
            if (c.width <= 0 || c.height <= 0) {
                root.inViewport = false
                root.nearViewport = false
                return
            }
            const ctl = c.mapToItem(wc, 0, 0)
            const cbr = c.mapToItem(wc, c.width, c.height)
            const cx1 = Math.min(ctl.x, cbr.x)
            const cy1 = Math.min(ctl.y, cbr.y)
            const cx2 = Math.max(ctl.x, cbr.x)
            const cy2 = Math.max(ctl.y, cbr.y)

            const cPadX = (cx2 - cx1) * 0.5
            const cPadY = (cy2 - cy1) * 0.5
            if (rx2 <= cx1 - cPadX || rx1 >= cx2 + cPadX || ry2 <= cy1 - cPadY || ry1 >= cy2 + cPadY) {
                near = false
            }

            ix1 = Math.max(ix1, cx1)
            iy1 = Math.max(iy1, cy1)
            ix2 = Math.min(ix2, cx2)
            iy2 = Math.min(iy2, cy2)
        }

        const visW = Math.max(0, ix2 - ix1)
        const visH = Math.max(0, iy2 - iy1)
        const visRatio = (visW * visH) / totalArea

        root.nearViewport = near
        root.inViewport = visRatio >= root.viewportThreshold
    }

    Timer {
        id: viewportCheckTimer
        interval: 60
        repeat: false
        onTriggered: root.updateViewportVisibility()
    }

    onNearViewportChanged: {
        if (nearViewport && root.sourceUrl.length > 0 && !root._imageRequested) {
            root._imageRequested = true
            if (root.effectiveVideoUrl.length === 0) {
                root._disconnectWatchers()
            }
        }
    }
    onVisibleChanged: {
        updateViewportVisibility()
        if (visible && (effectiveVideoUrl.length > 0 || sourceUrl.length > 0)) Qt.callLater(updateViewportVisibility)
    }
    onEffectiveVideoUrlChanged: {
        _attachWatchers()
        updateViewportVisibility()
        if (effectiveVideoUrl.length > 0) Qt.callLater(updateViewportVisibility)
    }
    onWidthChanged: { _updateBucket(); scheduleViewportCheck() }
    onHeightChanged: { _updateBucket(); scheduleViewportCheck() }
    onXChanged: scheduleViewportCheck()
    onYChanged: scheduleViewportCheck()
    onPausedChanged: updateViewportVisibility()
    onForceAnimationChanged: updateViewportVisibility()
    onWindowActiveChanged: updateViewportVisibility()
    onParentChanged: {
        _attachWatchers()
        scheduleViewportCheck()
    }
    Window.onWindowChanged: {
        _attachWatchers()
        scheduleViewportCheck()
    }
    Component.onCompleted: {
        _updateBucket()
        _attachWatchers()
        updateViewportVisibility()
        if (effectiveVideoUrl.length > 0 || sourceUrl.length > 0) Qt.callLater(updateViewportVisibility)
    }
    Component.onDestruction: _disconnectWatchers()

    Rectangle {
        id: bg
        anchors.fill: parent
        radius: root.effectiveRadius
        color: Theme.playerMissingArtworkBg
        visible: !roundedImg.ready && root.effectiveVideoUrl.length === 0

        SvgIcon {
            anchors.centerIn: parent
            width: Math.min(40, parent.width * 0.35)
            height: width
            iconWidth: width
            iconHeight: height
            source: "qrc:/icons/app-icon.svg"
            iconColor: Theme.playerMissingArtworkIcon
        }
    }

    RoundedArtworkItem {
        id: roundedImg
        anchors.fill: parent
        radius: root.effectiveRadius
        verticalAlign: root.effectiveVerticalAlign
        sourceSize: (root._lockedW > 0 && root._lockedH > 0) ? Qt.size(root._lockedW, root._lockedH) : Qt.size(512, 512)
        source: (root._imageRequested || !root.lazyLoad || root.forceAnimation) ? root.resolvedSourceUrl : ""
        visible: roundedImg.ready && root.effectiveVideoUrl.length === 0
    }

    Item {
        id: artContent
        anchors.fill: parent
        visible: root.effectiveVideoUrl.length > 0
        layer.enabled: root.effectiveRadius > 0
            && root.effectiveVideoUrl.length > 0
            && (root.nearViewport || root.forceAnimation)
        layer.smooth: true
        layer.textureSize: Qt.size(Math.max(1, Math.round(width * root.dpr)), Math.max(1, Math.round(height * root.dpr)))
        layer.effect: ShaderEffect {
            readonly property vector2d uSize: Qt.vector2d(artContent.width, artContent.height)
            readonly property real uRadius: root.effectiveRadius
            fragmentShader: "qrc:/shaders/rounded_mask.frag.qsb"
        }

        Image {
            id: img
            anchors.fill: parent
            source: (root.effectiveVideoUrl.length > 0 && (root._imageRequested || !root.lazyLoad || root.forceAnimation))
                ? root.resolvedSourceUrl
                : ""
            sourceSize: (root._lockedW > 0 && root._lockedH > 0) ? Qt.size(root._lockedW, root._lockedH) : undefined
            fillMode: Image.PreserveAspectCrop
            verticalAlignment: root.effectiveVerticalAlign <= 0.1 ? Image.AlignTop : Image.AlignVCenter
            smooth: true
            mipmap: false
            asynchronous: true
            cache: true
            visible: img.status === Image.Ready && !(videoLoader.item && videoLoader.item.videoOpaque)
        }

        Loader {
            id: videoLoader
            anchors.fill: parent
            active: root.visible && root.effectiveVideoUrl.length > 0 && (root.forceAnimation || root.nearViewport)
            sourceComponent: Item {
                id: videoItem
                anchors.fill: parent
                clip: true
                readonly property bool videoOpaque: videoFadeWrap.opacity >= 0.99

                MediaPlayer {
                    id: motionPlayer
                    property bool hasDecodedFrame: false
                    property bool videoReady: false
                    readonly property bool wantPlay: root.shouldPlay
                    source: root.effectiveVideoUrl
                    loops: MediaPlayer.Infinite
                    autoPlay: root.shouldPlay
                    videoOutput: motionOutput

                    function _syncVideoReady() {
                        if (hasDecodedFrame && playbackState === MediaPlayer.PlayingState) {
                            videoReady = true
                        }
                    }

                    onWantPlayChanged: {
                        if (wantPlay) {
                            play()
                        } else {
                            pause()
                        }
                    }
                    onPlaybackStateChanged: _syncVideoReady()
                    onSourceChanged: {
                        hasDecodedFrame = false
                        videoReady = false
                    }
                    onMediaStatusChanged: {
                        if (mediaStatus === MediaPlayer.NoMedia || mediaStatus === MediaPlayer.InvalidMedia) {
                            hasDecodedFrame = false
                            videoReady = false
                        } else if (mediaStatus === MediaPlayer.EndOfMedia && root.shouldPlay) {
                            setPosition(0)
                            play()
                        }
                    }
                    onErrorOccurred: {
                        hasDecodedFrame = false
                        videoReady = false
                    }
                    Component.onCompleted: {
                        if (root.shouldPlay) play()
                    }
                    Component.onDestruction: {
                        stop()
                        source = ""
                    }
                }

                Connections {
                    target: motionOutput.videoSink
                    function onVideoFrameChanged() {
                        if (!motionPlayer.hasDecodedFrame) {
                            motionPlayer.hasDecodedFrame = true
                        }
                        motionPlayer._syncVideoReady()
                    }
                }

                Item {
                    id: videoFadeWrap
                    anchors.fill: parent
                    clip: true
                    opacity: motionPlayer.videoReady ? 1.0 : 0.0
                    Behavior on opacity {
                        enabled: motionPlayer.videoReady
                        NumberAnimation { duration: 200; easing.type: Easing.OutQuad }
                    }

                    VideoOutput {
                        id: motionOutput
                        readonly property size natSize: motionOutput.videoSink ? motionOutput.videoSink.videoSize : Qt.size(0, 0)
                        readonly property bool hasNatSize: natSize.width > 0 && natSize.height > 0
                        readonly property real vAspect: hasNatSize ? (natSize.width / natSize.height) : 1.0
                        readonly property real cAspect: (parent.width > 0 && parent.height > 0) ? (parent.width / parent.height) : 1.0
                        readonly property bool fitByHeight: hasNatSize && (vAspect > cAspect)

                        x: !hasNatSize ? 0 : (fitByHeight ? (parent.width - width) * 0.5 : 0)
                        y: !hasNatSize ? 0 : (fitByHeight ? 0 : (parent.height - height) * root.effectiveVerticalAlign)
                        width: !hasNatSize ? parent.width : (fitByHeight ? parent.height * vAspect : parent.width)
                        height: !hasNatSize ? parent.height : (fitByHeight ? parent.height : parent.width / vAspect)
                        fillMode: hasNatSize ? VideoOutput.Stretch : VideoOutput.PreserveAspectCrop
                    }
                }
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        radius: root.effectiveRadius
        visible: root.effectiveRadius > 0
        color: "transparent"
        border.width: 1
        border.color: Theme.glassMaterialInnerStroke
    }
}
