#pragma once

#include <QImage>
#include <QQuickItem>
#include <QRectF>
#include <QString>
#include <QTimer>
#include <QVariantList>
#include <QVector>

// GPU-rendered word-by-word lyric line item.
// Lays out words and emphasized/CJK glyphs once per font/width change into a
// Retina glyph atlas (with pre-blurred emphasis glow sprites), then renders the
// entire line in one Metal draw call via word_sweep.vert/frag with exact Apple
// Music / Electron karaoke sweep frontiers, whole-word spring lift, per-glyph
// emphasis stagger/scale/spread/glow, RTL direction, and duet alignment.
class LyricLineItem : public QQuickItem
{
    Q_OBJECT
    Q_PROPERTY(QString text READ text WRITE setText NOTIFY layoutChanged)
    Q_PROPERTY(QVariantList words READ words WRITE setWords NOTIFY layoutChanged)
    Q_PROPERTY(QString fontFamily READ fontFamily WRITE setFontFamily NOTIFY layoutChanged)
    Q_PROPERTY(QString arabicFontFamily READ arabicFontFamily WRITE setArabicFontFamily NOTIFY layoutChanged)
    Q_PROPERTY(qreal fontSize READ fontSize WRITE setFontSize NOTIFY layoutChanged)
    Q_PROPERTY(qreal lineHeightFactor READ lineHeightFactor WRITE setLineHeightFactor NOTIFY layoutChanged)
    Q_PROPERTY(qreal lineWidth READ lineWidth WRITE setLineWidth NOTIFY layoutChanged)
    Q_PROPERTY(qreal padding READ padding WRITE setPadding NOTIFY layoutChanged)
    Q_PROPERTY(bool rightAligned READ rightAligned WRITE setRightAligned NOTIFY layoutChanged)
    Q_PROPERTY(bool backgroundLine READ backgroundLine WRITE setBackgroundLine NOTIFY layoutChanged)
    Q_PROPERTY(qreal dpr READ dpr WRITE setDpr NOTIFY layoutChanged)
    Q_PROPERTY(qreal contentHeight READ contentHeight NOTIFY contentHeightChanged)
    Q_PROPERTY(bool hasWords READ hasWords NOTIFY layoutChanged)
    Q_PROPERTY(bool rtl READ rtl NOTIFY layoutChanged)

public:
    explicit LyricLineItem(QQuickItem *parent = nullptr);

    QString text() const { return m_text; }
    void setText(const QString &t);

    QVariantList words() const { return m_words; }
    void setWords(const QVariantList &w);

    QString fontFamily() const { return m_fontFamily; }
    void setFontFamily(const QString &f);

    QString arabicFontFamily() const { return m_arabicFontFamily; }
    void setArabicFontFamily(const QString &f);

    qreal fontSize() const { return m_fontSize; }
    void setFontSize(qreal s);

    qreal lineHeightFactor() const { return m_lineHeightFactor; }
    void setLineHeightFactor(qreal f);

    qreal lineWidth() const { return m_lineWidth; }
    void setLineWidth(qreal w);

    qreal padding() const { return m_padding; }
    void setPadding(qreal p);

    bool rightAligned() const { return m_rightAligned; }
    void setRightAligned(bool r);

    bool backgroundLine() const { return m_backgroundLine; }
    void setBackgroundLine(bool b);

    qreal dpr() const { return m_dpr; }
    void setDpr(qreal d);

    qreal contentHeight() const { return m_contentHeight; }
    bool hasWords() const { return !m_parsedWords.isEmpty(); }
    bool rtl() const { return m_rtl; }

