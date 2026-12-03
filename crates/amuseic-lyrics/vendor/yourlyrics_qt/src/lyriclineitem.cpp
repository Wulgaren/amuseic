#include "lyriclineitem.h"

#include <QFont>
#include <QFontMetricsF>
#include <QPainter>
#include <QQuickWindow>
#include <QRegularExpression>
#include <QSGGeometry>
#include <QSGGeometryNode>
#include <QSGMaterial>
#include <QSGMaterialShader>
#include <QSGTexture>

#include <algorithm>
#include <cmath>
#include <cstring>

namespace {

constexpr double kWordFadeWidth = 0.4;
constexpr double kWordRisePeak = -3.0;
constexpr double kWordRiseDurationMs = 2000.0;
constexpr double kAnimationHeadstart = 0.1;
constexpr double kFillAccelDuration = 0.25;
const double kWordRiseFrequency = std::sqrt(14.0);

inline double clamp01(double v) { return std::clamp(v, 0.0, 1.0); }

// Exact port of src/renderer/lyrics/index.js lines 957-1010
double springPosition(double time, double frequency, double damping)
{
    const double omega = std::sqrt(frequency * frequency - damping * damping);
    const double decay = std::exp(-damping * time);
    return decay * (std::cos(omega * time) + (damping / omega) * std::sin(omega * time));
}

double wordRiseOffset(double elapsedMs)
{
    if (elapsedMs <= 0.0)
        return 0.0;
    if (elapsedMs >= kWordRiseDurationMs)
        return kWordRisePeak;
    const double rise = 1.0 - springPosition(elapsedMs / 1000.0, kWordRiseFrequency, 3.5);
    return kWordRisePeak * rise;
}

double springProgress(double time, double response)
{
    if (time <= 0.0)
        return 0.0;
    const double phase = (2.0 * M_PI * time) / std::max(0.001, response);
    return 1.0 - (1.0 + phase) * std::exp(-phase);
}

double syllableSpringProgress(double time)
{
    if (time <= 0.0)
        return 0.0;
    if (time >= kWordRiseDurationMs / 1000.0)
        return 1.0;
    return 1.0 - springPosition(time, kWordRiseFrequency, 3.5);
}

bool isCjkChar(char32_t cp)
{
    return (cp >= 0x3400 && cp <= 0x4DBF)
        || (cp >= 0x4E00 && cp <= 0x9FFF)
        || (cp >= 0x3040 && cp <= 0x30FF)
        || (cp >= 0xAC00 && cp <= 0xD7AF);
}

bool isHanKanaChar(char32_t cp)
{
    return (cp >= 0x3400 && cp <= 0x4DBF)
        || (cp >= 0x4E00 && cp <= 0x9FFF)
        || (cp >= 0x3040 && cp <= 0x30FF);
}

bool isRtlChar(char32_t cp)
{
    return (cp >= 0x0590 && cp <= 0x08FF)
        || (cp >= 0xFB1D && cp <= 0xFDFF)
        || (cp >= 0xFE70 && cp <= 0xFEFC);
}

bool isArabicChar(char32_t cp)
{
    return (cp >= 0x0600 && cp <= 0x06FF)
        || (cp >= 0x0750 && cp <= 0x077F)
        || (cp >= 0x08A0 && cp <= 0x08FF)
        || (cp >= 0xFB50 && cp <= 0xFDFF)
        || (cp >= 0xFE70 && cp <= 0xFEFC);
}

bool containsCjk(const QString &s)
{
    for (char32_t cp : s.toUcs4())
        if (isCjkChar(cp))
            return true;
    return false;
}

bool containsHanKana(const QString &s)
{
    for (char32_t cp : s.toUcs4())
        if (isHanKanaChar(cp))
            return true;
    return false;
}

bool containsRtl(const QString &s)
{
    for (char32_t cp : s.toUcs4())
        if (isRtlChar(cp))
            return true;
    return false;
}

bool containsArabic(const QString &s)
{
    for (char32_t cp : s.toUcs4())
        if (isArabicChar(cp))
            return true;
    return false;
}

bool detectRtlDirection(const QString &s)
{
    int rtl = 0;
    int latin = 0;
    for (char32_t cp : s.toUcs4()) {
        if (cp >= 0x0590 && cp <= 0x08FF)
            ++rtl;
        else if ((cp >= 'A' && cp <= 'Z') || (cp >= 'a' && cp <= 'z') || (cp >= 0x00C0 && cp <= 0x024F))
            ++latin;
    }
    return rtl > 0 && rtl >= latin;
}

int nonSpaceCodePoints(const QString &s)
{
    int count = 0;
    for (char32_t cp : s.toUcs4()) {
        if (!QChar::isSpace(cp))
            ++count;
    }
    return count;
}

// O(W * H) 3-pass sliding-window box blur (approximates Gaussian to <1%,
// completely independent of blur radius, ~50x faster than naive convolution).
void gaussianBlurAlphaSprite(QImage &img, double sigma)
{
    if (sigma <= 0.25 || img.isNull())
        return;
    const int w = img.width();
    const int h = img.height();
    const int r = std::clamp(static_cast<int>(std::round(std::sqrt((12.0 * sigma * sigma) / 3.0 + 1.0) * 0.5)), 1, 40);
    const float invWindow = 1.0f / static_cast<float>(2 * r + 1);

    QVector<float> a(w * h, 0.0f);
    QVector<float> b(w * h, 0.0f);
    for (int y = 0; y < h; ++y) {
        const uchar *row = img.constScanLine(y);
        for (int x = 0; x < w; ++x)
            a[y * w + x] = static_cast<float>(row[x * 4 + 3]) / 255.0f;
    }

    for (int pass = 0; pass < 3; ++pass) {
        // Horizontal sliding box pass: a -> b
        for (int y = 0; y < h; ++y) {
            const float *srcRow = a.constData() + y * w;
            float *dstRow = b.data() + y * w;
            float sum = 0.0f;
            for (int k = 0; k <= r && k < w; ++k)
                sum += srcRow[k];
            for (int x = 0; x < w; ++x) {
                dstRow[x] = sum * invWindow;
                const int addX = x + r + 1;
                const int subX = x - r;
                if (addX < w)
                    sum += srcRow[addX];
                if (subX >= 0)
                    sum -= srcRow[subX];
            }
        }
        // Vertical sliding box pass: b -> a
        for (int x = 0; x < w; ++x) {
            float sum = 0.0f;
            for (int k = 0; k <= r && k < h; ++k)
                sum += b[k * w + x];
            for (int y = 0; y < h; ++y) {
                a[y * w + x] = sum * invWindow;
                const int addY = y + r + 1;
                const int subY = y - r;
                if (addY < h)
                    sum += b[addY * w + x];
                if (subY >= 0)
                    sum -= b[subY * w + x];
            }
        }
    }

    for (int y = 0; y < h; ++y) {
        uchar *row = img.scanLine(y);
        const float *srcRow = a.constData() + y * w;
        for (int x = 0; x < w; ++x) {
            // Match CSS text-shadow: 0 0 0.28em rgba(255, 255, 255, 0.75)
            const uchar alpha = static_cast<uchar>(std::clamp(srcRow[x] * 0.75f * 255.0f, 0.0f, 255.0f));
            row[x * 4 + 0] = alpha;
            row[x * 4 + 1] = alpha;
            row[x * 4 + 2] = alpha;
            row[x * 4 + 3] = alpha;
        }
    }
}

// --- Custom GPU QSGMaterial / QSGMaterialShader ---

struct LyricVertex {
    float x;
    float y;
    float u;
    float v;
    float localX;
    float fillStart;
    float fadeWidth;
    float isGlow;
    float alpha;
};

static const QSGGeometry::AttributeSet &lyricAttributeSet()
{
    static QSGGeometry::Attribute attrs[] = {
        QSGGeometry::Attribute::createWithAttributeType(0, 2, QSGGeometry::FloatType, QSGGeometry::PositionAttribute),
        QSGGeometry::Attribute::createWithAttributeType(1, 2, QSGGeometry::FloatType, QSGGeometry::TexCoordAttribute),
        QSGGeometry::Attribute::createWithAttributeType(2, 4, QSGGeometry::FloatType, QSGGeometry::UnknownAttribute),
        QSGGeometry::Attribute::createWithAttributeType(3, 1, QSGGeometry::FloatType, QSGGeometry::UnknownAttribute),
    };
    static QSGGeometry::AttributeSet set = { 4, sizeof(LyricVertex), attrs };
    return set;
}

class WordSweepMaterial : public QSGMaterial
{
public:
    WordSweepMaterial()
    {
        setFlag(Blending, true);
        setFlag(RequiresFullMatrix, true);
    }

