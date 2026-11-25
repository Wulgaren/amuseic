#pragma once

#include <QFont>
#include <QString>
#include <QStringList>
#include <QVector>

struct MeasuredWordBox {
    int wordIndex = 0;
    int rowIndex = 0;
    double rowX = 0.0;
    double width = 0.0;
    double gapAfter = 0.0;
    double rowY = 0.0;
    double rowHeight = 0.0;
};

struct MeasuredLineLayout {
    QVector<MeasuredWordBox> words;
    int rowCount = 0;
    double totalHeight = 0.0;
    double fontSizePx = 25.0;
};

double youly_measure_text_width_px(
    const QString &text,
    const QString &fontFamily,
    double fontSizePx,
    int fontWeight);

MeasuredLineLayout youly_layout_line_words(
    const QStringList &wordTexts,
    const QVector<bool> &hasSpaceAfter,
    const QString &fontFamily,
    double fontSizePx,
    int fontWeight,
    double maxContainerWidthPx,
    double lineHeightMultiplier,
    bool isRtl);
