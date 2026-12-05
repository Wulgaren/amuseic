#pragma once

#include <QElapsedTimer>
#include <QObject>
#include <QPointer>
#include <QQuickItem>
#include <QQuickWindow>
#include <QTimer>
#include <rhi/qrhi.h>

#include <array>
#include <atomic>
#include <cstddef>
#include <cstdint>
#include <vector>

extern "C" {
void amuseic_cast_push_video_frame(const uint8_t *rgba, size_t len, uint32_t width, uint32_t height);
}

class CastTvEncoder : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool active READ active WRITE setActive NOTIFY activeChanged)
    Q_PROPERTY(QQuickItem *targetItem READ targetItem WRITE setTargetItem NOTIFY targetItemChanged)
    Q_PROPERTY(int captureWidth READ captureWidth WRITE setCaptureWidth NOTIFY captureSizeChanged)
    Q_PROPERTY(int captureHeight READ captureHeight WRITE setCaptureHeight NOTIFY captureSizeChanged)
    Q_PROPERTY(int fps READ fps WRITE setFps NOTIFY fpsChanged)

public:
    explicit CastTvEncoder(QObject *parent = nullptr);
    ~CastTvEncoder() override;

    bool active() const { return active_; }
    void setActive(bool enabled);

    QQuickItem *targetItem() const { return targetItem_.data(); }
    void setTargetItem(QQuickItem *item);

    int captureWidth() const { return captureWidth_; }
    void setCaptureWidth(int w);

    int captureHeight() const { return captureHeight_; }
    void setCaptureHeight(int h);

    int fps() const { return fps_; }
    void setFps(int f);

signals:
    void activeChanged();
    void targetItemChanged();
    void captureSizeChanged();
    void fpsChanged();

private:
    static constexpr int kReadbackSlots = 3;

    void attachWindow();
    void detachWindow();
    void onAfterRendering();

    bool active_ = false;
    QPointer<QQuickItem> targetItem_;
    QPointer<QQuickWindow> connectedWindow_;
    QMetaObject::Connection renderConn_;
    int captureWidth_ = 1280;
    int captureHeight_ = 720;
    int fps_ = 30;

    QTimer kickTimer_;
    QElapsedTimer frameThrottle_;
    int nextSlot_ = 0;
    std::array<std::atomic<bool>, kReadbackSlots> slotInFlight_{false, false, false};
    std::array<QRhiReadbackResult, kReadbackSlots> readbackResults_;
    std::vector<uint8_t> rgbaScratch_;
};
