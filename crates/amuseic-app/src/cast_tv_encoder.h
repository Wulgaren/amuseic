#pragma once

#include <QElapsedTimer>
#include <QObject>
#include <QPointer>
#include <QQuickItem>
#include <QQuickRenderControl>
#include <QQuickWindow>
#include <QTimer>
#include <rhi/qrhi.h>

#include <cstddef>
#include <cstdint>
#include <memory>
#include <vector>

#ifdef __linux__
#include <QProcess>
#endif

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
    void beforeOffscreenFrame();

private:
    bool initOffscreenRenderer();
    bool ensureRenderTarget(QRhi *rhi);
    void releaseRenderTarget();
    void teardownOffscreenRenderer();
    void renderOffscreenFrame();
    void setSystemKeepAwake(bool enabled);

    bool active_ = false;
    bool rendering_ = false;
    QPointer<QQuickItem> targetItem_;
    QPointer<QQuickItem> originalParent_;
    int captureWidth_ = 1280;
    int captureHeight_ = 720;
    int fps_ = 30;

    std::unique_ptr<QQuickRenderControl> renderControl_;
    std::unique_ptr<QQuickWindow> offscreenWindow_;
    std::unique_ptr<QRhiTexture> texture_;
    std::unique_ptr<QRhiRenderBuffer> depthStencil_;
    std::unique_ptr<QRhiTextureRenderTarget> renderTarget_;
    std::unique_ptr<QRhiRenderPassDescriptor> rpDesc_;
    QSize targetSize_;

    QTimer frameTimer_;
    std::vector<uint8_t> rgbaScratch_;
#ifdef __linux__
    std::unique_ptr<QProcess> linuxInhibitProc_;
#endif
};
