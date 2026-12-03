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
    property real baseFontSize: fullscreenMode ? 40 : 28
    property string writtenByLabel: "Written by:"
    property string providedByLabel: "Lyrics provided by:"
    property string syncedByLabel: "Submitted by "
    property string lyricsNotAvailableLabel: "Lyrics Not Available"
    property string timingResetToastText: "Lyrics timing reset (0 ms)"
    property string timingOffsetToastTemplate: "Lyrics offset: @@offset@@ ms"

    property color defaultLyricColor: "#ffffff"
    readonly property color lyricColor: fullscreenMode ? "#ffffff" : defaultLyricColor
    property bool blurInactiveEnabled: true
    property bool relaxScroll: false
    property bool replaceWithRomanization: false
    property bool lineScaleEnabled: false
    property bool fadeCompletedEnabled: false
    property bool accelerateFillEnabled: true
    property bool reducedMotion: false

    property real currentTimeMs: playerBridge ? playerBridge.position_ms : 0
    property real durationMs: playerBridge ? playerBridge.duration_ms : 0
    property bool isPlaying: playerBridge ? playerBridge.is_playing : false
    property real playbackRate: 1.0
    property string fontFamily: Qt.application.font.family

    readonly property real dpr: (Window.window && Window.window.devicePixelRatio > 0)
        ? Window.window.devicePixelRatio : Screen.devicePixelRatio
    readonly property real fontSizePx: baseFontSize
    readonly property real lineHeightRatio: 1.207
    readonly property real widthCoefficient: 0.85
    readonly property real lineSpacingPx: Math.max(25.0, fontSizePx * 0.735)
    readonly property real bgFontSizePx: fontSizePx * 0.5417
    readonly property real bgTopSpacingPx: Math.max(15.0, fontSizePx * 0.44)
    readonly property real interludeFontSizePx: Math.max(24.0, fontSizePx * 1.124)
    readonly property real interludeActiveHeightPx: interludeFontSizePx * 2.007
    readonly property real anchorRatio: fullscreenMode ? 0.3815 : 0.30

    readonly property bool showTranslation: lyricsBridge ? !!lyricsBridge.show_translation : false
    readonly property bool showTranslit: lyricsBridge ? !!lyricsBridge.show_transliteration : false
    readonly property bool isPlainTextMode: !!(lyricsBridge && lyricsBridge.has_lyrics && !lyricsBridge.is_synced)
    readonly property real userOffsetMs: bridge.user_offset_ms
    property bool userScrolling: bridge.is_scrolling

    property string _toastText: ""
    property bool _toastVisible: false
    property real _anchorPosMs: 0
    property real _anchorWallMs: 0
    property bool _hasMeasuredOnce: false
    property int _cancelledClickIndex: -1
    property int _holdIndex: -1
    property real _holdStartX: 0
    property real _holdStartY: 0
    property int _hoveredLineIndex: -1
    property real _annotationTrackUntil: 0

    property var assembledData: ({ hasWordTiming: false, lines: [], interludes: [] })
    property var frameState: ({
        isPlaying: false,
        isScrolling: false,
        isEmpty: true,
        activeIndex: -1,
        anchorIndex: -1,
        interludeIndex: -1,
        hasActiveMotion: false,
        lines: [],
        interludes: []
    })

    signal seekRequested(real timeMs)
    signal seekToMs(int targetMs)
    onSeekRequested: (t) => seekToMs(Math.round(t))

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
        if (root.active && root.visible && root.assembledData.lines.length > 0) {
            const now = Date.now();
            bridge.tick_playback(
                root._effectivePositionMs(now) / 1000.0,
                root.durationMs / 1000.0,
                root.isPlaying,
                now
            );
        }
    }

    function forceScrollToActive() {
        scrollReturnTimer.stop();
        bridge.end_manual_scroll();
        if (root.active && root.assembledData.lines.length > 0) {
            const now = Date.now();
            bridge.tick_playback(
                root._effectivePositionMs(now) / 1000.0,
                root.durationMs / 1000.0,
                root.isPlaying,
                now
            );
        }
    }

    function _effectivePositionMs(nowMs) {
        if (!root.isPlaying) return root._anchorPosMs;
        const dt = Math.max(0, Math.min(2000, nowMs - root._anchorWallMs));
        return root._anchorPosMs + dt * root.playbackRate;
    }

    readonly property string plainTextFull: {
        if (!isPlainTextMode) return "";
        const raw = lyricsBridge ? (lyricsBridge.lines_json || "[]") : "[]";
        try {
            const arr = JSON.parse(raw);
            if (!Array.isArray(arr) || arr.length === 0) return "";
            let out = "";
            for (let i = 0; i < arr.length; i++) {
                const t = arr[i].content || "";
                out += t.trim() ? (t + "\n") : "\n";
            }
            return out;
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

    readonly property string _payloadJson: {
        const raw = lyricsBridge ? (lyricsBridge.lines_json || "[]") : "[]";
        if (isPlainTextMode) return "";
        try {
            const arr = JSON.parse(raw);
            if (!Array.isArray(arr) || arr.length === 0) return "";
            const outLines = [];
            for (let i = 0; i < arr.length; i++) {
                const l = arr[i];
                const beginSec = (l.begin_ms || 0) / 1000.0;
                const endSec = (l.end_ms || l.begin_ms || 0) / 1000.0;
                const words = [];
                if (Array.isArray(l.words)) {
                    for (let j = 0; j < l.words.length; j++) {
                        const w = l.words[j];
                        const wb = (w.begin_ms || l.begin_ms || 0) / 1000.0;
                        const we = (w.end_ms || w.begin_ms || l.begin_ms || 0) / 1000.0;
                        words.push({
                            time: wb,
                            end: we,
                            text: (w.content || "") + (w.has_trailing_whitespace ? " " : "")
                        });
                    }
                }
                const bgWords = [];
                let bgText = null;
                let bgBefore = false;
                if (l.bg) {
                    if (l.bg.content && l.bg.content.length > 0) {
                        bgText = l.bg.content;
                    }
                    if (Array.isArray(l.bg.words) && l.bg.words.length > 0) {
                        for (let j = 0; j < l.bg.words.length; j++) {
                            const bw = l.bg.words[j];
                            const bwb = (bw.begin_ms || l.bg.begin_ms || l.begin_ms || 0) / 1000.0;
                            const bwe = (bw.end_ms || bw.begin_ms || l.bg.begin_ms || l.begin_ms || 0) / 1000.0;
                            bgWords.push({
                                time: bwb,
                                end: bwe,
                                text: (bw.content || "") + (bw.has_trailing_whitespace ? " " : "")
                            });
                        }
                    }
                    const firstMain = words.length > 0 ? words[0].time : beginSec;
                    const firstBg = bgWords.length > 0 ? bgWords[0].time : ((l.bg.begin_ms || l.begin_ms || 0) / 1000.0);
                    if (firstBg < firstMain - 0.001) {
                        bgBefore = true;
                    }
                }
                const trWords = [];
                if (Array.isArray(l.transliteration) && l.transliteration.length > 0) {
                    for (let j = 0; j < l.transliteration.length; j++) {
                        const tw = l.transliteration[j];
                        const twb = (tw.begin_ms || l.begin_ms || 0) / 1000.0;
                        const twe = (tw.end_ms || tw.begin_ms || l.begin_ms || 0) / 1000.0;
                        trWords.push({
                            time: twb,
                            end: twe,
                            text: (tw.content || "") + (tw.has_trailing_whitespace ? " " : "")
                        });
                    }
                }
                let pronText = (l.transliteration_text && l.transliteration_text.trim().length > 0)
                    ? l.transliteration_text.trim()
                    : (trWords.length > 0 ? trWords.map(w => w.text).join("").trim() : null);

                const swapRom = root.replaceWithRomanization && root.showTranslit && (pronText && pronText.length > 0);
                const primaryText = swapRom ? pronText : (l.content || "");
                const primaryWords = swapRom ? (trWords.length > 0 ? trWords : []) : words;
                const secondaryPron = swapRom ? (l.content || null) : pronText;
                const secondaryPronWords = swapRom ? [] : trWords;
                const bgTrans = (l.bg && l.bg.translation) ? l.bg.translation : null;
                const bgPron = (l.bg && l.bg.transliteration_text) ? l.bg.transliteration_text : null;

                outLines.push({
                    time: beginSec,
                    end: endSec > beginSec ? endSec : null,
                    text: primaryText,
                    words: primaryWords,
                    voice: (l.agent && l.agent.length > 0) ? l.agent : null,
                    oppositeAligned: (typeof l.align_right === "boolean") ? l.align_right : null,
                    isBackground: false,
                    backgroundText: bgText,
                    backgroundWords: bgWords,
                    backgroundBefore: bgBefore,
                    translation: l.translation ? l.translation : null,
                    pronunciation: secondaryPron,
                    pronunciationWords: secondaryPronWords,
                    wordPronunciations: [],
                    bgTranslation: bgTrans,
                    bgPronunciation: bgPron
                });
            }
            const writers = root.songwritersList;
            const providers = root.lyricsSource ? [root.lyricsSource] : [];
            const syncers = root.lyricsCurator ? [root.lyricsCurator] : [];
            const credits = (writers.length > 0 || providers.length > 0 || syncers.length > 0) ? {
                writers: writers,
                providers: providers,
                providerUrl: root.lyricsSourceUrl || "",
                syncers: syncers,
                syncerUrl: root.lyricsCuratorUrl || "",
                writtenByLabel: root.writtenByLabel,
                providedByLabel: root.providedByLabel,
                syncedByLabel: root.syncedByLabel
            } : null;

            return JSON.stringify({
                lines: outLines,
                credits: credits
            });
        } catch (e) {
            return "";
        }
    }

    YourLyricsRendererBridge {
        id: bridge

        onAssembled_jsonChanged: {
            try {
                root.assembledData = JSON.parse(bridge.assembled_json);
            } catch (e) {
                root.assembledData = { hasWordTiming: false, lines: [], interludes: [] };
            }
            root._hasMeasuredOnce = false;
            remeasureTimer.restart();
        }

        onFrame_jsonChanged: {
            try {
                root.frameState = JSON.parse(bridge.frame_json);
            } catch (e) {}
        }
    }

    function _loadCurrentLyrics() {
        const now = Date.now();
        root._anchorPosMs = root.currentTimeMs;
        root._anchorWallMs = now;
        if (root._payloadJson.length > 0) {
            bridge.load_lyrics_json(root._payloadJson);
            bridge.tick_playback(
                root._effectivePositionMs(now) / 1000.0,
                root.durationMs / 1000.0,
                root.isPlaying,
                now
            );
        } else {
            root.assembledData = { hasWordTiming: false, lines: [], interludes: [] };
            root.frameState = {
                isPlaying: false, isScrolling: false, isEmpty: true,
                activeIndex: -1, anchorIndex: -1, interludeIndex: -1,
                hasActiveMotion: false, lines: [], interludes: []
            };
        }
    }

    Component.onCompleted: {
        bridge.set_reduce_motion(root.reducedMotion);
        bridge.set_line_scale(root.lineScaleEnabled, Date.now());
        bridge.set_fade_completed(root.fadeCompletedEnabled);
        bridge.set_accelerate_fill(root.accelerateFillEnabled);
        root._loadCurrentLyrics();
    }

    on_PayloadJsonChanged: root._loadCurrentLyrics()

    onVisibleChanged: {
        if (visible) {
            remeasureTimer.restart();
        }
    }

    onActiveChanged: {
        if (active) {
            root._anchorPosMs = root.currentTimeMs;
            root._anchorWallMs = Date.now();
            remeasureTimer.restart();
        }
    }

    onCurrentTimeMsChanged: {
        const now = Date.now();
        const predicted = root._effectivePositionMs(now);
        const drift = Math.abs(root.currentTimeMs - predicted);
        if (!root.isPlaying || root._anchorWallMs === 0 || drift > 120) {
            root._anchorPosMs = root.currentTimeMs;
            root._anchorWallMs = now;
        } else if (drift > 15) {
            root._anchorPosMs = predicted + (root.currentTimeMs - predicted) * 0.15;
            root._anchorWallMs = now;
        }
        if (!root.isPlaying && root.active && root.visible && root.assembledData.lines.length > 0) {
            bridge.tick_playback(
                root._anchorPosMs / 1000.0,
                root.durationMs / 1000.0,
                false,
                now
            );
        }
    }

    onIsPlayingChanged: {
        const now = Date.now();
        if (!isPlaying) {
            const dt = root._anchorWallMs > 0 ? Math.max(0, Math.min(2000, now - root._anchorWallMs)) : 0;
            root._anchorPosMs = root._anchorPosMs + dt * root.playbackRate;
            root._anchorWallMs = now;
        } else {
            root._anchorPosMs = root.currentTimeMs;
            root._anchorWallMs = now;
        }
        if (root.active && root.visible && root.assembledData.lines.length > 0) {
            bridge.tick_playback(
                root._effectivePositionMs(now) / 1000.0,
                root.durationMs / 1000.0,
                root.isPlaying,
                now
            );
        }
    }

    function _invalidateAndRemeasure() {
        root._hasMeasuredOnce = false;
        bridge.invalidate_layout();
        remeasureTimer.restart();
    }

    onWidthChanged: root._invalidateAndRemeasure()
    onHeightChanged: root._invalidateAndRemeasure()
    onFontSizePxChanged: root._invalidateAndRemeasure()
    function _startAnnotationLayoutTracking() {
        root._annotationTrackUntil = Date.now() + 750;
        annotationTrackTimer.start();
        remeasureTimer.restart();
    }

    onShowTranslationChanged: root._startAnnotationLayoutTracking()
    onShowTranslitChanged: root._startAnnotationLayoutTracking()
    onReplaceWithRomanizationChanged: root._startAnnotationLayoutTracking()
    onReducedMotionChanged: bridge.set_reduce_motion(reducedMotion)
    onLineScaleEnabledChanged: bridge.set_line_scale(lineScaleEnabled, Date.now())
    onFadeCompletedEnabledChanged: bridge.set_fade_completed(fadeCompletedEnabled)
    onAccelerateFillEnabledChanged: bridge.set_accelerate_fill(accelerateFillEnabled)

    readonly property bool windowActive: Window.window !== null && Window.window.visible && Window.window.visibility !== Window.Minimized

    FrameAnimation {
        id: frameAnim
        running: root.active && root.visible && root.windowActive && !root.isPlainTextMode
            && root.assembledData.lines.length > 0
            && (root.isPlaying || bridge.has_active_motion)
        onTriggered: {
            const now = Date.now();
            bridge.tick_playback(
                root._effectivePositionMs(now) / 1000.0,
                root.durationMs / 1000.0,
                root.isPlaying,
                now
            );
        }
    }

    Timer {
        id: scrollReturnTimer
        interval: 3000
        repeat: false
        onTriggered: bridge.end_manual_scroll()
    }

    Timer {
        id: holdTimer
        interval: 420
        repeat: false
        onTriggered: {
            if (root._holdIndex >= 0) {
                root._cancelledClickIndex = root._holdIndex;
                root._holdIndex = -1;
                bridge.release_line_press(true, false);
            }
        }
    }

    Timer {
        id: toastHideTimer
        interval: 1600
        repeat: false
        onTriggered: root._toastVisible = false
    }

    Timer {
        id: remeasureTimer
        interval: 16
        repeat: false
        onTriggered: root.measureAndSyncLayout(root._hasMeasuredOnce)
    }

    Timer {
        id: annotationTrackTimer
        interval: 16
        repeat: true
        onTriggered: {
            if (!root.active || !root.visible) {
                stop();
                return;
            }
            root.measureAndSyncLayout(true);
            if (Date.now() >= root._annotationTrackUntil) {
                stop();
            }
        }
    }

    // Custom row-wrapping layout that honors both LTR/RTL reading order and
    // left/right horizontal alignment (Qt Quick's built-in Flow cannot right-align
    // wrapped rows for duet lines).
    function layoutFlowItems(container, items, maxWidth, isRightAligned, isRtl, itemGapX, rowGapY) {
        if (!container || !items || items.length === 0 || maxWidth <= 0) {
            if (container) container.implicitHeight = 0;
            return 0;
        }
        const gapX = itemGapX || 0.0;
        const gapY = rowGapY || 0.0;
        const rows = [];
        let curRow = [];
        let curW = 0.0;
        let curH = 0.0;
        for (let i = 0; i < items.length; i++) {
            const it = items[i];
            if (!it) continue;
            const w = Math.max(0.0, it.width > 0 ? it.width : it.implicitWidth);
            const h = Math.max(1.0, it.height > 0 ? it.height : it.implicitHeight);
            const prevGap = curRow.length > 0
                ? ((typeof curRow[curRow.length - 1].item.afterGapX === "number")
                    ? curRow[curRow.length - 1].item.afterGapX : gapX)
                : 0.0;
            if (curRow.length > 0 && (curW + prevGap + w) > maxWidth + 0.5) {
                rows.push({ items: curRow, width: curW, height: curH });
                curRow = [];
                curW = 0.0;
                curH = 0.0;
            }
            const effGap = curRow.length > 0
                ? ((typeof curRow[curRow.length - 1].item.afterGapX === "number")
                    ? curRow[curRow.length - 1].item.afterGapX : gapX)
                : 0.0;
            curRow.push({ item: it, width: w, height: h });
            curW += effGap + w;
            curH = Math.max(curH, h);
        }
        if (curRow.length > 0) {
            rows.push({ items: curRow, width: curW, height: curH });
        }

        let y = 0.0;
        for (let r = 0; r < rows.length; r++) {
            const row = rows[r];
            const rowW = Math.min(maxWidth, row.width);
            if (!isRtl) {
                let x = isRightAligned ? Math.max(0.0, maxWidth - rowW) : 0.0;
                for (let k = 0; k < row.items.length; k++) {
                    const entry = row.items[k];
                    entry.item.x = x;
                    entry.item.y = y;
                    const itemGap = (typeof entry.item.afterGapX === "number") ? entry.item.afterGapX : gapX;
                    x += entry.width + itemGap;
                }
            } else {
                let rightEdge = isRightAligned ? maxWidth : rowW;
                for (let k = 0; k < row.items.length; k++) {
                    const entry = row.items[k];
                    rightEdge -= entry.width;
                    entry.item.x = rightEdge;
                    entry.item.y = y;
                    const itemGap = (typeof entry.item.afterGapX === "number") ? entry.item.afterGapX : gapX;
                    rightEdge -= itemGap;
                }
            }
            y += row.height + gapY;
        }
        container.implicitHeight = y;
        return y;
    }

    // Interleaved RTL + transliteration subrow layout (mirrors YouLyPlus rtlSubrow containers):
    // wraps main RTL chunks into visual rows, then places each row's linked transliteration words
    // in a right/left-aligned subrow immediately beneath that visual row.
    function layoutInterleavedRtlFlow(container, chunks, pronItems, maxWidth, isRightAligned, mainIsRtl, pronIsRtl, subTopGap, subBottomGap) {
        if (!container || !chunks || chunks.length === 0 || maxWidth <= 0) {
            if (container) container.implicitHeight = 0;
            return 0;
        }
        const mainRows = [];
        let curRow = [];
        let curW = 0.0;
        let curH = 0.0;
        let rowStartIdx = 0;
        for (let i = 0; i < chunks.length; i++) {
            const it = chunks[i];
            if (!it) continue;
            const w = Math.max(0.0, it.width > 0 ? it.width : it.implicitWidth);
            const h = Math.max(1.0, it.height > 0 ? it.height : it.implicitHeight);
            if (curRow.length > 0 && (curW + w) > maxWidth + 0.5) {
                mainRows.push({ startIdx: rowStartIdx, endIdx: i, items: curRow, width: curW, height: curH });
                curRow = [];
                curW = 0.0;
                curH = 0.0;
                rowStartIdx = i;
            }
            curRow.push({ item: it, width: w, height: h });
            curW += w;
            curH = Math.max(curH, h);
        }
        if (curRow.length > 0) {
            mainRows.push({ startIdx: rowStartIdx, endIdx: chunks.length, items: curRow, width: curW, height: curH });
        }

        let y = 0.0;
        for (let r = 0; r < mainRows.length; r++) {
            const row = mainRows[r];
            const rowW = Math.min(maxWidth, row.width);
            if (!mainIsRtl) {
                let x = isRightAligned ? Math.max(0.0, maxWidth - rowW) : 0.0;
                for (let k = 0; k < row.items.length; k++) {
                    const entry = row.items[k];
                    entry.item.x = x;
                    entry.item.y = y;
                    x += entry.width;
                }
            } else {
                let rightEdge = isRightAligned ? maxWidth : rowW;
                for (let k = 0; k < row.items.length; k++) {
                    const entry = row.items[k];
                    rightEdge -= entry.width;
                    entry.item.x = rightEdge;
                    entry.item.y = y;
                }
            }
            y += row.height;

            // Gather linked transliteration words belonging to this visual row
            const isLastRow = (r === mainRows.length - 1);
            const rowProns = [];
            if (pronItems && pronItems.length > 0) {
                for (let p = 0; p < pronItems.length; p++) {
                    const pi = pronItems[p];
                    if (!pi) continue;
                    const linked = (pi.modelData && typeof pi.modelData.linkedChunkIndex === "number")
                        ? pi.modelData.linkedChunkIndex : -1;
                    if ((linked >= row.startIdx && linked < row.endIdx) || (isLastRow && (linked < 0 || linked >= row.endIdx))) {
                        rowProns.push(pi);
                    }
                }
            }

            if (rowProns.length > 0) {
                y += subTopGap;
                // Wrap rowProns into one or more sub-lines if wider than maxWidth
                const subLines = [];
                let sCur = [];
                let sW = 0.0;
                let sH = 0.0;
                for (let p = 0; p < rowProns.length; p++) {
                    const pi = rowProns[p];
                    const pw = Math.max(0.0, pi.implicitWidth > 0 ? pi.implicitWidth : pi.width);
                    const ph = Math.max(1.0, pi.implicitHeight > 0 ? pi.implicitHeight : pi.height);
                    if (sCur.length > 0 && (sW + pw) > maxWidth + 0.5) {
                        subLines.push({ items: sCur, width: sW, height: sH });
                        sCur = [];
                        sW = 0.0;
                        sH = 0.0;
                    }
                    sCur.push({ item: pi, width: pw, height: ph });
                    sW += pw;
                    sH = Math.max(sH, ph);
                }
                if (sCur.length > 0) {
                    subLines.push({ items: sCur, width: sW, height: sH });
                }
                for (let s = 0; s < subLines.length; s++) {
                    const sl = subLines[s];
                    const slW = Math.min(maxWidth, sl.width);
                    if (!pronIsRtl) {
                        let sx = isRightAligned ? Math.max(0.0, maxWidth - slW) : 0.0;
                        for (let k = 0; k < sl.items.length; k++) {
                            const se = sl.items[k];
                            se.item.x = sx;
                            se.item.y = y;
                            sx += se.width;
                        }
                    } else {
                        let sRight = isRightAligned ? maxWidth : slW;
                        for (let k = 0; k < sl.items.length; k++) {
                            const se = sl.items[k];
                            sRight -= se.width;
                            se.item.x = sRight;
                            se.item.y = y;
                        }
                    }
                    y += sl.height;
                }
                if (!isLastRow) {
                    y += subBottomGap;
                }
            }
        }
        container.implicitHeight = y;
        return y;
    }

    function measureWordFlow(flowContainer, wordItems, charItemGroups, isBackground) {
        if (!flowContainer || !wordItems || wordItems.length === 0) return null;
        const widths = [];
        const prefix = [];
        const charWidths = [];
        const runs = [];
        const wordRuns = [];
        const wordFragments = [];
        const charRuns = [];
        const avgAdvances = [];
        let total = 0.0;
        let fadeWidth = 1.0;

        for (let i = 0; i < wordItems.length; i++) {
            const el = wordItems[i];
            if (!el) {
                widths.push(0.01);
                prefix.push(total);
                wordRuns.push({ runIndex: 0, offset: 0 });
                wordFragments.push([{ runIndex: 0, offset: 0, width: 0.01 }]);
                charWidths.push(null);
                charRuns.push(null);
                avgAdvances.push(0);
                continue;
            }
            const rectH = Math.max(1.0, el.height);
            const rectW = Math.max(0.01, el.width);
            const pt = el.mapToItem(flowContainer, 0, 0);
            const center = pt.y + rectH * 0.5;
            let runIndex = -1;
            for (let r = 0; r < runs.length; r++) {
                if (Math.abs(runs[r].center - center) < Math.min(runs[r].height, rectH) * 0.45) {
                    runIndex = r;
                    break;
                }
            }
            if (runIndex < 0) {
                runIndex = runs.length;
                runs.push({ center: center, height: rectH, start: total, total: 0.0 });
            }
            const run = runs[runIndex];
            const offsetInRun = run.total;
            run.total += rectW;
            fadeWidth = Math.max(fadeWidth, rectH * 0.4);

            prefix.push(total);
            widths.push(rectW);
            total += rectW;
            wordRuns.push({ runIndex: runIndex, offset: offsetInRun });
            wordFragments.push([{ runIndex: runIndex, offset: offsetInRun, width: rectW }]);

            const chars = charItemGroups ? charItemGroups[i] : null;
            if (!chars || chars.length === 0) {
                charWidths.push(null);
                charRuns.push(null);
                avgAdvances.push(0);
            } else {
                const gw = [];
                const gr = [];
                let cOff = 0.0;
                for (let c = 0; c < chars.length; c++) {
                    const cw = Math.max(0.01, chars[c].width);
                    gw.push(cw);
                    gr.push({ runIndex: runIndex, offset: offsetInRun + cOff });
                    cOff += cw;
                }
                charWidths.push(gw);
                charRuns.push(gr);
                avgAdvances.push(chars.length > 0 ? (cOff / chars.length) : 0);
            }
        }

        return {
            geo: {
                widths: widths,
                prefix: prefix,
                total: total,
                fadeWidth: fadeWidth,
                charWidths: charWidths,
                runs: runs,
                wordRuns: wordRuns,
                wordFragments: wordFragments,
                charRuns: charRuns
            },
            avgAdvances: avgAdvances
        };
    }

    function measureAndSyncLayout(preserveDelay) {
        const lineCount = root.assembledData.lines ? root.assembledData.lines.length : 0;
        if (lineCount === 0 || root.width <= 0 || root.height <= 0) return;

        const interludeMap = {};
        if (root.assembledData.interludes) {
            for (let i = 0; i < root.assembledData.interludes.length; i++) {
                interludeMap[root.assembledData.interludes[i].before] = root.assembledData.interludes[i];
            }
        }

        const measuredLines = [];
        const measuredInterludes = [];
        let cursorY = 0.0;

        for (let i = 0; i < lineCount; i++) {
            const inter = interludeMap[i];
            if (inter) {
                const interFrame = root.frameState.interludes && root.frameState.interludes[inter.index];
                const isActiveInter = interFrame ? !!interFrame.active : false;
                const ih = isActiveInter ? root.interludeActiveHeightPx : 0.0;
                measuredInterludes.push({
                    offsetTop: cursorY,
                    offsetHeight: ih
                });
                if (isActiveInter) {
                    cursorY += ih + root.lineSpacingPx;
                }
            }

            const item = lineRepeater.itemAt(i);
            if (item) {
                item.relayoutFlows();
            }
            const h = item ? Math.max(1.0, item.measuredBaseHeight) : Math.round(root.fontSizePx * root.lineHeightRatio);
            const w = item ? Math.max(1.0, item.width) : Math.round(root.width * root.widthCoefficient);
            const mainTopRel = item ? item.measuredMainTopRel : 0.0;
            const mainH = item ? Math.max(1.0, item.measuredMainHeight) : h;
            const bgInnerH = item ? item.measuredBgInnerHeight : 0.0;
            const leadGeoRes = item ? item.collectLeadFillGeo() : null;
            const bgGeoRes = item ? item.collectBgFillGeo() : null;
            const pronGeoRes = item ? item.collectPronFillGeo() : null;

            // Credit lines sit closer together (`0.3em - rowGap`)
            if (i > 0 && root.assembledData.lines[i].isCredit && root.assembledData.lines[i - 1].isCredit) {
                cursorY += (root.fontSizePx * 0.56 * 0.3) - root.lineSpacingPx;
            }

            measuredLines.push({
                offsetTop: cursorY,
                offsetHeight: h,
                offsetWidth: w,
                mainTopRel: mainTopRel,
                mainHeight: mainH,
                bgInnerHeight: bgInnerH,
                fillGeo: leadGeoRes ? leadGeoRes.geo : null,
                bgFillGeo: bgGeoRes ? bgGeoRes.geo : null,
                pronFillGeo: pronGeoRes ? pronGeoRes.geo : null,
                avgCharAdvances: leadGeoRes ? leadGeoRes.avgAdvances : []
            });

            if (item) {
                item.baseLayoutY = cursorY;
            }

            cursorY += h + root.lineSpacingPx;
        }

        for (let i = 0; i < measuredInterludes.length; i++) {
            const interItem = interludeRepeater.itemAt(i);
            if (interItem) {
                interItem.baseLayoutY = measuredInterludes[i].offsetTop;
            }
        }

        const payload = {
            viewportHeight: root.height,
            anchorRatio: root.anchorRatio,
            anchorAlignment: 0.5,
            anchorPadding: 0.0,
            rowGap: root.lineSpacingPx,
            interludeActiveHeight: root.interludeActiveHeightPx,
            lines: measuredLines,
            interludes: measuredInterludes
        };

        root._hasMeasuredOnce = true;
        bridge.set_layout_metrics_json(JSON.stringify(payload), preserveDelay);
    }

    function handleWheelEvent(event) {
        if (root.isPlainTextMode || !root.assembledData.lines || root.assembledData.lines.length === 0) {
            return;
        }
        let dy = 0;
        if (event.pixelDelta && event.pixelDelta.y !== 0) {
            dy = -event.pixelDelta.y;
        } else if (event.angleDelta && event.angleDelta.y !== 0) {
            dy = -(event.angleDelta.y / 120.0) * 48.0;
        }
        if (dy !== 0) {
            bridge.on_wheel(dy, 0);
            scrollReturnTimer.restart();
            event.accepted = true;
        }
    }

    HoverHandler {
        id: containerHover
        target: null
        onHoveredChanged: {
            if (hovered) {
                bridge.set_readability(true, false);
            } else if (root._hoveredLineIndex < 0) {
                bridge.set_readability(false, false);
                bridge.set_line_hover(-1, false);
                bridge.release_line_press(true, false);
                holdTimer.stop();
                root._holdIndex = -1;
            }
        }
    }

    WheelHandler {
        id: wheelHandler
        target: null
        acceptedDevices: PointerDevice.AllDevices
        enabled: !root.isPlainTextMode && root.assembledData.lines.length > 0
        onWheel: (event) => root.handleWheelEvent(event)
    }

    Flickable {
        id: plainTextFlick
        anchors.fill: parent
        visible: !emptyStateLayer.isLoading && root.isPlainTextMode && root.plainTextFull.length > 0
        contentWidth: width
        contentHeight: plainTextLabel.implicitHeight + 96
        clip: true
        boundsBehavior: Flickable.DragAndOvershootBounds

        Text {
            id: plainTextLabel
            x: 0
            y: 28
            width: parent.width * root.widthCoefficient
            text: root.plainTextFull
            color: root.lyricColor
            opacity: 0.85
            font.family: root.fontFamily
            font.pixelSize: Math.round(root.fontSizePx * 0.78)
            font.weight: Font.DemiBold
            lineHeight: root.lineHeightRatio
            wrapMode: Text.WordWrap
        }
    }

    Item {
        id: emptyStateLayer
        anchors.fill: parent
        readonly property bool isLoading: !!(root.lyricsBridge && root.lyricsBridge.loading)
        visible: isLoading || (root.isPlainTextMode ? root.plainTextFull.length === 0 : (!root.assembledData.lines || root.assembledData.lines.length === 0))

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

    Item {
        id: lyricsTrack
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 12
        visible: !emptyStateLayer.isLoading && !root.isPlainTextMode && root.assembledData.lines && root.assembledData.lines.length > 0
        opacity: root.frameState.isEmpty ? 0.0 : 1.0
        Behavior on opacity {
            NumberAnimation { duration: 300; easing.type: Easing.InOutQuad }
        }

        // Layer 1: Hover plates (`.lyrics-line-hover`) rendered behind text (`z: 0`) so
        // inactive opacity and blur never dim or smear the highlight pill.
        Repeater {
            id: hoverPlateRepeater
            model: root.assembledData.lines ? root.assembledData.lines.length : 0

            delegate: Item {
                id: hoverPlate
                required property int index
                readonly property var lineFrame: (root.frameState.lines && index < root.frameState.lines.length)
                    ? root.frameState.lines[index] : null
                readonly property var lineMeta: (root.assembledData.lines && index < root.assembledData.lines.length)
                    ? root.assembledData.lines[index] : null
                readonly property bool isRightOrigin: lineMeta ? (!!lineMeta.isRtl !== !!lineMeta.isDuet) : false

                readonly property real lineY: lineFrame ? lineFrame.y : 0
                width: (lineFrame && lineFrame.width > 0) ? lineFrame.width : Math.max(1, lyricsTrack.width * root.widthCoefficient)
                height: (lineFrame && lineFrame.height > 0) ? lineFrame.height : Math.round(root.fontSizePx * root.lineHeightRatio)
                readonly property bool inViewport: (lineY + height >= -240) && (lineY <= root.height + 240)
                visible: inViewport && (lineFrame ? !!lineFrame.hoverVisible : false)
                opacity: lineFrame ? lineFrame.hoverOpacity : 0.0
                x: isRightOrigin ? (lyricsTrack.width - width) : 0
                y: lineY
                z: 0

                transform: [
                    Scale {
                        origin.x: hoverPlate.isRightOrigin ? hoverPlate.width : 0
                        origin.y: hoverPlate.height * 0.5
                        xScale: lineFrame ? lineFrame.scale : 1.0
                        yScale: lineFrame ? lineFrame.scale : 1.0
                    },
                    Translate {
                        x: lineFrame ? lineFrame.pressX : 0.0
                    }
                ]

                Rectangle {
                    readonly property real padY: root.fontSizePx * 0.233333
                    readonly property real padX: root.fontSizePx * 0.266667
                    x: -padX
                    y: -padY
                    width: parent.width + padX * 2
                    height: parent.height + padY * 2
                    radius: root.fontSizePx * 0.266667
                    color: Qt.rgba(root.lyricColor.r, root.lyricColor.g, root.lyricColor.b, 0.08)
                }
            }
        }

        Repeater {
            id: interludeRepeater
            model: root.assembledData.interludes ? root.assembledData.interludes : []

            delegate: Item {
                id: interludeItem
                required property int index
                required property var modelData
                property real baseLayoutY: 0.0
                readonly property var interFrame: (root.frameState.interludes && index < root.frameState.interludes.length)
                    ? root.frameState.interludes[index] : null

                visible: interFrame ? !!interFrame.active : false
                x: 0
                y: interFrame ? interFrame.y : baseLayoutY
                width: lyricsTrack.width
                height: root.interludeActiveHeightPx
                z: 1

                Row {
                    id: dotsGroup
                    anchors.verticalCenter: parent.verticalCenter
                    anchors.left: modelData.isRight ? undefined : parent.left
                    anchors.right: modelData.isRight ? parent.right : undefined
                    spacing: root.interludeFontSizePx * 0.24
                    opacity: interFrame ? interFrame.groupOpacity : 0.0
                    scale: interFrame ? interFrame.groupScale : 0.0
                    transformOrigin: Item.Center

                    Repeater {
                        model: 3
                        delegate: Rectangle {
                            required property int index
                            readonly property real dotSize: root.interludeFontSizePx * 0.4
                            width: dotSize
                            height: dotSize
                            radius: dotSize * 0.5
                            color: root.lyricColor
                            opacity: (interFrame && interFrame.dotOpacities && index < 3)
                                ? interFrame.dotOpacities[index] : 0.0
                        }
                    }
                }
            }
        }

        Repeater {
            id: lineRepeater
            model: root.assembledData.lines ? root.assembledData.lines : []

            delegate: Item {
                id: lineItem
                required property int index
                required property var modelData
                property real baseLayoutY: 0.0

                readonly property var lineFrame: (root.frameState.lines && index < root.frameState.lines.length)
                    ? root.frameState.lines[index] : null
                readonly property bool isRtl: !!modelData.isRtl
                readonly property bool isDuet: !!modelData.isDuet
                readonly property bool isRightAligned: isRtl !== isDuet
                readonly property bool isCredit: !!modelData.isCredit
                readonly property bool isActive: lineFrame ? !!lineFrame.active : false
                readonly property bool isCompleted: lineFrame ? !!lineFrame.completed : false
                readonly property real darkAlpha: lineFrame ? lineFrame.darkAlpha : 1.0
                readonly property real blurRadius: (root.blurInactiveEnabled && lineFrame) ? lineFrame.blur : 0.0
                readonly property real effectiveOpacity: {
                    if (!lineFrame) return 0.175;
                    if (root.fadeCompletedEnabled && !root.frameState.isScrolling && lineFrame.completed && !lineFrame.active) {
                        return lineFrame.completedOpacity;
                    }
                    return lineFrame.opacity;
                }

                readonly property var activeBgSlot: modelData.backgroundBefore ? bgSlotBeforeLoader.item : bgSlotAfterLoader.item
                readonly property real measuredMainTopRel: mainTextContainer.y
                readonly property real measuredMainHeight: mainTextContainer.height
                readonly property real measuredBgInnerHeight: activeBgSlot ? activeBgSlot.measuredInnerHeight : 0.0
                readonly property real measuredBaseHeight:
                    mainTextContainer.height
                    + pronWrap.height
                    + transWrap.height
                readonly property real measuredTotalHeight:
                    (bgSlotBeforeLoader.active ? bgSlotBeforeLoader.height : 0)
                    + measuredBaseHeight
                    + (bgSlotAfterLoader.active ? bgSlotAfterLoader.height : 0)

                readonly property string effectiveFontFamily: modelData.isArabic
                    ? "SF Arabic"
                    : root.fontFamily

                readonly property real renderedY: lineFrame ? lineFrame.y : baseLayoutY
                readonly property bool inViewport: !root._hasMeasuredOnce || ((renderedY + height >= -300) && (renderedY <= root.height + 300))
                readonly property real pronDarkAlpha: (!modelData.hasWords && isActive) ? 0.38 : darkAlpha
                readonly property bool needsWordMask: inViewport && (isActive || darkAlpha < 0.995)
                readonly property bool needsPronMask: inViewport && (isActive || pronDarkAlpha < 0.995)

                visible: inViewport
                width: Math.max(1, lyricsTrack.width * root.widthCoefficient)
                height: measuredTotalHeight
                x: isRightAligned ? (lyricsTrack.width - width) : 0
                y: renderedY
                opacity: effectiveOpacity
                z: 2

                transform: [
                    Scale {
                        origin.x: lineItem.isRightAligned ? lineItem.width : 0
                        origin.y: lineItem.height * 0.5
                        xScale: lineFrame ? lineFrame.scale : 1.0
                        yScale: lineFrame ? lineFrame.scale : 1.0
                    },
                    Translate {
                        x: lineFrame ? lineFrame.pressX : 0.0
                    }
                ]

                function collectLeadFillGeo() {
                    if (!modelData.hasWords) return null;
                    const wordItems = [];
                    const charGroups = [];
                    for (let c = 0; c < leadChunkRepeater.count; c++) {
                        const chunkItem = leadChunkRepeater.itemAt(c);
                        if (!chunkItem) continue;
                        chunkItem.appendWordItems(wordItems, charGroups);
                    }
                    return root.measureWordFlow(leadFlow, wordItems, charGroups, false);
                }

                readonly property bool showWordPron: !modelData.isCredit
                    && root.showTranslit
                    && !root.replaceWithRomanization
                    && !!modelData.hasWordPronunciation

                readonly property bool useRtlSubrows: !modelData.isCredit
                    && root.showTranslit
                    && !root.replaceWithRomanization
                    && !lineItem.showWordPron
                    && !!modelData.hasWords
                    && modelData.pronunciationWords
                    && modelData.pronunciationWords.length > 0

                function relayoutFlows() {
                    if (!modelData.isCredit && modelData.hasWords) {
                        const chunks = [];
                        for (let c = 0; c < leadChunkRepeater.count; c++) {
                            const ci = leadChunkRepeater.itemAt(c);
                            if (ci) chunks.push(ci);
                        }
                        if (lineItem.useRtlSubrows) {
                            const pItems = [];
                            for (let p = 0; p < rtlSubPronRepeater.count; p++) {
                                const pi = rtlSubPronRepeater.itemAt(p);
                                if (pi) pItems.push(pi);
                            }
                            const subTopGap = root.fontSizePx * 0.48 * 0.14;
                            const subBottomGap = root.fontSizePx * 0.24;
                            root.layoutInterleavedRtlFlow(
                                leadFlow,
                                chunks,
                                pItems,
                                lineItem.width,
                                lineItem.isRightAligned,
                                lineItem.isRtl,
                                !!modelData.pronIsRtl,
                                subTopGap,
                                subBottomGap
                            );
                        } else {
                            const gapY = lineItem.showWordPron ? (root.fontSizePx * 0.24) : 0.0;
                            root.layoutFlowItems(leadFlow, chunks, lineItem.width, lineItem.isRightAligned, lineItem.isRtl, 0.0, gapY);
                        }
                    }
                    if (modelData.hasBackgroundWords && lineItem.activeBgSlot) {
                        lineItem.activeBgSlot.relayoutBgFlow();
                    }
                    if (!modelData.isCredit && !lineItem.showWordPron && !lineItem.useRtlSubrows
                        && modelData.pronunciationWords && modelData.pronunciationWords.length > 0) {
                        const pItems = [];
                        for (let p = 0; p < pronWordRepeater.count; p++) {
                            const pi = pronWordRepeater.itemAt(p);
                            if (pi) pItems.push(pi);
                        }
                        root.layoutFlowItems(pronFlow, pItems, lineItem.width, lineItem.isRightAligned, !!modelData.pronIsRtl, 0.0, 0.0);
                    }
                }

                function collectBgFillGeo() {
                    if (!modelData.hasBackgroundWords || !lineItem.activeBgSlot) return null;
                    return lineItem.activeBgSlot.collectFillGeo();
                }

                function collectPronFillGeo() {
                    if (lineItem.showWordPron) {
                        const pItems = [];
                        const charGroups = [];
                        for (let c = 0; c < leadChunkRepeater.count; c++) {
                            const ci = leadChunkRepeater.itemAt(c);
                            if (!ci) continue;
                            const pEl = ci.pronElement();
                            if (pEl) {
                                pItems.push(pEl);
                                charGroups.push(null);
                            }
                        }
                        return pItems.length > 0 ? root.measureWordFlow(leadFlow, pItems, charGroups, false) : null;
                    }
                    if (lineItem.useRtlSubrows) {
                        const pItems = [];
                        const charGroups = [];
                        for (let p = 0; p < rtlSubPronRepeater.count; p++) {
                            const pi = rtlSubPronRepeater.itemAt(p);
                            if (pi) {
                                pItems.push(pi);
                                charGroups.push(null);
                            }
                        }
                        return pItems.length > 0 ? root.measureWordFlow(leadFlow, pItems, charGroups, false) : null;
                    }
                    if (!modelData.isCredit && root.showTranslit && !root.replaceWithRomanization
                        && modelData.pronunciationWords && modelData.pronunciationWords.length > 0) {
                        const pItems = [];
                        const charGroups = [];
                        for (let p = 0; p < pronWordRepeater.count; p++) {
                            const pi = pronWordRepeater.itemAt(p);
                            if (pi) {
                                pItems.push(pi);
                                charGroups.push(null);
                            }
                        }
                        return pItems.length > 0 ? root.measureWordFlow(pronFlow, pItems, charGroups, false) : null;
                    }
                    return null;
                }

                Item {
                    id: blurWrapper
                    readonly property real blurPad: lineItem.blurRadius > 0.1 ? Math.ceil(lineItem.blurRadius * 3.0) : 0
                    readonly property bool blurActive: root.active && root.visible && lineItem.inViewport && lineItem.blurRadius > 0.1
                    x: -blurPad
                    y: -blurPad
                    width: lineItem.width + blurPad * 2
                    height: lineContentCol.implicitHeight + blurPad * 2

                    ShaderEffectSource {
                        id: lineBlurSource
                        width: 1
                        height: 1
                        visible: blurWrapper.blurActive
                        opacity: 0.001
                        smooth: true
                        mipmap: false
                        sourceItem: lineBlurHost
                        live: blurWrapper.blurActive
                        hideSource: blurWrapper.blurActive
                        textureSize: Qt.size(
                            Math.max(1, Math.ceil(blurWrapper.width * root.dpr)),
                            Math.max(1, Math.ceil(blurWrapper.height * root.dpr))
                        )
                    }

                    TextBlurRhi {
                        anchors.fill: parent
                        visible: blurWrapper.blurActive
                        textureSource: lineBlurSource
                        sigma: lineItem.blurRadius
                    }

                    Item {
                        id: lineBlurHost
                        anchors.fill: parent

                    Column {
                        id: lineContentCol
                        x: blurWrapper.blurPad
                        y: blurWrapper.blurPad
                        width: lineItem.width
                        spacing: 0

                        Loader {
                            id: bgSlotBeforeLoader
                            active: !!modelData.hasBackground && !!modelData.backgroundBefore
                            visible: active
                            width: parent.width
                            height: (active && lineFrame && lineFrame.background) ? lineFrame.background.layoutHeight : 0
                            sourceComponent: bgSlotComponent
                        }

                        Item {
                            id: mainTextContainer
                            width: parent.width
                            height: modelData.isCredit
                                ? creditText.implicitHeight
                                : (modelData.hasWords ? leadFlow.implicitHeight : plainLineText.implicitHeight)

                            Text {
                                id: creditText
                                visible: modelData.isCredit
                                width: parent.width
                                textFormat: Text.RichText
                                text: "<b>" + modelData.creditLabel + "</b> " + modelData.text
                                color: root.lyricColor
                                font.family: root.fontFamily
                                font.pixelSize: Math.round(root.fontSizePx * 0.56)
                                font.weight: Font.Normal
                                lineHeight: 1.3
                                wrapMode: Text.WordWrap
                                horizontalAlignment: lineItem.isRightAligned ? Text.AlignRight : Text.AlignLeft
                            }

                            Text {
                                id: plainLineText
                                visible: !modelData.isCredit && !modelData.hasWords
                                width: parent.width
                                text: modelData.text
                                color: root.lyricColor
                                font.family: lineItem.effectiveFontFamily
                                font.pixelSize: Math.round(root.fontSizePx)
                                font.weight: Font.Bold
                                lineHeight: root.lineHeightRatio
                                wrapMode: Text.WordWrap
                                horizontalAlignment: lineItem.isRightAligned ? Text.AlignRight : Text.AlignLeft
                            }

                            Item {
                                id: leadFlow
                                visible: !modelData.isCredit && modelData.hasWords
                                width: parent.width
                                height: implicitHeight

                                Repeater {
                                    id: leadChunkRepeater
                                    model: modelData.hasWords ? modelData.chunks : []

                                    delegate: Column {
                                        id: chunkCol
                                        required property var modelData
                                        readonly property bool hasPron: lineItem.showWordPron && modelData.wordPronunciation && modelData.wordPronunciation.length > 0
                                        readonly property var pronFrame: (modelData.pronIndex >= 0 && lineFrame && lineFrame.pronWords && modelData.pronIndex < lineFrame.pronWords.length)
                                            ? lineFrame.pronWords[modelData.pronIndex] : null
                                        spacing: 0
                                        width: lineItem.showWordPron
                                            ? Math.max(chunkWordRow.implicitWidth, chunkPronText.implicitWidth)
                                            : chunkWordRow.implicitWidth
                                        height: chunkWordRow.implicitHeight + chunkPronWrap.height

                                        Behavior on width {
                                            enabled: root._hasMeasuredOnce && !root.reducedMotion
                                            NumberAnimation {
                                                duration: 700
                                                easing.type: Easing.BezierSpline
                                                easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                            }
                                        }

                                        function appendWordItems(wordItems, charGroups) {
                                            for (let w = 0; w < chunkWordRepeater.count; w++) {
                                                const wi = chunkWordRepeater.itemAt(w);
                                                if (!wi) continue;
                                                wordItems.push(wi);
                                                charGroups.push(wi.collectCharItems());
                                            }
                                        }

                                        function pronElement() {
                                            return hasPron ? chunkPronText : null;
                                        }

                                        Row {
                                            id: chunkWordRow
                                            x: lineItem.isRtl ? Math.max(0, chunkCol.width - implicitWidth) : 0
                                            layoutDirection: lineItem.isRtl ? Qt.RightToLeft : Qt.LeftToRight
                                            spacing: 0

                                            Repeater {
                                                id: chunkWordRepeater
                                                model: modelData.words

                                            delegate: Item {
                                                id: wordBox
                                                required property var modelData
                                                readonly property int wordIdx: modelData.wordIndex
                                                readonly property var wordFrame: (lineFrame && lineFrame.words && wordIdx < lineFrame.words.length)
                                                    ? lineFrame.words[wordIdx] : null

                                                width: modelData.hasChars ? charRow.implicitWidth : singleWordText.implicitWidth
                                                height: modelData.hasChars ? charRow.implicitHeight : singleWordText.implicitHeight

                                                function collectCharItems() {
                                                    if (!modelData.hasChars) return null;
                                                    const out = [];
                                                    for (let k = 0; k < charRepeater.count; k++) {
                                                        const ci = charRepeater.itemAt(k);
                                                        if (ci && !ci.isSpace) out.push(ci);
                                                    }
                                                    return out;
                                                }

                                                Text {
                                                    id: singleWordText
                                                    visible: !modelData.hasChars
                                                    text: modelData.text
                                                    color: root.lyricColor
                                                    font.family: lineItem.effectiveFontFamily
                                                    font.pixelSize: Math.round(root.fontSizePx)
                                                    font.weight: Font.Bold
                                                    lineHeight: root.lineHeightRatio
                                                    y: wordFrame ? wordFrame.dy : 0.0

                                                    readonly property real _fillVal: wordFrame ? wordFrame.fill : -1000.0
                                                    readonly property real _fadeW: (wordFrame && wordFrame.fadeWidth > 0) ? wordFrame.fadeWidth : (height * 0.4)
                                                    readonly property bool _isSweeping: lineItem.needsWordMask && (_fillVal > -_fadeW + 0.25) && (_fillVal < width - 0.25)
                                                    readonly property bool _isSung: _fillVal >= width - 0.25
                                                    opacity: !lineItem.needsWordMask ? 0.92 : (_isSweeping ? 1.0 : (_isSung ? 0.92 : lineItem.darkAlpha))
                                                    layer.enabled: visible && _isSweeping
                                                    layer.smooth: true
                                                    layer.textureSize: Qt.size(
                                                        Math.max(1, Math.ceil(width * root.dpr)),
                                                        Math.max(1, Math.ceil(height * root.dpr))
                                                    )
                                                    layer.effect: ShaderEffect {
                                                        property real uFillPx: wordFrame ? wordFrame.fill : -1000.0
                                                        property real uItemWidth: Math.max(1.0, singleWordText.width)
                                                        property real uFadeWidth: (wordFrame && wordFrame.fadeWidth > 0) ? wordFrame.fadeWidth : (singleWordText.height * 0.4)
                                                        property real uBrightAlpha: 0.92
                                                        property real uDarkAlpha: lineItem.darkAlpha
                                                        property real uRtl: modelData.isRtl ? 1.0 : 0.0
                                                        fragmentShader: "qrc:/amuseic_lyrics/shaders/yourlyrics_mask.frag.qsb"
                                                    }
                                                }

                                                Row {
                                                    id: charRow
                                                    visible: modelData.hasChars
                                                    spacing: 0

                                                    Repeater {
                                                        id: charRepeater
                                                        model: modelData.hasChars ? modelData.chars : []

                                                        delegate: Item {
                                                            id: charMotionBox
                                                            required property int index
                                                            required property var modelData
                                                            readonly property bool isSpace: modelData.ch.trim().length === 0
                                                            readonly property int nonSpaceIdx: {
                                                                let n = 0;
                                                                const arr = wordBox.modelData.chars;
                                                                for (let k = 0; k < index; k++) {
                                                                    if (arr[k].ch.trim().length > 0) n++;
                                                                }
                                                                return n;
                                                            }
                                                            readonly property var charFrame: (!isSpace && wordFrame && wordFrame.chars && nonSpaceIdx < wordFrame.chars.length)
                                                                ? wordFrame.chars[nonSpaceIdx] : null

                                                            width: glyphText.implicitWidth
                                                            height: glyphText.implicitHeight

                                                            transform: [
                                                                Scale {
                                                                    origin.x: charMotionBox.width * 0.5
                                                                    origin.y: charMotionBox.height * 0.8
                                                                    xScale: charFrame ? charFrame.scale : 1.0
                                                                    yScale: charFrame ? charFrame.scale : 1.0
                                                                },
                                                                Translate {
                                                                    x: charFrame ? charFrame.dx : 0.0
                                                                    y: charFrame ? charFrame.dy : 0.0
                                                                }
                                                            ]

                                                            // Emphasis glow sibling (`.lyrics-char-glow`) with outer blur padding so halo is never clipped
                                                            Item {
                                                                id: glyphGlowWrap
                                                                readonly property real glowPad: Math.ceil(root.fontSizePx * 0.45)
                                                                visible: !!modelData.hasGlow && charFrame && charFrame.glow > 0.001
                                                                x: -glowPad
                                                                y: -glowPad
                                                                width: glyphText.implicitWidth + glowPad * 2
                                                                height: glyphText.implicitHeight + glowPad * 2
                                                                opacity: charFrame ? charFrame.glow : 0.0

                                                                ShaderEffectSource {
                                                                    id: glyphGlowSource
                                                                    width: 1
                                                                    height: 1
                                                                    visible: glyphGlowWrap.visible
                                                                    opacity: 0.001
                                                                    smooth: true
                                                                    mipmap: false
                                                                    sourceItem: glyphGlowHost
                                                                    live: glyphGlowWrap.visible
                                                                    hideSource: glyphGlowWrap.visible
                                                                    textureSize: Qt.size(
                                                                        Math.max(1, Math.ceil(glyphGlowWrap.width * root.dpr)),
                                                                        Math.max(1, Math.ceil(glyphGlowWrap.height * root.dpr))
                                                                    )
                                                                }

                                                                TextBlurRhi {
                                                                    anchors.fill: parent
                                                                    visible: glyphGlowWrap.visible
                                                                    textureSource: glyphGlowSource
                                                                    sigma: root.fontSizePx * 0.14
                                                                }

                                                                Item {
                                                                    id: glyphGlowHost
                                                                    anchors.fill: parent

                                                                    Text {
                                                                        x: glyphGlowWrap.glowPad
                                                                        y: glyphGlowWrap.glowPad
                                                                        text: modelData.ch
                                                                        color: Qt.rgba(root.lyricColor.r, root.lyricColor.g, root.lyricColor.b, 0.75)
                                                                        font.family: lineItem.effectiveFontFamily
                                                                        font.pixelSize: Math.round(root.fontSizePx)
                                                                        font.weight: Font.Bold
                                                                        lineHeight: root.lineHeightRatio
                                                                    }
                                                                }
                                                            }

                                                            Text {
                                                                id: glyphText
                                                                text: modelData.ch
                                                                color: root.lyricColor
                                                                font.family: lineItem.effectiveFontFamily
                                                                font.pixelSize: Math.round(root.fontSizePx)
                                                                font.weight: Font.Bold
                                                                lineHeight: root.lineHeightRatio

                                                                readonly property real _fillVal: charFrame ? charFrame.fill : -1000.0
                                                                readonly property real _fadeW: (wordFrame && wordFrame.fadeWidth > 0) ? wordFrame.fadeWidth : (height * 0.4)
                                                                readonly property bool _isSweeping: !charMotionBox.isSpace && lineItem.needsWordMask && (_fillVal > -_fadeW + 0.25) && (_fillVal < width - 0.25)
                                                                readonly property bool _isSung: _fillVal >= width - 0.25
                                                                opacity: !lineItem.needsWordMask ? 0.92 : (_isSweeping ? 1.0 : (_isSung ? 0.92 : lineItem.darkAlpha))
                                                                layer.enabled: _isSweeping
                                                                layer.smooth: true
                                                                layer.textureSize: Qt.size(
                                                                    Math.max(1, Math.ceil(width * root.dpr)),
                                                                    Math.max(1, Math.ceil(height * root.dpr))
                                                                )
                                                                layer.effect: ShaderEffect {
                                                                    property real uFillPx: charFrame ? charFrame.fill : -1000.0
                                                                    property real uItemWidth: Math.max(1.0, glyphText.width)
                                                                    property real uFadeWidth: (wordFrame && wordFrame.fadeWidth > 0) ? wordFrame.fadeWidth : (glyphText.height * 0.4)
                                                                    property real uBrightAlpha: 0.92
                                                                    property real uDarkAlpha: lineItem.darkAlpha
                                                                    property real uRtl: wordBox.modelData.isRtl ? 1.0 : 0.0
                                                                    fragmentShader: "qrc:/amuseic_lyrics/shaders/yourlyrics_mask.frag.qsb"
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        }

                                        Item {
                                            id: chunkPronWrap
                                            readonly property real topGap: root.fontSizePx * 0.48 * 0.14
                                            width: chunkCol.width
                                            height: chunkCol.hasPron ? (chunkPronText.implicitHeight + topGap + 2) : 0
                                            opacity: chunkCol.hasPron ? 1.0 : 0.0
                                            clip: !chunkCol.hasPron
                                            Behavior on height {
                                                enabled: root._hasMeasuredOnce && !root.reducedMotion
                                                NumberAnimation {
                                                    duration: 700
                                                    easing.type: Easing.BezierSpline
                                                    easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                                }
                                            }
                                            Behavior on opacity {
                                                enabled: root._hasMeasuredOnce && !root.reducedMotion
                                                NumberAnimation {
                                                    duration: 550
                                                    easing.type: Easing.BezierSpline
                                                    easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                                }
                                            }

                                            Text {
                                                id: chunkPronText
                                                x: lineItem.isRtl ? Math.max(0, chunkPronWrap.width - implicitWidth) : 0
                                                text: chunkCol.modelData.wordPronunciation || ""
                                                color: root.lyricColor
                                                font.family: root.fontFamily
                                                font.pixelSize: Math.round(root.fontSizePx * 0.48)
                                                font.weight: Font.Bold
                                                lineHeight: 1.22
                                                y: chunkCol.hasPron ? chunkPronWrap.topGap : (-root.fontSizePx * 0.48 * 0.45)
                                                readonly property real _fillVal: chunkCol.pronFrame ? chunkCol.pronFrame.fill : -1000.0
                                                readonly property real _fadeW: (chunkCol.pronFrame && chunkCol.pronFrame.fadeWidth > 0) ? chunkCol.pronFrame.fadeWidth : (height * 0.4)
                                                readonly property bool _isSweeping: chunkCol.hasPron && lineItem.needsPronMask && (_fillVal > -_fadeW + 0.25) && (_fillVal < width - 0.25)
                                                readonly property bool _isSung: _fillVal >= width - 0.25
                                                opacity: !lineItem.needsPronMask ? 0.92 : (_isSweeping ? 1.0 : (_isSung ? 0.92 : lineItem.pronDarkAlpha))
                                                Behavior on y {
                                                    enabled: root._hasMeasuredOnce && !root.reducedMotion
                                                    NumberAnimation {
                                                        duration: 700
                                                        easing.type: Easing.BezierSpline
                                                        easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                                    }
                                                }
                                                layer.enabled: _isSweeping
                                                layer.smooth: true
                                                layer.textureSize: Qt.size(
                                                    Math.max(1, Math.ceil(width * root.dpr)),
                                                    Math.max(1, Math.ceil(height * root.dpr))
                                                )
                                                layer.effect: ShaderEffect {
                                                    property real uFillPx: chunkCol.pronFrame ? chunkCol.pronFrame.fill : -1000.0
                                                    property real uItemWidth: Math.max(1.0, chunkPronText.width)
                                                    property real uFadeWidth: (chunkCol.pronFrame && chunkCol.pronFrame.fadeWidth > 0)
                                                        ? chunkCol.pronFrame.fadeWidth
                                                        : (chunkPronText.height * 0.4)
                                                    property real uBrightAlpha: 0.92
                                                    property real uDarkAlpha: lineItem.pronDarkAlpha
                                                    property real uRtl: lineItem.isRtl ? 1.0 : 0.0
                                                    fragmentShader: "qrc:/amuseic_lyrics/shaders/yourlyrics_mask.frag.qsb"
                                                }
                                            }
                                        }
                                    }
                                }

                                Repeater {
                                    id: rtlSubPronRepeater
                                    model: lineItem.useRtlSubrows ? modelData.pronunciationWords : []

                                    delegate: Text {
                                        id: rtlSubPronText
                                        required property var modelData
                                        readonly property var pwFrame: (lineFrame && lineFrame.pronWords && modelData.wordIndex < lineFrame.pronWords.length)
                                            ? lineFrame.pronWords[modelData.wordIndex] : null
                                        text: modelData.text
                                        color: root.lyricColor
                                        font.family: root.fontFamily
                                        font.pixelSize: Math.round(root.fontSizePx * 0.48)
                                        font.weight: Font.Bold
                                        lineHeight: 1.22
                                        readonly property real _fillVal: pwFrame ? pwFrame.fill : -1000.0
                                        readonly property real _fadeW: (pwFrame && pwFrame.fadeWidth > 0) ? pwFrame.fadeWidth : (height * 0.4)
                                        readonly property bool _isSweeping: visible && lineItem.useRtlSubrows && lineItem.needsPronMask && (_fillVal > -_fadeW + 0.25) && (_fillVal < width - 0.25)
                                        readonly property bool _isSung: _fillVal >= width - 0.25
                                        opacity: !lineItem.needsPronMask ? 0.92 : (_isSweeping ? 1.0 : (_isSung ? 0.92 : lineItem.pronDarkAlpha))
                                        layer.enabled: _isSweeping
                                        layer.smooth: true
                                        layer.textureSize: Qt.size(
                                            Math.max(1, Math.ceil(width * root.dpr)),
                                            Math.max(1, Math.ceil(height * root.dpr))
                                        )
                                        layer.effect: ShaderEffect {
                                            property real uFillPx: pwFrame ? pwFrame.fill : -1000.0
                                            property real uItemWidth: Math.max(1.0, rtlSubPronText.width)
                                            property real uFadeWidth: (pwFrame && pwFrame.fadeWidth > 0) ? pwFrame.fadeWidth : (rtlSubPronText.height * 0.4)
                                            property real uBrightAlpha: 0.92
                                            property real uDarkAlpha: lineItem.pronDarkAlpha
                                            property real uRtl: modelData.isRtl ? 1.0 : 0.0
                                            fragmentShader: "qrc:/amuseic_lyrics/shaders/yourlyrics_mask.frag.qsb"
                                        }
                                    }
                                }
                            }
                        }

                        Loader {
                            id: bgSlotAfterLoader
                            active: !!modelData.hasBackground && !modelData.backgroundBefore
                            visible: active
                            width: parent.width
                            height: (active && lineFrame && lineFrame.background) ? lineFrame.background.layoutHeight : 0
                            sourceComponent: bgSlotComponent
                        }

                        Component {
                            id: bgSlotComponent
                            Item {
                                id: bgSlot
                                readonly property real measuredInnerHeight: {
                                    const pad = root.bgTopSpacingPx;
                                    const textH = modelData.hasBackgroundWords ? bgFlow.implicitHeight : bgPlainText.implicitHeight;
                                    const pronH = (root.showTranslit && modelData.bgPronunciation && modelData.bgPronunciation.length > 0)
                                        ? (bgPronText.implicitHeight + Math.round(root.bgFontSizePx * 0.16)) : 0;
                                    const transH = (root.showTranslation && modelData.bgTranslation && modelData.bgTranslation.length > 0)
                                        ? (bgTransText.implicitHeight + Math.round(root.bgFontSizePx * 0.18)) : 0;
                                    return pad + textH + pronH + transH;
                                }
                                width: lineItem.width
                                clip: true

                                function relayoutBgFlow() {
                                    const chunks = [];
                                    for (let c = 0; c < bgChunkRepeater.count; c++) {
                                        const ci = bgChunkRepeater.itemAt(c);
                                        if (ci) chunks.push(ci);
                                    }
                                    root.layoutFlowItems(bgFlow, chunks, lineItem.width, lineItem.isRightAligned, lineItem.isRtl);
                                }

                                function collectFillGeo() {
                                    const wordItems = [];
                                    const charGroups = [];
                                    for (let c = 0; c < bgChunkRepeater.count; c++) {
                                        const chunkItem = bgChunkRepeater.itemAt(c);
                                        if (!chunkItem) continue;
                                        chunkItem.appendWordItems(wordItems, charGroups);
                                    }
                                    return root.measureWordFlow(bgFlow, wordItems, charGroups, true);
                                }

                                Item {
                                    id: bgTextWrap
                                    readonly property var bgFrame: lineFrame ? lineFrame.background : null
                                    readonly property bool bgHidden: bgFrame ? !!bgFrame.hidden : true
                                    readonly property bool pauseHidden: !root.frameState.isPlaying && !(bgFrame && bgFrame.active)
                                    readonly property bool bgShown: !bgHidden && !pauseHidden
                                    // Keep visible: true so Qt Quick always lays out Row/Text children (matching CSS `visibility: hidden`);
                                    // visual hiding is handled by opacity: 0 and bgSlot height: 0 + clip: true.
                                    visible: true
                                    width: parent.width
                                    height: bgSlot.measuredInnerHeight
                                    opacity: (bgShown && bgFrame)
                                        ? Math.min(1.0, bgFrame.opacity / Math.max(lineItem.effectiveOpacity, 0.001))
                                        : 0.0

                                    onBgShownChanged: {
                                        if (bgShown) {
                                            bgSlot.relayoutBgFlow();
                                            if (bgSlot.measuredInnerHeight > 0 && bgFrame && bgFrame.layoutHeight < 0.5) {
                                                remeasureTimer.restart();
                                            }
                                        }
                                    }

                                    transform: [
                                        Scale {
                                            origin.x: lineItem.isRightAligned ? bgTextWrap.width : 0
                                            origin.y: modelData.backgroundBefore ? bgTextWrap.height : 0
                                            xScale: bgTextWrap.bgFrame ? bgTextWrap.bgFrame.scale : 0.9
                                            yScale: bgTextWrap.bgFrame ? bgTextWrap.bgFrame.scale : 0.9
                                        },
                                        Translate {
                                            y: bgTextWrap.bgFrame ? bgTextWrap.bgFrame.translateY : 0.0
                                        }
                                    ]

                                    Column {
                                        id: bgInnerCol
                                        width: parent.width
                                        topPadding: modelData.backgroundBefore ? 0 : root.bgTopSpacingPx
                                        bottomPadding: modelData.backgroundBefore ? root.bgTopSpacingPx : 0

                                        Text {
                                            id: bgPlainText
                                            visible: !modelData.hasBackgroundWords
                                            width: parent.width
                                            text: modelData.backgroundText
                                            color: Qt.rgba(root.lyricColor.r, root.lyricColor.g, root.lyricColor.b, 0.92)
                                            font.family: lineItem.effectiveFontFamily
                                            font.pixelSize: Math.round(root.bgFontSizePx)
                                            font.weight: Font.Bold
                                            lineHeight: root.lineHeightRatio
                                            wrapMode: Text.WordWrap
                                            horizontalAlignment: lineItem.isRightAligned ? Text.AlignRight : Text.AlignLeft
                                        }

                                        Item {
                                            id: bgFlow
                                            visible: modelData.hasBackgroundWords
                                            width: parent.width
                                            height: implicitHeight

                                            Repeater {
                                                id: bgChunkRepeater
                                                model: modelData.hasBackgroundWords ? modelData.backgroundChunks : []

                                                delegate: Row {
                                                    required property var modelData
                                                    layoutDirection: lineItem.isRtl ? Qt.RightToLeft : Qt.LeftToRight
                                                    spacing: 0

                                                    function appendWordItems(wordItems, charGroups) {
                                                        for (let w = 0; w < bgWordRep.count; w++) {
                                                            const wi = bgWordRep.itemAt(w);
                                                            if (wi) {
                                                                wordItems.push(wi);
                                                                charGroups.push(null);
                                                            }
                                                        }
                                                    }

                                                    Repeater {
                                                        id: bgWordRep
                                                        model: modelData.words

                                                        delegate: Text {
                                                            id: bgWordText
                                                            required property var modelData
                                                            readonly property var bwFrame: (bgTextWrap.bgFrame && bgTextWrap.bgFrame.words && modelData.wordIndex < bgTextWrap.bgFrame.words.length)
                                                                ? bgTextWrap.bgFrame.words[modelData.wordIndex] : null
                                                            text: modelData.text
                                                            color: Qt.rgba(root.lyricColor.r, root.lyricColor.g, root.lyricColor.b, 0.92)
                                                            font.family: lineItem.effectiveFontFamily
                                                            font.pixelSize: Math.round(root.bgFontSizePx)
                                                            font.weight: Font.Bold
                                                            lineHeight: root.lineHeightRatio
                                                            y: bwFrame ? bwFrame.dy : 0.0

                                                            layer.enabled: visible && bgTextWrap.bgShown && lineItem.inViewport
                                                            layer.smooth: true
                                                            layer.textureSize: Qt.size(
                                                                Math.max(1, Math.ceil(width * root.dpr)),
                                                                Math.max(1, Math.ceil(height * root.dpr))
                                                            )
                                                            layer.effect: ShaderEffect {
                                                                property real uFillPx: bwFrame ? bwFrame.fill : -1000.0
                                                                property real uItemWidth: Math.max(1.0, bgWordText.width)
                                                                property real uFadeWidth: (bwFrame && bwFrame.fadeWidth > 0) ? bwFrame.fadeWidth : (bgWordText.height * 0.4)
                                                                property real uBrightAlpha: 0.92
                                                                property real uDarkAlpha: 0.38
                                                                property real uRtl: modelData.isRtl ? 1.0 : 0.0
                                                                fragmentShader: "qrc:/amuseic_lyrics/shaders/yourlyrics_mask.frag.qsb"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }

                                        Text {
                                            id: bgPronText
                                            visible: root.showTranslit && modelData.bgPronunciation && modelData.bgPronunciation.length > 0
                                            width: parent.width
                                            topPadding: Math.round(root.bgFontSizePx * 0.16)
                                            text: modelData.bgPronunciation || ""
                                            color: Qt.rgba(root.lyricColor.r, root.lyricColor.g, root.lyricColor.b, 0.72)
                                            font.family: root.fontFamily
                                            font.pixelSize: Math.round(root.bgFontSizePx * 0.75)
                                            font.weight: Font.Bold
                                            lineHeight: 1.25
                                            wrapMode: Text.WordWrap
                                            horizontalAlignment: lineItem.isRightAligned ? Text.AlignRight : Text.AlignLeft
                                        }

                                        Text {
                                            id: bgTransText
                                            visible: root.showTranslation && modelData.bgTranslation && modelData.bgTranslation.length > 0
                                            width: parent.width
                                            topPadding: Math.round(root.bgFontSizePx * 0.18)
                                            text: modelData.bgTranslation || ""
                                            color: Qt.rgba(root.lyricColor.r, root.lyricColor.g, root.lyricColor.b, 0.65)
                                            font.family: root.fontFamily
                                            font.pixelSize: Math.round(root.bgFontSizePx * 0.72)
                                            font.weight: Font.Bold
                                            lineHeight: 1.28
                                            wrapMode: Text.WordWrap
                                            horizontalAlignment: lineItem.isRightAligned ? Text.AlignRight : Text.AlignLeft
                                        }
                                    }
                                }
                            }
                        }

                        Item {
                            id: pronWrap
                            readonly property bool hasPronWords: !modelData.isCredit
                                && !lineItem.showWordPron
                                && !lineItem.useRtlSubrows
                                && !root.replaceWithRomanization
                                && modelData.pronunciationWords
                                && modelData.pronunciationWords.length > 0
                            readonly property bool shown: !modelData.isCredit
                                && root.showTranslit
                                && !lineItem.showWordPron
                                && !lineItem.useRtlSubrows
                                && (hasPronWords || modelData.pronunciation.length > 0)
                            readonly property real topGap: root.fontSizePx * 0.52 * 0.28
                            readonly property real contentH: hasPronWords ? pronFlow.implicitHeight : pronText.implicitHeight
                            width: parent.width
                            height: shown ? (contentH + topGap + 4) : 0
                            clip: !shown
                            Behavior on height {
                                enabled: root._hasMeasuredOnce && !root.reducedMotion
                                NumberAnimation {
                                    duration: 700
                                    easing.type: Easing.BezierSpline
                                    easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                }
                            }

                            Item {
                                id: pronContent
                                width: parent.width
                                height: pronWrap.contentH
                                y: pronWrap.shown ? pronWrap.topGap : (-root.fontSizePx * 0.52 * 0.45)
                                opacity: pronWrap.shown ? (pronWrap.hasPronWords ? 1.0 : 0.72) : 0.0
                                Behavior on y {
                                    enabled: root._hasMeasuredOnce && !root.reducedMotion
                                    NumberAnimation {
                                        duration: 700
                                        easing.type: Easing.BezierSpline
                                        easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                    }
                                }
                                Behavior on opacity {
                                    enabled: root._hasMeasuredOnce && !root.reducedMotion
                                    NumberAnimation {
                                        duration: 550
                                        easing.type: Easing.BezierSpline
                                        easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                    }
                                }

                                Item {
                                    id: pronFlow
                                    visible: pronWrap.hasPronWords
                                    width: parent.width
                                    height: implicitHeight

                                    Repeater {
                                        id: pronWordRepeater
                                        model: pronWrap.hasPronWords ? modelData.pronunciationWords : []

                                        delegate: Text {
                                            id: pronWordText
                                            required property var modelData
                                            readonly property var pwFrame: (lineFrame && lineFrame.pronWords && modelData.wordIndex < lineFrame.pronWords.length)
                                                ? lineFrame.pronWords[modelData.wordIndex] : null
                                            text: modelData.text
                                            color: root.lyricColor
                                            font.family: root.fontFamily
                                            font.pixelSize: Math.round(root.fontSizePx * 0.52)
                                            font.weight: Font.Bold
                                            lineHeight: 1.28
                                            readonly property real _fillVal: pwFrame ? pwFrame.fill : -1000.0
                                            readonly property real _fadeW: (pwFrame && pwFrame.fadeWidth > 0) ? pwFrame.fadeWidth : (height * 0.4)
                                            readonly property bool _isSweeping: visible && pronWrap.shown && lineItem.needsPronMask && (_fillVal > -_fadeW + 0.25) && (_fillVal < width - 0.25)
                                            readonly property bool _isSung: _fillVal >= width - 0.25
                                            opacity: !lineItem.needsPronMask ? 0.92 : (_isSweeping ? 1.0 : (_isSung ? 0.92 : lineItem.pronDarkAlpha))
                                            layer.enabled: _isSweeping
                                            layer.smooth: true
                                            layer.textureSize: Qt.size(
                                                Math.max(1, Math.ceil(width * root.dpr)),
                                                Math.max(1, Math.ceil(height * root.dpr))
                                            )
                                            layer.effect: ShaderEffect {
                                                property real uFillPx: pwFrame ? pwFrame.fill : -1000.0
                                                property real uItemWidth: Math.max(1.0, pronWordText.width)
                                                property real uFadeWidth: (pwFrame && pwFrame.fadeWidth > 0) ? pwFrame.fadeWidth : (pronWordText.height * 0.4)
                                                property real uBrightAlpha: 0.92
                                                property real uDarkAlpha: lineItem.pronDarkAlpha
                                                property real uRtl: modelData.isRtl ? 1.0 : 0.0
                                                fragmentShader: "qrc:/amuseic_lyrics/shaders/yourlyrics_mask.frag.qsb"
                                            }
                                        }
                                    }
                                }

                                Text {
                                    id: pronText
                                    visible: !pronWrap.hasPronWords
                                    width: parent.width
                                    text: modelData.pronunciation
                                    color: root.lyricColor
                                    font.family: root.fontFamily
                                    font.pixelSize: Math.round(root.fontSizePx * 0.52)
                                    font.weight: Font.Bold
                                    lineHeight: 1.28
                                    wrapMode: Text.WordWrap
                                    horizontalAlignment: lineItem.isRightAligned ? Text.AlignRight : Text.AlignLeft
                                }
                            }
                        }

                        Item {
                            id: transWrap
                            readonly property bool shown: !modelData.isCredit && root.showTranslation && modelData.translation.length > 0
                            width: parent.width
                            height: shown ? (transText.implicitHeight + root.fontSizePx * 0.46 * 0.72 + 4) : 0
                            clip: !shown
                            Behavior on height {
                                enabled: root._hasMeasuredOnce && !root.reducedMotion
                                NumberAnimation {
                                    duration: 700
                                    easing.type: Easing.BezierSpline
                                    easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                }
                            }

                            Text {
                                id: transText
                                width: parent.width
                                y: transWrap.shown ? (root.fontSizePx * 0.46 * 0.72) : (-root.fontSizePx * 0.46 * 0.45)
                                opacity: transWrap.shown ? (lineItem.isActive ? 0.34 : 1.0) : 0.0
                                text: modelData.translation
                                color: root.lyricColor
                                font.family: root.fontFamily
                                font.pixelSize: Math.round(root.fontSizePx * 0.46)
                                font.weight: Font.Bold
                                lineHeight: 1.3
                                wrapMode: Text.WordWrap
                                horizontalAlignment: lineItem.isRightAligned ? Text.AlignRight : Text.AlignLeft
                                Behavior on y {
                                    enabled: root._hasMeasuredOnce && !root.reducedMotion
                                    NumberAnimation {
                                        duration: 700
                                        easing.type: Easing.BezierSpline
                                        easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                    }
                                }
                                Behavior on opacity {
                                    enabled: root._hasMeasuredOnce && !root.reducedMotion
                                    NumberAnimation {
                                        duration: 550
                                        easing.type: Easing.BezierSpline
                                        easing.bezierCurve: [0.22, 1.0, 0.36, 1.0, 1.0, 1.0]
                                    }
                                }
                            }
                        }
                    }
                    }
                }

                MouseArea {
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: (modelData.isCredit && modelData.creditUrl.length > 0) ? Qt.PointingHandCursor : Qt.ArrowCursor
                    onWheel: (wheel) => root.handleWheelEvent(wheel)
                    onEntered: {
                        root._hoveredLineIndex = lineItem.index;
                        bridge.set_readability(true, false);
                        bridge.set_line_hover(lineItem.index, false);
                    }
                    onExited: {
                        if (root._hoveredLineIndex === lineItem.index) {
                            root._hoveredLineIndex = -1;
                        }
                        bridge.clear_line_hover_if(lineItem.index, false);
                        if (root._holdIndex === lineItem.index) {
                            holdTimer.stop();
                            root._holdIndex = -1;
                        }
                        bridge.release_line_press_if(lineItem.index, true, false);
                        if (!containerHover.hovered && root._hoveredLineIndex < 0) {
                            bridge.set_readability(false, false);
                        }
                    }
                    onPressed: (mouse) => {
                        if (mouse.button !== Qt.LeftButton) return;
                        root._cancelledClickIndex = -1;
                        root._holdIndex = lineItem.index;
                        root._holdStartX = mouse.x;
                        root._holdStartY = mouse.y;
                        holdTimer.restart();
                        bridge.press_line(lineItem.index);
                    }
                    onPositionChanged: (mouse) => {
                        if (holdTimer.running && root._holdIndex === lineItem.index) {
                            const dx = mouse.x - root._holdStartX;
                            const dy = mouse.y - root._holdStartY;
                            if (Math.hypot(dx, dy) > 10.0) {
                                holdTimer.stop();
                                root._holdIndex = -1;
                            }
                        }
                    }
                    onReleased: {
                        holdTimer.stop();
                        root._holdIndex = -1;
                        bridge.release_line_press(false, false);
                    }
                    onCanceled: {
                        holdTimer.stop();
                        root._holdIndex = -1;
                        bridge.release_line_press(true, false);
                    }
                    onClicked: {
                        if (root._cancelledClickIndex === lineItem.index) {
                            root._cancelledClickIndex = -1;
                            return;
                        }
                        if (modelData.isCredit) {
                            if (modelData.creditUrl.length > 0) {
                                Qt.openUrlExternally(modelData.creditUrl);
                            }
                            return;
                        }
                        scrollReturnTimer.stop();
                        bridge.end_manual_scroll();
                        const targetMs = Math.max(0, Math.round(modelData.time * 1000.0 - bridge.user_offset_ms));
                        root.seekRequested(targetMs);
                    }
                }
            }
        }
    }

    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 18
        z: 40
        visible: opacity > 0.01
        opacity: root._toastVisible ? 1.0 : 0.0
        radius: 999
        color: "#a8101010"
        border.width: 1
        border.color: "#1fffffff"
        width: toastLabel.implicitWidth + 28
        height: toastLabel.implicitHeight + 14

        Behavior on opacity {
            NumberAnimation { duration: 180; easing.type: Easing.InOutQuad }
        }

        Text {
            id: toastLabel
            anchors.centerIn: parent
            text: root._toastText
            color: "#ccffffff"
            font.family: root.fontFamily
            font.pixelSize: 12
            font.weight: Font.Normal
        }
    }
}