    ~WordSweepMaterial() override
    {
        delete texture;
    }

    QSGMaterialType *type() const override
    {
        static QSGMaterialType t;
        return &t;
    }

    QSGMaterialShader *createShader(QSGRendererInterface::RenderMode) const override;

    int compare(const QSGMaterial *other) const override
    {
        const auto *o = static_cast<const WordSweepMaterial *>(other);
        if (texture != o->texture)
            return texture < o->texture ? -1 : 1;
        if (brightAlpha != o->brightAlpha)
            return brightAlpha < o->brightAlpha ? -1 : 1;
        if (darkAlpha != o->darkAlpha)
            return darkAlpha < o->darkAlpha ? -1 : 1;
        return 0;
    }

    QSGTexture *texture = nullptr;
    float brightAlpha = 1.0f;
    float darkAlpha = 0.4f;
};

class WordSweepShader : public QSGMaterialShader
{
public:
    WordSweepShader()
    {
        setShaderFileName(VertexStage, QStringLiteral(":/shaders/word_sweep.vert.qsb"));
        setShaderFileName(FragmentStage, QStringLiteral(":/shaders/word_sweep.frag.qsb"));
    }

    bool updateUniformData(RenderState &state,
                           QSGMaterial *newMaterial,
                           QSGMaterial *oldMaterial) override
    {
        bool changed = false;
        QByteArray *buf = state.uniformData();
        Q_ASSERT(buf->size() >= 76);

        if (state.isMatrixDirty()) {
            const QMatrix4x4 m = state.combinedMatrix();
            std::memcpy(buf->data(), m.constData(), 64);
            changed = true;
        }
        if (state.isOpacityDirty()) {
            const float op = state.opacity();
            std::memcpy(buf->data() + 64, &op, 4);
            changed = true;
        }

        const auto *mat = static_cast<WordSweepMaterial *>(newMaterial);
        const auto *old = static_cast<WordSweepMaterial *>(oldMaterial);
        if (!old || old->brightAlpha != mat->brightAlpha) {
            std::memcpy(buf->data() + 68, &mat->brightAlpha, 4);
            changed = true;
        }
        if (!old || old->darkAlpha != mat->darkAlpha) {
            std::memcpy(buf->data() + 72, &mat->darkAlpha, 4);
            changed = true;
        }
        return changed;
    }

    void updateSampledImage(RenderState &state,
                            int binding,
                            QSGTexture **texture,
                            QSGMaterial *newMaterial,
                            QSGMaterial *) override
    {
        if (binding != 1)
            return;
        auto *mat = static_cast<WordSweepMaterial *>(newMaterial);
        if (mat->texture) {
            mat->texture->commitTextureOperations(state.rhi(), state.resourceUpdateBatch());
            *texture = mat->texture;
        }
    }
};

QSGMaterialShader *WordSweepMaterial::createShader(QSGRendererInterface::RenderMode) const
{
    return new WordSweepShader();
}

} // namespace

// --- LyricLineItem ---

LyricLineItem::LyricLineItem(QQuickItem *parent)
    : QQuickItem(parent)
{
    setFlag(ItemHasContents, true);
    m_atlasDebounce.setSingleShot(true);
    m_atlasDebounce.setInterval(90);
    connect(&m_atlasDebounce, &QTimer::timeout, this, [this]() {
        m_layoutDirty = true;
        m_atlasImageDirty = true;
        m_atlasTextureDirty = true;
        m_geomDirty = true;
        polish();
        update();
    });
}

void LyricLineItem::setText(const QString &t)
{
    if (m_text == t)
        return;
    m_text = t;
    markLayoutDirty();
}

