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
    for (int i = 0; i < kReadbackSlots; ++i) {
        slotInFlight_[i].store(false, std::memory_order_release);
        readbackResults_[i].completed = nullptr;
        readbackResults_[i].data.clear();
        readbackResults_[i].data.squeeze();
    }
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

    int slot = -1;
    for (int attempt = 0; attempt < kReadbackSlots; ++attempt) {
        const int cand = (nextSlot_ + attempt) % kReadbackSlots;
        bool expected = false;
        if (slotInFlight_[cand].compare_exchange_strong(expected, true, std::memory_order_acq_rel)) {
            slot = cand;
            nextSlot_ = (cand + 1) % kReadbackSlots;
            break;
        }
    }
    if (slot < 0) {
        return;
    }

    QSGTextureProvider *provider = targetItem_->isTextureProvider()
        ? targetItem_->textureProvider()
        : nullptr;
    QSGTexture *sgTex = provider ? provider->texture() : nullptr;
    QRhiTexture *rhiTex = sgTex ? sgTex->rhiTexture() : nullptr;
    if (!rhiTex) {
        slotInFlight_[slot].store(false, std::memory_order_release);
        return;
    }

    QSGRendererInterface *rif = connectedWindow_->rendererInterface();
    if (!rif) {
        slotInFlight_[slot].store(false, std::memory_order_release);
        return;
    }
    auto *rhi = static_cast<QRhi *>(rif->getResource(connectedWindow_, QSGRendererInterface::RhiResource));
    auto *sc = static_cast<QRhiSwapChain *>(rif->getResource(connectedWindow_, QSGRendererInterface::RhiSwapchainResource));
    QRhiCommandBuffer *cb = sc ? sc->currentFrameCommandBuffer() : nullptr;
    if (!rhi || !cb) {
        slotInFlight_[slot].store(false, std::memory_order_release);
        return;
    }

    const bool flipY = rhi->isYUpInFramebuffer();
    const int targetW = captureWidth_;
    const int targetH = captureHeight_;
    QRhiReadbackResult &rb = readbackResults_[slot];

    rb.completed = [this, slot, flipY, targetW, targetH]() {
#ifdef __APPLE__
        void *arp = objc_autoreleasePoolPush();
#endif
        QRhiReadbackResult &res = readbackResults_[slot];
        const QSize sz = res.pixelSize;
        const int w = sz.width();
        const int h = sz.height();
        const QByteArray &raw = res.data;
        const size_t expectedBytes = static_cast<size_t>(w) * static_cast<size_t>(h) * 4;

        if (active_ && w == targetW && h == targetH && static_cast<size_t>(raw.size()) >= expectedBytes) {
            const auto *src = reinterpret_cast<const uint8_t *>(raw.constData());
            const bool isBgra = (res.format == QRhiTexture::BGRA8);
            const size_t stride = static_cast<size_t>(w) * 4;
#ifdef __APPLE__
            const bool needSwap = !isBgra;
#else
            const bool needSwap = isBgra;
#endif
            if (!needSwap && !flipY) {
                amuseic_cast_push_video_frame(src, expectedBytes, static_cast<uint32_t>(w), static_cast<uint32_t>(h));
            } else {
                if (rgbaScratch_.size() != expectedBytes) {
                    rgbaScratch_.resize(expectedBytes);
                }
                for (int y = 0; y < h; ++y) {
                    const int srcY = flipY ? (h - 1 - y) : y;
                    const uint8_t *sRow = src + static_cast<size_t>(srcY) * stride;
                    uint8_t *dRow = rgbaScratch_.data() + static_cast<size_t>(y) * stride;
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
                    rgbaScratch_.data(),
                    expectedBytes,
                    static_cast<uint32_t>(w),
                    static_cast<uint32_t>(h));
            }
        }
        res.data.clear();
        slotInFlight_[slot].store(false, std::memory_order_release);
#ifdef __APPLE__
        objc_autoreleasePoolPop(arp);
#endif
    };

    frameThrottle_.restart();
    QRhiResourceUpdateBatch *u = rhi->nextResourceUpdateBatch();
    u->readBackTexture(QRhiReadbackDescription(rhiTex), &rb);
    cb->resourceUpdate(u);
}
