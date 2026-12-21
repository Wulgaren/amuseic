#pragma once

#include <QHash>
#include <QObject>
#include <QString>
#include <QVariant>
#include <QVariantList>
#include <QVariantMap>
#include <QVector>
#include <cstdint>

struct YouLyCharPush {
    double tx_em;
    double ty_em;
    double scale;
    double glow_opacity;
};

struct YouLyWordPush {
    int32_t word_index;
    int32_t track;
    int32_t state;
    int32_t rtl;
    double mask_pos_x;
    double item_width;
    double fade_width;
    double dim_alpha;
    double lift_em;
    const YouLyCharPush *chars;
    int32_t char_count;
};

struct YouLyLinePush {
    int32_t index;
    int32_t flags;
    int32_t pos_code;
    double scroll_ty;
    double bg_sibling_ty;
    double bg_progress;
    double bg_opacity;
    double gap_opacity;
    double gap_loop_scale;
    double gap_ended_scale;
    const double *gap_dot_alphas;
    const double *gap_dot_scales;
    int32_t gap_dot_count;
};

class YouLyLineState : public QObject {
    Q_OBJECT
    Q_PROPERTY(int lineIndex READ lineIndex CONSTANT)
    Q_PROPERTY(bool isActive READ isActive NOTIFY isActiveChanged)
    Q_PROPERTY(bool isCatchingUp READ isCatchingUp NOTIFY isCatchingUpChanged)
    Q_PROPERTY(bool isNoFade READ isNoFade NOTIFY isNoFadeChanged)
    Q_PROPERTY(bool isPast READ isPast NOTIFY isPastChanged)
    Q_PROPERTY(QString positionClass READ positionClass NOTIFY positionClassChanged)
    Q_PROPERTY(qreal scrollTranslateY READ scrollTranslateY NOTIFY scrollTranslateYChanged)
    Q_PROPERTY(qreal bgSiblingTranslateY READ bgSiblingTranslateY NOTIFY bgSiblingTranslateYChanged)
    Q_PROPERTY(bool isGapOpen READ isGapOpen NOTIFY isGapOpenChanged)
    Q_PROPERTY(qreal gapOpacity READ gapOpacity NOTIFY gapOpacityChanged)
    Q_PROPERTY(qreal gapLoopScale READ gapLoopScale NOTIFY gapLoopScaleChanged)
    Q_PROPERTY(qreal gapEndedScale READ gapEndedScale NOTIFY gapEndedScaleChanged)
    Q_PROPERTY(QVariantList gapDotAlphas READ gapDotAlphas NOTIFY gapDotsChanged)
    Q_PROPERTY(QVariantList gapDotScales READ gapDotScales NOTIFY gapDotsChanged)
    Q_PROPERTY(qreal bgProgress READ bgProgress NOTIFY bgProgressChanged)
    Q_PROPERTY(qreal bgOpacity READ bgOpacity NOTIFY bgOpacityChanged)
    Q_PROPERTY(bool hasBgEval READ hasBgEval NOTIFY hasBgEvalChanged)
    Q_PROPERTY(bool hasWords READ hasWords NOTIFY wordEvalRevisionChanged)
    Q_PROPERTY(int wordEvalRevision READ wordEvalRevision NOTIFY wordEvalRevisionChanged)

public:
    explicit YouLyLineState(int lineIndex, QObject *parent = nullptr);

    int lineIndex() const { return m_lineIndex; }
    bool isActive() const { return m_isActive; }
    bool isCatchingUp() const { return m_isCatchingUp; }
    bool isNoFade() const { return m_isNoFade; }
    bool isPast() const { return m_isPast; }
    QString positionClass() const { return m_positionClass; }
    qreal scrollTranslateY() const { return m_scrollTranslateY; }
    qreal bgSiblingTranslateY() const { return m_bgSiblingTranslateY; }
    bool isGapOpen() const { return m_isGapOpen; }
    qreal gapOpacity() const { return m_gapOpacity; }
    qreal gapLoopScale() const { return m_gapLoopScale; }
    qreal gapEndedScale() const { return m_gapEndedScale; }
    QVariantList gapDotAlphas() const { return m_gapDotAlphas; }
    QVariantList gapDotScales() const { return m_gapDotScales; }
    qreal bgProgress() const { return m_bgProgress; }
    qreal bgOpacity() const { return m_bgOpacity; }
    bool hasBgEval() const { return m_hasBgEval; }
    bool hasWords() const { return !m_wordEvals.isEmpty(); }
    int wordEvalRevision() const { return m_wordEvalRevision; }

    Q_INVOKABLE QVariant wordEval(int trackId, int wordIndex) const;

    void resetToDefault();
    void applyPush(const YouLyLinePush &line, const YouLyWordPush *words, int32_t wordCount);

signals:
    void isActiveChanged();
    void isCatchingUpChanged();
    void isNoFadeChanged();
    void isPastChanged();
    void positionClassChanged();
    void scrollTranslateYChanged();
    void bgSiblingTranslateYChanged();
    void isGapOpenChanged();
    void gapOpacityChanged();
    void gapLoopScaleChanged();
    void gapEndedScaleChanged();
    void gapDotsChanged();
    void bgProgressChanged();
    void bgOpacityChanged();
    void hasBgEvalChanged();
    void wordEvalRevisionChanged();

private:
    int m_lineIndex = 0;
    bool m_isActive = false;
    bool m_isCatchingUp = false;
    bool m_isNoFade = false;
    bool m_isPast = false;
    QString m_positionClass;
    qreal m_scrollTranslateY = 0.0;
    qreal m_bgSiblingTranslateY = 0.0;
    bool m_isGapOpen = false;
    qreal m_gapOpacity = 0.0;
    qreal m_gapLoopScale = 1.0;
    qreal m_gapEndedScale = 0.0;
    QVariantList m_gapDotAlphas;
    QVariantList m_gapDotScales;
    qreal m_bgProgress = 0.0;
    qreal m_bgOpacity = 0.0;
    bool m_hasBgEval = false;
    int m_wordEvalRevision = 0;
    QHash<uint32_t, QVariantMap> m_wordEvals;
};

class YouLyStateStore : public QObject {
    Q_OBJECT
    Q_PROPERTY(qint64 storeId READ storeId CONSTANT)
    Q_PROPERTY(int lineCount READ lineCount NOTIFY lineCountChanged)

public:
    explicit YouLyStateStore(QObject *parent = nullptr);
    ~YouLyStateStore() override;

    qint64 storeId() const { return m_storeId; }
    int lineCount() const { return m_lines.size(); }

    Q_INVOKABLE QObject *lineState(int index);

    void resetAll();
    void pushLine(const YouLyLinePush &line, const YouLyWordPush *words, int32_t wordCount);

signals:
    void lineCountChanged();

private:
    void ensureLineCount(int count);

    qint64 m_storeId = 0;
    QVector<YouLyLineState *> m_lines;
};

void amuseic_lyrics_register_youly_state_types();

extern "C" {
void youly_state_store_reset(int64_t store_id);
void youly_state_store_push_line(
    int64_t store_id,
    const YouLyLinePush *line,
    const YouLyWordPush *words,
    int32_t word_count);
}
