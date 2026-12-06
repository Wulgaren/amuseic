#pragma once

#include <QMetaObject>
#include <QPointer>
#include <QQuickItem>
#include <atomic>
#include <memory>

class TextBlurRhiItem : public QQuickItem {
    Q_OBJECT
    Q_PROPERTY(QQuickItem *textureSource READ textureSource WRITE setTextureSource NOTIFY textureSourceChanged)
    Q_PROPERTY(double sigma READ sigma WRITE setSigma NOTIFY paramsChanged)

public:
    explicit TextBlurRhiItem(QQuickItem *parent = nullptr);
    ~TextBlurRhiItem() override;

    QQuickItem *textureSource() const { return m_textureSource; }
    void setTextureSource(QQuickItem *src);

    double sigma() const { return m_sigma; }
    void setSigma(double v);

signals:
    void textureSourceChanged();
    void paramsChanged();

protected:
    QSGNode *updatePaintNode(QSGNode *oldNode, UpdatePaintNodeData *data) override;
    void itemChange(ItemChange change, const ItemChangeData &value) override;

private:
    QPointer<QQuickItem> m_textureSource;
    QMetaObject::Connection m_syncConn;
    std::shared_ptr<std::atomic<bool>> m_armed = std::make_shared<std::atomic<bool>>(true);
    double m_sigma = 0.0;
};

extern "C" void amuseic_lyrics_register_rhi_qml_types();
