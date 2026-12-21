#include "youly_line_state.h"

#include <QPointer>
#include <QQmlEngine>
#include <QtQml>
#include <atomic>
#include <cmath>

namespace {

std::atomic<int64_t> g_nextStoreId{1};

QHash<int64_t, QPointer<YouLyStateStore>> &storeRegistry() {
    static QHash<int64_t, QPointer<YouLyStateStore>> reg;
    return reg;
}

QString posClassFromCode(int32_t code) {
    switch (code) {
    case 0: return QStringLiteral("lyrics-activest");
    case -1: return QStringLiteral("post-active-line");
    case 1: return QStringLiteral("next-active-line");
    case -2: return QStringLiteral("prev-2");
    case -3: return QStringLiteral("prev-3");
    case -4: return QStringLiteral("prev-4");
    case 2: return QStringLiteral("next-2");
    case 3: return QStringLiteral("next-3");
    case 4: return QStringLiteral("next-4");
    default: return QString();
    }
}

inline bool realDiffers(qreal a, qreal b) {
    return std::abs(a - b) > 1e-6;
}

QVariantMap wordPushToVariantMap(const YouLyWordPush &w) {
    QVariantMap map;
    map.insert(QStringLiteral("wordIndex"), w.word_index);
    map.insert(QStringLiteral("track"), w.track);
    map.insert(QStringLiteral("state"), w.state);
    map.insert(QStringLiteral("maskPosX"), w.mask_pos_x);
    map.insert(QStringLiteral("itemWidth"), w.item_width);
    map.insert(QStringLiteral("fadeWidth"), w.fade_width);
    map.insert(QStringLiteral("dimAlpha"), w.dim_alpha);
    map.insert(QStringLiteral("rtl"), w.rtl != 0);
    map.insert(QStringLiteral("liftEm"), w.lift_em);
    if (w.chars && w.char_count > 0) {
        QVariantList chars;
        chars.reserve(w.char_count);
        for (int32_t ci = 0; ci < w.char_count; ++ci) {
            QVariantMap cm;
            cm.insert(QStringLiteral("txEm"), w.chars[ci].tx_em);
            cm.insert(QStringLiteral("tyEm"), w.chars[ci].ty_em);
            cm.insert(QStringLiteral("scale"), w.chars[ci].scale);
            cm.insert(QStringLiteral("glowOpacity"), w.chars[ci].glow_opacity);
            chars.append(cm);
        }
        map.insert(QStringLiteral("charEmphasis"), chars);
    }
    return map;
}

} // namespace

YouLyLineState::YouLyLineState(int lineIndex, QObject *parent)
    : QObject(parent)
    , m_lineIndex(lineIndex) {}

QVariant YouLyLineState::wordEval(int trackId, int wordIndex) const {
    if (m_wordEvals.isEmpty() || trackId < 0 || wordIndex < 0) {
        return QVariant();
    }
    const uint32_t key = (static_cast<uint32_t>(trackId) << 16) | (static_cast<uint32_t>(wordIndex) & 0xFFFFu);
    auto it = m_wordEvals.constFind(key);
    if (it == m_wordEvals.constEnd()) {
        return QVariant();
    }
    return it.value();
}

void YouLyLineState::resetToDefault() {
    if (m_isActive) { m_isActive = false; emit isActiveChanged(); }
    if (m_isCatchingUp) { m_isCatchingUp = false; emit isCatchingUpChanged(); }
    if (m_isNoFade) { m_isNoFade = false; emit isNoFadeChanged(); }
    if (m_isPast) { m_isPast = false; emit isPastChanged(); }
    if (!m_positionClass.isEmpty()) { m_positionClass.clear(); emit positionClassChanged(); }
    if (realDiffers(m_scrollTranslateY, 0.0)) { m_scrollTranslateY = 0.0; emit scrollTranslateYChanged(); }
    if (realDiffers(m_bgSiblingTranslateY, 0.0)) { m_bgSiblingTranslateY = 0.0; emit bgSiblingTranslateYChanged(); }
    if (m_isGapOpen) { m_isGapOpen = false; emit isGapOpenChanged(); }
    if (realDiffers(m_gapOpacity, 0.0)) { m_gapOpacity = 0.0; emit gapOpacityChanged(); }
    if (realDiffers(m_gapLoopScale, 1.0)) { m_gapLoopScale = 1.0; emit gapLoopScaleChanged(); }
    if (realDiffers(m_gapEndedScale, 0.0)) { m_gapEndedScale = 0.0; emit gapEndedScaleChanged(); }
    if (!m_gapDotAlphas.isEmpty() || !m_gapDotScales.isEmpty()) {
        m_gapDotAlphas.clear();
        m_gapDotScales.clear();
        emit gapDotsChanged();
    }
    if (realDiffers(m_bgProgress, 0.0)) { m_bgProgress = 0.0; emit bgProgressChanged(); }
    if (realDiffers(m_bgOpacity, 0.0)) { m_bgOpacity = 0.0; emit bgOpacityChanged(); }
    if (m_hasBgEval) { m_hasBgEval = false; emit hasBgEvalChanged(); }
    if (!m_wordEvals.isEmpty()) {
        m_wordEvals.clear();
        ++m_wordEvalRevision;
        emit wordEvalRevisionChanged();
    }
}

