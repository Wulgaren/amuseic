#include "cast_tv_encoder.h"

#include <QSGRendererInterface>
#include <QSGTexture>
#include <QSGTextureProvider>
#include <cstring>

#ifdef __APPLE__
extern "C" {
void *objc_autoreleasePoolPush(void);
void objc_autoreleasePoolPop(void *pool);
}
#endif

CastTvEncoder::CastTvEncoder(QObject *parent) : QObject(parent) {
    kickTimer_.setTimerType(Qt::PreciseTimer);
    connect(&kickTimer_, &QTimer::timeout, this, [this]() {
        if (!active_) {
            return;
        }
        if (!connectedWindow_ && targetItem_ && targetItem_->window()) {
            attachWindow();
        }
        if (connectedWindow_) {
            connectedWindow_->update();
        }
    });
}

CastTvEncoder::~CastTvEncoder() {
    active_ = false;
    kickTimer_.stop();
    detachWindow();
}

void CastTvEncoder::setActive(bool enabled) {
    if (active_ == enabled) {
        return;
    }
    active_ = enabled;
    emit activeChanged();
    if (active_) {
        attachWindow();
        kickTimer_.start(16);
    } else {
        kickTimer_.stop();
        detachWindow();
    }
}

void CastTvEncoder::setTargetItem(QQuickItem *item) {
    if (targetItem_ == item) {
        return;
    }
    detachWindow();
    targetItem_ = item;
    emit targetItemChanged();
    if (active_) {
        attachWindow();
    }
}

void CastTvEncoder::setCaptureWidth(int w) {
    const int clamped = qBound(320, w, 1920);
    if (captureWidth_ == clamped) {
        return;
    }
    captureWidth_ = clamped;
    emit captureSizeChanged();
}

void CastTvEncoder::setCaptureHeight(int h) {
    const int clamped = qBound(180, h, 1080);
    if (captureHeight_ == clamped) {
        return;
    }
    captureHeight_ = clamped;
    emit captureSizeChanged();
}

void CastTvEncoder::setFps(int f) {
    const int clamped = qBound(15, f, 60);
    if (fps_ == clamped) {
        return;
    }
    fps_ = clamped;
    emit fpsChanged();
}

void CastTvEncoder::attachWindow() {
    detachWindow();
    if (!active_ || !targetItem_) {
        return;
    }
    QQuickWindow *win = targetItem_->window();
    if (!win) {
        return;
    }
    connectedWindow_ = win;
    frameThrottle_.invalidate();
    renderConn_ = connect(
        win,
        &QQuickWindow::afterRendering,
        this,
        &CastTvEncoder::onAfterRendering,
        Qt::DirectConnection);
}

void CastTvEncoder::detachWindow() {
    if (renderConn_) {
        disconnect(renderConn_);
        renderConn_ = {};
    }
    connectedWindow_ = nullptr;
    rgbaScratch_.clear();
    rgbaScratch_.shrink_to_fit();
}

