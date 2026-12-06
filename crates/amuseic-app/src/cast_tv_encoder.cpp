#include "cast_tv_encoder.h"

#include <QQuickRenderTarget>
#include <cstring>

#ifdef __APPLE__
#include "macos_window.h"
extern "C" {
void *objc_autoreleasePoolPush(void);
void objc_autoreleasePoolPop(void *pool);
}
#endif

#ifdef _WIN32
#include <windows.h>
#endif

CastTvEncoder::CastTvEncoder(QObject *parent) : QObject(parent) {
    frameTimer_.setTimerType(Qt::PreciseTimer);
    connect(&frameTimer_, &QTimer::timeout, this, &CastTvEncoder::renderOffscreenFrame);
}

CastTvEncoder::~CastTvEncoder() {
    active_ = false;
    frameTimer_.stop();
    teardownOffscreenRenderer();
    setSystemKeepAwake(false);
}

void CastTvEncoder::setActive(bool enabled) {
    if (active_ == enabled) {
        return;
    }
    active_ = enabled;
    emit activeChanged();
    if (active_) {
        setSystemKeepAwake(true);
        if (initOffscreenRenderer()) {
            frameTimer_.start(qMax(15, 1000 / qMax(1, fps_)));
        }
    } else {
        frameTimer_.stop();
        teardownOffscreenRenderer();
        setSystemKeepAwake(false);
    }
}

void CastTvEncoder::setTargetItem(QQuickItem *item) {
    if (targetItem_ == item) {
        return;
    }
    const bool wasActive = active_;
    if (wasActive) {
        frameTimer_.stop();
        teardownOffscreenRenderer();
    }
    targetItem_ = item;
    emit targetItemChanged();
    if (wasActive && targetItem_) {
        if (initOffscreenRenderer()) {
            frameTimer_.start(qMax(15, 1000 / qMax(1, fps_)));
        }
    }
}

void CastTvEncoder::setCaptureWidth(int w) {
    const int clamped = qBound(320, w, 1920);
    if (captureWidth_ == clamped) {
        return;
    }
    captureWidth_ = clamped;
    emit captureSizeChanged();
    if (offscreenWindow_) {
        offscreenWindow_->setGeometry(0, 0, captureWidth_, captureHeight_);
        offscreenWindow_->contentItem()->setSize(QSizeF(captureWidth_, captureHeight_));
    }
}

void CastTvEncoder::setCaptureHeight(int h) {
    const int clamped = qBound(180, h, 1080);
    if (captureHeight_ == clamped) {
        return;
    }
    captureHeight_ = clamped;
    emit captureSizeChanged();
    if (offscreenWindow_) {
        offscreenWindow_->setGeometry(0, 0, captureWidth_, captureHeight_);
        offscreenWindow_->contentItem()->setSize(QSizeF(captureWidth_, captureHeight_));
    }
}

void CastTvEncoder::setFps(int f) {
    const int clamped = qBound(15, f, 60);
    if (fps_ == clamped) {
        return;
    }
    fps_ = clamped;
    emit fpsChanged();
    if (frameTimer_.isActive()) {
        frameTimer_.setInterval(qMax(15, 1000 / qMax(1, fps_)));
    }
}

void CastTvEncoder::setSystemKeepAwake(bool enabled) {
#ifdef __APPLE__
    amuseic_set_cast_keep_awake(enabled);
#elif defined(_WIN32)
    SetThreadExecutionState(enabled ? (ES_CONTINUOUS | ES_SYSTEM_REQUIRED) : ES_CONTINUOUS);
#elif defined(__linux__)
    if (enabled) {
        if (!linuxInhibitProc_) {
            auto proc = std::make_unique<QProcess>();
            proc->start(
                QStringLiteral("systemd-inhibit"),
                {
                    QStringLiteral("--what=idle"),
                    QStringLiteral("--who=AMuseic"),
                    QStringLiteral("--why=Cast TV visuals"),
                    QStringLiteral("--mode=block"),
                    QStringLiteral("sleep"),
                    QStringLiteral("infinity")
                });
            if (proc->waitForStarted(200)) {
                linuxInhibitProc_ = std::move(proc);
            }
        }
    } else if (linuxInhibitProc_) {
        linuxInhibitProc_->terminate();
        if (!linuxInhibitProc_->waitForFinished(300)) {
            linuxInhibitProc_->kill();
        }
        linuxInhibitProc_.reset();
    }
#else
    Q_UNUSED(enabled);
#endif
}

bool CastTvEncoder::initOffscreenRenderer() {
    if (!targetItem_) {
        return false;
    }
    if (renderControl_ && offscreenWindow_) {
        return true;
    }

    renderControl_ = std::make_unique<QQuickRenderControl>();
    offscreenWindow_ = std::make_unique<QQuickWindow>(renderControl_.get());
    offscreenWindow_->setProperty("_amuseicOffscreen", true);
    offscreenWindow_->setProperty("_amuseicFrameHost", QVariant::fromValue<QObject *>(this));
    offscreenWindow_->setColor(Qt::black);
    offscreenWindow_->setGeometry(0, 0, captureWidth_, captureHeight_);

    if (!renderControl_->initialize()) {
        teardownOffscreenRenderer();
        return false;
    }

    QRhi *rhi = renderControl_->rhi();
    if (!rhi || !ensureRenderTarget(rhi)) {
        teardownOffscreenRenderer();
        return false;
    }

    offscreenWindow_->contentItem()->setSize(QSizeF(captureWidth_, captureHeight_));
    originalParent_ = targetItem_->parentItem();
    targetItem_->setParentItem(offscreenWindow_->contentItem());
    targetItem_->setPosition(QPointF(0.0, 0.0));
    targetItem_->setSize(QSizeF(captureWidth_, captureHeight_));
    return true;
}