void LyricLineItem::setWords(const QVariantList &w)
{
    m_words = w;
    m_parsedWords.clear();
    m_parsedWords.reserve(w.size());
    for (const QVariant &v : w) {
        const QVariantMap map = v.toMap();
        WordData wd;
        wd.text = map.value(QStringLiteral("text")).toString();
        wd.start = map.value(QStringLiteral("time")).toDouble();
        wd.end = map.value(QStringLiteral("end")).toDouble();
        if (wd.end < wd.start)
            wd.end = wd.start;
        wd.trimmedLen = nonSpaceCodePoints(wd.text);
        wd.rtl = containsRtl(wd.text);
        m_parsedWords.append(wd);
    }
    markLayoutDirty();
}

void LyricLineItem::setFontFamily(const QString &f)
{
    if (m_fontFamily == f)
        return;
    m_fontFamily = f;
    markLayoutDirty();
}

void LyricLineItem::setArabicFontFamily(const QString &f)
{
    if (m_arabicFontFamily == f)
        return;
    m_arabicFontFamily = f;
    markLayoutDirty();
}

void LyricLineItem::setFontSize(qreal s)
{
    if (qFuzzyCompare(m_fontSize, s))
        return;
    m_fontSize = s;
    if (isComponentComplete() && !m_atlasImage.isNull() && m_bakedFontSize > 0.0) {
        // Live resize: scale baked GPU quads smoothly at 120fps, re-bake crisp Retina once settled.
        m_geomDirty = true;
        m_atlasDebounce.start();
        update();
        return;
    }
    markLayoutDirty();
}

void LyricLineItem::setLineHeightFactor(qreal f)
{
    if (qFuzzyCompare(m_lineHeightFactor, f))
        return;
    m_lineHeightFactor = f;
    markLayoutDirty();
}

void LyricLineItem::setLineWidth(qreal w)
{
    const qreal clamped = std::max<qreal>(40.0, w);
    if (qFuzzyCompare(m_lineWidth, clamped))
        return;
    m_lineWidth = clamped;
    if (isComponentComplete() && !m_atlasImage.isNull() && m_bakedFontSize > 0.0) {
        m_geomDirty = true;
        m_atlasDebounce.start();
        update();
        return;
    }
    markLayoutDirty();
}

void LyricLineItem::setPadding(qreal p)
{
    if (qFuzzyCompare(m_padding, p))
        return;
    m_padding = std::max<qreal>(0.0, p);
    markLayoutDirty();
}

void LyricLineItem::setRightAligned(bool r)
{
    if (m_rightAligned == r)
        return;
    m_rightAligned = r;
    markLayoutDirty();
}

void LyricLineItem::setBackgroundLine(bool b)
{
    if (m_backgroundLine == b)
        return;
    m_backgroundLine = b;
    markLayoutDirty();
}

void LyricLineItem::setDpr(qreal d)
{
    const qreal clamped = std::clamp<qreal>(d, 1.0, 3.0);
    if (qFuzzyCompare(m_dpr, clamped))
        return;
    m_dpr = clamped;
    markLayoutDirty();
}

void LyricLineItem::componentComplete()
{
    QQuickItem::componentComplete();
    if (m_layoutDirty || m_atlasImageDirty) {
        ensureLayout();
        ensureAtlas();
        update();
    }
}

void LyricLineItem::updatePolish()
{
    if (m_layoutDirty || m_atlasImageDirty) {
        ensureLayout();
        ensureAtlas();
        update();
    }
}

void LyricLineItem::markLayoutDirty()
{
    m_layoutDirty = true;
    m_atlasImageDirty = true;
    m_atlasTextureDirty = true;
    m_geomDirty = true;
    if (isComponentComplete()) {
        polish();
        update();
    }
}

void LyricLineItem::buildSegmentsForRun(VisualRun &run, const QVector<int> &wordLengths)
{
    run.segments.clear();
    run.fillEnd = 0.0;
    if (run.wordIndices.isEmpty() || m_parsedWords.isEmpty())
        return;

    struct Checkpoint {
        double time;
        double end;
        double endpoint;
        int letters;
        int wordLength;
    };
    QVector<Checkpoint> checkpoints;
    for (int i = 0; i < run.wordIndices.size(); ++i) {
        const int wi = run.wordIndices[i];
        const WordData &w = m_parsedWords[wi];
        const double endpoint = run.wordOffsets[i] + run.wordWidths[i];
        const int wl = (wi < wordLengths.size()) ? wordLengths[wi] : w.trimmedLen;
        if (!checkpoints.isEmpty()
            && checkpoints.last().time == w.start
            && checkpoints.last().end == w.end) {
            checkpoints.last().endpoint = endpoint;
            checkpoints.last().letters += w.trimmedLen;
            checkpoints.last().wordLength = std::max(checkpoints.last().wordLength, wl);
        } else {
            checkpoints.append({w.start, w.end, endpoint, w.trimmedLen, wl});
        }
    }

    for (int i = 0; i < checkpoints.size(); ++i) {
        const Checkpoint &cp = checkpoints[i];
        double from = 0.0;
        if (!run.segments.isEmpty()) {
            const FillSegment &prev = run.segments.last();
            from = prev.duration > 0.0
                ? prev.from + (prev.to - prev.from) * clamp01((cp.time - prev.time) / prev.duration)
                : prev.to;
        }
        const bool isFinal = (i == checkpoints.size() - 1);
        const double factor = isFinal
            ? 1.0
            : (cp.wordLength > 0 && cp.wordLength < 3)
                ? 0.5
                : (cp.letters < 3)
                    ? 0.25
                    : 0.12;
        const double to = std::max(from, cp.endpoint + m_fadeWidth * factor);
        const double dur = std::max(0.0, cp.end - cp.time);
        run.segments.append({cp.time, from, to, dur});
    }
    if (!run.segments.isEmpty())
        run.fillEnd = run.segments.last().time + run.segments.last().duration;
}

