import QtQuick
import QtQuick.Controls
import QtQuick.Window
import com.amuseic.lyrics.rhi 1.0

// Thin bridge adapting AMuseic's playerBridge + lyricsBridge to the unmodified
// official yourLyrics Qt port (`vendor/yourlyrics_qt/qml/LyricsColumn.qml`).
Item {
    id: root

    property var playerBridge: null
    property var lyricsBridge: null
    property bool fullscreenMode: true
    property bool active: true
    property var offscreenFrameHost: null
    property real baseFontSize: fullscreenMode ? 38 : 28
    property color defaultLyricColor: "#ffffff"
    property bool blurInactiveEnabled: true
    property bool relaxScroll: false
    property bool replaceWithRomanization: false
    property string writtenByLabel: "Written by:"
    property string providedByLabel: "Lyrics provided by:"
    property string syncedByLabel: "Submitted by "
    property string lyricsNotAvailableLabel: "Lyrics Not Available"
    property string timingResetToastText: "Lyrics timing reset (0 ms)"
    property string timingOffsetToastTemplate: "Lyrics offset: @@offset@@ ms"

    property real userOffsetMs: 0
    property bool userScrolling: columnLoader.item ? columnLoader.item.userScrolling : false

    property real currentTimeMs: playerBridge ? playerBridge.position_ms : 0
    property bool isPlaying: playerBridge ? playerBridge.is_playing : false
    readonly property bool showTranslit: lyricsBridge ? !!lyricsBridge.show_transliteration : false
    readonly property bool isPlainTextMode: !!(lyricsBridge && lyricsBridge.has_lyrics && !lyricsBridge.is_synced)
    readonly property bool hasLyrics: !!(lyricsBridge && lyricsBridge.has_lyrics)

    property real _anchorPosMs: 0
    property real _anchorWallMs: Date.now()
    property string _toastText: ""
    property bool _toastVisible: false

    signal seekRequested(real timeMs)
    signal seekToMs(int targetMs)
    onSeekRequested: (t) => seekToMs(Math.round(t))

    function showToast(msg) {
        root._toastText = msg
        root._toastVisible = true
        toastHideTimer.restart()
    }

    function adjustUserOffsetMs(valueMs, isAbsolute) {
        const nextVal = isAbsolute ? valueMs : (root.userOffsetMs + valueMs)
        root.userOffsetMs = Math.max(-5000, Math.min(5000, Math.round(nextVal)))
        const sign = root.userOffsetMs > 0 ? "+" : ""
        const offsetText = sign + Math.round(root.userOffsetMs)
        showToast(root.userOffsetMs === 0
            ? root.timingResetToastText
            : root.timingOffsetToastTemplate.replace("@@offset@@", offsetText))
        nowPlayingAdapter.positionChanged()
        if (columnLoader.item) columnLoader.item.syncPlayback(nowPlayingAdapter.livePosition(), root.isPlaying, false)
    }

    function forceScrollToActive() {
        if (columnLoader.item) columnLoader.item.forceScrollToActive()
        if (columnLoader.item) columnLoader.item.syncPlayback(nowPlayingAdapter.livePosition(), root.isPlaying, false)
    }

    onCurrentTimeMsChanged: {
        const now = Date.now()
        const prevEst = root.isPlaying
            ? (root._anchorPosMs + Math.max(0, Math.min(2000, now - root._anchorWallMs)))
            : root._anchorPosMs
        const delta = Math.abs(root.currentTimeMs - prevEst)
        root._anchorPosMs = root.currentTimeMs
        root._anchorWallMs = now
        if (!root.isPlaying || delta > 350) {
            nowPlayingAdapter.positionChanged()
            if (delta > 600) {
                if (columnLoader.item) columnLoader.item.syncPlayback(nowPlayingAdapter.livePosition(), root.isPlaying, true)
            }
        }
    }

    onIsPlayingChanged: {
        root._anchorPosMs = root.currentTimeMs
        root._anchorWallMs = Date.now()
    }

    readonly property string plainTextFull: {
        if (!isPlainTextMode) return ""
        const raw = lyricsBridge ? (lyricsBridge.lines_json || "[]") : "[]"
        try {
            const arr = JSON.parse(raw)
            if (!Array.isArray(arr) || arr.length === 0) return ""
            let out = ""
            for (let i = 0; i < arr.length; ++i) {
                const t = arr[i].content || ""
                out += t.trim() ? (t + "\n") : "\n"
            }
            return out
        } catch (e) {
            return ""
        }
    }

    readonly property var songwritersList: {
        const raw = lyricsBridge ? (lyricsBridge.songwriters_json || "[]") : "[]"
        try {
            const arr = JSON.parse(raw)
            return Array.isArray(arr) ? arr : []
        } catch (e) {
            return []
        }
    }

    readonly property string lyricsSource: lyricsBridge ? (lyricsBridge.lyrics_source || "") : ""
    readonly property string lyricsSourceUrl: lyricsBridge ? (lyricsBridge.lyrics_source_url || "") : ""
    readonly property string lyricsCurator: lyricsBridge ? (lyricsBridge.lyrics_curator || "") : ""
    readonly property string lyricsCuratorUrl: lyricsBridge ? (lyricsBridge.lyrics_curator_url || "") : ""
    readonly property bool hasMetadataFooter: songwritersList.length > 0 || lyricsSource.length > 0

    function escapeHtml(s) {
        return String(s || "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;")
    }

    function buildSourceCreditHtml() {
        if (!lyricsSource) return ""
        const srcEsc = escapeHtml(lyricsSource)
        const srcPart = lyricsSourceUrl
            ? ("<a href=\"" + escapeHtml(lyricsSourceUrl) + "\" style=\"color:inherit;text-decoration:none;\">" + srcEsc + "</a>")
            : srcEsc
        let out = escapeHtml(providedByLabel) + " " + srcPart
        if (lyricsCurator) {
            const curEsc = escapeHtml(lyricsCurator)
            const curPart = lyricsCuratorUrl
                ? ("<a href=\"" + escapeHtml(lyricsCuratorUrl) + "\" style=\"color:inherit;text-decoration:none;\">" + curEsc + "</a>")
                : curEsc
            out += " (" + escapeHtml(syncedByLabel) + curPart + ")"
        }
        return out
    }

    property Item _lastLyricLineItem: null

    function _findLastLyricLine(colItem) {
        if (!colItem || !root.officialLines || root.officialLines.length === 0) return null
        const targetName = "lyricLine_" + (root.officialLines.length - 1)
        const stack = [colItem]
        while (stack.length > 0) {
            const cur = stack.pop()
            if (!cur) continue
            if (cur.objectName === targetName) return cur
            const kids = cur.children
            if (kids) {
                for (let i = 0; i < kids.length; ++i) {
                    stack.push(kids[i])
                }
            }
        }
        return null
    }

    function _refreshLastLineAnchor() {
        const host = columnLoader.item
        const found = host ? _findLastLyricLine(host.columnItem) : null
        root._lastLyricLineItem = found
        if (!found && host && host.columnItem && root.officialLines.length > 0) {
            lastLinePollTimer.restart()
        }
    }

    onOfficialLinesChanged: {
        root._lastLyricLineItem = null
        if (root.officialLines.length > 0) {
            lastLinePollTimer.restart()
        }
    }

    Timer {
        id: lastLinePollTimer
        interval: 60
        repeat: true
        property int attempts: 0
        onTriggered: {
            attempts += 1
            const host = columnLoader.item
            const found = host ? root._findLastLyricLine(host.columnItem) : null
            if (found || attempts > 25) {
                root._lastLyricLineItem = found
                attempts = 0
                stop()
            }
        }
    }

    readonly property var officialLines: {
        if (!root.active || !hasLyrics || isPlainTextMode) return []
        const raw = lyricsBridge ? (lyricsBridge.lines_json || "[]") : "[]"
        try {
            const arr = JSON.parse(raw)
            if (!Array.isArray(arr) || arr.length === 0) return []
            const out = []
            let maxEndSec = 0
            for (let i = 0; i < arr.length; ++i) {
                const l = arr[i]
                const beginSec = (l.begin_ms || 0) / 1000.0
                const endSec = (l.end_ms || l.begin_ms || 0) / 1000.0
                if (endSec > maxEndSec) maxEndSec = endSec

                const words = []
                if (Array.isArray(l.words)) {
                    for (let j = 0; j < l.words.length; ++j) {
                        const w = l.words[j]
                        const wb = (w.begin_ms || l.begin_ms || 0) / 1000.0
                        const we = (w.end_ms || w.begin_ms || l.begin_ms || 0) / 1000.0
                        if (we > maxEndSec) maxEndSec = we
                        words.push({
                            time: wb,
                            end: we,
                            text: (w.content || "") + (w.has_trailing_whitespace ? " " : "")
                        })
                    }
                }

                const trWords = []
                if (Array.isArray(l.transliteration) && l.transliteration.length > 0) {
                    for (let j = 0; j < l.transliteration.length; ++j) {
                        const tw = l.transliteration[j]
                        const twb = (tw.begin_ms || l.begin_ms || 0) / 1000.0
                        const twe = (tw.end_ms || tw.begin_ms || l.begin_ms || 0) / 1000.0
                        trWords.push({
                            time: twb,
                            end: twe,
                            text: (tw.content || "") + (tw.has_trailing_whitespace ? " " : "")
                        })
                    }
                }
                const pronText = (l.transliteration_text && l.transliteration_text.trim().length > 0)
                    ? l.transliteration_text.trim()
                    : (trWords.length > 0 ? trWords.map(w => w.text).join("").trim() : "")

                const swapRom = root.replaceWithRomanization && root.showTranslit && pronText.length > 0
                const primaryText = swapRom ? pronText : (l.content || "")
                const primaryWords = swapRom ? (trWords.length > 0 ? trWords : []) : words

                const entry = {
                    time: beginSec,
                    text: primaryText,
                    words: primaryWords,
                    isBackground: false,
                    isCredit: false
                }
                if (endSec > beginSec) {
                    entry.end = endSec
                }
                if (l.agent && l.agent.length > 0) {
                    entry.voice = l.agent
                }
                if (typeof l.align_right === "boolean") {
                    entry.oppositeAligned = l.align_right
                }

                if (l.bg) {
                    const bgWords = []
                    if (Array.isArray(l.bg.words) && l.bg.words.length > 0) {
                        for (let j = 0; j < l.bg.words.length; ++j) {
                            const bw = l.bg.words[j]
                            const bwb = (bw.begin_ms || l.bg.begin_ms || l.begin_ms || 0) / 1000.0
                            const bwe = (bw.end_ms || bw.begin_ms || l.bg.begin_ms || l.begin_ms || 0) / 1000.0
                            bgWords.push({
                                time: bwb,
                                end: bwe,
                                text: (bw.content || "") + (bw.has_trailing_whitespace ? " " : "")
                            })
                        }
                    }
                    if (l.bg.content && l.bg.content.length > 0) {
                        entry.backgroundText = l.bg.content
                    }
                    if (bgWords.length > 0) {
                        entry.backgroundWords = bgWords
                    }
                    const firstMain = primaryWords.length > 0 ? primaryWords[0].time : beginSec
                    const firstBg = bgWords.length > 0
                        ? bgWords[0].time
                        : ((l.bg.begin_ms || l.begin_ms || 0) / 1000.0)
                    if (firstBg < firstMain - 0.001) {
                        entry.backgroundBefore = true
                    }
                }

                out.push(entry)
            }

            return out
        } catch (e) {
            return []
        }
    }

    // Adapter matching the exact `nowPlaying` contract expected by official LyricsColumn.qml
    QtObject {
        id: nowPlayingAdapter
        property var lyrics: root.officialLines
        property bool playing: root.active && root.isPlaying

        signal positionChanged()

        function livePosition() {
            const now = Date.now()
            const posMs = root.isPlaying
                ? (root._anchorPosMs + Math.max(0, Math.min(2000, now - root._anchorWallMs)))
                : root._anchorPosMs
            return Math.max(0, (posMs + root.userOffsetMs) / 1000.0)
        }

        function seek(seconds) {
            const targetMs = Math.max(0, Number(seconds) * 1000.0 - root.userOffsetMs)
            root._anchorPosMs = targetMs
            root._anchorWallMs = Date.now()
            root.seekRequested(targetMs)
        }
    }

    // Load untouched official yourLyrics Theme.qml for all upstream metrics
    Loader {
        id: officialThemeLoader
        source: "qrc:/yourlyrics_qt/qml/Theme.qml"
    }

    readonly property real _effWinW: (root.fullscreenMode && Window.window && Window.window.width > 0)
        ? Window.window.width
        : Math.max(320, root.width)
    readonly property real _effWinH: (root.fullscreenMode && Window.window && Window.window.height > 0)
        ? Window.window.height
        : Math.max(320, root.height)
    readonly property real _targetFontPx: Math.max(18, Math.min(72, root.baseFontSize))

    // Thin proxy over official Theme.qml: keeps all upstream values intact while
    // mapping LyricsColumn's fontSize directly to `root.baseFontSize` (fixed Settings
    // size in sidebar; width-adaptive anchored to Settings in fullscreen).
    QtObject {
        id: bridgedTheme
        readonly property var base: officialThemeLoader.item
        readonly property string fontFamily: base ? base.fontFamily : "SF Pro Display"
        readonly property string arabicFontFamily: base ? base.arabicFontFamily : "SF Arabic"
        readonly property real lyricsFontHeightRatio: root._targetFontPx / root._effWinH
        readonly property real lyricsFontWidthRatio: root._targetFontPx / root._effWinW
        readonly property real lyricsWidthCoefficient: 1.0
        readonly property real lyricsLineHeight: base ? base.lyricsLineHeight : 1.207
        readonly property real titlebarHeight: root.fullscreenMode ? 0 : 0
    }

    // Only instantiate LyricsColumn when this view is active, visible, and laid out.
    Loader {
        id: columnLoader
        anchors.fill: parent
        active: root.active
            && root.visible
            && root.width >= 80
            && root.height >= 80
            && root.hasLyrics
            && !root.isPlainTextMode
            && root.officialLines.length > 0
            && officialThemeLoader.item !== null
        sourceComponent: Component {
            YourLyricsColumnHost {
                anchors.fill: parent
                nowPlaying: nowPlayingAdapter
                theme: bridgedTheme
                windowWidth: root._effWinW
                windowHeight: root._effWinH
                function syncPlusLighter() {
                    if (!columnItem) return
                    const kids = columnItem.children
                    for (let i = 0; i < kids.length; ++i) {
                        const c = kids[i]
                        if (c && c.layer && c.layer.effect) {
                            c.layer.enabled = root.fullscreenMode
                        }
                    }
                }
                onColumnItemChanged: {
                    syncPlusLighter()
                    root._refreshLastLineAnchor()
                }
                Component.onCompleted: {
                    syncPlusLighter()
                    root._refreshLastLineAnchor()
                }
            }
        }
    }

    // Small-font credits/source footer following right below the last synced lyric line
    Item {
        id: syncedMetadataClip
        anchors.fill: parent
        clip: true
        visible: columnLoader.active && root.hasMetadataFooter && root._lastLyricLineItem !== null

        Column {
            id: syncedMetadataFooter
            x: 0
            y: root._lastLyricLineItem
                ? (root._lastLyricLineItem.y + root._lastLyricLineItem.height + Math.max(24, root._targetFontPx * 0.75))
                : root.height + 100
            width: Math.max(120, parent.width * bridgedTheme.lyricsWidthCoefficient)
            spacing: 4
            readonly property real topFade: Math.max(0, Math.min(1, y / Math.max(1, parent.height * 0.12)))
            readonly property real botFade: Math.max(0, Math.min(1, (parent.height - (y + height * 0.5)) / Math.max(1, parent.height * 0.12)))
            opacity: topFade * botFade
            visible: y < parent.height + 40 && (y + height) > -40

            Text {
                visible: root.songwritersList.length > 0
                width: parent.width
                textFormat: Text.StyledText
                text: "<b>" + root.escapeHtml(root.writtenByLabel) + "</b> " + root.escapeHtml(root.songwritersList.join(", "))
                color: root.fullscreenMode ? "#ffffff" : root.defaultLyricColor
                opacity: 0.50
                font.family: bridgedTheme.fontFamily
                font.pixelSize: Math.max(12, Math.round(root._targetFontPx * 0.42))
                font.weight: Font.Normal
                wrapMode: Text.WordWrap
            }

            Text {
                visible: root.lyricsSource.length > 0
                width: parent.width
                textFormat: Text.StyledText
                text: root.buildSourceCreditHtml()
                color: root.fullscreenMode ? "#ffffff" : root.defaultLyricColor
                linkColor: color
                opacity: 0.36
                font.family: bridgedTheme.fontFamily
                font.pixelSize: Math.max(11, Math.round(root._targetFontPx * 0.36))
                font.weight: Font.Normal
                wrapMode: Text.WordWrap
                onLinkActivated: (link) => Qt.openUrlExternally(link)
            }
        }
    }

    // Plain-text (unsynced) lyrics fallback
    Flickable {
        id: plainTextFlick
        anchors.fill: parent
        anchors.leftMargin: 20
        anchors.rightMargin: 20
        anchors.topMargin: 24
        anchors.bottomMargin: 24
        visible: root.isPlainTextMode && root.plainTextFull.length > 0
        contentWidth: width
        contentHeight: plainTextCol.implicitHeight
        clip: true

        Column {
            id: plainTextCol
            width: plainTextFlick.width
            spacing: 18

            Text {
                id: plainTextLabel
                width: parent.width
                text: root.plainTextFull
                color: root.fullscreenMode ? "#ffffff" : root.defaultLyricColor
                font.family: bridgedTheme.fontFamily
                font.pixelSize: Math.max(18, root.baseFontSize * 0.72)
                font.weight: Font.Bold
                lineHeight: 1.35
                wrapMode: Text.WordWrap
            }

            Column {
                visible: root.hasMetadataFooter
                width: parent.width
                spacing: 4

                Text {
                    visible: root.songwritersList.length > 0
                    width: parent.width
                    textFormat: Text.StyledText
                    text: "<b>" + root.escapeHtml(root.writtenByLabel) + "</b> " + root.escapeHtml(root.songwritersList.join(", "))
                    color: root.fullscreenMode ? "#ffffff" : root.defaultLyricColor
                    opacity: 0.65
                    font.family: bridgedTheme.fontFamily
                    font.pixelSize: Math.max(12, Math.round(root._targetFontPx * 0.45))
                    wrapMode: Text.WordWrap
                }

                Text {
                    visible: root.lyricsSource.length > 0
                    width: parent.width
                    textFormat: Text.StyledText
                    text: root.buildSourceCreditHtml()
                    color: root.fullscreenMode ? "#ffffff" : root.defaultLyricColor
                    linkColor: color
                    opacity: 0.50
                    font.family: bridgedTheme.fontFamily
                    font.pixelSize: Math.max(11, Math.round(root._targetFontPx * 0.38))
                    wrapMode: Text.WordWrap
                    onLinkActivated: (link) => Qt.openUrlExternally(link)
                }
            }
        }
    }

    // Loading spinner / empty state (matches YouLyLyricsView)
    Item {
        id: emptyStateLayer
        anchors.fill: parent
        readonly property bool isLoading: !!(root.lyricsBridge && root.lyricsBridge.loading)
        readonly property color fgColor: root.fullscreenMode ? "#ffffff" : root.defaultLyricColor
        visible: isLoading || !root.hasLyrics

        Item {
            id: appleSpinner
            anchors.centerIn: parent
            width: 28
            height: 28
            visible: emptyStateLayer.isLoading
            property int activeSpoke: 0

            Timer {
                interval: 80
                repeat: true
                running: appleSpinner.visible && root.active
                onTriggered: appleSpinner.activeSpoke = (appleSpinner.activeSpoke + 1) % 12
            }

            Repeater {
                model: 12
                Item {
                    required property int index
                    anchors.fill: parent
                    rotation: index * 30

                    Rectangle {
                        anchors.horizontalCenter: parent.horizontalCenter
                        anchors.top: parent.top
                        width: 2.5
                        height: 7.5
                        radius: 1.25
                        color: emptyStateLayer.fgColor
                        readonly property int dist: (appleSpinner.activeSpoke - parent.index + 12) % 12
                        opacity: Math.max(0.18, 1.0 - dist * 0.085)
                    }
                }
            }
        }

        Text {
            anchors.centerIn: parent
            visible: !emptyStateLayer.isLoading
            width: Math.min(parent.width - 48, 360)
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            text: (root.lyricsBridge && root.lyricsBridge.error_message && root.lyricsBridge.error_message.length > 0)
                ? root.lyricsBridge.error_message
                : root.lyricsNotAvailableLabel
            color: emptyStateLayer.fgColor
            opacity: 0.55
            font.family: bridgedTheme.fontFamily
            font.pixelSize: 20
            font.weight: Font.DemiBold
        }
    }

    // Timing offset toast
    Connections {
        target: root.offscreenFrameHost
        enabled: root.offscreenFrameHost !== null && root.active && root.visible && columnLoader.item !== null
        function onBeforeOffscreenFrame() {
            if (columnLoader.item && columnLoader.item.columnItem) {
                columnLoader.item.columnItem.stepOffscreen()
            }
        }
    }

    Timer {
        id: toastHideTimer
        interval: 1800
        onTriggered: root._toastVisible = false
    }

    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 24
        width: toastLabel.implicitWidth + 28
        height: toastLabel.implicitHeight + 14
        radius: height * 0.5
        color: "#cc1c1c1e"
        opacity: root._toastVisible ? 1.0 : 0.0
        visible: opacity > 0.01
        Behavior on opacity { NumberAnimation { duration: 180 } }

        Text {
            id: toastLabel
            anchors.centerIn: parent
            text: root._toastText
            color: "#ffffff"
            font.pixelSize: 13
            font.weight: Font.Medium
        }
    }
}