bool CastTvEncoder::ensureRenderTarget(QRhi *rhi) {
    const QSize desired(captureWidth_, captureHeight_);
    if (renderTarget_ && targetSize_ == desired) {
        return true;
    }
    releaseRenderTarget();

#ifdef __APPLE__
    const QRhiTexture::Format fmt = QRhiTexture::BGRA8;
#else
    const QRhiTexture::Format fmt = QRhiTexture::RGBA8;
#endif
    texture_.reset(rhi->newTexture(
        fmt,
        desired,
        1,
        QRhiTexture::RenderTarget | QRhiTexture::UsedAsTransferSource));
    if (!texture_ || !texture_->create()) {
        releaseRenderTarget();
        return false;
    }

    depthStencil_.reset(rhi->newRenderBuffer(QRhiRenderBuffer::DepthStencil, desired, 1));
    if (!depthStencil_ || !depthStencil_->create()) {
        releaseRenderTarget();
        return false;
    }

    QRhiTextureRenderTargetDescription rtDesc(QRhiColorAttachment(texture_.get()));
    rtDesc.setDepthStencilBuffer(depthStencil_.get());
    renderTarget_.reset(rhi->newTextureRenderTarget(rtDesc));
    if (!renderTarget_) {
        releaseRenderTarget();
        return false;
    }
    rpDesc_.reset(renderTarget_->newCompatibleRenderPassDescriptor());
    if (!rpDesc_) {
        releaseRenderTarget();
        return false;
    }
    renderTarget_->setRenderPassDescriptor(rpDesc_.get());
    if (!renderTarget_->create()) {
        releaseRenderTarget();
        return false;
    }

    QQuickRenderTarget qrt = QQuickRenderTarget::fromRhiRenderTarget(renderTarget_.get());
    qrt.setDevicePixelRatio(1.0);
    offscreenWindow_->setRenderTarget(qrt);
    offscreenWindow_->setGeometry(0, 0, captureWidth_, captureHeight_);
    offscreenWindow_->contentItem()->setSize(QSizeF(captureWidth_, captureHeight_));
    targetSize_ = desired;
    return true;
}

void CastTvEncoder::releaseRenderTarget() {
    if (offscreenWindow_) {
        offscreenWindow_->setRenderTarget(QQuickRenderTarget());
    }
    renderTarget_.reset();
    rpDesc_.reset();
    depthStencil_.reset();
    texture_.reset();
    targetSize_ = QSize();
}

void CastTvEncoder::teardownOffscreenRenderer() {
    if (targetItem_ && offscreenWindow_ && targetItem_->parentItem() == offscreenWindow_->contentItem()) {
        targetItem_->setParentItem(originalParent_.data());
    }
    originalParent_ = nullptr;

    releaseRenderTarget();
    if (renderControl_) {
        renderControl_->invalidate();
    }
    offscreenWindow_.reset();
    renderControl_.reset();
    rgbaScratch_.clear();
    rgbaScratch_.shrink_to_fit();
}

void CastTvEncoder::renderOffscreenFrame() {
    if (!active_ || rendering_ || !targetItem_) {
        return;
    }
    if (!renderControl_ || !offscreenWindow_) {
        if (!initOffscreenRenderer()) {
            return;
        }
    }
    QRhi *rhi = renderControl_->rhi();
    if (!rhi || !ensureRenderTarget(rhi)) {
        return;
    }

    rendering_ = true;
#ifdef __APPLE__
    void *arp = objc_autoreleasePoolPush();
#endif

    if (offscreenWindow_->contentItem()->width() != captureWidth_
        || offscreenWindow_->contentItem()->height() != captureHeight_) {
        offscreenWindow_->contentItem()->setSize(QSizeF(captureWidth_, captureHeight_));
    }
    if (targetItem_->width() != captureWidth_ || targetItem_->height() != captureHeight_) {
        targetItem_->setSize(QSizeF(captureWidth_, captureHeight_));
    }

    emit beforeOffscreenFrame();
    renderControl_->polishItems();
    renderControl_->beginFrame();
    renderControl_->sync();
    renderControl_->render();

    QRhiReadbackResult rb;
    QRhiCommandBuffer *cb = renderControl_->commandBuffer();
    if (cb && texture_) {
        QRhiResourceUpdateBatch *u = rhi->nextResourceUpdateBatch();
        u->readBackTexture(QRhiReadbackDescription(texture_.get()), &rb);
        cb->resourceUpdate(u);
    }

    renderControl_->endFrame();

    const QSize sz = rb.pixelSize;
    const int w = sz.width();
    const int h = sz.height();
    const size_t expectedBytes = static_cast<size_t>(w) * static_cast<size_t>(h) * 4;
    if (w == captureWidth_ && h == captureHeight_ && static_cast<size_t>(rb.data.size()) >= expectedBytes) {
        const auto *src = reinterpret_cast<const uint8_t *>(rb.data.constData());
        const bool isBgra = (rb.format == QRhiTexture::BGRA8);
        const bool flipY = rhi->isYUpInFramebuffer();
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
            const size_t stride = static_cast<size_t>(w) * 4;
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

#ifdef __APPLE__
    objc_autoreleasePoolPop(arp);
#endif
    rendering_ = false;
}