double LyricLineItem::wordFillFrontierFor(const VisualRun &run, double position) const
{
    for (int i = run.segments.size() - 1; i >= 0; --i) {
        const FillSegment &seg = run.segments[i];
        if (position < seg.time)
            continue;
        return seg.duration > 0.0
            ? seg.from + (seg.to - seg.from) * clamp01((position - seg.time) / seg.duration)
            : seg.to;
    }
    return 0.0;
}

double LyricLineItem::lineFillFrontierFor(const VisualRun &run,
                                          double position,
                                          bool hasAccelWindow,
                                          double accelStart,
                                          double accelEnd) const
{
    const double progress = position + kAnimationHeadstart;
    const double natural = wordFillFrontierFor(run, progress);
    if (!hasAccelWindow)
        return natural;

    const double from = wordFillFrontierFor(run, accelStart + kAnimationHeadstart);
    const double full = run.totalWidth + m_fadeWidth;
    if (from >= full)
        return natural;
    if (position < accelStart)
        return natural;
    const double dur = std::max(0.001, accelEnd - accelStart);
    return from + (full - from) * clamp01((position - accelStart) / dur);
}

void LyricLineItem::ensureLayout()
{
    if (!m_layoutDirty)
        return;
    m_layoutDirty = false;
    m_pieces.clear();
    m_runs.clear();

    QString fullText = m_text;
    if (fullText.isEmpty() && !m_parsedWords.isEmpty()) {
        for (const auto &w : m_parsedWords)
            fullText += w.text;
    }
    m_rtl = detectRtlDirection(fullText);
    m_arabic = containsArabic(fullText);

    QFont font(m_arabic ? m_arabicFontFamily : m_fontFamily);
    font.setPixelSize(std::max(10, static_cast<int>(std::round(m_fontSize))));
    font.setWeight(m_backgroundLine ? QFont::DemiBold : QFont::Bold);
    font.setHintingPreference(QFont::PreferNoHinting);

    const QFontMetricsF fm(font);
    const double rowHeight = m_fontSize * m_lineHeightFactor;
    m_baselineInRow = (rowHeight - (fm.ascent() + fm.descent())) * 0.5 + fm.ascent();
    m_fadeWidth = rowHeight * kWordFadeWidth;

    // Build effective word list (timed words, or plain fallback tokens)
    QVector<WordData> words = m_parsedWords;
    const bool timed = !words.isEmpty();
    if (!timed && !fullText.isEmpty()) {
        // Split into whitespace-preserving tokens for clean wrapping
        int pos = 0;
        while (pos < fullText.size()) {
            int next = pos;
            while (next < fullText.size() && !fullText[next].isSpace())
                ++next;
            while (next < fullText.size() && fullText[next].isSpace())
                ++next;
            WordData wd;
            wd.text = fullText.mid(pos, next - pos);
            wd.trimmedLen = nonSpaceCodePoints(wd.text);
            wd.rtl = containsRtl(wd.text);
            words.append(wd);
            pos = next;
        }
    }

    // Strip outer parentheses from background vocals (e.g. "(blur into gold)" -> "blur into gold")
    if (m_backgroundLine && !words.isEmpty()) {
        QString &first = words.first().text;
        int lead = 0;
        while (lead < first.size() && first[lead].isSpace())
            ++lead;
        if (lead < first.size() && (first[lead] == QLatin1Char('(') || first[lead] == QChar(0xFF08))) {
            first.remove(lead, 1);
            words.first().trimmedLen = nonSpaceCodePoints(first);
        }
        QString &last = words.last().text;
        int trail = last.size() - 1;
        while (trail >= 0 && last[trail].isSpace())
            --trail;
        if (trail >= 0 && (last[trail] == QLatin1Char(')') || last[trail] == QChar(0xFF09))) {
            last.remove(trail, 1);
            words.last().trimmedLen = nonSpaceCodePoints(last);
        }
    }

    if (words.isEmpty()) {
        m_contentHeight = rowHeight;
        m_atlasImage = QImage();
        emit contentHeightChanged();
        return;
    }

    // 1. Group words into chunks (exact port of chunkLyricWords, lines 1075-1106)
    QVector<QVector<int>> chunks;
    QVector<int> group;
    auto flushGroup = [&]() {
        if (!group.isEmpty()) {
            chunks.append(group);
            group.clear();
        }
    };
    for (int i = 0; i < words.size(); ++i) {
        const QString &t = words[i].text;
        const bool blank = t.trimmed().isEmpty();
        const bool hk = containsHanKana(t);
        const bool leadSpace = !t.isEmpty() && t.at(0).isSpace();
        if (blank || hk || leadSpace)
            flushGroup();
        if (blank || hk) {
            chunks.append(QVector<int>{i});
            continue;
        }
        group.append(i);
        if (!t.isEmpty() && t.at(t.size() - 1).isSpace())
            flushGroup();
    }
    flushGroup();

    // Precompute containing word lengths for feather-band lead factors
    QVector<int> wordLengths(words.size(), 0);
    for (const auto &chunk : chunks) {
        int totalChars = 0;
        for (int wi : chunk)
            totalChars += words[wi].trimmedLen;
        for (int wi : chunk)
            wordLengths[wi] = totalChars;
    }

    // 2. Wrap chunks into visual rows and create GlyphPieces
    double cursorX = 0.0;
    int runIdx = 0;
    m_runs.append(VisualRun{});

    for (const auto &chunk : chunks) {
        // Measure whole chunk width (for unbreakable wrap check)
        double chunkWidth = 0.0;
        QString mergedText;
        double chunkStart = 1e18;
        double chunkEnd = -1e18;
        int charTotal = 0;
        for (int wi : chunk) {
            chunkWidth += fm.horizontalAdvance(words[wi].text);
            mergedText += words[wi].text;
            chunkStart = std::min(chunkStart, words[wi].start);
            chunkEnd = std::max(chunkEnd, words[wi].end);
            charTotal += words[wi].trimmedLen;
        }

        // Trim trailing whitespace width when deciding wrap
        const QString trimmedRight = mergedText;
        double visibleChunkWidth = chunkWidth;
        if (!trimmedRight.isEmpty() && trimmedRight.at(trimmedRight.size() - 1).isSpace()) {
            visibleChunkWidth = fm.horizontalAdvance(trimmedRight.trimmed());
        }

        if (cursorX > 0.0 && cursorX + visibleChunkWidth > m_lineWidth) {
            m_runs[runIdx].totalWidth = cursorX;
            ++runIdx;
            m_runs.append(VisualRun{});
            cursorX = 0.0;
        }

        const bool cjk = containsCjk(mergedText);
        const bool rtlChunk = containsRtl(mergedText);
        const double chunkDur = std::max(0.0, chunkEnd - chunkStart);
        const bool emphasize = timed && !m_backgroundLine && !rtlChunk
            && charTotal >= 1 && charTotal <= 7 && chunkDur >= 1.0;

        EmphasisParams chunkParams;
        double chunkStaggerMs = 0.0;
        if (emphasize) {
            const int anchor = std::max(1, charTotal);
            const double response = std::clamp(chunkDur, 0.001, 3.0);
            const double perCharDelay = std::min(0.4, (0.4 * chunkDur) / anchor);
            const double hold = (2.0 * chunkDur) / anchor;
            const double ramp = std::clamp(chunkDur, 1.0, 2.0) - 1.0;
            chunkParams.valid = true;
            chunkParams.cjk = cjk;
            chunkParams.emphasis = true;
            chunkParams.start = chunkStart;
            chunkParams.scaleDelta = 0.14 * ramp;
            chunkParams.liftExtra = 1.5 * ramp;
            chunkParams.glow = 0.4 * ramp;
            chunkParams.glowOff = chunkDur;
            chunkParams.spanDuration = std::max(hold + response * 2.0, cjk ? 2.5 : 0.0);
            chunkParams.hold = hold;
            chunkParams.response = response;
            chunkParams.response2 = response;
            chunkStaggerMs = perCharDelay * 1000.0;
        }

        int charOffset = 0;
        const double avgAdvance = charTotal > 0
            ? fm.horizontalAdvance(mergedText.trimmed()) / charTotal
            : 0.0;

        for (int wi : chunk) {
            const WordData &w = words[wi];
            // Strip leading spaces at start of a wrapped row
            QString drawText = w.text;
            if (cursorX == 0.0 && !drawText.isEmpty() && drawText.at(0).isSpace())
                drawText = drawText.mid(1);
            const double wordAdv = fm.horizontalAdvance(drawText);
            const double rowY = runIdx * rowHeight;

            VisualRun &run = m_runs[runIdx];
            run.wordIndices.append(wi);
            run.wordOffsets.append(cursorX);
            run.wordWidths.append(wordAdv);

            const bool cjkRise = timed && !emphasize && !w.rtl && containsCjk(drawText) && w.trimmedLen > 1;

            if (emphasize || cjkRise) {
                EmphasisParams pieceParams = chunkParams;
                double delayBase = 0.0;
                double delayStep = 0.0;
                if (emphasize) {
                    delayBase = (chunkStart - w.start) * 1000.0;
                    delayStep = chunkStaggerMs;
                } else {
                    const double durSec = std::max(0.0, w.end - w.start);
                    const int cnt = std::max(1, w.trimmedLen);
                    const double stag = (durSec * 1000.0 / cnt) * 0.4;
                    delayStep = std::min({stag, 50.0, 200.0 / cnt});
                    delayBase = delayStep;
                    const double hold = (2.0 * durSec) / cnt;
                    const double resp = std::min(3.0, std::max(0.001, durSec));
                    pieceParams.valid = true;
                    pieceParams.cjk = true;
                    pieceParams.emphasis = false;
                    pieceParams.start = w.start;
                    pieceParams.hold = hold;
                    pieceParams.response = resp;
                    pieceParams.response2 = std::max(1.25 * resp, 0.001);
                    pieceParams.spanDuration = std::max(hold + resp * 2.0, 3.0);
                }

                // Split into individual codepoints preserving kerning via prefix advances
                const auto ucs = drawText.toUcs4();
                QString prefix;
                double prevAdv = 0.0;
                int localCharIdx = 0;
                for (char32_t cp : ucs) {
                    const QString ch = QString::fromUcs4(&cp, 1);
                    prefix += ch;
                    const double nextAdv = fm.horizontalAdvance(prefix);
                    const double chW = std::max(0.0, nextAdv - prevAdv);
                    if (!QChar::isSpace(cp)) {
                        const int globalCharIdx = charOffset + localCharIdx;
                        GlyphPiece p;
                        p.text = ch;
                        p.wordIndex = wi;
                        p.runIndex = runIdx;
                        p.x = cursorX + prevAdv;
                        p.y = rowY;
                        p.width = chW;
                        p.height = rowHeight;
                        p.runOffset = cursorX + prevAdv;
                        p.rtl = w.rtl;
                        p.hasCharMotion = true;
                        p.wordStart = w.start;
                        p.charOffset = (globalCharIdx - (std::max(1, charTotal) - 1) * 0.5) * 0.5;
                        p.avgAdvance = avgAdvance > 0.0 ? avgAdvance : chW;
                        p.delayMs = delayBase + (emphasize ? (globalCharIdx + 1) : globalCharIdx) * delayStep;
                        p.params = pieceParams;
                        p.hasGlow = pieceParams.glow > 0.0;
                        m_pieces.append(p);
                        ++localCharIdx;
                    }
                    prevAdv = nextAdv;
                }
                charOffset += localCharIdx;
            } else if (!drawText.trimmed().isEmpty()) {
                GlyphPiece p;
                p.text = drawText;
                p.wordIndex = wi;
                p.runIndex = runIdx;
                p.x = cursorX;
                p.y = rowY;
                p.width = wordAdv;
                p.height = rowHeight;
                p.runOffset = cursorX;
                p.rtl = w.rtl;
                p.hasCharMotion = false;
                p.wordStart = w.start;
                m_pieces.append(p);
                charOffset += w.trimmedLen;
            }
            cursorX += wordAdv;
        }
    }
    m_runs[runIdx].totalWidth = cursorX;

    // Right-align rows for duets or RTL lines
    const bool alignRight = m_rightAligned || m_rtl;
    if (alignRight) {
        for (int r = 0; r < m_runs.size(); ++r) {
            // Compute visual trailing trim so right edge sits flush
            const double shift = std::max(0.0, m_lineWidth - m_runs[r].totalWidth);
            for (auto &p : m_pieces) {
                if (p.runIndex == r)
                    p.x += shift;
            }
        }
    }

    // Build exact Apple Music karaoke segments for each visual row
    if (timed) {
        for (auto &run : m_runs)
            buildSegmentsForRun(run, wordLengths);
    }

    const qreal newContentH = std::max<qreal>(rowHeight, m_runs.size() * rowHeight);
    if (!qFuzzyCompare(m_contentHeight, newContentH)) {
        m_contentHeight = newContentH;
        emit contentHeightChanged();
    }

    m_atlasImageDirty = true;
    m_atlasTextureDirty = true;
    m_geomDirty = true;
    m_bakedFontSize = m_fontSize;
    emit layoutChanged();
    if (m_lastPosition > -1e8)
        updatePlayback(m_lastPosition, 0.0, m_brightAlpha, m_darkAlpha, m_lastActive, false, 0.0, 0.0);
}