void YouLyLineState::applyPush(const YouLyLinePush &line, const YouLyWordPush *words, int32_t wordCount) {
    const bool nextActive = (line.flags & 1) != 0;
    const bool nextCatch = (line.flags & 2) != 0;
    const bool nextNoFade = (line.flags & 4) != 0;
    const bool nextPast = (line.flags & 8) != 0;
    const bool nextGapOpen = (line.flags & 16) != 0;
    const bool wordsUnchanged = (line.flags & 32) != 0;
    const bool wordsDelta = (line.flags & 64) != 0;

    if (m_isActive != nextActive) {
        m_isActive = nextActive;
        emit isActiveChanged();
    }
    if (m_isCatchingUp != nextCatch) {
        m_isCatchingUp = nextCatch;
        emit isCatchingUpChanged();
    }
    if (m_isNoFade != nextNoFade) {
        m_isNoFade = nextNoFade;
        emit isNoFadeChanged();
    }
    if (m_isPast != nextPast) {
        m_isPast = nextPast;
        emit isPastChanged();
    }
    const QString nextPos = posClassFromCode(line.pos_code);
    if (m_positionClass != nextPos) {
        m_positionClass = nextPos;
        emit positionClassChanged();
    }
    if (realDiffers(m_scrollTranslateY, line.scroll_ty)) {
        m_scrollTranslateY = line.scroll_ty;
        emit scrollTranslateYChanged();
    }
    if (realDiffers(m_bgSiblingTranslateY, line.bg_sibling_ty)) {
        m_bgSiblingTranslateY = line.bg_sibling_ty;
        emit bgSiblingTranslateYChanged();
    }
    if (m_isGapOpen != nextGapOpen) {
        m_isGapOpen = nextGapOpen;
        emit isGapOpenChanged();
    }
    if (realDiffers(m_gapOpacity, line.gap_opacity)) {
        m_gapOpacity = line.gap_opacity;
        emit gapOpacityChanged();
    }
    if (realDiffers(m_gapLoopScale, line.gap_loop_scale)) {
        m_gapLoopScale = line.gap_loop_scale;
        emit gapLoopScaleChanged();
    }
    if (realDiffers(m_gapEndedScale, line.gap_ended_scale)) {
        m_gapEndedScale = line.gap_ended_scale;
        emit gapEndedScaleChanged();
    }

    bool dotsChanged = (m_gapDotAlphas.size() != line.gap_dot_count || m_gapDotScales.size() != line.gap_dot_count);
    if (!dotsChanged && line.gap_dot_count > 0 && line.gap_dot_alphas && line.gap_dot_scales) {
        for (int32_t di = 0; di < line.gap_dot_count; ++di) {
            if (realDiffers(m_gapDotAlphas[di].toDouble(), line.gap_dot_alphas[di])
                || realDiffers(m_gapDotScales[di].toDouble(), line.gap_dot_scales[di])) {
                dotsChanged = true;
                break;
            }
        }
    }
    if (dotsChanged) {
        m_gapDotAlphas.clear();
        m_gapDotScales.clear();
        if (line.gap_dot_count > 0 && line.gap_dot_alphas && line.gap_dot_scales) {
            m_gapDotAlphas.reserve(line.gap_dot_count);
            m_gapDotScales.reserve(line.gap_dot_count);
            for (int32_t di = 0; di < line.gap_dot_count; ++di) {
                m_gapDotAlphas.append(line.gap_dot_alphas[di]);
                m_gapDotScales.append(line.gap_dot_scales[di]);
            }
        }
        emit gapDotsChanged();
    }

    if (realDiffers(m_bgProgress, line.bg_progress)) {
        m_bgProgress = line.bg_progress;
        emit bgProgressChanged();
    }
    if (realDiffers(m_bgOpacity, line.bg_opacity)) {
        m_bgOpacity = line.bg_opacity;
        emit bgOpacityChanged();
    }
    if (!m_hasBgEval) {
        m_hasBgEval = true;
        emit hasBgEvalChanged();
    }

    if (wordsUnchanged) {
        return;
    }

    if (wordsDelta && !m_wordEvals.isEmpty()) {
        if (!words || wordCount <= 0) {
            return;
        }
        for (int32_t wi = 0; wi < wordCount; ++wi) {
            const uint32_t key = (static_cast<uint32_t>(words[wi].track) << 16)
                | (static_cast<uint32_t>(words[wi].word_index) & 0xFFFFu);
            m_wordEvals.insert(key, wordPushToVariantMap(words[wi]));
        }
        ++m_wordEvalRevision;
        emit wordEvalRevisionChanged();
        return;
    }

    if (!words || wordCount <= 0) {
        if (!m_wordEvals.isEmpty()) {
            m_wordEvals.clear();
            ++m_wordEvalRevision;
            emit wordEvalRevisionChanged();
        }
        return;
    }

    m_wordEvals.clear();
    m_wordEvals.reserve(wordCount);
    for (int32_t wi = 0; wi < wordCount; ++wi) {
        const uint32_t key = (static_cast<uint32_t>(words[wi].track) << 16)
            | (static_cast<uint32_t>(words[wi].word_index) & 0xFFFFu);
        m_wordEvals.insert(key, wordPushToVariantMap(words[wi]));
    }
    ++m_wordEvalRevision;
    emit wordEvalRevisionChanged();
}

