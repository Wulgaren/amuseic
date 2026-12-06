import QtQuick
import QtQuick.Controls
import QtQuick.Effects
import QtQuick.Window
import com.amuseic.lyrics 1.0
import com.amuseic.lyrics.rhi 1.0

Item {
    id: root

    property var playerBridge: null
    property var lyricsBridge: null
    property bool fullscreenMode: true
    property bool active: true
    property var offscreenFrameHost: null
    property real baseFontSize: fullscreenMode ? 38 : 28
    property string writtenByLabel: "Written by:"
    property string providedByLabel: "Lyrics provided by:"
    property string syncedByLabel: "Submitted by "
    property string lyricsNotAvailableLabel: "Lyrics Not Available"
    property string timingResetToastText: "Lyrics timing reset (0 ms)"
    property string timingOffsetToastTemplate: "Lyrics offset: @@offset@@ ms"
    readonly property int lineBaseSidePad: Math.max(16, Math.ceil(root.fontSizePx * 0.45))

    property string lyricsPayloadJson: _bridgePayloadJson
    property real currentTimeMs: playerBridge ? playerBridge.position_ms : 0
    property bool isPlaying: playerBridge ? playerBridge.is_playing : false
    property real playbackRate: 1.0
    property bool blurInactiveEnabled: true
    property bool relaxScroll: false
    property bool lightweight: false
    property bool replaceWithRomanization: false
    property bool rtlSubrowsEnabled: true
    readonly property bool _debugDeactivate: bridge.is_debug_deactivate()
    property string fontFamily: Qt.application.font.family
    property real fontSizePx: baseFontSize
    property real scrollPaddingTopPx: Math.round(height * (fullscreenMode ? 0.36 : 0.25))
    property real blurAmountEm: 0.07
    property real blurAmountNearEm: 0.035
    readonly property real dpr: (Window.window && Window.window.devicePixelRatio > 0) ? Window.window.devicePixelRatio : Screen.devicePixelRatio
    readonly property real mainLineHeightPx: Math.round(root.fontSizePx * (fullscreenMode ? 1.2 : 1.3))
    readonly property real mainRubyLineHeightPx: Math.round(root.fontSizePx * 1.5)
    readonly property real bgLineHeightPx: Math.round(root.fontSizePx * 0.6 * 1.2)
    readonly property real trLineHeightPx: Math.round(root.fontSizePx * 0.6 * 1.2)
    readonly property real trSubrowLineHeightPx: Math.round(root.fontSizePx * 0.6 * 1.3)
    readonly property real sylPadX: Math.round(root.fontSizePx * 0.25)
    readonly property real sylPadY: Math.round(root.fontSizePx * 0.5)
    readonly property real growSylPadX: Math.max(sylPadX, Math.ceil(root.fontSizePx * 0.45))
    readonly property real growSylPadY: Math.max(sylPadY, Math.ceil(root.fontSizePx * 0.55))
    readonly property real bgPadX: Math.max(4, Math.round(root.fontSizePx * 0.6 * 0.25))
    readonly property real bgPadY: Math.max(6, Math.round(root.fontSizePx * 0.6 * 0.5))
    readonly property real mainSpaceWidth: mainSpaceMetrics.advanceWidth
    readonly property real bgSpaceWidth: bgSpaceMetrics.advanceWidth
    readonly property real trSpaceWidth: trSpaceMetrics.advanceWidth

    TextMetrics {
        id: mainSpaceMetrics
        font.family: root.fontFamily
        font.pixelSize: Math.round(root.fontSizePx)
        font.weight: Font.Bold
        text: " "
    }
    TextMetrics {
        id: bgSpaceMetrics
        font.family: root.fontFamily
        font.pixelSize: Math.round(root.fontSizePx * 0.6)
        font.weight: Font.Bold
        text: " "
    }
    TextMetrics {
        id: trSpaceMetrics
        font.family: root.fontFamily
        font.pixelSize: Math.round(root.fontSizePx * 0.6)
        font.weight: Font.Bold
        text: " "
    }
    property color defaultLyricColor: "#ffffff"
    readonly property color lyricColor: fullscreenMode ? "#ffffff" : defaultLyricColor
    readonly property bool isDarkSurface: fullscreenMode ? true : ((defaultLyricColor.r + defaultLyricColor.g + defaultLyricColor.b) > 1.5)
    readonly property bool showTranslation: lyricsBridge ? !!lyricsBridge.show_translation : false
    readonly property bool showTranslit: lyricsBridge ? !!lyricsBridge.show_transliteration : false
    readonly property bool isPlainTextMode: !!(lyricsBridge && lyricsBridge.has_lyrics && !lyricsBridge.is_synced)
    readonly property real userOffsetMs: bridge.user_offset_ms
    readonly property bool isNotFocused: root.userScrolling
    property bool _pauseSettleActive: false
    property string _toastText: ""
    property bool _toastVisible: false

    function showToast(msg) {
        root._toastText = msg;
        root._toastVisible = true;
        toastHideTimer.restart();
    }

    function adjustUserOffsetMs(valueMs, isAbsolute) {
        const nextVal = isAbsolute ? valueMs : (bridge.user_offset_ms + valueMs);
        bridge.apply_user_offset_ms(nextVal);
        const applied = bridge.user_offset_ms;
        const sign = applied > 0 ? "+" : "";
        const offsetText = sign + Math.round(applied);
        showToast(applied === 0
            ? root.timingResetToastText
            : root.timingOffsetToastTemplate.replace("@@offset@@", offsetText));
        root._forceNextScroll = true;
        if (root.active && root.visible && root.assembledData.lines && root.assembledData.lines.length > 0) {
            const now = Date.now();
            bridge.tick_playback(
                root._effectivePositionMs(now),
                now,
                flick.contentY,
                true,
                root.relaxScroll,
                root.lightweight
            );
            root._forceNextScroll = false;
        }
    }

    function isRtlString(s) {
        if (!s) return false;
        return /[\u0600-\u06FF\u0750-\u077F\u0590-\u05FF\u08A0-\u08FF\uFB50-\uFDCF\uFDF0-\uFDFF\uFE70-\uFEFF]/.test(s);
    }

    signal seekRequested(real timeMs)
    signal seekToMs(int targetMs)
    onSeekRequested: (t) => seekToMs(Math.round(t))

    property real _anchorPosMs: 0
    property real _anchorWallMs: 0
    property bool _forceNextScroll: false
    property bool _settingContentY: false
    property bool _isResizing: false

    function _effectivePositionMs(nowMs) {
        if (!root.isPlaying) return root._anchorPosMs;
        const dt = Math.max(0, Math.min(2000, nowMs - root._anchorWallMs));
        return root._anchorPosMs + dt * root.playbackRate;
    }

    function forceScrollToActive() {
        root.userScrolling = false;
        userScrollIdleTimer.stop();
        root._forceNextScroll = true;
        if (root.active) {
            const now = Date.now();
            bridge.tick_playback(
                root._effectivePositionMs(now),
                now,
                flick.contentY,
                true,
                root.relaxScroll,
                root.lightweight
            );
            root._forceNextScroll = false;
        }
    }

    readonly property string plainTextFull: {
        if (!isPlainTextMode) return "";
        const raw = lyricsBridge ? (lyricsBridge.lines_json || "[]") : "[]";
        try {
            const arr = JSON.parse(raw);
            if (!Array.isArray(arr) || arr.length === 0) return "";
            let fullText = "";
            for (let i = 0; i < arr.length; i++) {
                const t = (arr[i].content || "");
                if (!t.trim()) {
                    fullText += "\n";
                } else {
                    fullText += t + "\n";
                }
            }
            return fullText;
        } catch (e) {
            return "";
        }
    }

    readonly property var songwritersList: {
        const raw = lyricsBridge ? (lyricsBridge.songwriters_json || "[]") : "[]";
        try {
            const arr = JSON.parse(raw);
            return Array.isArray(arr) ? arr : [];
        } catch (e) {
            return [];
        }
    }

    readonly property string lyricsSource: lyricsBridge ? (lyricsBridge.lyrics_source || "") : ""
    readonly property string lyricsSourceUrl: lyricsBridge ? (lyricsBridge.lyrics_source_url || "") : ""
    readonly property string lyricsCurator: lyricsBridge ? (lyricsBridge.lyrics_curator || "") : ""
    readonly property string lyricsCuratorUrl: lyricsBridge ? (lyricsBridge.lyrics_curator_url || "") : ""
    readonly property bool hasMetadataFooter: songwritersList.length > 0 || lyricsSource.length > 0

    function escapeHtml(s) {
        return String(s || "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
    }

    function buildSourceCreditHtml() {
        if (!lyricsSource) return "";
        const srcEsc = escapeHtml(lyricsSource);
        const srcPart = lyricsSourceUrl
            ? ("<a href=\"" + escapeHtml(lyricsSourceUrl) + "\" style=\"color:inherit;text-decoration:none;\">" + srcEsc + "</a>")
            : srcEsc;
        let out = escapeHtml(providedByLabel) + " " + srcPart;
        if (lyricsCurator) {
            const curEsc = escapeHtml(lyricsCurator);
            const curPart = lyricsCuratorUrl
                ? ("<a href=\"" + escapeHtml(lyricsCuratorUrl) + "\" style=\"color:inherit;text-decoration:none;\">" + curEsc + "</a>")
                : curEsc;
            out += " (" + escapeHtml(syncedByLabel) + curPart + ")";
        }
        return out;
    }

    readonly property string _bridgePayloadJson: {
        const raw = lyricsBridge ? (lyricsBridge.lines_json || "[]") : "[]";
        const agentsRaw = lyricsBridge ? (lyricsBridge.agents_json || "{}") : "{}";
        const wordSynced = lyricsBridge ? !!lyricsBridge.is_word_synced : true;
        try {
            const arr = JSON.parse(raw);
            if (!Array.isArray(arr) || arr.length === 0) return "";
            let agentsObj = {};
            try { agentsObj = JSON.parse(agentsRaw) || {}; } catch (e) {}
            const outLines = [];
            for (let i = 0; i < arr.length; i++) {
                const l = arr[i];
                const beginMs = l.begin_ms || 0;
                const endMs = l.end_ms || beginMs;
                const syl = [];
                const words = Array.isArray(l.words) ? l.words : [];
                for (let j = 0; j < words.length; j++) {
                    const w = words[j];
                    const wb = w.begin_ms || beginMs;
                    const we = w.end_ms || wb;
                    syl.push({
                        text: (w.content || "") + (w.has_trailing_whitespace ? " " : ""),
                        time: wb,
                        duration: Math.max(0, we - wb),
                        isBackground: false
                    });
                }
                if (l.bg && Array.isArray(l.bg.words) && l.bg.words.length > 0) {
                    for (let j = 0; j < l.bg.words.length; j++) {
                        const bw = l.bg.words[j];
                        const bwb = bw.begin_ms || beginMs;
                        const bwe = bw.end_ms || bwb;
                        syl.push({
                            text: (bw.content || "") + (bw.has_trailing_whitespace ? " " : ""),
                            time: bwb,
                            duration: Math.max(0, bwe - bwb),
                            isBackground: true
                        });
                    }
                } else if (l.bg && l.bg.content && l.bg.content.length > 0) {
                    const bgb = l.bg.begin_ms || beginMs;
                    const bge = l.bg.end_ms || endMs;
                    syl.push({
                        text: l.bg.content,
                        time: bgb,
                        duration: Math.max(0, bge - bgb),
                        isBackground: true
                    });
                }
                const trSyl = [];
                if (Array.isArray(l.transliteration) && l.transliteration.length > 0) {
                    for (let j = 0; j < l.transliteration.length; j++) {
                        const tw = l.transliteration[j];
                        const twb = tw.begin_ms || beginMs;
                        const twe = tw.end_ms || twb;
                        trSyl.push({
                            text: (tw.content || "") + (tw.has_trailing_whitespace ? " " : ""),
                            time: twb,
                            duration: Math.max(0, twe - twb),
                            isBackground: false
                        });
                    }
                }
                if (l.bg && Array.isArray(l.bg.transliteration) && l.bg.transliteration.length > 0) {
                    for (let j = 0; j < l.bg.transliteration.length; j++) {
                        const btw = l.bg.transliteration[j];
                        const btwb = btw.begin_ms || (l.bg.begin_ms || beginMs);
                        const btwe = btw.end_ms || btwb;
                        trSyl.push({
                            text: (btw.content || "") + (btw.has_trailing_whitespace ? " " : ""),
                            time: btwb,
                            duration: Math.max(0, btwe - btwb),
                            isBackground: true
                        });
                    }
                }
                outLines.push({
                    time: beginMs / 1000.0,
                    duration: Math.max(0, (endMs - beginMs) / 1000.0),
                    text: l.content || "",
                    syllabus: syl,
                    translitSyllabus: trSyl,
                    singer: (l.agent && l.agent.length > 0) ? l.agent : null,
                    translatedText: l.translation ? l.translation : null,
                    romanizedText: l.transliteration_text ? l.transliteration_text : null,
                    bgTranslatedText: (l.bg && l.bg.translation) ? l.bg.translation : null,
                    bgRomanizedText: (l.bg && l.bg.transliteration_text) ? l.bg.transliteration_text : null
                });
            }
            return JSON.stringify({
                lines: outLines,
                agents: agentsObj,
                wordByWord: wordSynced,
                largerTextMode: root.replaceWithRomanization ? "romanization" : "lyrics"
            });
        } catch (e) {
            return "";
        }
    }

    property bool userScrolling: false
    onUserScrollingChanged: bridge.set_user_scrolled(userScrolling)
    property var assembledData: ({ lines: [], isDualSide: false, isMixedDirection: false, isWordByWord: true })
    property var _lineStates: ([])

    YouLyRendererBridge {
        id: bridge

        onAssembled_jsonChanged: {
            root._lineStates = [];
            try {
                root.assembledData = JSON.parse(bridge.assembled_json);
            } catch (e) {
                root.assembledData = { lines: [], isDualSide: false, isMixedDirection: false, isWordByWord: true };
            }
            remeasureTimer.restart();
        }

        onFrame_jsonChanged: {
            const raw = bridge.frame_json;
            if (!raw || raw.length <= 2) return;
            try {
                const snap = JSON.parse(raw);
                const lines = snap.lines;
                if (Array.isArray(lines)) {
                    if (!snap.isDelta) {
                        root._lineStates = new Array(lines.length);
                    }
                    for (let i = 0; i < lines.length; ++i) {
                        const ln = lines[i];
                        const idx = ln.index;
                        if (idx >= 0 && idx < lineRepeater.count) {
                            const item = lineRepeater.itemAt(idx);
                            if (item) item.applyEvalState(ln);
                        }
                        if (snap.isDelta && root._lineStates[idx]) {
                            const prev = root._lineStates[idx];
                            if (ln.wordsUnchanged) {
                                ln.words = prev.words;
                            } else if (ln.wordsDelta && prev.words && ln.words) {
                                const mergedWords = prev.words.slice();
                                for (let j = 0; j < ln.words.length; ++j) {
                                    const nw = ln.words[j];
                                    let replaced = false;
                                    for (let k = 0; k < mergedWords.length; ++k) {
                                        if (mergedWords[k].track === nw.track && mergedWords[k].wordIndex === nw.wordIndex) {
                                            mergedWords[k] = nw;
                                            replaced = true;
                                            break;
                                        }
                                    }
                                    if (!replaced) mergedWords.push(nw);
                                }
                                ln.words = mergedWords;
                            }
                            ln.wordsDelta = false;
                            ln.wordsUnchanged = false;
                        }
                        root._lineStates[idx] = ln;
                        if (idx >= 0 && idx < gapOverlayRepeater.count) {
                            const gapItem = gapOverlayRepeater.itemAt(idx);
                            if (gapItem && gapItem.isGapLine) gapItem.evalState = ln;
                        }
                    }
                }
                if (!root.userScrolling && !root._isResizing && snap.targetScrollTop !== undefined && Math.abs(flick.contentY - snap.targetScrollTop) >= 0.5) {
                    if (snap.scrollMode === "native-smooth") {
                        if (!nativeScrollAnim.running || Math.abs(nativeScrollAnim.to - snap.targetScrollTop) >= 0.5) {
                            nativeScrollAnim.stop();
                            nativeScrollAnim.from = flick.contentY;
                            nativeScrollAnim.to = snap.targetScrollTop;
                            nativeScrollAnim.start();
                        }
                    } else {
                        nativeScrollAnim.stop();
                        root._settingContentY = true;
                        flick.contentY = snap.targetScrollTop;
                        root._settingContentY = false;
                    }
                }
            } catch (e) {}
        }

        onLayout_generationChanged: {
            remeasureTimer.restart();
        }
    }

    Component.onCompleted: {
        root._anchorPosMs = root.currentTimeMs;
        root._anchorWallMs = Date.now();
        if (lyricsPayloadJson.length > 0) {
            bridge.load_lyrics_json(lyricsPayloadJson);
        }
    }

    onLyricsPayloadJsonChanged: {
        const now = Date.now();
        root._anchorPosMs = root.currentTimeMs;
        root._anchorWallMs = now;
        if (lyricsPayloadJson.length > 0) {
            bridge.load_lyrics_json(lyricsPayloadJson);
        } else {
            root.assembledData = { lines: [], isDualSide: false, isMixedDirection: false, isWordByWord: true };
            root._lineStates = [];
        }
    }

    onVisibleChanged: {
        if (visible) remeasureTimer.restart();
    }

    onCurrentTimeMsChanged: {
        const now = Date.now();
        const predicted = root._effectivePositionMs(now);
        const drift = Math.abs(root.currentTimeMs - predicted);
        // Only hard-reanchor when paused or drift > 120ms
        // so quantized backend ticks never jitter the 60/120 FPS syllable wipe edge!)
        if (!root.isPlaying || root._anchorWallMs === 0 || drift > 120) {
            root._anchorPosMs = root.currentTimeMs;
            root._anchorWallMs = now;
        } else if (drift > 15) {
            root._anchorPosMs = predicted + (root.currentTimeMs - predicted) * 0.15;
            root._anchorWallMs = now;
        }
        if (drift > 1000) {
            root._forceNextScroll = true;
        }
        if (!root.isPlaying && root.active && root.visible && root.assembledData.lines && root.assembledData.lines.length > 0) {
            bridge.tick_playback(
                root._anchorPosMs,
                now,
                flick.contentY,
                root._forceNextScroll,
                root.relaxScroll,
                root.lightweight
            );
            root._forceNextScroll = false;
        }
    }

    onActiveChanged: {
        if (active) {
            const now = Date.now();
            root._anchorPosMs = root.currentTimeMs;
            root._anchorWallMs = now;
            root._forceNextScroll = true;
        }
    }

    onIsPlayingChanged: {
        const now = Date.now();
        if (!isPlaying) {
            const dt = root._anchorWallMs > 0 ? Math.max(0, Math.min(2000, now - root._anchorWallMs)) : 0;
            root._anchorPosMs = root._anchorPosMs + dt * root.playbackRate;
            root._anchorWallMs = now;
            root._pauseSettleActive = true;
            pauseSettleTimer.restart();
        } else {
            root._anchorPosMs = root.currentTimeMs;
            root._anchorWallMs = now;
            root._pauseSettleActive = false;
            pauseSettleTimer.stop();
        }
    }
    onShowTranslationChanged: remeasureTimer.restart()
    onShowTranslitChanged: remeasureTimer.restart()
    onReplaceWithRomanizationChanged: remeasureTimer.restart()
    onRtlSubrowsEnabledChanged: remeasureTimer.restart()

    Timer {
        id: pauseSettleTimer
        interval: 1500
        repeat: false
        onTriggered: root._pauseSettleActive = false
    }

    Timer {
        id: toastHideTimer
        interval: 3000
        repeat: false
        onTriggered: root._toastVisible = false
    }

    readonly property bool isOffscreenWindow: root.offscreenFrameHost !== null
    readonly property bool windowActive: isOffscreenWindow || (Window.window !== null && Window.window.visible && Window.window.visibility !== Window.Minimized)
    readonly property bool _shouldTickLyrics: root.active && root.visible && root.windowActive && !root.isPlainTextMode && (root.isPlaying || root._pauseSettleActive) && (root.assembledData.lines && root.assembledData.lines.length > 0)

    function _tickLyricsFrame() {
        const now = Date.now();
        const posMs = root._effectivePositionMs(now);
        const force = root._forceNextScroll;
        root._forceNextScroll = false;
        bridge.tick_playback(
            posMs,
            now,
            flick.contentY,
            force,
            root.relaxScroll,
            root.lightweight
        );
    }

    FrameAnimation {
        id: frameDriver
        running: !root.isOffscreenWindow && root._shouldTickLyrics
        onTriggered: root._tickLyricsFrame()
    }

    Connections {
        target: root.offscreenFrameHost
        enabled: root.isOffscreenWindow && root._shouldTickLyrics
        function onBeforeOffscreenFrame() {
            root._tickLyricsFrame();
        }
    }

    function _scheduleResizeRemeasure() {
        root._isResizing = true;
        bridge.invalidate_layout();
        remeasureTimer.restart();
    }
    onWidthChanged: _scheduleResizeRemeasure()
    onHeightChanged: _scheduleResizeRemeasure()
    onFontSizePxChanged: _scheduleResizeRemeasure()
    onFontFamilyChanged: _scheduleResizeRemeasure()

    Timer {
        id: remeasureTimer
        interval: 100
        repeat: false
        onTriggered: root.collectAndPushGeometry()
    }

    Timer {
        id: userScrollIdleTimer
        interval: 5000
        repeat: false
        onTriggered: root.forceScrollToActive()
    }

    function collectAndPushGeometry() {
        if (root.width <= 1 || root.height <= 1) return;
        var wordsPayload = [];
        var linesPayload = [];
        const baseY = linesColumn.y;
        var runningY = 0;
        for (var i = 0; i < lineRepeater.count; ++i) {
            var lineItem = lineRepeater.itemAt(i);
            if (!lineItem) continue;
            lineItem.alignRowsIfNeeded();
            var itemY = (i > 0 && lineItem.y === 0 && runningY > 0) ? runningY : lineItem.y;
            linesPayload.push({
                offsetTop: baseY + itemY,
                offsetHeight: lineItem.height,
                bgHeight: lineItem.measuredBgHeight || 0
            });
            runningY = Math.max(runningY, itemY + lineItem.height);
            var wordList = lineItem.collectWordBoxes();
            for (var w = 0; w < wordList.length; ++w) {
                wordsPayload.push(wordList[w]);
            }
        }
        bridge.set_measured_geometry(
            JSON.stringify(wordsPayload),
            JSON.stringify(linesPayload),
            flick.contentHeight,
            flick.height,
            flick.contentY,
            root.scrollPaddingTopPx,
            root.fontSizePx
        );
        const wasResizing = root._isResizing;
        root._isResizing = false;
        const now = Date.now();
        bridge.tick_playback(
            root._effectivePositionMs(now),
            now,
            flick.contentY,
            wasResizing,
            root.relaxScroll,
            root.lightweight
        );
        if (wasResizing && !root.userScrolling) {
            nativeScrollAnim.stop();
            root._settingContentY = true;
            flick.contentY = Math.max(0, Math.min(Math.max(0, flick.contentHeight - flick.height), bridge.target_scroll_top));
            root._settingContentY = false;
        }
    }

    function lineEvalAt(idx) {
        if (!root._lineStates || idx < 0 || idx >= root._lineStates.length) {
            return null;
        }
        return root._lineStates[idx] || null;
    }

    NumberAnimation {
        id: nativeScrollAnim
        target: flick
        property: "contentY"
        duration: 420
        easing.type: Easing.OutCubic
        onStarted: root._settingContentY = true
        onStopped: root._settingContentY = false
    }

    Flickable {
        id: flick
        anchors.fill: parent
        clip: true
        contentWidth: width
        contentHeight: linesColumn.y + linesColumn.height + Math.round(root.isPlainTextMode ? root.fontSizePx * 2 : root.height)
        boundsBehavior: Flickable.DragOverBounds



        onContentYChanged: {
            if (!root._settingContentY && (moving || dragging)) {
                root.userScrolling = true;
                userScrollIdleTimer.restart();
            }
        }
        onMovementStarted: {
            if (!root._settingContentY) {
                root.userScrolling = true;
                userScrollIdleTimer.stop();
            }
        }
        onMovementEnded: {
            if (!root._settingContentY) {
                userScrollIdleTimer.restart();
            }
        }

        Column {
            id: linesColumn
            width: flick.width
            y: root.isPlainTextMode ? Math.round(root.fontSizePx) : Math.round(root.fontSizePx + root.scrollPaddingTopPx)
            spacing: 0

            Column {
                id: plainMetadataCol
                visible: root.isPlainTextMode && root.hasMetadataFooter
                x: root.lineBaseSidePad
                width: Math.max(1, parent.width - root.lineBaseSidePad * 2)
                bottomPadding: Math.round(root.fontSizePx * 0.5)
                spacing: 0

                Text {
                    id: plainMetadataText
                    visible: root.songwritersList.length > 0
                    width: parent.width
                    textFormat: Text.StyledText
                    text: "<b>" + root.escapeHtml(root.writtenByLabel) + "</b> " + root.escapeHtml(root.songwritersList.join(", "))
                    color: root.lyricColor
                    opacity: 0.75
                    font.family: root.fontFamily
                    font.pixelSize: Math.round(root.fontSizePx * 0.6)
                    font.weight: Font.Normal
                    wrapMode: Text.WordWrap
                }

                Text {
                    id: plainSourceText
                    visible: root.lyricsSource.length > 0
                    width: parent.width
                    textFormat: Text.StyledText
                    text: root.buildSourceCreditHtml()
                    color: root.lyricColor
                    linkColor: root.lyricColor
                    opacity: 0.65
                    font.family: root.fontFamily
                    font.pixelSize: Math.round(root.fontSizePx * 0.5)
                    font.weight: Font.Normal
                    wrapMode: Text.WordWrap
                    onLinkActivated: (link) => Qt.openUrlExternally(link)
                }
            }

            Text {
                id: plainTextBlock
                visible: root.isPlainTextMode && text.length > 0
                x: root.lineBaseSidePad
                width: Math.max(1, parent.width - root.lineBaseSidePad * 2)
                text: root.plainTextFull
                color: root.lyricColor
                opacity: 0.75
                font.family: root.fontFamily
                font.pixelSize: Math.round(root.fontSizePx * 0.6)
                font.weight: Font.Normal
                wrapMode: Text.WordWrap
            }

            Repeater {
                id: lineRepeater
                model: root.isPlainTextMode ? [] : (root.assembledData.lines || [])

                Item {
                    id: lineRoot
                    required property var modelData
                    required property int index

                    property bool isActive: false
                    property bool isCatchingUp: false
                    property bool isNoFade: false
                    property bool _isPastEval: false
                    property string posClass: ""
                    property real scrollTranslateY: 0
                    property real bgSiblingTranslateY: 0
                    property bool isGapOpen: false
                    property real _gapOpacity: 0
                    property real _bgProgress: 0
                    property real _bgOpacity: 0
                    property bool _hasBgEval: false
                    property var wordEvalMap: null

                    function applyEvalState(ln) {
                        if (!ln) return;
                        const nextActive = !!ln.isActive;
                        if (isActive !== nextActive) isActive = nextActive;
                        const nextCatch = !!ln.isCatchingUp;
                        if (isCatchingUp !== nextCatch) isCatchingUp = nextCatch;
                        const nextNoFade = !!ln.isNoFade;
                        if (isNoFade !== nextNoFade) isNoFade = nextNoFade;
                        const nextPast = !!ln.isPast;
                        if (_isPastEval !== nextPast) _isPastEval = nextPast;
                        const nextPos = ln.positionClass || "";
                        if (posClass !== nextPos) posClass = nextPos;
                        const nextTy = ln.scrollTranslateY || 0;
                        if (scrollTranslateY !== nextTy) scrollTranslateY = nextTy;
                        const nextBgTy = (modelData.bgOnTop && ln.bgSiblingTranslateY) ? ln.bgSiblingTranslateY : 0;
                        if (bgSiblingTranslateY !== nextBgTy) bgSiblingTranslateY = nextBgTy;
                        const nextGapOpen = !!ln.isGapOpen;
                        if (isGapOpen !== nextGapOpen) isGapOpen = nextGapOpen;
                        const nextGapOp = ln.gapOpacity || 0;
                        if (_gapOpacity !== nextGapOp) _gapOpacity = nextGapOp;
                        const nextBgProg = ln.bgProgress || 0;
                        if (_bgProgress !== nextBgProg) _bgProgress = nextBgProg;
                        const nextBgOp = ln.bgOpacity || 0;
                        if (_bgOpacity !== nextBgOp) _bgOpacity = nextBgOp;
                        if (!_hasBgEval) _hasBgEval = true;

                        if (ln.wordsUnchanged) return;
                        const ws = ln.words;
                        if (ln.wordsDelta && wordEvalMap !== null) {
                            if (!ws || ws.length === 0) return;
                            const m = Object.assign({}, wordEvalMap);
                            for (let j = 0; j < ws.length; ++j) {
                                const w = ws[j];
                                m[(w.track << 16) | w.wordIndex] = w;
                            }
                            wordEvalMap = m;
                            return;
                        }
                        if (!ws || ws.length === 0) {
                            if (wordEvalMap !== null) wordEvalMap = null;
                            return;
                        }
                        const m = {};
                        for (let j = 0; j < ws.length; ++j) {
                            const w = ws[j];
                            m[(w.track << 16) | w.wordIndex] = w;
                        }
                        wordEvalMap = m;
                    }

                    Component.onCompleted: {
                        const initial = root.lineEvalAt(index);
                        if (initial) applyEvalState(initial);
                    }
                    readonly property bool inViewport: {
                        const itemTop = linesColumn.y + y + scrollTranslateY
                        const top = flick.contentY - 260
                        const bot = flick.contentY + flick.height + 260
                        return (itemTop + height) >= top && itemTop <= bot
                    }
                    readonly property bool isRightAligned: modelData.singerSide === "singer-right"
                    readonly property bool isRtlLine: !!modelData.isRtl
                    readonly property bool isGapLine: !!modelData.isGap
                    readonly property bool isMetadataLine: !!modelData.isMetadata
                    property real _lastGapY: 0
                    onYChanged: if (isGapLine && isGapOpen) _lastGapY = y
                    onIsGapOpenChanged: if (isGapLine && isGapOpen) _lastGapY = y
                    readonly property real measuredBgHeight: bgWordGroups.length > 0 ? (bgWordFlow.implicitHeight + Math.round(root.fontSizePx * 0.36)) : 0
                    readonly property bool originIsRight: {
                        const mixedDual = !!root.assembledData.isMixedDirection && !!root.assembledData.isDualSide;
                        return (isRightAligned && !isRtlLine)
                            || (isRtlLine && !isRightAligned && !mixedDual)
                            || (mixedDual && isRtlLine && isRightAligned);
                    }

                    readonly property var mainWordGroups: {
                        const out = [];
                        const wgs = modelData.wordGroups;
                        const syls = modelData.syllables || [];
                        if (wgs && wgs.length > 0) {
                            for (let i = 0; i < wgs.length; ++i) {
                                if (!wgs[i].isBackground) {
                                    const wraps = [];
                                    let prevOrig = -1;
                                    let curWrap = null;
                                    for (let k = 0; k < wgs[i].syllableIndices.length; ++k) {
                                        const si = wgs[i].syllableIndices[k];
                                        if (si < 0 || si >= syls.length) continue;
                                        const s = syls[si];
                                        const isSplit = !!s.isSplitPiece;
                                        const oIdx = (s.origSylIdx !== undefined && s.origSylIdx !== null) ? s.origSylIdx : -1;
                                        if (curWrap && isSplit && oIdx >= 0 && oIdx === prevOrig) {
                                            curWrap.pieces.push({ syl: s, origIdx: si });
                                            if (!curWrap.rubyText && s.romanizedText) curWrap.rubyText = s.romanizedText;
                                        } else {
                                            curWrap = {
                                                pieces: [{ syl: s, origIdx: si }],
                                                rubyText: s.romanizedText || "",
                                                isSplit: isSplit
                                            };
                                            wraps.push(curWrap);
                                            prevOrig = isSplit ? oIdx : -1;
                                        }
                                    }
                                    if (wraps.length > 0) {
                                        if (wgs[i].allowBreak && !wgs[i].isGrowable && wraps.length > 1) {
                                            for (let m = 0; m < wraps.length; ++m) {
                                                out.push({
                                                    wg: {
                                                        isGrowable: false,
                                                        isBackground: false,
                                                        allowBreak: true,
                                                        hasTrailingSpace: (m === wraps.length - 1) ? !!wgs[i].hasTrailingSpace : false,
                                                        isRtlWord: !!wgs[i].isRtlWord
                                                    },
                                                    wraps: [wraps[m]]
                                                });
                                            }
                                        } else {
                                            out.push({ wg: wgs[i], wraps: wraps });
                                        }
                                    }
                                }
                            }
                        }
                        if (out.length === 0 && !isGapLine && !isMetadataLine && modelData.text) {
                            out.push({
                                wg: { isGrowable: false, isBackground: false, allowBreak: true },
                                wraps: [{
                                    pieces: [{
                                        syl: {
                                            text: modelData.text,
                                            startTimeMs: modelData.startTimeMs,
                                            durationMs: modelData.endTimeMs - modelData.startTimeMs,
                                            isBackground: false,
                                            isGrowable: false,
                                            graphemes: [],
                                            romanizedText: null
                                        },
                                        origIdx: 0
                                    }],
                                    rubyText: "",
                                    isSplit: false
                                }]
                            });
                        }
                        return out;
                    }

                    readonly property var bgWordGroups: {
                        const out = [];
                        const wgs = modelData.wordGroups;
                        const syls = modelData.syllables || [];
                        if (wgs && wgs.length > 0) {
                            for (let i = 0; i < wgs.length; ++i) {
                                if (wgs[i].isBackground) {
                                    const items = [];
                                    for (let k = 0; k < wgs[i].syllableIndices.length; ++k) {
                                        const si = wgs[i].syllableIndices[k];
                                        if (si >= 0 && si < syls.length) {
                                            items.push({ syl: syls[si], origIdx: si });
                                        }
                                    }
                                    if (items.length > 0) {
                                        if (wgs[i].allowBreak && items.length > 1) {
                                            for (let m = 0; m < items.length; ++m) {
                                                out.push({
                                                    wg: {
                                                        isGrowable: false,
                                                        isBackground: true,
                                                        allowBreak: true,
                                                        hasTrailingSpace: (m === items.length - 1) ? !!wgs[i].hasTrailingSpace : false,
                                                        isRtlWord: !!wgs[i].isRtlWord
                                                    },
                                                    items: [items[m]]
                                                });
                                            }
                                        } else {
                                            out.push({ wg: wgs[i], items: items });
                                        }
                                    }
                                }
                            }
                        }
                        return out;
                    }

                    readonly property bool hasInlinePerSylTranslit: {
                        if (!root.showTranslit) return false;
                        const syls = modelData.syllables;
                        if (!syls || syls.length === 0) return false;
                        for (let i = 0; i < syls.length; ++i) {
                            if (!syls[i].isBackground && syls[i].romanizedText && syls[i].romanizedText.length > 0) {
                                return true;
                            }
                        }
                        return false;
                    }
                    readonly property var standaloneTranslitSyls: {
                        if (hasInlinePerSylTranslit) return [];
                        const ts = modelData.translitSyllables;
                        if (!ts || ts.length === 0) return [];
                        const out = [];
                        for (let i = 0; i < ts.length; ++i) {
                            out.push({ syl: ts[i], origIdx: i });
                        }
                        return out;
                    }
                    readonly property var standaloneTranslitGroups: {
                        const out = [];
                        let cur = [];
                        for (let i = 0; i < standaloneTranslitSyls.length; ++i) {
                            const item = standaloneTranslitSyls[i];
                            cur.push(item);
                            const txt = item.syl.text || "";
                            const endsSpace = /\s$/.test(txt);
                            if (endsSpace || i === standaloneTranslitSyls.length - 1) {
                                const wgIdx = (cur[0].syl.linkedWordGroupIdx !== undefined && cur[0].syl.linkedWordGroupIdx !== null)
                                    ? cur[0].syl.linkedWordGroupIdx : -1;
                                out.push({ items: cur, hasTrailingSpace: endsSpace, linkedWgIdx: wgIdx });
                                cur = [];
                            }
                        }
                        return out;
                    }
                    readonly property string standaloneTranslitJoined: {
                        if (standaloneTranslitSyls.length === 0) return "";
                        let s = "";
                        for (let i = 0; i < standaloneTranslitSyls.length; ++i) {
                            s += (standaloneTranslitSyls[i].syl.text || "");
                        }
                        return s;
                    }
                    readonly property bool standaloneTranslitIsRtl: root.isRtlString(standaloneTranslitJoined)
                    readonly property bool useRtlSubrows: root.rtlSubrowsEnabled && root.showTranslit && !root.replaceWithRomanization
                        && (lineRoot.isRtlLine || lineRoot.standaloneTranslitIsRtl)
                        && lineRoot.standaloneTranslitGroups.length > 0 && lineRoot.mainWordGroups.length > 0 && !vocalStack.usePlainLineText
                    property var rtlSubrowModels: []
                    property real rtlTotalSubrowsHeight: 0
                    property int _rtlMeasurePass: 0
                    property string _rtlLastPartitionKey: ""
                    onWidthChanged: _rtlMeasurePass = 0
                    onModelDataChanged: _rtlMeasurePass = 0
                    Connections {
                        target: root
                        function onFontSizePxChanged() { lineRoot._rtlMeasurePass = 0; }
                        function onShowTranslitChanged() { lineRoot._rtlMeasurePass = 0; }
                        function onRtlSubrowsEnabledChanged() { lineRoot._rtlMeasurePass = 0; }
                    }

                    readonly property bool isMixedDual: !!root.assembledData.isMixedDirection && !!root.assembledData.isDualSide
                    readonly property real dualPadLeft: {
                        if (!root.assembledData.isDualSide) return 0;
                        if (!isRtlLine && isRightAligned) return Math.round(width * 0.20);
                        if (!root.assembledData.isMixedDirection && isRtlLine && !isRightAligned && modelData.singerSide === "singer-left") return Math.round(width * 0.20);
                        if (isMixedDual && isRtlLine && isRightAligned) return Math.round(width * 0.20);
                        return 0;
                    }
                    readonly property real dualPadRight: {
                        if (!root.assembledData.isDualSide) return 0;
                        if (!isRtlLine && !isRightAligned && modelData.singerSide === "singer-left") return Math.round(width * 0.20);
                        if (!root.assembledData.isMixedDirection && isRtlLine && isRightAligned) return Math.round(width * 0.20);
                        if (isMixedDual && isRtlLine && !isRightAligned && modelData.singerSide === "singer-left") return Math.round(width * 0.20);
                        return 0;
                    }
                    function resolveSubtextAlign(subText, isRom) {
                        const subRtl = root.isRtlString(subText);
                        if (isMixedDual) {
                            if (isRom && isRtlLine) {
                                return isRightAligned ? (subRtl ? Text.AlignLeft : Text.AlignRight) : (subRtl ? Text.AlignRight : Text.AlignLeft);
                            }
                            return isRightAligned ? Text.AlignRight : Text.AlignLeft;
                        }
                        if (isRom && root.assembledData.isDualSide && isRtlLine) {
                            return isRightAligned ? (subRtl ? Text.AlignRight : Text.AlignLeft) : (subRtl ? Text.AlignLeft : Text.AlignRight);
                        }
                        if (subRtl) return Text.AlignRight;
                        if (isRtlLine) return isRightAligned ? Text.AlignLeft : Text.AlignRight;
                        return isRightAligned ? Text.AlignRight : Text.AlignLeft;
                    }

                    function findWordEval(trackId, origIdx) {
                        return wordEvalMap ? (wordEvalMap[(trackId << 16) | origIdx] || null) : null;
                    }

                    function _alignFlowRows(flowItem, repeaterItem, targetRight, flowIsRtl) {
                        if (isGapLine || isMetadataLine || !flowItem || !repeaterItem) return;
                        const count = repeaterItem.count;
                        let rowStart = 0;
                        while (rowStart < count) {
                            const first = repeaterItem.itemAt(rowStart);
                            if (!first) { rowStart++; continue; }
                            const rowY = first.y;
                            let rowEnd = rowStart;
                            let minLeft = first.x;
                            let maxRight = first.x + first.width;
                            while (rowEnd + 1 < count) {
                                const nxt = repeaterItem.itemAt(rowEnd + 1);
                                if (!nxt || Math.abs(nxt.y - rowY) > 6) break;
                                rowEnd++;
                                minLeft = Math.min(minLeft, nxt.x);
                                maxRight = Math.max(maxRight, nxt.x + nxt.width);
                            }
                            const lastIt = repeaterItem.itemAt(rowEnd);
                            const trimRight = lastIt ? ((lastIt.trailingSpaceWidth || 0) + (lastIt.rtlBreakPad || 0)) : 0;
                            let shift = 0;
                            if (!flowIsRtl && targetRight) {
                                const visualRight = Math.max(0, maxRight - trimRight);
                                shift = Math.max(0, flowItem.width - visualRight);
                            } else if (flowIsRtl && !targetRight) {
                                shift = -minLeft;
                            }
                            for (let k = rowStart; k <= rowEnd; ++k) {
                                const it = repeaterItem.itemAt(k);
                                if (it) it.rowShiftX = shift;
                            }
                            rowStart = rowEnd + 1;
                        }
                    }

                    function _collectRtlSubrowBoxes(trackId) {
                        var boxes = [];
                        if (!lineRoot.useRtlSubrows) return boxes;
                        var nextRowIdx = 0;
                        for (var r = 0; r < rtlSubrowRepeater.count; ++r) {
                            var srItem = rtlSubrowRepeater.itemAt(r);
                            if (!srItem || !srItem.subrowFlow || !srItem.subrowRepeater) continue;
                            var subBoxes = _collectWordGroupBoxes(srItem.subrowFlow, srItem.subrowRepeater, trackId);
                            var maxLocalRow = 0;
                            for (var s = 0; s < subBoxes.length; ++s) {
                                if (subBoxes[s].rowIndex > maxLocalRow) maxLocalRow = subBoxes[s].rowIndex;
                                subBoxes[s].rowIndex = nextRowIdx + subBoxes[s].rowIndex;
                                boxes.push(subBoxes[s]);
                            }
                            nextRowIdx += maxLocalRow + 1;
                        }
                        return boxes;
                    }

                    function _measureRtlSubrowsDeferred() {
                        if (!lineRoot.useRtlSubrows) return;
                        if (rtlSubrowRepeater.count !== lineRoot.rtlSubrowModels.length) return;
                        const trRight = (resolveSubtextAlign(standaloneTranslitJoined, true) === Text.AlignRight);
                        let cumExtraY = 0;
                        for (let r = 0; r < rtlSubrowRepeater.count; ++r) {
                            const srItem = rtlSubrowRepeater.itemAt(r);
                            if (!srItem) continue;
                            if (srItem.subrowFlow && srItem.subrowRepeater) {
                                _alignFlowRows(srItem.subrowFlow, srItem.subrowRepeater, trRight, standaloneTranslitIsRtl);
                            }
                            const rowSpec = lineRoot.rtlSubrowModels[r];
                            const srH = srItem.height;
                            for (let w = rowSpec.startW; w < rowSpec.breakW; ++w) {
                                const wgIt = mainWordRepeater.itemAt(w);
                                if (wgIt) wgIt.rowOffsetY = cumExtraY;
                            }
                            srItem.y = rowSpec.rowY + cumExtraY + rowSpec.rowH;
                            cumExtraY += srH;
                        }
                        const changed = Math.abs(cumExtraY - lineRoot.rtlTotalSubrowsHeight) > 0.5;
                        lineRoot.rtlTotalSubrowsHeight = cumExtraY;
                        let anySubrowWrapped = false;
                        for (let r = 0; r < rtlSubrowRepeater.count; ++r) {
                            const srItem = rtlSubrowRepeater.itemAt(r);
                            if (!srItem || !srItem.subrowRepeater || srItem.subrowRepeater.count <= 1) continue;
                            const srRep = srItem.subrowRepeater;
                            const baseSrY = srRep.itemAt(0) ? srRep.itemAt(0).y : 0;
                            for (let k = 1; k < srRep.count; ++k) {
                                const srW = srRep.itemAt(k);
                                if (srW && Math.abs(srW.y - baseSrY) > 2) {
                                    anySubrowWrapped = true;
                                    break;
                                }
                            }
                            if (anySubrowWrapped) break;
                        }
                        if ((changed || anySubrowWrapped) && lineRoot._rtlMeasurePass < 4) {
                            lineRoot._rtlMeasurePass += 1;
                            remeasureTimer.restart();
                        }
                    }

                    function _layoutRtlSubrows() {
                        if (!lineRoot.useRtlSubrows) {
                            if (lineRoot.rtlSubrowModels.length > 0 || lineRoot.rtlTotalSubrowsHeight > 0) {
                                lineRoot.rtlSubrowModels = [];
                                lineRoot.rtlTotalSubrowsHeight = 0;
                                lineRoot._rtlLastPartitionKey = "";
                                for (let w = 0; w < mainWordRepeater.count; ++w) {
                                    const wgIt = mainWordRepeater.itemAt(w);
                                    if (wgIt) {
                                        wgIt.rowOffsetY = 0;
                                        wgIt.rtlBreakPad = 0;
                                    }
                                }
                            }
                            return;
                        }
                        const wLen = mainWordRepeater.count;
                        if (wLen === 0) return;
                        const rows = [];
                        let rowStart = 0;
                        let partKey = "";
                        while (rowStart < wLen) {
                            const firstWg = mainWordRepeater.itemAt(rowStart);
                            if (!firstWg) break;
                            let curTop = firstWg.y;
                            let prevH = firstWg.height;
                            let prevX = firstWg.x + firstWg.rowShiftX;
                            let prevRtl = (firstWg.modelData && firstWg.modelData.wg) ? !!firstWg.modelData.wg.isRtlWord : lineRoot.isRtlLine;
                            let maxRowH = firstWg.height;
                            let breakW = wLen;
                            for (let w = rowStart + 1; w < wLen; ++w) {
                                const wgIt = mainWordRepeater.itemAt(w);
                                if (!wgIt) continue;
                                const wordBaseX = wgIt.x + wgIt.rowShiftX;
                                const itemRtl = (wgIt.modelData && wgIt.modelData.wg) ? !!wgIt.modelData.wg.isRtlWord : lineRoot.isRtlLine;
                                const itemH = wgIt.height;
                                const minStep = Math.max(6, Math.min(prevH, itemH) * 0.6);
                                const verticalWrap = Math.abs(wgIt.y - curTop) > minStep;
                                const dirWrap = itemRtl !== prevRtl;
                                const horizontalWrap = !dirWrap && (!itemRtl ? (wordBaseX < prevX - 2) : (wordBaseX > prevX + 2));
                                if (verticalWrap || dirWrap || horizontalWrap) {
                                    breakW = w;
                                    break;
                                }
                                maxRowH = Math.max(maxRowH, itemH);
                                prevH = itemH;
                                prevX = wordBaseX;
                                prevRtl = itemRtl;
                            }
                            const rIdx = rows.length;
                            if (rIdx < rtlSubrowRepeater.count) {
                                const existingSr = rtlSubrowRepeater.itemAt(rIdx);
                                if (existingSr && existingSr.subrowRepeater && existingSr.subrowRepeater.count > 1) {
                                    const srRep = existingSr.subrowRepeater;
                                    const baseSrY = srRep.itemAt(0) ? srRep.itemAt(0).y : 0;
                                    for (let k = 1; k < srRep.count; ++k) {
                                        const srW = srRep.itemAt(k);
                                        if (srW && Math.abs(srW.y - baseSrY) > 2) {
                                            const wgLink = (srW.modelData && srW.modelData.linkedWgIdx !== undefined) ? srW.modelData.linkedWgIdx : -1;
                                            if (wgLink > rowStart && wgLink < breakW) {
                                                breakW = wgLink;
                                                // Parity with lyricsRenderer.js:1660-1700: force mainWordFlow to wrap word wgLink
                                                // onto the next visual row by padding word (wgLink - 1) to fill the remainder of this row.
                                                const prevWg = mainWordRepeater.itemAt(wgLink - 1);
                                                if (prevWg) {
                                                    let usedW = 0;
                                                    for (let u = rowStart; u < wgLink; ++u) {
                                                        const uIt = mainWordRepeater.itemAt(u);
                                                        if (uIt) usedW += (uIt.width - (uIt.rtlBreakPad || 0));
                                                    }
                                                    const padNeeded = Math.max(0, mainWordFlow.width - usedW - 1);
                                                    if (Math.abs((prevWg.rtlBreakPad || 0) - padNeeded) > 1) {
                                                        prevWg.rtlBreakPad = padNeeded;
                                                        if (lineRoot._rtlMeasurePass < 3) {
                                                            lineRoot._rtlMeasurePass += 1;
                                                            remeasureTimer.restart();
                                                        }
                                                    }
                                                }
                                            }
                                            break;
                                        }
                                    }
                                }
                            }
                            const trGroups = [];
                            for (let g = 0; g < lineRoot.standaloneTranslitGroups.length; ++g) {
                                const grp = lineRoot.standaloneTranslitGroups[g];
                                if (grp.linkedWgIdx >= rowStart && grp.linkedWgIdx < breakW) {
                                    trGroups.push(grp);
                                }
                            }
                            const cleanedGroups = [];
                            for (let g = 0; g < trGroups.length; ++g) {
                                const src = trGroups[g];
                                cleanedGroups.push({
                                    items: src.items,
                                    hasTrailingSpace: (g < trGroups.length - 1) ? src.hasTrailingSpace : false,
                                    linkedWgIdx: src.linkedWgIdx
                                });
                            }
                            partKey += rowStart + "-" + breakW + "@" + Math.round(curTop) + ";";
                            rows.push({
                                startW: rowStart,
                                breakW: breakW,
                                rowY: curTop,
                                rowH: maxRowH,
                                isLast: breakW >= wLen,
                                groups: cleanedGroups
                            });
                            rowStart = breakW;
                        }
                        if (partKey !== lineRoot._rtlLastPartitionKey) {
                            if (lineRoot._rtlLastPartitionKey === "") {
                                lineRoot._rtlMeasurePass = 0;
                            }
                            lineRoot._rtlLastPartitionKey = partKey;
                            lineRoot.rtlSubrowModels = rows;
                            Qt.callLater(lineRoot._measureRtlSubrowsDeferred);
                        } else {
                            _measureRtlSubrowsDeferred();
                        }
                    }

                    function alignRowsIfNeeded() {
                        const mainTargetRight = isMixedDual ? isRightAligned : (isRtlLine ? !isRightAligned : isRightAligned);
                        _alignFlowRows(mainWordFlow, mainWordRepeater, mainTargetRight, isRtlLine);
                        if (bgWordGroups.length > 0) {
                            _alignFlowRows(bgWordFlow, bgWordRepeater, mainTargetRight, isRtlLine);
                        }
                        if (lineRoot.useRtlSubrows) {
                            _layoutRtlSubrows();
                        } else {
                            if (lineRoot.rtlSubrowModels.length > 0 || lineRoot.rtlTotalSubrowsHeight > 0) {
                                _layoutRtlSubrows();
                            }
                            if (standaloneTranslitSyls.length > 0) {
                                const trRight = (resolveSubtextAlign(standaloneTranslitJoined, true) === Text.AlignRight);
                                _alignFlowRows(translitFlow, translitRepeater, trRight, standaloneTranslitIsRtl);
                            }
                        }
                    }

                    function _collectWordGroupBoxes(flowItem, wordRep, trackId) {
                        var boxes = [];
                        if (isGapLine || !flowItem || !wordRep) return boxes;
                        var curTop = 0;
                        var prevH = 0;
                        var prevX = 0;
                        var prevRtl = false;
                        var hasPrev = false;
                        var rowIdx = -1;
                        for (var w = 0; w < wordRep.count; ++w) {
                            var wgItem = wordRep.itemAt(w);
                            if (!wgItem) continue;
                            var wordBaseX = wgItem.x + wgItem.rowShiftX;
                            var itemRtl = (wgItem.modelData && wgItem.modelData.wg)
                                ? !!wgItem.modelData.wg.isRtlWord
                                : (trackId === 2 ? lineRoot.standaloneTranslitIsRtl : lineRoot.isRtlLine);
                            var itemH = wgItem.height;
                            if (!hasPrev) {
                                rowIdx = 0;
                                curTop = wgItem.y;
                                hasPrev = true;
                            } else {
                                var minStep = Math.max(6, Math.min(prevH, itemH) * 0.6);
                                var verticalWrap = Math.abs(wgItem.y - curTop) > minStep;
                                var dirWrap = itemRtl !== prevRtl;
                                var horizontalWrap = !dirWrap && (!itemRtl
                                    ? (wordBaseX < prevX - 2)
                                    : (wordBaseX > prevX + 2));
                                if (verticalWrap || dirWrap || horizontalWrap) {
                                    rowIdx += 1;
                                    curTop = wgItem.y;
                                }
                            }
                            prevH = itemH;
                            prevX = wordBaseX;
                            prevRtl = itemRtl;
                            var sylBoxes = wgItem.collectSyllableBoxes(lineRoot.index, trackId, rowIdx, wordBaseX, flowItem.width);
                            for (var s = 0; s < sylBoxes.length; ++s) {
                                sylBoxes[s].rtl = itemRtl;
                                boxes.push(sylBoxes[s]);
                            }
                        }
                        return boxes;
                    }

                    function _collectFlatBoxes(flowItem, rep, trackId) {
                        var boxes = [];
                        if (isGapLine || !flowItem || !rep) return boxes;
                        var lastY = -9999;
                        var rowIdx = -1;
                        for (var k = 0; k < rep.count; ++k) {
                            var it = rep.itemAt(k);
                            if (!it) continue;
                            if (Math.abs(it.y - lastY) > 6) {
                                rowIdx += 1;
                                lastY = it.y;
                            }
                            boxes.push({
                                lineIndex: lineRoot.index,
                                wordIndex: it.origIdx,
                                rowIndex: rowIdx,
                                rowX: it.x + it.rowShiftX,
                                width: it.width,
                                padding: 0.0,
                                gapAfter: 0.0,
                                rowContainerWidth: flowItem.width,
                                track: trackId
                            });
                        }
                        return boxes;
                    }

                    function collectWordBoxes() {
                        var boxes = _collectWordGroupBoxes(mainWordFlow, mainWordRepeater, 0);
                        if (bgWordGroups.length > 0) {
                            var bgBoxes = _collectWordGroupBoxes(bgWordFlow, bgWordRepeater, 1);
                            for (var i = 0; i < bgBoxes.length; ++i) boxes.push(bgBoxes[i]);
                        }
                        if (lineRoot.useRtlSubrows) {
                            var subBoxes = _collectRtlSubrowBoxes(2);
                            for (var k = 0; k < subBoxes.length; ++k) boxes.push(subBoxes[k]);
                        } else if (standaloneTranslitGroups.length > 0) {
                            var trBoxes = _collectWordGroupBoxes(translitFlow, translitRepeater, 2);
                            for (var i = 0; i < trBoxes.length; ++i) boxes.push(trBoxes[i]);
                        }
                        return boxes;
                    }

                    readonly property int lineMarginBottom: (!isGapLine && !isMetadataLine && !root.isPlainTextMode) ? Math.round(root.fontSizePx * 0.4) : 0
                    width: linesColumn.width
                    height: isMetadataLine
                        ? (root.hasMetadataFooter ? (metadataCol.implicitHeight + Math.round(root.fontSizePx * 1.1)) : 0)
                        : (isGapLine
                            ? (isGapOpen ? Math.round(root.fontSizePx * 1.8) : 0)
                            : (contentCol.implicitHeight + (root.isPlainTextMode ? 0 : 20) + lineMarginBottom))
                    // Keep gap lines `visible: true` even at height 0 so Qt Column always assigns their true vertical `y` (never `y == 0`)!
                    visible: isMetadataLine
                        ? root.hasMetadataFooter
                        : true

                    readonly property bool isPastLine: !isGapLine && !isMetadataLine && !isActive && !root.isPlainTextMode
                        && (_isPastEval || posClass === "past-line" || posClass === "post-active-line" || posClass.indexOf("prev-") === 0)
                    readonly property bool shouldHidePast: false
                    readonly property real _directLineOpacity: isMetadataLine
                        ? 1.0
                        : (isGapLine ? _gapOpacity : 1.0)
                    opacity: (isGapLine || isMetadataLine || root.isPlainTextMode)
                        ? _directLineOpacity
                        : (shouldHidePast ? 0.0 : (isActive ? 1.0 : 0.8))
                    state: (isGapLine || isMetadataLine || root.isPlainTextMode)
                        ? "direct"
                        : (shouldHidePast ? "pastHidden" : (isActive ? "active" : "inactive"))
                    states: [
                        State { name: "direct"; PropertyChanges { target: lineRoot; opacity: lineRoot._directLineOpacity } },
                        State { name: "active"; PropertyChanges { target: lineRoot; opacity: 1.0 } },
                        State { name: "inactive"; PropertyChanges { target: lineRoot; opacity: 0.8 } },
                        State { name: "pastHidden"; PropertyChanges { target: lineRoot; opacity: 0.0 } }
                    ]
                    transitions: [
                        Transition {
                            to: "pastHidden"
                            SequentialAnimation {
                                PauseAnimation { duration: 300 }
                                NumberAnimation {
                                    property: "opacity"
                                    duration: 300
                                    easing.type: Easing.BezierSpline
                                    easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                }
                            }
                        },
                        Transition {
                            to: "active"
                            NumberAnimation {
                                property: "opacity"
                                duration: 300
                                easing.type: Easing.BezierSpline
                                easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                            }
                        },
                        Transition {
                            to: "inactive"
                            NumberAnimation {
                                property: "opacity"
                                duration: 300
                                easing.type: Easing.BezierSpline
                                easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                            }
                        }
                    ]

                    transform: Translate {
                        y: lineRoot.inViewport ? lineRoot.scrollTranslateY : 0
                    }

                    readonly property real targetBlurSigma: {
                        if (!root.blurInactiveEnabled || lineRoot.isGapLine || root.isNotFocused || root.isPlainTextMode) return 0.0;
                        if (lineRoot.isMetadataLine) {
                            return (posClass === "lyrics-activest") ? 0.0 : (root.blurAmountEm * root.fontSizePx);
                        }
                        if (lineRoot.isActive) return 0.0;
                        if (posClass === "post-active-line" || posClass === "next-active-line" || posClass === "lyrics-activest") {
                            return root.blurAmountNearEm * root.fontSizePx;
                        }
                        return root.blurAmountEm * root.fontSizePx;
                    }
                    property real animBlurSigma: targetBlurSigma
                    Behavior on animBlurSigma {
                        NumberAnimation {
                            duration: 300
                            easing.type: Easing.BezierSpline
                            easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                        }
                    }

                    Rectangle {
                        id: hoverPill
                        visible: !lineRoot.isGapLine && !lineRoot.isMetadataLine && !root.isPlainTextMode && lineRoot.inViewport && lineMouse.containsMouse
                        anchors.fill: parent
                        anchors.topMargin: 0
                        anchors.bottomMargin: lineRoot.lineMarginBottom
                        radius: Math.round(root.fontSizePx * 0.6)
                        color: root.isDarkSurface ? "#21ffffff" : "#14000000"
                    }

                    MouseArea {
                        id: lineMouse
                        anchors.fill: hoverPill
                        enabled: !lineRoot.isMetadataLine && !root.isPlainTextMode && lineRoot.inViewport
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor

                        onClicked: {
                            const targetMs = Math.max(0, modelData.startTimeMs + root.userOffsetMs - 50);
                            const now = Date.now();
                            root.userScrolling = false;
                            userScrollIdleTimer.stop();
                            root._anchorPosMs = targetMs;
                            root._anchorWallMs = now;
                            root._forceNextScroll = true;
                            if (!root.isPlaying) {
                                root._pauseSettleActive = true;
                                pauseSettleTimer.restart();
                            }
                            bridge.notify_lyric_click(targetMs, now);
                            root.seekRequested(targetMs);
                        }
                    }

                    Item {
                        id: metadataBlurWrap
                        readonly property int blurPad: Math.max(8, Math.min(root.lineBaseSidePad, Math.ceil(root.blurAmountEm * root.fontSizePx * 3.0)))
                        readonly property bool blurActive: root.active && root.visible && lineRoot.inViewport && lineRoot.isMetadataLine && lineRoot.animBlurSigma > 0.05
                        visible: lineRoot.isMetadataLine && root.hasMetadataFooter
                        opacity: lineRoot.inViewport ? 1.0 : 0.0
                        x: root.lineBaseSidePad - blurPad
                        y: Math.round(root.fontSizePx * 0.6) - blurPad
                        width: Math.max(1, lineRoot.width - root.lineBaseSidePad * 2) + blurPad * 2
                        height: metadataCol.implicitHeight + blurPad * 2

                        ShaderEffectSource {
                            id: metadataBlurSource
                            width: 1
                            height: 1
                            visible: metadataBlurWrap.blurActive
                            opacity: 0.001
                            smooth: true
                            mipmap: false
                            sourceItem: metadataBlurHost
                            live: metadataBlurWrap.blurActive
                            hideSource: metadataBlurWrap.blurActive
                            textureSize: Qt.size(Math.max(1, Math.ceil(metadataBlurWrap.width * root.dpr)), Math.max(1, Math.ceil(metadataBlurWrap.height * root.dpr)))
                        }

                        TextBlurRhi {
                            anchors.fill: parent
                            visible: metadataBlurWrap.blurActive
                            textureSource: metadataBlurSource
                            sigma: lineRoot.animBlurSigma
                        }

                        Item {
                            id: metadataBlurHost
                            anchors.fill: parent

                        Column {
                            id: metadataCol
                            x: metadataBlurWrap.blurPad
                            y: metadataBlurWrap.blurPad
                            width: Math.max(1, metadataBlurWrap.width - metadataBlurWrap.blurPad * 2)
                            spacing: 0

                            Text {
                                id: metadataText
                                visible: root.songwritersList.length > 0
                                width: parent.width
                                textFormat: Text.StyledText
                                text: "<b>" + root.escapeHtml(root.writtenByLabel) + "</b> " + root.escapeHtml(root.songwritersList.join(", "))
                                color: root.lyricColor
                                opacity: root.isPlainTextMode ? 0.75 : 0.45
                                font.family: root.fontFamily
                                font.pixelSize: Math.round(root.fontSizePx * 0.6)
                                font.weight: Font.Normal
                                wrapMode: Text.WordWrap
                            }

                            Text {
                                id: metadataSourceText
                                visible: root.lyricsSource.length > 0
                                width: parent.width
                                textFormat: Text.StyledText
                                text: root.buildSourceCreditHtml()
                                color: root.lyricColor
                                linkColor: root.lyricColor
                                opacity: root.isPlainTextMode ? 0.65 : 0.25
                                font.family: root.fontFamily
                                font.pixelSize: Math.round(root.fontSizePx * 0.5)
                                font.weight: Font.Normal
                                wrapMode: Text.WordWrap
                                onLinkActivated: (link) => Qt.openUrlExternally(link)
                            }
                        }
                        }
                    }

                    Item {
                        id: contentBlurWrap
                        readonly property int rawBlurPad: Math.max(10, Math.ceil(root.blurAmountEm * root.fontSizePx * 3.0))
                        visible: !lineRoot.isGapLine && !lineRoot.isMetadataLine
                        opacity: lineRoot.inViewport ? 1.0 : 0.0
                        readonly property bool blurActive: root.active && root.visible && lineRoot.inViewport && lineRoot.animBlurSigma > 0.05
                        readonly property real padLeft: lineRoot.dualPadLeft > 0 ? lineRoot.dualPadLeft : root.lineBaseSidePad
                        readonly property real padRight: lineRoot.dualPadRight > 0 ? lineRoot.dualPadRight : root.lineBaseSidePad
                        readonly property int blurPadX: Math.max(8, Math.min(Math.floor(Math.min(padLeft, padRight)), rawBlurPad + Math.ceil(root.fontSizePx * 0.15)))
                        readonly property int blurPadY: Math.max(12, rawBlurPad + Math.ceil(root.fontSizePx * 0.35))
                        readonly property int bgFlipPad: (modelData.bgOnTop && Math.abs(lineRoot.bgSiblingTranslateY) > 0.5)
                            ? Math.ceil(Math.max(lineRoot.measuredBgHeight, Math.abs(lineRoot.bgSiblingTranslateY)) * 1.15)
                            : 0
                        readonly property int blurPadTop: blurPadY + bgFlipPad
                        readonly property int blurPadBot: blurPadY + bgFlipPad
                        x: padLeft - blurPadX
                        y: (root.isPlainTextMode ? 0 : 10) - blurPadTop
                        width: Math.max(1, lineRoot.width - padLeft - padRight) + blurPadX * 2
                        height: contentCol.implicitHeight + blurPadTop + blurPadBot

                        ShaderEffectSource {
                            id: contentBlurSource
                            width: 1
                            height: 1
                            visible: contentBlurWrap.blurActive
                            opacity: 0.001
                            smooth: true
                            mipmap: false
                            sourceItem: contentBlurHost
                            live: contentBlurWrap.blurActive
                            hideSource: contentBlurWrap.blurActive
                            textureSize: Qt.size(Math.max(1, Math.ceil(contentBlurWrap.width * root.dpr)), Math.max(1, Math.ceil(contentBlurWrap.height * root.dpr)))
                        }

                        TextBlurRhi {
                            anchors.fill: parent
                            visible: contentBlurWrap.blurActive
                            textureSource: contentBlurSource
                            sigma: lineRoot.animBlurSigma
                        }

                        Item {
                            id: contentBlurHost
                            anchors.fill: parent

                    Column {
                        id: contentCol
                        x: contentBlurWrap.blurPadX
                        y: contentBlurWrap.blurPadTop
                        width: Math.max(1, contentBlurWrap.width - contentBlurWrap.blurPadX * 2)
                        spacing: 0

                        property real animScale: (root.isPlainTextMode || root.relaxScroll || !root.fullscreenMode) ? 1.0 : (lineRoot.isActive ? 1.001 : 0.93)
                        state: (root.isPlainTextMode || root.relaxScroll || !root.fullscreenMode) ? "relax" : (lineRoot.isActive ? "active" : "inactive")
                        states: [
                            State { name: "active"; PropertyChanges { target: contentCol; animScale: 1.001 } },
                            State { name: "inactive"; PropertyChanges { target: contentCol; animScale: 0.93 } },
                            State { name: "relax"; PropertyChanges { target: contentCol; animScale: 1.0 } }
                        ]
                        transitions: [
                            Transition {
                                to: "active"
                                NumberAnimation {
                                    properties: "animScale"
                                    duration: 500
                                    easing.type: Easing.BezierSpline
                                    easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                }
                            },
                            Transition {
                                to: "inactive"
                                NumberAnimation {
                                    properties: "animScale"
                                    duration: 700
                                    easing.type: Easing.BezierSpline
                                    easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                }
                            },
                            Transition {
                                to: "relax"
                                NumberAnimation {
                                    properties: "animScale"
                                    duration: 300
                                    easing.type: Easing.BezierSpline
                                    easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                }
                            }
                        ]
                        transform: Scale {
                            xScale: contentCol.animScale
                            yScale: contentCol.animScale
                            origin.x: lineRoot.originIsRight ? contentCol.width : 0
                            origin.y: contentCol.height * 0.5
                        }

                        Item {
                            id: vocalStack
                            readonly property bool usePlainLineText: root.isPlainTextMode || !root.assembledData.isWordByWord || !(modelData.wordGroups && modelData.wordGroups.length > 0)
                            readonly property real mainVocalHeight: usePlainLineText ? plainLineText.implicitHeight : mainWordFlow.implicitHeight
                            width: parent.width
                            implicitHeight: mainVocalHeight + bgLayoutSpacer.height + lineRoot.rtlTotalSubrowsHeight
                            height: implicitHeight

                            Item {
                                id: bgLayoutSpacer
                                width: parent.width
                                height: (lineRoot.bgWordGroups.length > 0 && modelData.bgOnTop && lineRoot.isActive)
                                    ? Math.round(lineRoot.measuredBgHeight)
                                    : 0
                            }

                            Text {
                                id: plainLineText
                                visible: vocalStack.usePlainLineText
                                width: parent.width
                                y: (modelData.bgOnTop && bgLayoutSpacer.height > 0) ? bgLayoutSpacer.height : 0
                                transform: Translate { y: lineRoot.bgSiblingTranslateY }
                                text: modelData.text || ""
                                color: root.lyricColor
                                font.family: root.fontFamily
                                font.pixelSize: Math.round(root.fontSizePx * (root.isPlainTextMode ? 0.6 : 1.0))
                                font.weight: root.isPlainTextMode ? Font.Normal : Font.Bold
                                lineHeightMode: root.isPlainTextMode ? Text.ProportionalHeight : Text.FixedHeight
                                lineHeight: root.isPlainTextMode ? 1.45 : root.mainLineHeightPx
                                wrapMode: Text.Wrap
                                horizontalAlignment: {
                                    if (lineRoot.isMixedDual) return lineRoot.isRightAligned ? Text.AlignRight : Text.AlignLeft;
                                    if (lineRoot.isRtlLine) return lineRoot.isRightAligned ? Text.AlignLeft : Text.AlignRight;
                                    return lineRoot.isRightAligned ? Text.AlignRight : Text.AlignLeft;
                                }
                                opacity: root.isPlainTextMode ? 0.75 : (lineRoot.isActive ? 1.0 : 0.35)
                                state: root.isPlainTextMode ? "plain" : (lineRoot.isActive ? "active" : "inactive")
                                states: [
                                    State { name: "plain"; PropertyChanges { target: plainLineText; opacity: 0.75 } },
                                    State { name: "active"; PropertyChanges { target: plainLineText; opacity: 1.0 } },
                                    State { name: "inactive"; PropertyChanges { target: plainLineText; opacity: 0.35 } }
                                ]
                                transitions: [
                                    Transition {
                                        to: "active"
                                        NumberAnimation {
                                            properties: "opacity"
                                            duration: 180
                                            easing.type: Easing.BezierSpline
                                            easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                        }
                                    },
                                    Transition {
                                        to: "inactive"
                                        NumberAnimation {
                                            properties: "opacity"
                                            duration: 700
                                            easing.type: Easing.BezierSpline
                                            easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                        }
                                    }
                                ]
                            }

                        Flow {
                            id: mainWordFlow
                            visible: !vocalStack.usePlainLineText
                            width: parent.width
                            y: (modelData.bgOnTop && bgLayoutSpacer.height > 0) ? bgLayoutSpacer.height : 0
                            transform: Translate { y: lineRoot.bgSiblingTranslateY }
                            layoutDirection: lineRoot.isRtlLine ? Qt.RightToLeft : Qt.LeftToRight
                            spacing: 0

                            Repeater {
                                id: mainWordRepeater
                                model: lineRoot.mainWordGroups

                                Row {
                                    id: wordGroupRow
                                    required property var modelData
                                    required property int index

                                    property real rowShiftX: 0
                                    property real rowOffsetY: 0
                                    property real rtlBreakPad: 0
                                    readonly property real trailingSpaceWidth: (modelData.wg && modelData.wg.hasTrailingSpace) ? root.mainSpaceWidth : 0
                                    layoutDirection: (modelData.wg && modelData.wg.isRtlWord) ? Qt.RightToLeft : Qt.LeftToRight
                                    spacing: 0
                                    transform: Translate { x: wordGroupRow.rowShiftX; y: wordGroupRow.rowOffsetY }

                                    function collectSyllableBoxes(lineIdx, trackId, rowIdx, wordBaseX, containerW) {
                                        var out = [];
                                        var hasTrail = !!(wordGroupRow.modelData.wg && wordGroupRow.modelData.wg.hasTrailingSpace);
                                        for (var k = 0; k < sylRepeater.count; ++k) {
                                            var wrapIt = sylRepeater.itemAt(k);
                                            if (!wrapIt) continue;
                                            var isLastWrap = (k === sylRepeater.count - 1);
                                            var pieceBoxes = wrapIt.collectPieceBoxes(
                                                lineIdx,
                                                trackId,
                                                rowIdx,
                                                wordBaseX + wrapIt.x,
                                                containerW,
                                                isLastWrap && hasTrail ? root.mainSpaceWidth : 0.0
                                            );
                                            for (var p = 0; p < pieceBoxes.length; ++p) {
                                                out.push(pieceBoxes[p]);
                                            }
                                        }
                                        return out;
                                    }

                                    Repeater {
                                        id: sylRepeater
                                        model: wordGroupRow.modelData.wraps

                                        Column {
                                            id: sylWrap
                                            required property var modelData
                                            required property int index

                                            readonly property var pieces: modelData.pieces || []
                                            readonly property string wrapRubyText: modelData.rubyText || ""
                                            readonly property bool showRubyTranslit: root.showTranslit && wrapRubyText.length > 0
                                            readonly property real sylHeight: showRubyTranslit ? root.mainRubyLineHeightPx : root.mainLineHeightPx
                                            spacing: 0

                                            function collectPieceBoxes(lineIdx, trackId, rowIdx, wrapBaseX, containerW, trailingGap) {
                                                var out = [];
                                                for (var p = 0; p < pieceRepeater.count; ++p) {
                                                    var pi = pieceRepeater.itemAt(p);
                                                    if (!pi) continue;
                                                    var isLast = (p === pieceRepeater.count - 1);
                                                    out.push({
                                                        lineIndex: lineIdx,
                                                        wordIndex: pi.origIdx,
                                                        rowIndex: rowIdx,
                                                        rowX: wrapBaseX + sylLettersRow.x + pi.x,
                                                        width: pi.pieceWidth,
                                                        wrapWidth: sylWrap.width,
                                                        groupWidth: sylLettersRow.width,
                                                        padding: pi.piecePadX,
                                                        gapAfter: isLast ? trailingGap : 0.0,
                                                        rowContainerWidth: containerW,
                                                        track: trackId
                                                    });
                                                }
                                                if (trackId === 0 && sylWrap.showRubyTranslit && pieceRepeater.count > 0) {
                                                    var firstP = pieceRepeater.itemAt(0);
                                                    if (firstP) {
                                                        out.push({
                                                            lineIndex: lineIdx,
                                                            wordIndex: firstP.origIdx,
                                                            rowIndex: rowIdx,
                                                            rowX: wrapBaseX + rubyText.x,
                                                            width: rubyText.width,
                                                            wrapWidth: sylWrap.width,
                                                            groupWidth: rubyText.width,
                                                            padding: root.bgPadX,
                                                            gapAfter: 0.0,
                                                            rowContainerWidth: containerW,
                                                            track: 3
                                                        });
                                                    }
                                                }
                                                return out;
                                            }

                                            readonly property int wrapMaskState: {
                                                if (!lineRoot.isActive && !lineRoot.isCatchingUp) return 0;
                                                if (!root.assembledData.isWordByWord) return 2;
                                                let anyActive = false;
                                                let anyPlayed = false;
                                                let allFinished = pieces.length > 0;
                                                for (let i = 0; i < pieces.length; ++i) {
                                                    const ev = lineRoot.findWordEval(0, pieces[i].origIdx);
                                                    const st = ev ? ev.state : 0;
                                                    if (st === 1) anyActive = true;
                                                    if (st > 0) anyPlayed = true;
                                                    if (st !== 2) allFinished = false;
                                                }
                                                if (allFinished) return 2;
                                                if (anyActive || anyPlayed) return 1;
                                                return 0;
                                            }
                                            readonly property real wrapProgress: {
                                                if (wrapMaskState === 0) return 0.0;
                                                if (wrapMaskState === 2) return 1.0;
                                                const n = Math.max(1, pieces.length);
                                                let done = 0.0;
                                                for (let i = 0; i < pieces.length; ++i) {
                                                    const ev = lineRoot.findWordEval(0, pieces[i].origIdx);
                                                    if (!ev) continue;
                                                    if (ev.state === 2) {
                                                        done += 1.0;
                                                    } else if (ev.state === 1) {
                                                        const gw = Math.max(1.0, ev.itemWidth - root.sylPadX * 2);
                                                        const fw = ev.fadeWidth || (0.88 * root.fontSizePx);
                                                        const frac = Math.max(0.0, Math.min(1.0, (ev.maskPosX + root.sylPadX + gw + fw) / Math.max(1.0, gw + fw)));
                                                        done += frac;
                                                    }
                                                }
                                                return Math.max(0.0, Math.min(1.0, done / n));
                                            }

                                            Row {
                                                id: sylLettersRow
                                                spacing: 0

                                                Repeater {
                                                    id: pieceRepeater
                                                    model: sylWrap.pieces

                                                    Item {
                                                        id: pieceItem
                                                        required property var modelData
                                                        required property int index

                                                        readonly property var syl: modelData.syl
                                                        readonly property int origIdx: modelData.origIdx
                                                        readonly property var wordEval: lineRoot.findWordEval(0, origIdx)
                                                        readonly property int maskState: {
                                                            if (wordEval) return wordEval.state;
                                                            if (!lineRoot.isActive) return 0;
                                                            return root.assembledData.isWordByWord ? 0 : 2;
                                                        }
                                                        readonly property bool useGrowable: !root.lightweight && !!syl.isGrowable && syl.graphemes && syl.graphemes.length > 0
                                                        readonly property real piecePadX: useGrowable ? root.growSylPadX : root.sylPadX
                                                        readonly property real pieceWidth: useGrowable ? growRow.implicitWidth : wordText.implicitWidth
                                                        readonly property bool useMaskLayer: (lineRoot.isActive || lineRoot.isCatchingUp) && root.assembledData.isWordByWord && !root.isPlainTextMode
                                                        property bool _wasBright: false
                                                        readonly property bool _isLastWord: wordGroupRow.index === lineRoot.mainWordGroups.length - 1
                                                        readonly property real _opacityTarget: useMaskLayer ? 1.0 : (maskState === 0 ? 0.35 : 1.0)
                                                        onMaskStateChanged: {
                                                            if (useMaskLayer && maskState >= 1) _wasBright = true;
                                                            else if (lineRoot.isActive && maskState === 0) _wasBright = false;
                                                            if (root._debugDeactivate && _isLastWord) {
                                                                console.log("[youly-deact-qml] line=" + lineRoot.index + " syl=" + origIdx + " event=maskStateChanged maskState=" + maskState + " useMaskLayer=" + useMaskLayer + " _wasBright=" + _wasBright + " opTarget=" + _opacityTarget);
                                                            }
                                                        }
                                                        onUseMaskLayerChanged: {
                                                            if (useMaskLayer) {
                                                                _wasBright = (maskState >= 1);
                                                            }
                                                            if (root._debugDeactivate && _isLastWord) {
                                                                console.log("[youly-deact-qml] line=" + lineRoot.index + " syl=" + origIdx + " event=useMaskLayerChanged maskState=" + maskState + " useMaskLayer=" + useMaskLayer + " _wasBright=" + _wasBright + " opTarget=" + _opacityTarget);
                                                            }
                                                        }
                                                        on_WasBrightChanged: {
                                                            if (root._debugDeactivate && _isLastWord) {
                                                                console.log("[youly-deact-qml] line=" + lineRoot.index + " syl=" + origIdx + " event=_wasBrightChanged maskState=" + maskState + " useMaskLayer=" + useMaskLayer + " _wasBright=" + _wasBright + " opTarget=" + _opacityTarget);
                                                            }
                                                        }
                                                        on_OpacityTargetChanged: {
                                                            if (root._debugDeactivate && _isLastWord) {
                                                                console.log("[youly-deact-qml] line=" + lineRoot.index + " syl=" + origIdx + " event=opacityTargetChanged maskState=" + maskState + " useMaskLayer=" + useMaskLayer + " _wasBright=" + _wasBright + " opTarget=" + _opacityTarget);
                                                            }
                                                        }

                                                        width: pieceWidth
                                                        height: sylWrap.sylHeight

                                                        transform: Translate {
                                                            y: (!root.lightweight && !pieceItem.useGrowable && pieceItem.wordEval)
                                                                ? ((pieceItem.wordEval.liftEm || 0) * root.fontSizePx) : 0
                                                        }

                                                        Item {
                                                            visible: !pieceItem.useGrowable
                                                            x: -root.sylPadX
                                                            y: -root.sylPadY
                                                            width: wordText.implicitWidth + root.sylPadX * 2
                                                            height: sylWrap.sylHeight + root.sylPadY * 2
                                                            layer.enabled: lineRoot.inViewport && !pieceItem.useGrowable && pieceItem.useMaskLayer
                                                            layer.smooth: true
                                                            layer.textureSize: Qt.size(Math.max(1, Math.ceil(width * root.dpr)), Math.max(1, Math.ceil(height * root.dpr)))
                                                            layer.effect: ShaderEffect {
                                                                property real uMaskPosX: pieceItem.wordEval ? pieceItem.wordEval.maskPosX : 0.0
                                                                property real uItemWidth: pieceItem.wordEval ? pieceItem.wordEval.itemWidth : Math.max(1.0, wordText.implicitWidth + root.sylPadX * 2)
                                                                property real uFadeWidth: pieceItem.wordEval ? pieceItem.wordEval.fadeWidth : (0.88 * root.fontSizePx)
                                                                property real uDimAlpha: pieceItem.wordEval ? pieceItem.wordEval.dimAlpha : 0.35
                                                                property real uRtl: (pieceItem.wordEval && pieceItem.wordEval.rtl) ? 1.0 : 0.0
                                                                property real uState: pieceItem.maskState
                                                                fragmentShader: "qrc:/amuseic_lyrics/shaders/syllable_mask.frag.qsb"
                                                            }
                                                            Text {
                                                                id: wordText
                                                                x: root.sylPadX
                                                                y: root.sylPadY
                                                                height: sylWrap.sylHeight
                                                                verticalAlignment: Text.AlignVCenter
                                                                text: (pieceItem.syl.text || "").replace(/\s+$/, "")
                                                                color: root.lyricColor
                                                                font.family: root.fontFamily
                                                                font.pixelSize: Math.round(root.fontSizePx)
                                                                font.weight: Font.Bold
                                                                font.features: lineRoot.isRtlLine ? ({}) : ({ "liga": 0 })
                                                                opacity: pieceItem.useMaskLayer ? 1.0 : (pieceItem.maskState === 0 ? 0.35 : 1.0)
                                                                Behavior on opacity {
                                                                    enabled: !pieceItem.useMaskLayer && pieceItem._wasBright && !lineRoot.isNoFade
                                                                    NumberAnimation {
                                                                        duration: 500
                                                                        easing.type: Easing.BezierSpline
                                                                        easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                                                    }
                                                                }
                                                            }
                                                        }

                                                        Item {
                                                            visible: pieceItem.useGrowable
                                                            x: -root.growSylPadX
                                                            y: -root.growSylPadY
                                                            width: growRow.implicitWidth + root.growSylPadX * 2
                                                            height: sylWrap.sylHeight + root.growSylPadY * 2
                                                            layer.enabled: lineRoot.inViewport && pieceItem.useGrowable && pieceItem.useMaskLayer
                                                            layer.smooth: true
                                                            layer.textureSize: Qt.size(Math.max(1, Math.ceil(width * root.dpr)), Math.max(1, Math.ceil(height * root.dpr)))
                                                            layer.effect: ShaderEffect {
                                                                property real uMaskPosX: pieceItem.wordEval ? pieceItem.wordEval.maskPosX : 0.0
                                                                property real uItemWidth: pieceItem.wordEval ? pieceItem.wordEval.itemWidth : Math.max(1.0, growRow.implicitWidth + root.growSylPadX * 2)
                                                                property real uFadeWidth: pieceItem.wordEval ? pieceItem.wordEval.fadeWidth : (0.88 * root.fontSizePx)
                                                                property real uDimAlpha: pieceItem.wordEval ? pieceItem.wordEval.dimAlpha : 0.35
                                                                property real uRtl: (pieceItem.wordEval && pieceItem.wordEval.rtl) ? 1.0 : 0.0
                                                                property real uState: pieceItem.maskState
                                                                fragmentShader: "qrc:/amuseic_lyrics/shaders/syllable_mask.frag.qsb"
                                                            }
                                                            Row {
                                                                id: growRow
                                                                x: root.growSylPadX
                                                                y: root.growSylPadY
                                                                spacing: 0

                                                                Repeater {
                                                                    model: {
                                                                        if (!pieceItem.useGrowable) return [];
                                                                        const gs = pieceItem.syl.graphemes || [];
                                                                        if (gs.length > 0 && /^\s+$/.test(gs[gs.length - 1])) {
                                                                            return gs.slice(0, gs.length - 1);
                                                                        }
                                                                        return gs;
                                                                    }

                                                                    Item {
                                                                        id: charItem
                                                                        required property string modelData
                                                                        required property int index

                                                                        readonly property int nonSpaceIdx: {
                                                                            if (/^\s+$/.test(modelData)) return -1;
                                                                            let c = 0;
                                                                            const gs = pieceItem.syl.graphemes || [];
                                                                            for (let i = 0; i < index && i < gs.length; ++i) {
                                                                                if (!/^\s+$/.test(gs[i])) c++;
                                                                            }
                                                                            return c;
                                                                        }
                                                                        readonly property var cEmph: (nonSpaceIdx >= 0 && pieceItem.wordEval && pieceItem.wordEval.charEmphasis && nonSpaceIdx < pieceItem.wordEval.charEmphasis.length)
                                                                            ? pieceItem.wordEval.charEmphasis[nonSpaceIdx] : null
                                                                        readonly property real txPx: cEmph ? (cEmph.txEm * root.fontSizePx) : 0
                                                                        readonly property real tyPx: cEmph ? (cEmph.tyEm * root.fontSizePx) : 0
                                                                        readonly property real cScale: cEmph ? cEmph.scale : 1.0
                                                                        readonly property real cGlow: cEmph ? cEmph.glowOpacity : 0.0

                                                                        width: charText.implicitWidth
                                                                        height: sylWrap.sylHeight

                                                                        transform: [
                                                                            Scale {
                                                                                xScale: charItem.cScale
                                                                                yScale: charItem.cScale
                                                                                origin.x: charItem.width * 0.5
                                                                                origin.y: charItem.height * 0.8
                                                                            },
                                                                            Translate {
                                                                                x: charItem.txPx
                                                                                y: charItem.tyPx
                                                                            }
                                                                        ]

                                                                        Item {
                                                                            id: charGlowBox
                                                                            readonly property real glowPad: Math.max(10, Math.round(root.fontSizePx * 0.35))
                                                                            visible: lineRoot.inViewport && charItem.cGlow > 0.01
                                                                            x: -glowPad
                                                                            y: -glowPad
                                                                            width: charText.implicitWidth + glowPad * 2
                                                                            height: sylWrap.sylHeight + glowPad * 2
                                                                            opacity: Math.min(1.0, charItem.cGlow)

                                                                            ShaderEffectSource {
                                                                                id: charGlowSource
                                                                                width: 1
                                                                                height: 1
                                                                                visible: charGlowBox.visible
                                                                                opacity: 0.001
                                                                                smooth: true
                                                                                mipmap: false
                                                                                sourceItem: charGlowHost
                                                                                live: charGlowBox.visible
                                                                                hideSource: charGlowBox.visible
                                                                                textureSize: Qt.size(Math.max(1, Math.ceil(charGlowBox.width * root.dpr)), Math.max(1, Math.ceil(charGlowBox.height * root.dpr)))
                                                                            }

                                                                            TextBlurRhi {
                                                                                anchors.fill: parent
                                                                                visible: charGlowBox.visible
                                                                                textureSource: charGlowSource
                                                                                sigma: Math.max(1.0, root.fontSizePx * 0.1)
                                                                            }

                                                                            Item {
                                                                                id: charGlowHost
                                                                                anchors.fill: parent

                                                                                Text {
                                                                                    x: charGlowBox.glowPad
                                                                                    y: charGlowBox.glowPad
                                                                                    height: sylWrap.sylHeight
                                                                                    verticalAlignment: Text.AlignVCenter
                                                                                    text: charItem.modelData
                                                                                    color: "#ffffff"
                                                                                    font.family: root.fontFamily
                                                                                    font.pixelSize: Math.round(root.fontSizePx)
                                                                                    font.weight: Font.Bold
                                                                                }
                                                                            }
                                                                        }

                                                                        Text {
                                                                            id: charText
                                                                            height: sylWrap.sylHeight
                                                                            verticalAlignment: Text.AlignVCenter
                                                                            text: charItem.modelData
                                                                            color: root.lyricColor
                                                                            font.family: root.fontFamily
                                                                            font.pixelSize: Math.round(root.fontSizePx)
                                                                            font.weight: Font.Bold
                                                                            font.features: lineRoot.isRtlLine ? ({}) : ({ "liga": 0 })
                                                                            opacity: pieceItem.useMaskLayer ? 1.0 : (pieceItem.maskState === 0 ? 0.35 : 1.0)
                                                                            Behavior on opacity {
                                                                                enabled: !pieceItem.useMaskLayer && pieceItem._wasBright && !lineRoot.isNoFade
                                                                                NumberAnimation {
                                                                                    duration: 500
                                                                                    easing.type: Easing.BezierSpline
                                                                                    easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }

                                            Item {
                                                id: rubyText
                                                visible: sylWrap.showRubyTranslit
                                                readonly property int rubyOrigIdx: sylWrap.pieces.length > 0 ? sylWrap.pieces[0].origIdx : -1
                                                readonly property var rubyEval: rubyOrigIdx >= 0 ? lineRoot.findWordEval(3, rubyOrigIdx) : null
                                                readonly property int rubyMaskState: {
                                                    if (rubyEval) return rubyEval.state;
                                                    return sylWrap.wrapMaskState;
                                                }
                                                readonly property string rubyString: (sylWrap.index === sylRepeater.count - 1 && wordGroupRow.trailingSpaceWidth > 0)
                                                    ? sylWrap.wrapRubyText.replace(/\s+$/, "")
                                                    : sylWrap.wrapRubyText
                                                readonly property bool isRubyRtl: root.isRtlString(rubyString)
                                                readonly property bool useRubyMask: sylWrap.showRubyTranslit && (lineRoot.isActive || lineRoot.isCatchingUp) && root.assembledData.isWordByWord && !root.isPlainTextMode
                                                property bool _wasBright: false
                                                onRubyMaskStateChanged: {
                                                    if (useRubyMask && rubyMaskState >= 1) _wasBright = true;
                                                    else if (lineRoot.isActive && rubyMaskState === 0) _wasBright = false;
                                                }
                                                onUseRubyMaskChanged: { if (useRubyMask) _wasBright = (rubyMaskState >= 1); }
                                                anchors.right: isRubyRtl ? parent.right : undefined
                                                width: rubyTextInner.implicitWidth
                                                height: rubyTextInner.implicitHeight

                                                Item {
                                                    x: -root.bgPadX
                                                    y: -root.bgPadY
                                                    width: rubyTextInner.implicitWidth + root.bgPadX * 2
                                                    height: rubyTextInner.implicitHeight + root.bgPadY * 2
                                                    layer.enabled: lineRoot.inViewport && rubyText.useRubyMask
                                                    layer.smooth: true
                                                    layer.textureSize: Qt.size(Math.max(1, Math.ceil(width * root.dpr)), Math.max(1, Math.ceil(height * root.dpr)))
                                                    layer.effect: ShaderEffect {
                                                        property real uMaskPosX: rubyText.rubyEval ? rubyText.rubyEval.maskPosX : 0.0
                                                        property real uItemWidth: rubyText.rubyEval ? rubyText.rubyEval.itemWidth : Math.max(1.0, rubyTextInner.implicitWidth + root.bgPadX * 2)
                                                        property real uFadeWidth: rubyText.rubyEval ? rubyText.rubyEval.fadeWidth : (0.88 * root.fontSizePx * 0.6)
                                                        property real uDimAlpha: rubyText.rubyEval ? rubyText.rubyEval.dimAlpha : 0.35
                                                        property real uRtl: (rubyText.rubyEval && rubyText.rubyEval.rtl) ? 1.0 : (rubyText.isRubyRtl ? 1.0 : 0.0)
                                                        property real uState: rubyText.rubyMaskState
                                                        fragmentShader: "qrc:/amuseic_lyrics/shaders/syllable_mask.frag.qsb"
                                                    }
                                                    Text {
                                                        id: rubyTextInner
                                                        x: root.bgPadX
                                                        y: root.bgPadY
                                                        text: rubyText.rubyString
                                                        color: root.lyricColor
                                                        font.family: root.fontFamily
                                                        font.pixelSize: Math.round(root.fontSizePx * 0.6)
                                                        font.weight: Font.Bold
                                                        opacity: rubyText.useRubyMask ? 1.0 : (rubyText.rubyMaskState === 0 ? 0.35 : 1.0)
                                                        Behavior on opacity {
                                                            enabled: !rubyText.useRubyMask && rubyText._wasBright && !lineRoot.isNoFade
                                                            NumberAnimation {
                                                                duration: 500
                                                                easing.type: Easing.BezierSpline
                                                                easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    Item {
                                        visible: (wordGroupRow.trailingSpaceWidth + wordGroupRow.rtlBreakPad) > 0
                                        width: wordGroupRow.trailingSpaceWidth + wordGroupRow.rtlBreakPad
                                        height: 1
                                    }
                                }
                            }
                        }

                        Repeater {
                            id: rtlSubrowRepeater
                            model: lineRoot.useRtlSubrows ? lineRoot.rtlSubrowModels : []
                            onItemAdded: Qt.callLater(lineRoot._measureRtlSubrowsDeferred)

                            Item {
                                id: rtlSubrowItem
                                required property var modelData
                                required property int index

                                readonly property alias subrowFlow: rtlSubrowFlow
                                readonly property alias subrowRepeater: rtlSubrowWordRepeater
                                readonly property real topPad: Math.round(root.fontSizePx * 0.6 * 0.1)
                                readonly property real bottomPad: modelData.isLast ? 0 : Math.round(root.fontSizePx * 0.6 * 0.25)

                                x: 0
                                y: modelData.rowY + modelData.rowH
                                width: vocalStack.width
                                height: rtlSubrowFlow.implicitHeight + topPad + bottomPad
                                opacity: 0.8
                                transform: Translate { y: lineRoot.bgSiblingTranslateY }
                                onHeightChanged: Qt.callLater(lineRoot._measureRtlSubrowsDeferred)

                                Flow {
                                    id: rtlSubrowFlow
                                    width: parent.width
                                    y: rtlSubrowItem.topPad
                                    layoutDirection: lineRoot.standaloneTranslitIsRtl ? Qt.RightToLeft : Qt.LeftToRight
                                    spacing: 0

                                    Repeater {
                                        id: rtlSubrowWordRepeater
                                        model: rtlSubrowItem.modelData.groups

                                        Row {
                                            id: rtlSubWordRow
                                            required property var modelData
                                            required property int index

                                            property real rowShiftX: 0
                                            readonly property real trailingSpaceWidth: modelData.hasTrailingSpace ? root.trSpaceWidth : 0
                                            spacing: 0
                                            transform: Translate { x: rtlSubWordRow.rowShiftX }

                                            function collectSyllableBoxes(lineIdx, trackId, rowIdx, wordBaseX, containerW) {
                                                var out = [];
                                                for (var k = 0; k < rtlSubSylRepeater.count; ++k) {
                                                    var si = rtlSubSylRepeater.itemAt(k);
                                                    if (!si) continue;
                                                    var isLast = (k === rtlSubSylRepeater.count - 1);
                                                    out.push({
                                                        lineIndex: lineIdx,
                                                        wordIndex: si.origIdx,
                                                        rowIndex: rowIdx,
                                                        rowX: wordBaseX + si.x,
                                                        width: si.width,
                                                        padding: root.bgPadX,
                                                        gapAfter: (isLast && rtlSubWordRow.modelData.hasTrailingSpace) ? root.trSpaceWidth : 0.0,
                                                        rowContainerWidth: containerW,
                                                        track: trackId
                                                    });
                                                }
                                                return out;
                                            }

                                            Repeater {
                                                id: rtlSubSylRepeater
                                                model: rtlSubWordRow.modelData.items

                                                Item {
                                                    id: rtlSubSylItem
                                                    required property var modelData
                                                    required property int index

                                                    readonly property var syl: modelData.syl
                                                    readonly property int origIdx: modelData.origIdx
                                                    readonly property var wordEval: lineRoot.findWordEval(2, origIdx)
                                                    readonly property int maskState: {
                                                        if (wordEval) return wordEval.state;
                                                        if (!lineRoot.isActive) return 0;
                                                        return root.assembledData.isWordByWord ? 0 : 2;
                                                    }
                                                    readonly property bool useMaskLayer: (lineRoot.isActive || lineRoot.isCatchingUp) && root.assembledData.isWordByWord && !root.isPlainTextMode
                                                    property bool _wasBright: false
                                                    onMaskStateChanged: {
                                                        if (useMaskLayer && maskState >= 1) _wasBright = true;
                                                        else if (lineRoot.isActive && maskState === 0) _wasBright = false;
                                                    }
                                                    onUseMaskLayerChanged: { if (useMaskLayer) _wasBright = (maskState >= 1); }

                                                    width: rtlSubSylText.implicitWidth
                                                    height: root.trSubrowLineHeightPx

                                                    Item {
                                                        x: -root.bgPadX
                                                        y: -root.bgPadY
                                                        width: rtlSubSylText.implicitWidth + root.bgPadX * 2
                                                        height: root.trSubrowLineHeightPx + root.bgPadY * 2
                                                        layer.enabled: lineRoot.inViewport && rtlSubSylItem.useMaskLayer
                                                        layer.smooth: true
                                                        layer.textureSize: Qt.size(Math.max(1, Math.ceil(width * root.dpr)), Math.max(1, Math.ceil(height * root.dpr)))
                                                        layer.effect: ShaderEffect {
                                                            property real uMaskPosX: rtlSubSylItem.wordEval ? rtlSubSylItem.wordEval.maskPosX : 0.0
                                                            property real uItemWidth: rtlSubSylItem.wordEval ? rtlSubSylItem.wordEval.itemWidth : Math.max(1.0, rtlSubSylText.implicitWidth + root.bgPadX * 2)
                                                            property real uFadeWidth: rtlSubSylItem.wordEval ? rtlSubSylItem.wordEval.fadeWidth : (0.88 * root.fontSizePx * 0.6)
                                                            property real uDimAlpha: rtlSubSylItem.wordEval ? rtlSubSylItem.wordEval.dimAlpha : 0.35
                                                            property real uRtl: (rtlSubSylItem.wordEval && rtlSubSylItem.wordEval.rtl) ? 1.0 : 0.0
                                                            property real uState: rtlSubSylItem.maskState
                                                            fragmentShader: "qrc:/amuseic_lyrics/shaders/syllable_mask.frag.qsb"
                                                        }
                                                        Text {
                                                            id: rtlSubSylText
                                                            x: root.bgPadX
                                                            y: root.bgPadY
                                                            height: root.trSubrowLineHeightPx
                                                            verticalAlignment: Text.AlignVCenter
                                                            text: (rtlSubSylItem.index === rtlSubSylRepeater.count - 1 && rtlSubWordRow.trailingSpaceWidth > 0)
                                                                ? (rtlSubSylItem.syl.text || "").replace(/\s+$/, "")
                                                                : (rtlSubSylItem.syl.text || "")
                                                            color: root.lyricColor
                                                            font.family: root.fontFamily
                                                            font.pixelSize: Math.round(root.fontSizePx * 0.6)
                                                            font.weight: Font.Bold
                                                            font.features: lineRoot.standaloneTranslitIsRtl ? ({}) : ({ "liga": 0 })
                                                            opacity: rtlSubSylItem.useMaskLayer ? 1.0 : (rtlSubSylItem.maskState === 0 ? 0.35 : 1.0)
                                                            Behavior on opacity {
                                                                enabled: !rtlSubSylItem.useMaskLayer && rtlSubSylItem._wasBright && !lineRoot.isNoFade
                                                                NumberAnimation {
                                                                    duration: 500
                                                                    easing.type: Easing.BezierSpline
                                                                    easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }

                                            Item {
                                                visible: rtlSubWordRow.trailingSpaceWidth > 0
                                                width: rtlSubWordRow.trailingSpaceWidth
                                                height: 1
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        }

                        Flow {
                            id: translitFlow
                            visible: !lineRoot.useRtlSubrows && root.showTranslit && !root.replaceWithRomanization && lineRoot.standaloneTranslitGroups.length > 0
                            width: parent.width
                            topPadding: Math.round(root.fontSizePx * 0.2)
                            opacity: 0.8
                            transform: Translate { y: lineRoot.bgSiblingTranslateY }
                            layoutDirection: lineRoot.standaloneTranslitIsRtl ? Qt.RightToLeft : Qt.LeftToRight
                            spacing: 0

                            Repeater {
                                id: translitRepeater
                                model: lineRoot.standaloneTranslitGroups

                                Row {
                                    id: trWordRow
                                    required property var modelData
                                    required property int index

                                    property real rowShiftX: 0
                                    readonly property real trailingSpaceWidth: modelData.hasTrailingSpace ? root.trSpaceWidth : 0
                                    spacing: 0
                                    transform: Translate { x: trWordRow.rowShiftX }

                                    function collectSyllableBoxes(lineIdx, trackId, rowIdx, wordBaseX, containerW) {
                                        var out = [];
                                        for (var k = 0; k < trSylRepeater.count; ++k) {
                                            var si = trSylRepeater.itemAt(k);
                                            if (!si) continue;
                                            var isLast = (k === trSylRepeater.count - 1);
                                            out.push({
                                                lineIndex: lineIdx,
                                                wordIndex: si.origIdx,
                                                rowIndex: rowIdx,
                                                rowX: wordBaseX + si.x,
                                                width: si.width,
                                                padding: root.bgPadX,
                                                gapAfter: (isLast && trWordRow.modelData.hasTrailingSpace) ? root.trSpaceWidth : 0.0,
                                                rowContainerWidth: containerW,
                                                track: trackId
                                            });
                                        }
                                        return out;
                                    }

                                    Repeater {
                                        id: trSylRepeater
                                        model: trWordRow.modelData.items

                                        Item {
                                            id: trSylItem
                                            required property var modelData
                                            required property int index

                                            readonly property var syl: modelData.syl
                                            readonly property int origIdx: modelData.origIdx
                                            readonly property var wordEval: lineRoot.findWordEval(2, origIdx)
                                            readonly property int maskState: {
                                                if (wordEval) return wordEval.state;
                                                if (!lineRoot.isActive) return 0;
                                                return root.assembledData.isWordByWord ? 0 : 2;
                                            }
                                            readonly property bool useMaskLayer: (lineRoot.isActive || lineRoot.isCatchingUp) && root.assembledData.isWordByWord && !root.isPlainTextMode
                                            property bool _wasBright: false
                                            onMaskStateChanged: {
                                                if (useMaskLayer && maskState >= 1) _wasBright = true;
                                                else if (lineRoot.isActive && maskState === 0) _wasBright = false;
                                            }
                                            onUseMaskLayerChanged: { if (useMaskLayer) _wasBright = (maskState >= 1); }

                                            width: trSylText.implicitWidth
                                            height: root.trLineHeightPx

                                            Item {
                                                x: -root.bgPadX
                                                y: -root.bgPadY
                                                width: trSylText.implicitWidth + root.bgPadX * 2
                                                height: root.trLineHeightPx + root.bgPadY * 2
                                                layer.enabled: lineRoot.inViewport && trSylItem.useMaskLayer
                                                layer.smooth: true
                                                layer.textureSize: Qt.size(Math.max(1, Math.ceil(width * root.dpr)), Math.max(1, Math.ceil(height * root.dpr)))
                                                layer.effect: ShaderEffect {
                                                    property real uMaskPosX: trSylItem.wordEval ? trSylItem.wordEval.maskPosX : 0.0
                                                    property real uItemWidth: trSylItem.wordEval ? trSylItem.wordEval.itemWidth : Math.max(1.0, trSylText.implicitWidth + root.bgPadX * 2)
                                                    property real uFadeWidth: trSylItem.wordEval ? trSylItem.wordEval.fadeWidth : (0.88 * root.fontSizePx * 0.6)
                                                    property real uDimAlpha: trSylItem.wordEval ? trSylItem.wordEval.dimAlpha : 0.35
                                                    property real uRtl: (trSylItem.wordEval && trSylItem.wordEval.rtl) ? 1.0 : 0.0
                                                    property real uState: trSylItem.maskState
                                                    fragmentShader: "qrc:/amuseic_lyrics/shaders/syllable_mask.frag.qsb"
                                                }
                                                Text {
                                                    id: trSylText
                                                    x: root.bgPadX
                                                    y: root.bgPadY
                                                    height: root.trLineHeightPx
                                                    verticalAlignment: Text.AlignVCenter
                                                    text: (trSylItem.index === trSylRepeater.count - 1 && trWordRow.trailingSpaceWidth > 0)
                                                        ? (trSylItem.syl.text || "").replace(/\s+$/, "")
                                                        : (trSylItem.syl.text || "")
                                                    color: root.lyricColor
                                                    font.family: root.fontFamily
                                                    font.pixelSize: Math.round(root.fontSizePx * 0.6)
                                                    font.weight: Font.Bold
                                                    font.features: lineRoot.standaloneTranslitIsRtl ? ({}) : ({ "liga": 0 })
                                                    opacity: trSylItem.useMaskLayer ? 1.0 : (trSylItem.maskState === 0 ? 0.35 : 1.0)
                                                    Behavior on opacity {
                                                        enabled: !trSylItem.useMaskLayer && trSylItem._wasBright && !lineRoot.isNoFade
                                                        NumberAnimation {
                                                            duration: 500
                                                            easing.type: Easing.BezierSpline
                                                            easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    Item {
                                        visible: trWordRow.trailingSpaceWidth > 0
                                        width: trWordRow.trailingSpaceWidth
                                        height: 1
                                    }
                                }
                            }
                        }

                        Text {
                            visible: root.showTranslit && !root.replaceWithRomanization && !lineRoot.hasInlinePerSylTranslit && lineRoot.standaloneTranslitSyls.length === 0 && !!(modelData.romanizedText && modelData.romanizedText.length > 0)
                            width: parent.width
                            topPadding: Math.round(root.fontSizePx * 0.2)
                            transform: Translate { y: lineRoot.bgSiblingTranslateY }
                            text: modelData.romanizedText || ""
                            color: root.lyricColor
                            opacity: !root.assembledData.isWordByWord ? (lineRoot.isActive ? 1.0 : 0.6) : 0.8
                            Behavior on opacity {
                                NumberAnimation {
                                    duration: !root.assembledData.isWordByWord ? (lineRoot.isActive ? 180 : 700) : 300
                                    easing.type: Easing.BezierSpline
                                    easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                }
                            }
                            font.family: root.fontFamily
                            font.pixelSize: Math.round(root.fontSizePx * 0.6)
                            font.weight: Font.Bold
                            wrapMode: Text.WordWrap
                            horizontalAlignment: lineRoot.resolveSubtextAlign(text, true)
                        }

                        Text {
                            visible: root.showTranslation && !!(modelData.translatedText && modelData.translatedText.length > 0)
                            width: parent.width
                            topPadding: Math.round(root.fontSizePx * 0.2)
                            transform: Translate { y: lineRoot.bgSiblingTranslateY }
                            text: modelData.translatedText || ""
                            color: root.lyricColor
                            opacity: 0.5
                            Behavior on opacity { NumberAnimation { duration: 300; easing.type: Easing.BezierSpline; easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0] } }
                            font.family: root.fontFamily
                            font.pixelSize: Math.round(root.fontSizePx * 0.6)
                            font.weight: Font.Bold
                            wrapMode: Text.WordWrap
                            horizontalAlignment: lineRoot.resolveSubtextAlign(text, false)
                        }

                        Text {
                            visible: root.showTranslit && lineRoot.isActive && !!(modelData.bgRomanizedText && modelData.bgRomanizedText.length > 0)
                            width: parent.width
                            topPadding: Math.round(root.fontSizePx * 0.15)
                            transform: Translate { y: lineRoot.bgSiblingTranslateY }
                            text: modelData.bgRomanizedText || ""
                            color: root.lyricColor
                            opacity: 0.72
                            font.family: root.fontFamily
                            font.pixelSize: Math.round(root.fontSizePx * 0.52)
                            font.weight: Font.Bold
                            wrapMode: Text.WordWrap
                            horizontalAlignment: lineRoot.resolveSubtextAlign(text, true)
                        }

                        Text {
                            visible: root.showTranslation && lineRoot.isActive && !!(modelData.bgTranslatedText && modelData.bgTranslatedText.length > 0)
                            width: parent.width
                            topPadding: Math.round(root.fontSizePx * 0.12)
                            transform: Translate { y: lineRoot.bgSiblingTranslateY }
                            text: modelData.bgTranslatedText || ""
                            color: root.lyricColor
                            opacity: 0.5
                            font.family: root.fontFamily
                            font.pixelSize: Math.round(root.fontSizePx * 0.52)
                            font.weight: Font.Bold
                            wrapMode: Text.WordWrap
                            horizontalAlignment: lineRoot.resolveSubtextAlign(text, false)
                        }

                        Item {
                            id: bottomBgSpacer
                            width: parent.width
                            height: (lineRoot.bgWordGroups.length > 0 && !modelData.bgOnTop && lineRoot.isActive)
                                ? Math.round(lineRoot.measuredBgHeight)
                                : 0
                        }
                    }

                    }
                    }

                    Item {
                        id: bgContainer
                        visible: !lineRoot.isGapLine && !lineRoot.isMetadataLine && lineRoot.bgWordGroups.length > 0
                        x: contentBlurWrap.x + contentCol.x
                        y: contentBlurWrap.y + contentCol.y + (modelData.bgOnTop ? 0 : Math.max(0, contentCol.height - bottomBgSpacer.height))
                        width: contentCol.width
                        height: lineRoot.measuredBgHeight
                        clip: false

                        readonly property real bgProg: lineRoot._hasBgEval ? lineRoot._bgProgress : (lineRoot.isActive ? 1.0 : 0.0)
                        opacity: lineRoot.inViewport
                            ? (lineRoot._hasBgEval ? lineRoot._bgOpacity : (lineRoot.isActive ? 1.0 : 0.0))
                            : 0.0
                        readonly property real bgSlideY: (1.0 - bgProg) * ((modelData.bgOnTop ? 1 : -1) * root.fontSizePx * 0.84)
                        readonly property real bgScale: 0.9 + 0.1 * bgProg

                        transform: [
                            Scale {
                                xScale: bgContainer.bgScale
                                yScale: bgContainer.bgScale
                                origin.x: lineRoot.originIsRight ? bgContainer.width : 0
                                origin.y: bgContainer.height * 0.5
                            },
                            Translate { y: bgContainer.bgSlideY },
                            Scale {
                                xScale: contentCol.animScale
                                yScale: contentCol.animScale
                                origin.x: lineRoot.originIsRight ? bgContainer.width : 0
                                origin.y: contentCol.height * 0.5 - (bgContainer.y - (contentBlurWrap.y + contentCol.y))
                            }
                        ]

                        readonly property int blurPad: lineRoot.animBlurSigma > 0.05 ? Math.max(8, Math.ceil(root.blurAmountEm * root.fontSizePx * 3.0) + Math.ceil(root.bgPadY)) : 0
                        readonly property bool blurActive: root.active && root.visible && lineRoot.inViewport && bgContainer.visible && bgContainer.opacity > 0.005 && lineRoot.animBlurSigma > 0.05

                        ShaderEffectSource {
                            id: bgBlurSource
                            width: 1
                            height: 1
                            visible: bgContainer.blurActive
                            opacity: 0.001
                            smooth: true
                            mipmap: false
                            sourceItem: bgBlurHost
                            live: bgContainer.blurActive
                            hideSource: bgContainer.blurActive
                            textureSize: Qt.size(Math.max(1, Math.ceil(bgBlurHost.width * root.dpr)), Math.max(1, Math.ceil(bgBlurHost.height * root.dpr)))
                        }

                        TextBlurRhi {
                            x: -bgContainer.blurPad
                            y: -bgContainer.blurPad
                            width: bgBlurHost.width
                            height: bgBlurHost.height
                            visible: bgContainer.blurActive
                            textureSource: bgBlurSource
                            sigma: lineRoot.animBlurSigma
                        }

                        Item {
                            id: bgBlurHost
                            x: -bgContainer.blurPad
                            y: -bgContainer.blurPad
                            width: bgContainer.width + bgContainer.blurPad * 2
                            height: bgContainer.height + bgContainer.blurPad * 2

                        Flow {
                            id: bgWordFlow
                            x: bgContainer.blurPad
                            width: bgContainer.width
                            y: bgContainer.blurPad + (modelData.bgOnTop ? 0 : Math.round(root.fontSizePx * 0.36))
                            layoutDirection: lineRoot.isRtlLine ? Qt.RightToLeft : Qt.LeftToRight
                            spacing: 0

                            Repeater {
                                id: bgWordRepeater
                                model: lineRoot.bgWordGroups

                                Row {
                                    id: bgGroupRow
                                    required property var modelData
                                    required property int index

                                    property real rowShiftX: 0
                                    readonly property real trailingSpaceWidth: (modelData.wg && modelData.wg.hasTrailingSpace) ? root.bgSpaceWidth : 0
                                    spacing: 0
                                    transform: Translate { x: bgGroupRow.rowShiftX }

                                    function collectSyllableBoxes(lineIdx, trackId, rowIdx, wordBaseX, containerW) {
                                        var out = [];
                                        for (var k = 0; k < bgSylRepeater.count; ++k) {
                                            var si = bgSylRepeater.itemAt(k);
                                            if (!si) continue;
                                            out.push({
                                                lineIndex: lineIdx,
                                                wordIndex: si.origIdx,
                                                rowIndex: rowIdx,
                                                rowX: wordBaseX + si.x,
                                                width: si.width,
                                                padding: root.bgPadX,
                                                gapAfter: (k === bgSylRepeater.count - 1 && bgGroupRow.modelData.wg && bgGroupRow.modelData.wg.hasTrailingSpace) ? root.bgSpaceWidth : 0.0,
                                                rowContainerWidth: containerW,
                                                track: trackId
                                            });
                                        }
                                        return out;
                                    }

                                    Repeater {
                                        id: bgSylRepeater
                                        model: bgGroupRow.modelData.items

                                        Item {
                                            id: bgSylItem
                                            required property var modelData
                                            required property int index

                                            readonly property var syl: modelData.syl
                                            readonly property int origIdx: modelData.origIdx
                                            readonly property var wordEval: lineRoot.findWordEval(1, origIdx)
                                            readonly property int maskState: {
                                                if (wordEval) return wordEval.state;
                                                if (!lineRoot.isActive) return 0;
                                                return root.assembledData.isWordByWord ? 0 : 2;
                                            }
                                            readonly property bool useMaskLayer: (lineRoot.isActive || lineRoot.isCatchingUp) && root.assembledData.isWordByWord && !root.isPlainTextMode
                                            property bool _wasBright: false
                                            onMaskStateChanged: {
                                                if (useMaskLayer && maskState >= 1) _wasBright = true;
                                                else if (lineRoot.isActive && maskState === 0) _wasBright = false;
                                            }
                                            onUseMaskLayerChanged: { if (useMaskLayer) _wasBright = (maskState >= 1); }

                                            width: bgText.implicitWidth
                                            height: root.bgLineHeightPx
                                            transform: Translate {
                                                y: bgSylItem.wordEval ? ((bgSylItem.wordEval.liftEm || 0) * root.fontSizePx * 0.6) : 0
                                            }

                                            Item {
                                                x: -root.bgPadX
                                                y: -root.bgPadY
                                                width: bgText.implicitWidth + root.bgPadX * 2
                                                height: root.bgLineHeightPx + root.bgPadY * 2
                                                layer.enabled: lineRoot.inViewport && bgSylItem.useMaskLayer
                                                layer.smooth: true
                                                layer.textureSize: Qt.size(Math.max(1, Math.ceil(width * root.dpr)), Math.max(1, Math.ceil(height * root.dpr)))
                                                layer.effect: ShaderEffect {
                                                    property real uMaskPosX: bgSylItem.wordEval ? bgSylItem.wordEval.maskPosX : 0.0
                                                    property real uItemWidth: bgSylItem.wordEval ? bgSylItem.wordEval.itemWidth : Math.max(1.0, bgText.implicitWidth + root.bgPadX * 2)
                                                    property real uFadeWidth: bgSylItem.wordEval ? bgSylItem.wordEval.fadeWidth : (0.88 * root.fontSizePx * 0.6)
                                                    property real uDimAlpha: bgSylItem.wordEval ? bgSylItem.wordEval.dimAlpha : 0.35
                                                    property real uRtl: (bgSylItem.wordEval && bgSylItem.wordEval.rtl) ? 1.0 : 0.0
                                                    property real uState: bgSylItem.maskState
                                                    fragmentShader: "qrc:/amuseic_lyrics/shaders/syllable_mask.frag.qsb"
                                                }
                                                Text {
                                                    id: bgText
                                                    x: root.bgPadX
                                                    y: root.bgPadY
                                                    height: root.bgLineHeightPx
                                                    verticalAlignment: Text.AlignVCenter
                                                    text: (bgSylItem.syl.text || "").replace(/\s+$/, "")
                                                    color: root.lyricColor
                                                    font.family: root.fontFamily
                                                    font.pixelSize: Math.round(root.fontSizePx * 0.6)
                                                    font.weight: Font.Bold
                                                    font.features: lineRoot.isRtlLine ? ({}) : ({ "liga": 0 })
                                                    opacity: bgSylItem.useMaskLayer ? 1.0 : (bgSylItem.maskState === 0 ? 0.35 : 1.0)
                                                    Behavior on opacity {
                                                        enabled: !bgSylItem.useMaskLayer && bgSylItem._wasBright && !lineRoot.isNoFade
                                                        NumberAnimation {
                                                            duration: 500
                                                            easing.type: Easing.BezierSpline
                                                            easing.bezierCurve: [0.25, 0.1, 0.25, 1.0, 1.0, 1.0]
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    Item {
                                        visible: bgGroupRow.trailingSpaceWidth > 0
                                        width: bgGroupRow.trailingSpaceWidth
                                        height: 1
                                    }
                                }
                            }
                        }
                        }
                    }

                }
            }


        }

        Repeater {
            id: gapOverlayRepeater
            model: root.isPlainTextMode ? [] : (root.assembledData.lines || [])

            Item {
                id: gapOverlayItem
                required property var modelData
                required property int index

                readonly property bool isGapLine: !!modelData.isGap
                property var evalState: null
                Component.onCompleted: {
                    if (isGapLine) {
                        const initial = root.lineEvalAt(index);
                        if (initial) evalState = initial;
                    }
                }
                readonly property bool isActive: evalState ? !!evalState.isActive : false
                readonly property bool isGapOpen: evalState ? !!evalState.isGapOpen : false
                readonly property var lineItem: (isGapLine && index >= 0 && index < lineRepeater.count) ? lineRepeater.itemAt(index) : null
                readonly property bool isRightAligned: modelData.singerSide === "singer-right"
                readonly property bool isRtlLine: !!modelData.isRtl
                readonly property bool isMixedDual: !!root.assembledData.isMixedDirection && !!root.assembledData.isDualSide
                readonly property bool originIsRight: (isRightAligned && !isRtlLine)
                    || (isRtlLine && !isRightAligned && !isMixedDual)
                    || (isMixedDual && isRtlLine && isRightAligned)
                readonly property real dualPadLeft: lineItem ? lineItem.dualPadLeft : 0
                readonly property real dualPadRight: lineItem ? lineItem.dualPadRight : 0

                visible: isGapLine && (isActive
                    || (evalState && evalState.gapEndedScale !== undefined && evalState.gapEndedScale > 0.001))
                x: 0
                y: linesColumn.y + (lineItem ? (isGapOpen ? lineItem.y : lineItem._lastGapY) : 0)
                width: linesColumn.width
                height: Math.round(root.fontSizePx * 1.8)
                opacity: evalState && evalState.gapOpacity !== undefined ? evalState.gapOpacity : 0.0
                z: 2
                transform: Translate {
                    y: gapOverlayItem.visible && gapOverlayItem.evalState ? (gapOverlayItem.evalState.scrollTranslateY || 0) : 0
                }

                Row {
                    id: gapDotsRow
                    y: Math.round(root.fontSizePx * 0.4) + Math.round((gapOverlayItem.height - height) * 0.25)
                    anchors.left: gapOverlayItem.originIsRight ? undefined : parent.left
                    anchors.right: gapOverlayItem.originIsRight ? parent.right : undefined
                    anchors.leftMargin: Math.round(root.fontSizePx * 0.5) + gapOverlayItem.dualPadLeft
                    anchors.rightMargin: Math.round(root.fontSizePx * 0.5) + gapOverlayItem.dualPadRight
                    spacing: Math.round(root.fontSizePx * 0.2)
                    transformOrigin: Item.Center
                    scale: gapOverlayItem.isActive
                        ? (gapOverlayItem.evalState ? (gapOverlayItem.evalState.gapLoopScale || 1.0) : 1.0)
                        : (gapOverlayItem.evalState ? (gapOverlayItem.evalState.gapEndedScale !== undefined ? gapOverlayItem.evalState.gapEndedScale : 0.0) : 0.0)

                    Repeater {
                        model: 3
                        Item {
                            required property int index
                            readonly property real dotAlpha: (gapOverlayItem.evalState && gapOverlayItem.evalState.gapDotAlphas && index < gapOverlayItem.evalState.gapDotAlphas.length)
                                ? gapOverlayItem.evalState.gapDotAlphas[index] : 0.35
                            readonly property real dotScale: (gapOverlayItem.evalState && gapOverlayItem.evalState.gapDotScales && index < gapOverlayItem.evalState.gapDotScales.length)
                                ? gapOverlayItem.evalState.gapDotScales[index] : 1.0
                            width: Math.round(root.fontSizePx * 0.4)
                            height: width
                            scale: dotScale

                            Rectangle {
                                anchors.fill: parent
                                radius: width * 0.5
                                color: root.lyricColor
                                opacity: 0x55 / 255
                            }
                            Rectangle {
                                anchors.fill: parent
                                radius: width * 0.5
                                color: root.lyricColor
                                opacity: Math.max(0.0, Math.min(1.0, (parent.dotAlpha - 0.35) / 0.65))
                            }
                        }
                    }
                }
            }
        }
    }

    Item {
        id: emptyStateLayer
        anchors.fill: parent
        readonly property bool isLoading: !!(root.lyricsBridge && root.lyricsBridge.loading)
        visible: isLoading || (root.isPlainTextMode ? root.plainTextFull.length === 0 : lineRepeater.count === 0)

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
                        color: root.lyricColor
                        readonly property int dist: (appleSpinner.activeSpoke - parent.index + 12) % 12
                        opacity: Math.max(0.18, 1.0 - dist * 0.085)
                    }
                }
            }
        }

        Text {
            id: notFoundText
            anchors.centerIn: parent
            visible: !emptyStateLayer.isLoading
            width: Math.min(parent.width - 48, 360)
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            text: (root.lyricsBridge && root.lyricsBridge.error_message && root.lyricsBridge.error_message.length > 0)
                ? root.lyricsBridge.error_message
                : root.lyricsNotAvailableLabel
            font.family: root.fontFamily
            font.pixelSize: 20
            font.weight: Font.DemiBold
            color: root.lyricColor
            property real _fadeY: 0
            opacity: 0.55
            transform: Translate { y: notFoundText._fadeY }

            onVisibleChanged: {
                if (visible) {
                    notFoundFadeIn.restart();
                }
            }

            ParallelAnimation {
                id: notFoundFadeIn
                NumberAnimation {
                    target: notFoundText
                    property: "opacity"
                    from: 0.0
                    to: 0.55
                    duration: 450
                    easing.type: Easing.OutQuad
                }
                NumberAnimation {
                    target: notFoundText
                    property: "_fadeY"
                    from: 12
                    to: 0
                    duration: 450
                    easing.type: Easing.OutQuad
                }
            }
        }
    }

    Rectangle {
        id: lyricsToast
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: Math.round(root.fontSizePx * 5)
        visible: opacity > 0.01
        opacity: root._toastVisible ? 1.0 : 0.0
        width: toastLabel.implicitWidth + 28
        height: toastLabel.implicitHeight + 14
        radius: 6
        color: "#eb1e1e1e"
        border.width: 1
        border.color: "#1affffff"
        z: 30
        property real _slideY: root._toastVisible ? 0 : 6
        transform: Translate { y: lyricsToast._slideY }

        Behavior on opacity {
            NumberAnimation {
                duration: root._toastVisible ? 200 : 250
                easing.type: root._toastVisible ? Easing.OutQuad : Easing.InOutQuad
            }
        }
        Behavior on _slideY {
            NumberAnimation {
                duration: root._toastVisible ? 200 : 250
                easing.type: root._toastVisible ? Easing.OutQuad : Easing.InOutQuad
            }
        }

        Text {
            id: toastLabel
            anchors.centerIn: parent
            text: root._toastText
            color: "#e6ffffff"
            font.family: root.fontFamily
            font.pixelSize: 12
            font.weight: Font.Medium
        }
    }
}