    // Called by LyricsSpringEngine every animation frame (pure C++, zero JS).
    // Returns fillEnd (seconds) for fillTails tracking.
    double updatePlayback(double position,
                          double dt,
                          double brightAlpha,
                          double darkAlpha,
                          bool active,
                          bool hasAccelWindow,
                          double accelStart,
                          double accelEnd);
    bool hasSettlingMotion() const { return m_hasSettlingMotion; }

signals:
    void layoutChanged();
    void contentHeightChanged();

protected:
    void componentComplete() override;
    void updatePolish() override;
    QSGNode *updatePaintNode(QSGNode *oldNode, UpdatePaintNodeData *) override;

private:
    struct WordData {
        QString text;
        double start = 0.0;
        double end = 0.0;
        int trimmedLen = 0;
        bool rtl = false;
    };

    struct EmphasisParams {
        bool valid = false;
        bool cjk = false;
        bool emphasis = false;
        double start = 0.0;
        double scaleDelta = 0.0;
        double liftExtra = 0.0;
        double glow = 0.0;
        double glowOff = 0.0;
        double spanDuration = 0.0;
        double hold = 0.0;
        double response = 1.0;
        double response2 = 1.0;
    };

    struct GlyphPiece {
        QString text;
        int wordIndex = 0;
        int runIndex = 0;
        double x = 0.0;          // layout x relative to line origin (before padding)
        double y = 0.0;          // layout top y of row (before padding)
        double width = 0.0;
        double height = 0.0;
        double runOffset = 0.0;  // offset from start of visual row in reading order
        bool rtl = false;

        // Motion metadata
        bool hasCharMotion = false;
        double wordStart = 0.0;
        double delayMs = 0.0;
        double charOffset = 0.0;
        double avgAdvance = 0.0;
        EmphasisParams params;

        // Atlas rect in normalized UVs + pixel draw offsets relative to (x, y)
        QRectF uvRect;
        QRectF drawRect;         // relative to (x, y)
        bool hasGlow = false;
        QRectF glowUvRect;
        QRectF glowDrawRect;     // relative to (x, y)

        // Live per-frame state
        double dx = 0.0;
        double dy = 0.0;
        double scale = 1.0;
        double fillStart = -1000.0;
        double glowOpacity = 0.0;
    };

    struct FillSegment {
        double time = 0.0;
        double from = 0.0;
        double to = 0.0;
        double duration = 0.0;
    };

    struct VisualRun {
        double totalWidth = 0.0;
        QVector<int> wordIndices;
        QVector<double> wordOffsets;
        QVector<double> wordWidths;
        QVector<FillSegment> segments;
        double fillEnd = 0.0;
    };

    void markLayoutDirty();
    void ensureLayout();
    void ensureAtlas();
    void buildSegmentsForRun(VisualRun &run, const QVector<int> &wordLengths);
    double wordFillFrontierFor(const VisualRun &run, double position) const;
    double lineFillFrontierFor(const VisualRun &run,
                               double position,
                               bool hasAccelWindow,
                               double accelStart,
                               double accelEnd) const;

    QString m_text;
    QVariantList m_words;
    QVector<WordData> m_parsedWords;
    QString m_fontFamily = QStringLiteral("SF Pro Display");
    QString m_arabicFontFamily = QStringLiteral("SF Arabic");
    qreal m_fontSize = 42.0;
    qreal m_lineHeightFactor = 1.207;
    qreal m_lineWidth = 520.0;
    qreal m_padding = 20.0;
    bool m_rightAligned = false;
    bool m_backgroundLine = false;
    qreal m_dpr = 2.0;

    bool m_rtl = false;
    bool m_arabic = false;
    bool m_layoutDirty = true;
    bool m_atlasImageDirty = true;
    bool m_atlasTextureDirty = true;
    bool m_geomDirty = true;
    bool m_hasSettlingMotion = false;
    double m_baselineInRow = 0.0;
    double m_bakedFontSize = 0.0;
    QTimer m_atlasDebounce;

    qreal m_contentHeight = 48.0;
    double m_fadeWidth = 20.0;
    double m_brightAlpha = 1.0;
    double m_darkAlpha = 0.4;
    double m_lastPosition = -1e9;
    bool m_lastActive = false;

    QVector<VisualRun> m_runs;
    QVector<GlyphPiece> m_pieces;
    QImage m_atlasImage;
};