YouLyStateStore::YouLyStateStore(QObject *parent)
    : QObject(parent)
    , m_storeId(g_nextStoreId.fetch_add(1, std::memory_order_relaxed)) {
    storeRegistry().insert(m_storeId, this);
}

YouLyStateStore::~YouLyStateStore() {
    storeRegistry().remove(m_storeId);
}

void YouLyStateStore::ensureLineCount(int count) {
    if (count <= m_lines.size()) {
        return;
    }
    m_lines.reserve(count);
    for (int i = m_lines.size(); i < count; ++i) {
        auto *item = new YouLyLineState(i, this);
        QQmlEngine::setObjectOwnership(item, QQmlEngine::CppOwnership);
        m_lines.append(item);
    }
    emit lineCountChanged();
}

QObject *YouLyStateStore::lineState(int index) {
    if (index < 0) {
        return nullptr;
    }
    if (index >= m_lines.size()) {
        ensureLineCount(index + 1);
    }
    return m_lines[index];
}

void YouLyStateStore::resetAll() {
    for (YouLyLineState *item : m_lines) {
        if (item) {
            item->resetToDefault();
        }
    }
}

void YouLyStateStore::pushLine(const YouLyLinePush &line, const YouLyWordPush *words, int32_t wordCount) {
    if (line.index < 0) {
        return;
    }
    if (line.index >= m_lines.size()) {
        ensureLineCount(line.index + 1);
    }
    if (YouLyLineState *item = m_lines[line.index]) {
        item->applyPush(line, words, wordCount);
    }
}

void amuseic_lyrics_register_youly_state_types() {
    qmlRegisterType<YouLyStateStore>("com.amuseic.lyrics.rhi", 1, 0, "YouLyStateStore");
    qmlRegisterUncreatableType<YouLyLineState>(
        "com.amuseic.lyrics.rhi",
        1,
        0,
        "YouLyLineState",
        QStringLiteral("Obtained from YouLyStateStore.lineState(index)"));
}

extern "C" void youly_state_store_reset(int64_t store_id) {
    if (store_id <= 0) {
        return;
    }
    auto it = storeRegistry().constFind(store_id);
    if (it != storeRegistry().constEnd() && !it.value().isNull()) {
        it.value()->resetAll();
    }
}

extern "C" void youly_state_store_push_line(
    int64_t store_id,
    const YouLyLinePush *line,
    const YouLyWordPush *words,
    int32_t word_count) {
    if (store_id <= 0 || !line) {
        return;
    }
    auto it = storeRegistry().constFind(store_id);
    if (it != storeRegistry().constEnd() && !it.value().isNull()) {
        it.value()->pushLine(*line, words, word_count);
    }
}