void LyricLineItem::ensureAtlas()
{
    ensureLayout();
    if (!m_atlasImageDirty)
        return;
    m_atlasImageDirty = false;
    if (m_pieces.isEmpty()) {
        m_atlasImage = QImage();
        return;
    }

    QFont font(m_arabic ? m_arabicFontFamily : m_fontFamily);
    font.setPixelSize(std::max(10, static_cast<int>(std::round(m_fontSize))));
    font.setWeight(m_backgroundLine ? QFont::DemiBold : QFont::Bold);
    font.setHintingPreference(QFont::PreferNoHinting);
    const QFontMetricsF fm(font);
    const double baselineInRow = m_baselineInRow;

    // Shelf-pack all pieces (plus pre-blurred glow sprites) into one Retina atlas
    const double dpr = m_dpr;
    const int glyphPadPx = static_cast<int>(std::ceil(4.0 * dpr));
    const double glowSigmaCss = m_fontSize * 0.14; // matches CSS 0.28em shadow blur radius
    const int glowPadPx = static_cast<int>(std::ceil(glowSigmaCss * 2.8 * dpr));
    const int maxAtlasW = std::max(512, static_cast<int>(std::ceil(std::max(m_lineWidth, 640.0) * dpr)));

    struct PackSlot {
        int pieceIndex;
        bool isGlow;
        int ax, ay, aw, ah;
        QRectF tightCss;
    };
    QVector<PackSlot> slotsList;
    slotsList.reserve(m_pieces.size() * 2);

    int shelfX = 2;
    int shelfY = 2;
    int shelfH = 0;

    auto allocateSlot = [&](int wPx, int hPx, int &outX, int &outY) {
        if (shelfX + wPx + 2 > maxAtlasW) {
            shelfX = 2;
            shelfY += shelfH + 2;
            shelfH = 0;
        }
        outX = shelfX;
        outY = shelfY;
        shelfX += wPx + 2;
        shelfH = std::max(shelfH, hPx);
    };

    for (int i = 0; i < m_pieces.size(); ++i) {
        const GlyphPiece &p = m_pieces[i];
        const QRectF br = fm.tightBoundingRect(p.text);
        const double minX = std::min(0.0, br.left()) - 2.0;
        const double maxX = std::max(p.width, br.right()) + 2.0;
        const double minY = std::min(0.0, baselineInRow + br.top()) - 2.0;
        const double maxY = std::max(p.height, baselineInRow + br.bottom()) + 2.0;
        const QRectF tightCss(minX, minY, std::max(1.0, maxX - minX), std::max(1.0, maxY - minY));

        const int wPx = static_cast<int>(std::ceil(tightCss.width() * dpr)) + glyphPadPx * 2;
        const int hPx = static_cast<int>(std::ceil(tightCss.height() * dpr)) + glyphPadPx * 2;
        int ax = 0, ay = 0;
        allocateSlot(wPx, hPx, ax, ay);
        slotsList.append({i, false, ax, ay, wPx, hPx, tightCss});

        if (p.hasGlow) {
            const int gwPx = static_cast<int>(std::ceil(tightCss.width() * dpr)) + glowPadPx * 2;
            const int ghPx = static_cast<int>(std::ceil(tightCss.height() * dpr)) + glowPadPx * 2;
            int gx = 0, gy = 0;
            allocateSlot(gwPx, ghPx, gx, gy);
            slotsList.append({i, true, gx, gy, gwPx, ghPx, tightCss});
        }
    }

    const int atlasW = std::min(maxAtlasW, std::max(16, (shelfY == 2 ? shelfX + 2 : maxAtlasW)));
    const int atlasH = std::max(16, shelfY + shelfH + 2);

    m_atlasImage = QImage(atlasW, atlasH, QImage::Format_RGBA8888_Premultiplied);
    m_atlasImage.fill(Qt::transparent);

    QPainter painter(&m_atlasImage);
    painter.setRenderHint(QPainter::Antialiasing, true);
    painter.setRenderHint(QPainter::TextAntialiasing, true);
    painter.setFont(font);
    painter.setPen(Qt::white);

    for (const PackSlot &slot : slotsList) {
        GlyphPiece &p = m_pieces[slot.pieceIndex];
        if (!slot.isGlow) {
            painter.save();
            painter.translate(slot.ax + glyphPadPx, slot.ay + glyphPadPx);
            painter.scale(dpr, dpr);
            painter.drawText(QPointF(-slot.tightCss.left(), baselineInRow - slot.tightCss.top()), p.text);
            painter.restore();

            const double padCss = glyphPadPx / dpr;
            p.drawRect = QRectF(slot.tightCss.left() - padCss,
                                slot.tightCss.top() - padCss,
                                slot.aw / dpr,
                                slot.ah / dpr);
            p.uvRect = QRectF(static_cast<double>(slot.ax) / atlasW,
                              static_cast<double>(slot.ay) / atlasH,
                              static_cast<double>(slot.aw) / atlasW,
                              static_cast<double>(slot.ah) / atlasH);
        } else {
            QImage glowImg(slot.aw, slot.ah, QImage::Format_RGBA8888_Premultiplied);
            glowImg.fill(Qt::transparent);
            {
                QPainter gp(&glowImg);
                gp.setRenderHint(QPainter::Antialiasing, true);
                gp.setRenderHint(QPainter::TextAntialiasing, true);
                gp.setFont(font);
                gp.setPen(Qt::white);
                gp.translate(glowPadPx, glowPadPx);
                gp.scale(dpr, dpr);
                gp.drawText(QPointF(-slot.tightCss.left(), baselineInRow - slot.tightCss.top()), p.text);
            }
            gaussianBlurAlphaSprite(glowImg, glowSigmaCss * dpr);
            painter.drawImage(slot.ax, slot.ay, glowImg);

            const double padCss = glowPadPx / dpr;
            p.glowDrawRect = QRectF(slot.tightCss.left() - padCss,
                                    slot.tightCss.top() - padCss,
                                    slot.aw / dpr,
                                    slot.ah / dpr);
            p.glowUvRect = QRectF(static_cast<double>(slot.ax) / atlasW,
                                  static_cast<double>(slot.ay) / atlasH,
                                  static_cast<double>(slot.aw) / atlasW,
                                  static_cast<double>(slot.ah) / atlasH);
        }
    }
    painter.end();

    m_atlasTextureDirty = true;
    m_geomDirty = true;
}

