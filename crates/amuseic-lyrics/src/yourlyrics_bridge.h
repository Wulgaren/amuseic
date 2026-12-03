#pragma once

#include <QPointer>
#include <QQuickItem>
#include <QVariant>

#include "lyricsspringengine.h"

class QQmlContext;

// Thin host item that embeds the unmodified official yourLyrics Qt `LyricsColumn.qml`
// inside a per-instance child QQmlContext with its own `lyricsEngine` property.
// This keeps upstream official Qt files 100% untouched while allowing multiple
// simultaneous LyricsView instances (FullscreenPlayer, LyricsDrawer, MiniPlayer).
class YourLyricsColumnHost : public QQuickItem {
    Q_OBJECT
    Q_PROPERTY(QVariant nowPlaying READ nowPlaying WRITE setNowPlaying NOTIFY nowPlayingChanged)
    Q_PROPERTY(QVariant theme READ theme WRITE setTheme NOTIFY themeChanged)
    Q_PROPERTY(qreal windowWidth READ windowWidth WRITE setWindowWidth NOTIFY windowWidthChanged)
    Q_PROPERTY(qreal windowHeight READ windowHeight WRITE setWindowHeight NOTIFY windowHeightChanged)
    Q_PROPERTY(QQuickItem *columnItem READ columnItem NOTIFY columnItemChanged)
    Q_PROPERTY(bool userScrolling READ userScrolling NOTIFY userScrollingChanged)

public:
    explicit YourLyricsColumnHost(QQuickItem *parent = nullptr);
    ~YourLyricsColumnHost() override;

    QVariant nowPlaying() const { return m_nowPlaying; }
    void setNowPlaying(const QVariant &v);

    QVariant theme() const { return m_theme; }
    void setTheme(const QVariant &v);

    qreal windowWidth() const { return m_windowWidth; }
    void setWindowWidth(qreal w);

    qreal windowHeight() const { return m_windowHeight; }
    void setWindowHeight(qreal h);

    QQuickItem *columnItem() const { return m_column.data(); }

    bool userScrolling() const { return m_engine.scrolling(); }

    Q_INVOKABLE void forceScrollToActive();
    Q_INVOKABLE void syncPlayback(double positionSec, bool playing, bool forceSeek = false);

signals:
    void nowPlayingChanged();
    void themeChanged();
    void windowWidthChanged();
    void windowHeightChanged();
    void columnItemChanged();
    void userScrollingChanged();

protected:
    void componentComplete() override;
    void geometryChange(const QRectF &newGeometry, const QRectF &oldGeometry) override;

private:
    void ensureColumnCreated();

    // Declared before m_column / m_childCtx so QML bindings tear down while m_engine is alive.
    LyricsSpringEngine m_engine;
    QQmlContext *m_childCtx = nullptr;
    QPointer<QQuickItem> m_column;

    QVariant m_nowPlaying;
    QVariant m_theme;
    qreal m_windowWidth = 1335.0;
    qreal m_windowHeight = 935.0;
};

void amuseic_lyrics_register_yourlyrics_types();
