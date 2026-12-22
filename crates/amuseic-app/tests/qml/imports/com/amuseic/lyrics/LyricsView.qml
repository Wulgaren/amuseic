import QtQuick

// Stands in for the real lyrics renderer, which needs the app binary.
Item {
    property string rendererId
    property var playerBridge
    property var lyricsBridge
    property bool fullscreenMode
    property color defaultLyricColor
    property bool active
    property int baseFontSize
    property bool blurInactiveEnabled
    property bool relaxScroll
    property bool compactPronunciation
    property bool pronounceLatinWords
    property string writtenByLabel
    property string providedByLabel
    property string syncedByLabel
    property string lyricsNotAvailableLabel
    property string timingResetToastText
    property string timingOffsetToastTemplate

    signal seekToMs(int ms)
}