double LyricLineItem::updatePlayback(double position,
                                     double dt,
                                     double brightAlpha,
                                     double darkAlpha,
                                     bool active,
                                     bool hasAccelWindow,
                                     double accelStart,
                                     double accelEnd)
{
    ensureLayout();
    m_lastPosition = position;
    m_lastActive = active;
    m_hasSettlingMotion = false;

    bool changed = false;
    if (std::abs(m_brightAlpha - brightAlpha) > 1e-4) {
        m_brightAlpha = brightAlpha;
        changed = true;
    }
    if (std::abs(m_darkAlpha - darkAlpha) > 1e-4) {
        m_darkAlpha = darkAlpha;
        changed = true;
    }

    if (m_parsedWords.isEmpty()) {
        // Line-synced (no word timings): uniform brightAlpha, zero lift
        for (auto &p : m_pieces) {
            if (p.fillStart != p.width || p.dy != 0.0 || p.dx != 0.0 || p.scale != 1.0) {
                p.fillStart = p.width;
                p.dx = 0.0;
                p.dy = 0.0;
                p.scale = 1.0;
                p.glowOpacity = 0.0;
                changed = true;
            }
        }
        if (changed) {
            m_geomDirty = true;
            update();
        }
        return 0.0;
    }

    // 1. Compute per-visual-row karaoke frontiers
    QVector<double> frontiers(m_runs.size(), 0.0);
    double maxFillEnd = 0.0;
    for (int r = 0; r < m_runs.size(); ++r) {
        frontiers[r] = lineFillFrontierFor(m_runs[r], position, hasAccelWindow, accelStart, accelEnd);
        double fe = m_runs[r].fillEnd > 0.0 ? std::max(0.0, m_runs[r].fillEnd - kAnimationHeadstart) : 0.0;
        if (hasAccelWindow)
            fe = accelEnd;
        maxFillEnd = std::max(maxFillEnd, fe);
    }

    // 2. Update every word/glyph piece's fill, lift, emphasis scale, spread, and glow.
    //    When a line deactivates, ease words smoothly back to rest (never teleporting!).
    const double effPos = position + kAnimationHeadstart;
    const double clampedDt = std::clamp(dt, 0.0, 0.05);
    const double settleDecay = clampedDt > 0.0 ? std::exp(-clampedDt / 0.28) : 1.0;

    for (auto &p : m_pieces) {
        const double rawFill = frontiers[p.runIndex] - p.runOffset - m_fadeWidth;
        const double fill = std::clamp(rawFill, -m_fadeWidth, p.width);

        double dx = p.dx;
        double dy = p.dy;
        double scale = p.scale;
        double glowOp = p.glowOpacity;

        if (active) {
            dx = 0.0;
            dy = 0.0;
            scale = 1.0;
            glowOp = 0.0;
            const double elapsedMs = (effPos - p.wordStart) * 1000.0;
            if (!p.hasCharMotion || !p.params.valid) {
                dy = elapsedMs <= 0.0 ? 0.0 : wordRiseOffset(elapsedMs);
            } else {
                const EmphasisParams &ep = p.params;
                const double spanMs = ep.spanDuration * 1000.0;
                const double local = elapsedMs - p.delayMs;

                if (ep.glow > 0.0) {
                    const double t = effPos - ep.start;
                    glowOp = ep.glow * std::max(0.0,
                        springProgress(t, ep.response) - syllableSpringProgress(t - ep.glowOff));
                }

                if (local >= spanMs) {
                    dy = kWordRisePeak;
                } else if (local > 0.0) {
                    const double time = local / 1000.0;
                    const double s0 = springProgress(time, ep.response);
                    const double s1 = springProgress(time - ep.hold, ep.response2);
                    const double s11 = ep.cjk ? syllableSpringProgress(time) : s0;
                    const double pulse = ep.emphasis ? std::max(0.0, s0 - s1) : 0.0;
                    scale = (ep.scaleDelta > 0.0 && pulse > 0.0)
                        ? std::pow(1.0 + ep.scaleDelta, pulse)
                        : 1.0;
                    dy = kWordRisePeak * (s11 + ep.liftExtra * pulse);
                    dx = p.charOffset * ep.scaleDelta * pulse * p.avgAdvance;
                }
            }
        } else {
            dx = p.dx * settleDecay;
            dy = p.dy * settleDecay;
            scale = 1.0 + (p.scale - 1.0) * settleDecay;
            glowOp = p.glowOpacity * settleDecay;
            if (std::abs(dx) < 0.015) dx = 0.0;
            if (std::abs(dy) < 0.015) dy = 0.0;
            if (std::abs(scale - 1.0) < 0.0005) scale = 1.0;
            if (glowOp < 0.003) glowOp = 0.0;
            if (dx != 0.0 || dy != 0.0 || scale != 1.0 || glowOp != 0.0)
                m_hasSettlingMotion = true;
        }

        if (std::abs(p.fillStart - fill) > 0.02
            || std::abs(p.dx - dx) > 0.01
            || std::abs(p.dy - dy) > 0.01
            || std::abs(p.scale - scale) > 0.0005
            || std::abs(p.glowOpacity - glowOp) > 0.003) {
            p.fillStart = fill;
            p.dx = dx;
            p.dy = dy;
            p.scale = scale;
            p.glowOpacity = glowOp;
            changed = true;
        }
    }

    if (changed) {
        m_geomDirty = true;
        update();
    }
    return maxFillEnd;
}