void CastTvEncoder::onAfterRendering() {
    if (!active_ || !targetItem_ || !connectedWindow_) {
        return;
    }
    if (fps_ < 60) {
        const qint64 minIntervalMs = qMax<qint64>(14, (1000 / qMax(1, fps_)) - 5);
        if (frameThrottle_.isValid() && frameThrottle_.elapsed() < minIntervalMs) {
            return;
        }
    }

    int cur = inFlight_->load(std::memory_order_acquire);
    while (cur < kMaxInFlight) {
        if (inFlight_->compare_exchange_weak(cur, cur + 1, std::memory_order_acq_rel)) {
            break;
        }
    }
    if (cur >= kMaxInFlight) {
        return;
    }

    QSGTextureProvider *provider = targetItem_->isTextureProvider()
        ? targetItem_->textureProvider()
        : nullptr;
    QSGTexture *sgTex = provider ? provider->texture() : nullptr;
    QRhiTexture *rhiTex = sgTex ? sgTex->rhiTexture() : nullptr;
    if (!rhiTex) {
        inFlight_->fetch_sub(1, std::memory_order_acq_rel);
        return;
    }

    QSGRendererInterface *rif = connectedWindow_->rendererInterface();
    if (!rif) {
        inFlight_->fetch_sub(1, std::memory_order_acq_rel);
        return;
    }
    auto *rhi = static_cast<QRhi *>(rif->getResource(connectedWindow_, QSGRendererInterface::RhiResource));
    auto *sc = static_cast<QRhiSwapChain *>(rif->getResource(connectedWindow_, QSGRendererInterface::RhiSwapchainResource));
    QRhiCommandBuffer *cb = sc ? sc->currentFrameCommandBuffer() : nullptr;
    if (!rhi || !cb) {
        inFlight_->fetch_sub(1, std::memory_order_acq_rel);
        return;
    }

    const bool flipY = rhi->isYUpInFramebuffer();
    const int targetW = captureWidth_;
    const int targetH = captureHeight_;
    QPointer<CastTvEncoder> self(this);
    auto inFlight = inFlight_;
    auto *rb = new QRhiReadbackResult();

    rb->completed = [self, inFlight, rb, flipY, targetW, targetH]() {
#ifdef __APPLE__
        void *arp = objc_autoreleasePoolPush();
#endif
        if (self && self->active_) {
            const QSize sz = rb->pixelSize;
            const int w = sz.width();
            const int h = sz.height();
            const QByteArray &raw = rb->data;
            const size_t expectedBytes = static_cast<size_t>(w) * static_cast<size_t>(h) * 4;

            if (w == targetW && h == targetH && static_cast<size_t>(raw.size()) >= expectedBytes) {
                const auto *src = reinterpret_cast<const uint8_t *>(raw.constData());
                const bool isBgra = (rb->format == QRhiTexture::BGRA8);
                const size_t stride = static_cast<size_t>(w) * 4;
#ifdef __APPLE__
                const bool needSwap = !isBgra;
#else
                const bool needSwap = isBgra;
#endif
                if (!needSwap && !flipY) {
                    amuseic_cast_push_video_frame(src, expectedBytes, static_cast<uint32_t>(w), static_cast<uint32_t>(h));
                } else {
                    if (self->rgbaScratch_.size() != expectedBytes) {
                        self->rgbaScratch_.resize(expectedBytes);
                    }
                    for (int y = 0; y < h; ++y) {
                        const int srcY = flipY ? (h - 1 - y) : y;
                        const uint8_t *sRow = src + static_cast<size_t>(srcY) * stride;
                        uint8_t *dRow = self->rgbaScratch_.data() + static_cast<size_t>(y) * stride;
                        if (needSwap) {
                            for (int x = 0; x < w; ++x) {
                                const size_t off = static_cast<size_t>(x) * 4;
                                dRow[off + 0] = sRow[off + 2];
                                dRow[off + 1] = sRow[off + 1];
                                dRow[off + 2] = sRow[off + 0];
                                dRow[off + 3] = sRow[off + 3];
                            }
                        } else {
                            std::memcpy(dRow, sRow, stride);
                        }
                    }
                    amuseic_cast_push_video_frame(
                        self->rgbaScratch_.data(),
                        expectedBytes,
                        static_cast<uint32_t>(w),
                        static_cast<uint32_t>(h));
                }
            }
        }
        inFlight->fetch_sub(1, std::memory_order_acq_rel);
        delete rb;
#ifdef __APPLE__
        objc_autoreleasePoolPop(arp);
#endif
    };

    frameThrottle_.restart();
    QRhiResourceUpdateBatch *u = rhi->nextResourceUpdateBatch();
    u->readBackTexture(QRhiReadbackDescription(rhiTex), rb);
    cb->resourceUpdate(u);
}
