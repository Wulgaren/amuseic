#include "text_layout_metrics.h"

#include <QFontMetricsF>
#include <QTextLayout>
#include <QTextOption>
#include <algorithm>
#include <cmath>

static QFont makeYouLyFont(const QString &fontFamily, double fontSizePx, int fontWeight) {
    QFont f = fontFamily.isEmpty() ? QFontDatabase::systemFont(QFontDatabase::GeneralFont) : QFont(fontFamily);
    f.setPixelSize(std::max(1, static_cast<int>(std::lround(fontSizePx))));
    f.setWeight(static_cast<QFont::Weight>(std::clamp(fontWeight, 100, 900)));
    f.setHintingPreference(QFont::PreferNoHinting);
    return f;
}

double youly_measure_text_width_px(
    const QString &text,
    const QString &fontFamily,
    double fontSizePx,
    int fontWeight) {
    if (text.isEmpty()) {
        return 0.0;
    }
    const QFont font = makeYouLyFont(fontFamily, fontSizePx, fontWeight);
    const QFontMetricsF fm(font);
    return fm.horizontalAdvance(text);
}

MeasuredLineLayout youly_layout_line_words(
    const QStringList &wordTexts,
    const QVector<bool> &hasSpaceAfter,
    const QString &fontFamily,
    double fontSizePx,
    int fontWeight,
    double maxContainerWidthPx,
    double lineHeightMultiplier,
    bool isRtl) {
    MeasuredLineLayout out;
    out.fontSizePx = fontSizePx;
    if (wordTexts.isEmpty()) {
        return out;
    }

    const QFont font = makeYouLyFont(fontFamily, fontSizePx, fontWeight);
    const QFontMetricsF fm(font);
    const double spaceAdvance = fm.horizontalAdvance(QChar(' '));
    const double rowHeight = std::max(fm.height(), fontSizePx * lineHeightMultiplier);
    const double maxWidth = maxContainerWidthPx > 1.0 ? maxContainerWidthPx : 1e9;
    QTextOption opt;
    opt.setTextDirection(isRtl ? Qt::RightToLeft : Qt::LeftToRight);

    int currentRow = 0;
    double cursorX = 0.0;
    const int n = wordTexts.size();
    out.words.reserve(n);

    for (int i = 0; i < n; ++i) {
        const QString &text = wordTexts[i];
        QTextLayout layout(text, font);
        layout.setTextOption(opt);
        layout.beginLayout();
        QTextLine tl = layout.createLine();
        double w = 0.0;
        if (tl.isValid()) {
            tl.setLineWidth(1e9);
            w = tl.naturalTextWidth();
        } else {
            w = fm.horizontalAdvance(text);
        }
        layout.endLayout();

        const bool spaceAfter = (i < hasSpaceAfter.size()) ? hasSpaceAfter[i] : false;
        const double gapAfter = spaceAfter ? spaceAdvance : 0.0;

        if (cursorX > 0.0 && (cursorX + w) > maxWidth) {
            currentRow += 1;
            cursorX = 0.0;
        }

        MeasuredWordBox box;
        box.wordIndex = i;
        box.rowIndex = currentRow;
        box.rowX = cursorX;
        box.width = w;
        box.gapAfter = gapAfter;
        box.rowY = static_cast<double>(currentRow) * rowHeight;
        box.rowHeight = rowHeight;
        out.words.push_back(box);

        cursorX += w + gapAfter;
    }

    out.rowCount = currentRow + 1;
    out.totalHeight = static_cast<double>(out.rowCount) * rowHeight;
    return out;
}