QSGNode *LyricLineItem::updatePaintNode(QSGNode *oldNode, UpdatePaintNodeData *)
{
    if (m_atlasImage.isNull() || m_pieces.isEmpty()) {
        delete oldNode;
        return nullptr;
    }

    auto *node = static_cast<QSGGeometryNode *>(oldNode);
    WordSweepMaterial *mat = nullptr;
    if (!node) {
        node = new QSGGeometryNode();
        auto *geom = new QSGGeometry(lyricAttributeSet(), 0, 0);
        geom->setDrawingMode(QSGGeometry::DrawTriangles);
        node->setGeometry(geom);
        node->setFlag(QSGNode::OwnsGeometry);

        mat = new WordSweepMaterial();
        node->setMaterial(mat);
        node->setFlag(QSGNode::OwnsMaterial);
        m_atlasTextureDirty = true;
        m_geomDirty = true;
    } else {
        mat = static_cast<WordSweepMaterial *>(node->material());
    }

    if (m_atlasTextureDirty && window()) {
        delete mat->texture;
        mat->texture = window()->createTextureFromImage(m_atlasImage, QQuickWindow::TextureHasAlphaChannel);
        if (mat->texture) {
            mat->texture->setFiltering(QSGTexture::Linear);
            mat->texture->setHorizontalWrapMode(QSGTexture::ClampToEdge);
            mat->texture->setVerticalWrapMode(QSGTexture::ClampToEdge);
        }
        m_atlasTextureDirty = false;
        node->markDirty(QSGNode::DirtyMaterial);
    }

    const float bAlpha = static_cast<float>(m_brightAlpha);
    const float dAlpha = static_cast<float>(m_darkAlpha);
    if (mat->brightAlpha != bAlpha || mat->darkAlpha != dAlpha) {
        mat->brightAlpha = bAlpha;
        mat->darkAlpha = dAlpha;
        node->markDirty(QSGNode::DirtyMaterial);
    }

    if (m_geomDirty) {
        int quadCount = m_pieces.size();
        for (const auto &p : m_pieces) {
            if (p.hasGlow && p.glowOpacity > 0.002)
                ++quadCount;
        }

        QSGGeometry *geom = node->geometry();
        geom->allocate(quadCount * 4, quadCount * 6);
        auto *verts = static_cast<LyricVertex *>(geom->vertexData());
        quint16 *indices = geom->indexDataAsUShort();
        int q = 0;

        const double resizeScale = (m_bakedFontSize > 0.0) ? (m_fontSize / m_bakedFontSize) : 1.0;

        auto emitQuad = [&](const GlyphPiece &p, const QRectF &localRect, const QRectF &uv, bool isGlow, float alpha) {
            // Transform origin: 50% width, 80% height (matching styles.css:2026 & 2043)
            const double ox = p.width * 0.5;
            const double oy = p.height * 0.8;
            const double s = p.scale;
            const double baseX = (p.x + p.dx) * resizeScale;
            const double baseY = (p.y + p.dy) * resizeScale;

            const float x0 = static_cast<float>(m_padding + baseX + (ox + (localRect.left() - ox) * s) * resizeScale);
            const float y0 = static_cast<float>(m_padding + baseY + (oy + (localRect.top() - oy) * s) * resizeScale);
            const float x1 = static_cast<float>(m_padding + baseX + (ox + (localRect.right() - ox) * s) * resizeScale);
            const float y1 = static_cast<float>(m_padding + baseY + (oy + (localRect.bottom() - oy) * s) * resizeScale);

            const float u0 = static_cast<float>(uv.left());
            const float v0 = static_cast<float>(uv.top());
            const float u1 = static_cast<float>(uv.right());
            const float v1 = static_cast<float>(uv.bottom());

            // Sweep coordinate in piece-local space (flipped for RTL!)
            const float lx0 = static_cast<float>(p.rtl ? (p.width - localRect.left()) : localRect.left());
            const float lx1 = static_cast<float>(p.rtl ? (p.width - localRect.right()) : localRect.right());
            const float fs = static_cast<float>(p.fillStart);
            const float fw = static_cast<float>(m_fadeWidth);
            const float glowFlag = isGlow ? 1.0f : 0.0f;

            const int vb = q * 4;
            verts[vb + 0] = { x0, y0, u0, v0, lx0, fs, fw, glowFlag, alpha };
            verts[vb + 1] = { x1, y0, u1, v0, lx1, fs, fw, glowFlag, alpha };
            verts[vb + 2] = { x1, y1, u1, v1, lx1, fs, fw, glowFlag, alpha };
            verts[vb + 3] = { x0, y1, u0, v1, lx0, fs, fw, glowFlag, alpha };

            const int ib = q * 6;
            indices[ib + 0] = static_cast<quint16>(vb + 0);
            indices[ib + 1] = static_cast<quint16>(vb + 1);
            indices[ib + 2] = static_cast<quint16>(vb + 2);
            indices[ib + 3] = static_cast<quint16>(vb + 0);
            indices[ib + 4] = static_cast<quint16>(vb + 2);
            indices[ib + 5] = static_cast<quint16>(vb + 3);
            ++q;
        };

        // Pass 1: glow quads behind glyphs
        for (const auto &p : m_pieces) {
            if (p.hasGlow && p.glowOpacity > 0.002)
                emitQuad(p, p.glowDrawRect, p.glowUvRect, true, static_cast<float>(p.glowOpacity));
        }
        // Pass 2: word/glyph quads with karaoke sweep
        for (const auto &p : m_pieces)
            emitQuad(p, p.drawRect, p.uvRect, false, 1.0f);

        m_geomDirty = false;
        node->markDirty(QSGNode::DirtyGeometry);
    }

    return node;
}
