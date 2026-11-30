#include "youly_rhi_bkg.h"
#include <QQmlApplicationEngine>
#include <QQmlEngine>
#include <QQmlNetworkAccessManagerFactory>

#include <QBuffer>
#include <QCoreApplication>
#include <QCache>
#include <QDateTime>
#include <QDir>
#include <QDirIterator>
#include <QElapsedTimer>
#include <QFile>
#include <QFileInfo>
#include <QImageReader>
#include <QMutex>
#include <QMutexLocker>
#include <QNetworkDiskCache>
#include <QNetworkRequest>
#include <QPixmapCache>
#include <QQuickWindow>
#include <QRandomGenerator>
#include <QSGGeometry>
#include <QSGGeometryNode>
#include <QSGDynamicTexture>
#include <QSGTexture>
#include <QSGTextureMaterial>
#include <QSGTextureProvider>
#include <QStandardPaths>
#include <QThreadPool>
#include <rhi/qrhi.h>
#include <rhi/qshader.h>

#include <algorithm>
#include <array>
#include <atomic>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <memory>
#include <vector>

extern "C" {
struct YouLyPinchMeshFFI {
    float *vertices;
    size_t vertex_floats;
    uint16_t *indices;
    size_t index_count;
};
YouLyPinchMeshFFI youly_make_pinch_mesh(bool landscape, double strength, int32_t preset_idx);
void youly_free_pinch_mesh(YouLyPinchMeshFFI mesh);
}

namespace {

constexpr double kMeshRenderScale = 0.35;
constexpr double kMeshRenderScaleLightweight = 0.2;
constexpr int kMeshBlurDownsample = 4;
constexpr int kMeshMaxBlurRadius = 512;
constexpr float kMeshInstanceScrimStep = 0.0075f;
constexpr double kMeshWarpPeriodDivisor = 3.5;
constexpr double kMeshTransitionDuration = 0.8;
constexpr double kMeshCrossfadeDuration = 1.0;
constexpr double kMeshBlurRadiusPointsPerSecond = 60.0;
constexpr double kTwoPi = 6.28318530717958647692;

struct RotateUniformBlock {
    float uModels[3][16];
    float uBlackScrim;
    float uInstanceStep;
    float uMix;
    float uContrast;
    float uSaturation;
    float uFlipY;
    float _pad0[2];
};

struct BlurUniformBlock {
    float uTexel[2];
    float uDir[2];
    float uSigma;
    int32_t uRadius;
    float uFlipY;
    float uFlipUvY;
};

struct PinchUniformBlock {
    float uPinchMix;
    float uWarpMix;
    float uWhiteScrim;
    float uBrightness;
    float uGrade;
    float uDitherStep;
    float uHueRotate;
    float uOpacity;
    float uFlipY;
    float uFlipUvY;
    float _pad0[2];
};

QShader loadQsbShader(const QString &qrcPath) {
    QFile f(qrcPath);
    if (!f.open(QIODevice::ReadOnly)) {
        qWarning("YouLyRhiBkg: failed to open shader %s", qPrintable(qrcPath));
        return QShader();
    }
    return QShader::fromSerialized(f.readAll());
}

double meshBezier(double t, double a, double b) {
    const double u = 1.0 - t;
    return 3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t;
}

double meshEaseInOut(double x) {
    x = std::clamp(x, 0.0, 1.0);
    if (x <= 0.0) return 0.0;
    if (x >= 1.0) return 1.0;
    double t = x;
    for (int i = 0; i < 8; ++i) {
        const double cx = meshBezier(t, 0.42, 0.58) - x;
        const double u = 1.0 - t;
        const double dx = 3.0 * u * u * 0.42 + 6.0 * u * t * (0.58 - 0.42) + 3.0 * t * t * (1.0 - 0.58);
        if (std::abs(cx) < 1e-5 || dx == 0.0) break;
        t = std::clamp(t - cx / dx, 0.0, 1.0);
    }
    return meshBezier(t, 0.0, 1.0);
}

void m4Mul(const float *a, const float *b, float *out) {
    for (int c = 0; c < 4; ++c) {
        const int i = c * 4;
        const float b0 = b[i], b1 = b[i + 1], b2 = b[i + 2], b3 = b[i + 3];
        out[i]     = a[0] * b0 + a[4] * b1 + a[8]  * b2 + a[12] * b3;
        out[i + 1] = a[1] * b0 + a[5] * b1 + a[9]  * b2 + a[13] * b3;
        out[i + 2] = a[2] * b0 + a[6] * b1 + a[10] * b2 + a[14] * b3;
        out[i + 3] = a[3] * b0 + a[7] * b1 + a[11] * b2 + a[15] * b3;
    }
}

void fillRot(double angle, float *out) {
    const float c = static_cast<float>(std::cos(angle));
    const float s = static_cast<float>(std::sin(angle));
    std::memset(out, 0, sizeof(float) * 16);
    out[0] = c; out[1] = -s;
    out[4] = s; out[5] = c;
    out[10] = 1.0f; out[15] = 1.0f;
}

void buildInstanceMatrix(int index, double time, double aspect, const std::array<double, 4> &power, float *out) {
    static constexpr float kBase[3][16] = {
        {1.4f, 0, 0, 0,  0, 1.4f, 0, 0,  0, 0, 1, 0,  0, 0, 0, 1},
        {0.7f, 0, 0, 0,  0, 0.7f, 0, 0,  0, 0, 1, 0,  -0.25f, 0.15f, 0, 1},
        {0.7f, 0, 0, 0,  0, 0.7f, 0, 0,  0, 0, 1, 0,  0.7f, 0.7f, 0, 1},
    };
    static constexpr int kParent[3] = {-1, -1, 0};
    static constexpr double kPeriod[3] = {120.0, 70.0, 90.0};

    const double angle = kTwoPi * time;
    const double mVal = power[0] + (power[1] - power[0]) * 0.1;
    const double s = 1.0 + mVal * mVal * 0.33;
    const float vx = static_cast<float>(aspect >= 1.0 ? s : s / aspect);
    const float vy = static_cast<float>(aspect >= 1.0 ? s * aspect : s);

    float cur[16] = {};
    cur[0] = vx; cur[5] = vy; cur[10] = 1.0f; cur[15] = 1.0f;

    float tmp[16], rot[16];
    if (kParent[index] >= 0) {
        fillRot(angle / kPeriod[kParent[index]], rot);
        m4Mul(cur, rot, tmp);
        std::memcpy(cur, tmp, sizeof(cur));
    }
    m4Mul(cur, kBase[index], tmp);
    fillRot(angle / kPeriod[index], rot);
    m4Mul(tmp, rot, out);
}

void buildPinchMeshFromRust(bool landscape, double strength, int presetIdx,
                            std::vector<float> &vertices, std::vector<uint16_t> &indices) {
    YouLyPinchMeshFFI mesh = youly_make_pinch_mesh(landscape, strength, presetIdx);
    if (mesh.vertices && mesh.vertex_floats > 0) {
        vertices.assign(mesh.vertices, mesh.vertices + mesh.vertex_floats);
    } else {
        vertices.clear();
    }
    if (mesh.indices && mesh.index_count > 0) {
        indices.assign(mesh.indices, mesh.indices + mesh.index_count);
    } else {
        indices.clear();
    }
    youly_free_pinch_mesh(mesh);
}

class YouLyRhiBkgRenderer : public QQuickRhiItemRenderer {
public:
    void initialize(QRhiCommandBuffer *cb) override {
        Q_UNUSED(cb);
        QRhi *r = rhi();
        if (!r) return;

        m_sampler.reset(r->newSampler(
            QRhiSampler::Linear, QRhiSampler::Linear, QRhiSampler::None,
            QRhiSampler::ClampToEdge, QRhiSampler::ClampToEdge));
        m_sampler->create();

        m_rotateUbo.reset(r->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(RotateUniformBlock)));
        m_rotateUbo->create();

        m_blurUboH.reset(r->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(BlurUniformBlock)));
        m_blurUboH->create();

        m_blurUboV.reset(r->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(BlurUniformBlock)));
        m_blurUboV->create();

        m_pinchUbo.reset(r->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(PinchUniformBlock)));
        m_pinchUbo->create();

        m_uploadedGen = 0;
        m_artworkDirty = false;
        ensurePlaceholderTextures(r);
        if (renderTarget() && !renderTarget()->pixelSize().isEmpty()) {
            ensureTargetsAndPipelines(r, renderTarget()->pixelSize());
        }
        m_elapsed.start();
    }

    void synchronize(QQuickRhiItem *item) override {
        auto *bkg = static_cast<YouLyRhiBkg *>(item);
        m_playing = bkg->playing();
        m_lightweight = bkg->lightweight();
        m_reducedMotion = bkg->reducedMotion();
        m_blackScrim = bkg->blackScrim();
        m_whiteScrim = bkg->whiteScrim();
        m_brightness = bkg->brightness();
        m_contrast = bkg->contrast();
        m_saturate = bkg->saturate();
        m_hueRotate = bkg->hueRotate();
        m_opacity = bkg->opacityValue();
        m_blurScale = bkg->blurScale();
        m_pinchEnabled = bkg->pinchEnabled();
        m_pinchStrength = bkg->pinchStrength();
        m_warpTimeScale = bkg->meshWarpTimeScale();
        const int requestedPreset = bkg->presetIndex();
        m_audioEnergy = bkg->audioEnergy();
        m_cssWidth = std::max(1.0, bkg->width());
        m_transitionProgress = bkg->artworkTransitionProgress();

        if (bkg->artworkGeneration() != m_uploadedGen) {
            m_pendingArtwork = bkg->artworkImage();
            m_pendingPrevious = bkg->previousArtworkImage();
            m_uploadedGen = bkg->artworkGeneration();
            m_artworkDirty = true;
        }
        static const int kSessionPreset = QRandomGenerator::global()->bounded(5);
        m_presetIndex = requestedPreset >= 0 ? (requestedPreset % 5) : kSessionPreset;
    }

    void render(QRhiCommandBuffer *cb) override {
        QRhi *r = rhi();
        if (!r || !cb || !renderTarget()) return;

        const QSize outSize = renderTarget()->pixelSize();
        if (outSize.isEmpty()) return;

        const bool landscape = outSize.width() > outSize.height();
        const double strength = std::clamp(m_pinchStrength, 0.0, 1.0);

        if (outSize != m_lastOutSize || m_lightweight != m_lastLightweight ||
            !m_rotatePipe || !m_blurPipe || !m_pinchPipe) {
            ensureTargetsAndPipelines(r, outSize);
        }

        if (m_meshActiveLandscape != landscape ||
            std::abs(m_meshActiveStrength - strength) > 1e-4 ||
            m_meshActivePreset != m_presetIndex) {
            rebuildPinchMeshBuffers(r, landscape, strength, m_presetIndex);
        }

        QRhiResourceUpdateBatch *u = r->nextResourceUpdateBatch();
        bool srbNeedsRebuild = false;
        if (m_artworkDirty && !m_pendingArtwork.isNull()) {
            srbNeedsRebuild |= uploadImage(r, u, m_artworkTex, m_pendingArtwork);
            if (!m_pendingPrevious.isNull()) {
                srbNeedsRebuild |= uploadImage(r, u, m_prevArtworkTex, m_pendingPrevious);
            } else {
                srbNeedsRebuild |= uploadImage(r, u, m_prevArtworkTex, m_pendingArtwork);
            }
            m_artworkDirty = false;
            m_placeholderDirty = false;
        } else if (m_placeholderDirty) {
            QImage blank(kArtworkTexSize, kArtworkTexSize, QImage::Format_RGBA8888);
            blank.fill(QColor(18, 18, 22, 255));
            if (m_artworkTex) u->uploadTexture(m_artworkTex.get(), blank);
            if (m_prevArtworkTex) u->uploadTexture(m_prevArtworkTex.get(), blank);
            m_placeholderDirty = false;
        }
        if (m_meshDirty && m_meshVbo && m_meshIbo && !m_pendingVerts.empty() && !m_pendingIdxs.empty()) {
            u->uploadStaticBuffer(m_meshVbo.get(), m_pendingVerts.data());
            u->uploadStaticBuffer(m_meshIbo.get(), m_pendingIdxs.data());
            m_meshDirty = false;
        }
        if (srbNeedsRebuild) {
            rebuildRotateSrb();
        }

        const double dt = std::clamp(m_elapsed.restart() / 1000.0, 1.0 / 240.0, 0.1);
        const bool animating = !m_lightweight && m_playing;
        const bool exciting = animating && m_pinchEnabled;
        const double rate = dt / (kMeshTransitionDuration * 0.5);
        const double speedTarget = animating ? 1.0 : 0.0;
        if (!m_stateInit) {
            m_playSpeed = speedTarget;
        } else {
            const double speedStep = dt / kMeshTransitionDuration;
            m_playSpeed += std::clamp(speedTarget - m_playSpeed, -speedStep, speedStep);
        }

        const double reduced = m_reducedMotion ? 0.1 : 1.0;
        if (!m_lightweight && m_playSpeed > 1e-4) {
            m_meshTime += dt * reduced * m_warpTimeScale * m_playSpeed;
        }

        const double frames = dt * 60.0;
        const double d0 = std::pow(1.0 - 1.0 / 50.0, frames);
        const double d1 = std::pow(1.0 - 1.0 / 100.0, frames);
        const double d2 = std::pow(1.0 - 1.0 / 1000.0, frames);
        m_specLevels[0] = std::max(m_specLevels[0] * d0, m_playing ? std::clamp(m_audioEnergy[0], 0.0, 1.0) : 0.0);
        m_specLevels[1] = std::max(m_specLevels[1] * d1, m_playing ? std::clamp(m_audioEnergy[1], 0.0, 1.0) : 0.0);
        m_specLevels[2] = std::max(m_specLevels[2] * d2, m_playing ? std::clamp(m_audioEnergy[3], 0.0, 1.0) : 0.0);
        m_specLevels[3] = m_playing ? std::clamp(m_audioEnergy[2], 0.0, 1.0) : 0.0;
        const double k = 1.0 - std::pow(0.5, frames);
        const double intensity = exciting ? 1.0 : 0.2;
        for (int i = 0; i < 4; ++i) {
            m_specSmoothed[i] += (m_specLevels[i] - m_specSmoothed[i]) * k;
            const double x = std::clamp(m_specSmoothed[i] * intensity, 0.0, 1.0);
            m_specPower[i] = x * x * x * (x * (x * 6.0 - 15.0) + 10.0);
        }
        m_pinchProgress = (exciting && strength > 0.0)
            ? std::min(1.0, m_pinchProgress + rate)
            : std::max(0.0, m_pinchProgress - rate);

        const double blurTarget = (landscape ? (exciting ? 120.0 : 200.0) : (exciting ? 85.0 : 160.0)) * m_blurScale;
        const double satTarget = (landscape ? (exciting ? 2.4 : 2.9) : (exciting ? 2.0 : 2.4)) * m_saturate;
        if (!m_stateInit) {
            m_blurRadius = blurTarget;
            m_saturation = satTarget;
            m_stateInit = true;
        } else {
            const double step = kMeshBlurRadiusPointsPerSecond * dt * std::max(0.25, m_blurScale);
            m_blurRadius += std::clamp(blurTarget - m_blurRadius, -step, step);
            m_saturation += (satTarget - m_saturation) * std::min(1.0, rate);
        }

        const float flipY = r->isYUpInNDC() ? 1.0f : -1.0f;
        const float flipUvY = r->isYUpInFramebuffer() ? 0.0f : 1.0f;
        const double aspect = static_cast<double>(outSize.width()) / std::max(1, outSize.height());

        RotateUniformBlock rotUbo = {};
        for (int i = 0; i < 3; ++i) {
            buildInstanceMatrix(i, m_meshTime, aspect, m_specPower, rotUbo.uModels[i]);
        }
        rotUbo.uBlackScrim = static_cast<float>(m_blackScrim);
        rotUbo.uInstanceStep = kMeshInstanceScrimStep;
        rotUbo.uMix = m_transitionProgress < 1.0 ? static_cast<float>(meshEaseInOut(m_transitionProgress)) : 1.0f;
        rotUbo.uContrast = static_cast<float>(m_contrast * (1.0 + m_specPower[0] * 0.076));
        rotUbo.uSaturation = static_cast<float>(m_saturation + m_specPower[2] * 0.166);
        rotUbo.uFlipY = flipY;
        u->updateDynamicBuffer(m_rotateUbo.get(), 0, sizeof(rotUbo), &rotUbo);

        const double pixelScale = static_cast<double>(m_scaledCanvasSize.width()) / std::max(1.0, m_cssWidth);
        const int sigmaKey = static_cast<int>(std::llround(m_blurRadius * pixelScale / kMeshBlurDownsample * 2.0));
        const float sigma = sigmaKey >= 1 ? static_cast<float>(sigmaKey) * 0.5f : 0.0f;
        const int radius = sigmaKey >= 1 ? std::clamp(static_cast<int>(std::ceil(3.0f * sigma)), 1, kMeshMaxBlurRadius) : 0;

        BlurUniformBlock blurH = {};
        blurH.uTexel[0] = 1.0f / std::max(1, m_blurSize.width());
        blurH.uTexel[1] = 1.0f / std::max(1, m_blurSize.height());
        blurH.uDir[0] = 1.0f; blurH.uDir[1] = 0.0f;
        blurH.uSigma = std::max(0.5f, sigma);
        blurH.uRadius = radius;
        blurH.uFlipY = flipY;
        blurH.uFlipUvY = flipUvY;
        u->updateDynamicBuffer(m_blurUboH.get(), 0, sizeof(blurH), &blurH);

        BlurUniformBlock blurV = blurH;
        blurV.uDir[0] = 0.0f; blurV.uDir[1] = 1.0f;
        u->updateDynamicBuffer(m_blurUboV.get(), 0, sizeof(blurV), &blurV);

        PinchUniformBlock pinchUbo = {};
        pinchUbo.uPinchMix = static_cast<float>(meshEaseInOut(m_pinchProgress));
        pinchUbo.uWarpMix = static_cast<float>((std::sin(m_meshTime / kMeshWarpPeriodDivisor) + 1.0) * 0.5);
        pinchUbo.uWhiteScrim = static_cast<float>(m_whiteScrim);
        pinchUbo.uBrightness = static_cast<float>(m_brightness);
        pinchUbo.uGrade = 1.0f;
        pinchUbo.uDitherStep = 1.0f / 255.0f;
        pinchUbo.uHueRotate = static_cast<float>(m_hueRotate);
        pinchUbo.uOpacity = static_cast<float>(m_opacity);
        pinchUbo.uFlipY = flipY;
        pinchUbo.uFlipUvY = flipUvY;
        u->updateDynamicBuffer(m_pinchUbo.get(), 0, sizeof(pinchUbo), &pinchUbo);

        cb->beginPass(m_renderRt.get(), Qt::black, {1.0f, 0}, u);
        cb->setGraphicsPipeline(m_rotatePipe.get());
        cb->setViewport(QRhiViewport(0, 0, m_blurSize.width(), m_blurSize.height()));
        cb->setShaderResources(m_rotateSrb.get());
        cb->draw(6, 3);
        cb->endPass();

        if (sigmaKey >= 1) {
            cb->beginPass(m_blurRt.get(), Qt::black, {1.0f, 0});
            cb->setGraphicsPipeline(m_blurPipe.get());
            cb->setViewport(QRhiViewport(0, 0, m_blurSize.width(), m_blurSize.height()));
            cb->setShaderResources(m_blurSrbH.get());
            cb->draw(3);
            cb->endPass();

            cb->beginPass(m_renderRt.get(), Qt::black, {1.0f, 0});
            cb->setGraphicsPipeline(m_blurPipe.get());
            cb->setViewport(QRhiViewport(0, 0, m_blurSize.width(), m_blurSize.height()));
            cb->setShaderResources(m_blurSrbV.get());
            cb->draw(3);
            cb->endPass();
        }

        cb->beginPass(renderTarget(), Qt::black, {1.0f, 0});
        cb->setGraphicsPipeline(m_pinchPipe.get());
        cb->setViewport(QRhiViewport(0, 0, outSize.width(), outSize.height()));
        cb->setShaderResources(m_pinchSrb.get());
        const QRhiCommandBuffer::VertexInput vbufBinding(m_meshVbo.get(), 0);
        cb->setVertexInput(0, 1, &vbufBinding, m_meshIbo.get(), 0, QRhiCommandBuffer::IndexUInt16);
        cb->drawIndexed(m_meshIndexCount);
        cb->endPass();
    }

private:
    static constexpr int kArtworkTexSize = 512;

    void ensurePlaceholderTextures(QRhi *r) {
        m_artworkTex.reset(r->newTexture(QRhiTexture::RGBA8, QSize(kArtworkTexSize, kArtworkTexSize), 1));
        m_artworkTex->create();
        m_prevArtworkTex.reset(r->newTexture(QRhiTexture::RGBA8, QSize(kArtworkTexSize, kArtworkTexSize), 1));
        m_prevArtworkTex->create();
        m_placeholderDirty = true;
    }

    bool uploadImage(QRhi *r, QRhiResourceUpdateBatch *u, std::unique_ptr<QRhiTexture> &tex, const QImage &src) {
        QImage sized = (src.width() == kArtworkTexSize && src.height() == kArtworkTexSize)
            ? src
            : src.scaled(kArtworkTexSize, kArtworkTexSize, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
        QImage rgba = (sized.format() == QImage::Format_RGBA8888)
            ? sized
            : sized.convertToFormat(QImage::Format_RGBA8888);
        bool recreated = false;
        if (!tex) {
            tex.reset(r->newTexture(QRhiTexture::RGBA8, QSize(kArtworkTexSize, kArtworkTexSize), 1));
            tex->create();
            recreated = true;
        }
        u->uploadTexture(tex.get(), rgba);
        return recreated;
    }

    void rebuildRotateSrb() {
        if (!m_rotateSrb) return;
        m_rotateSrb->destroy();
        m_rotateSrb->setBindings({
            QRhiShaderResourceBinding::uniformBuffer(0, QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage, m_rotateUbo.get()),
            QRhiShaderResourceBinding::sampledTexture(1, QRhiShaderResourceBinding::FragmentStage, m_artworkTex.get(), m_sampler.get()),
            QRhiShaderResourceBinding::sampledTexture(2, QRhiShaderResourceBinding::FragmentStage, m_prevArtworkTex.get(), m_sampler.get()),
        });
        m_rotateSrb->create();
    }

    void rebuildPinchMeshBuffers(QRhi *r, bool landscape, double strength, int presetIdx) {
        buildPinchMeshFromRust(landscape, strength, presetIdx, m_pendingVerts, m_pendingIdxs);
        m_meshIndexCount = static_cast<quint32>(m_pendingIdxs.size());
        m_meshActiveLandscape = landscape;
        m_meshActiveStrength = strength;
        m_meshActivePreset = presetIdx;
        m_meshDirty = true;

        if (!m_pendingVerts.empty() && !m_pendingIdxs.empty()) {
            m_meshVbo.reset(r->newBuffer(QRhiBuffer::Immutable, QRhiBuffer::VertexBuffer, m_pendingVerts.size() * sizeof(float)));
            m_meshVbo->create();
            m_meshIbo.reset(r->newBuffer(QRhiBuffer::Immutable, QRhiBuffer::IndexBuffer, m_pendingIdxs.size() * sizeof(uint16_t)));
            m_meshIbo->create();
        }
    }

    void ensureTargetsAndPipelines(QRhi *r, const QSize &outSize) {
        if (outSize.isEmpty()) return;
        m_lastOutSize = outSize;
        m_lastLightweight = m_lightweight;

        const double renderScale = m_lightweight ? kMeshRenderScaleLightweight : kMeshRenderScale;
        const int cw = std::max(1, static_cast<int>(std::llround(outSize.width() * renderScale)));
        const int ch = std::max(1, static_cast<int>(std::llround(outSize.height() * renderScale)));
        m_scaledCanvasSize = QSize(cw, ch);

        const int bw = std::max(1, cw / kMeshBlurDownsample);
        const int bh = std::max(1, ch / kMeshBlurDownsample);
        m_blurSize = QSize(bw, bh);

        const QRhiTexture::Format fmt = r->isTextureFormatSupported(QRhiTexture::RGBA16F)
            ? QRhiTexture::RGBA16F
            : QRhiTexture::RGBA8;

        m_renderTex.reset(r->newTexture(fmt, m_blurSize, 1, QRhiTexture::RenderTarget));
        m_renderTex->create();
        m_renderRt.reset(r->newTextureRenderTarget({m_renderTex.get()}));
        m_renderRp.reset(m_renderRt->newCompatibleRenderPassDescriptor());
        m_renderRt->setRenderPassDescriptor(m_renderRp.get());
        m_renderRt->create();

        m_blurTex.reset(r->newTexture(fmt, m_blurSize, 1, QRhiTexture::RenderTarget));
        m_blurTex->create();
        m_blurRt.reset(r->newTextureRenderTarget({m_blurTex.get()}));
        m_blurRp.reset(m_blurRt->newCompatibleRenderPassDescriptor());
        m_blurRt->setRenderPassDescriptor(m_blurRp.get());
        m_blurRt->create();

        const bool landscape = outSize.width() > outSize.height();
        const double strength = std::clamp(m_pinchStrength, 0.0, 1.0);
        rebuildPinchMeshBuffers(r, landscape, strength, m_presetIndex);

        m_rotateSrb.reset(r->newShaderResourceBindings());
        rebuildRotateSrb();

        m_blurSrbH.reset(r->newShaderResourceBindings());
        m_blurSrbH->setBindings({
            QRhiShaderResourceBinding::uniformBuffer(0, QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage, m_blurUboH.get()),
            QRhiShaderResourceBinding::sampledTexture(1, QRhiShaderResourceBinding::FragmentStage, m_renderTex.get(), m_sampler.get()),
        });
        m_blurSrbH->create();

        m_blurSrbV.reset(r->newShaderResourceBindings());
        m_blurSrbV->setBindings({
            QRhiShaderResourceBinding::uniformBuffer(0, QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage, m_blurUboV.get()),
            QRhiShaderResourceBinding::sampledTexture(1, QRhiShaderResourceBinding::FragmentStage, m_blurTex.get(), m_sampler.get()),
        });
        m_blurSrbV->create();

        m_pinchSrb.reset(r->newShaderResourceBindings());
        m_pinchSrb->setBindings({
            QRhiShaderResourceBinding::uniformBuffer(0, QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage, m_pinchUbo.get()),
            QRhiShaderResourceBinding::sampledTexture(1, QRhiShaderResourceBinding::FragmentStage, m_renderTex.get(), m_sampler.get()),
        });
        m_pinchSrb->create();

        if (!m_rotateVertShader.isValid()) {
            m_rotateVertShader = loadQsbShader(QStringLiteral(":/shaders/mesh_rotate.vert.qsb"));
            m_rotateFragShader = loadQsbShader(QStringLiteral(":/shaders/mesh_rotate.frag.qsb"));
            m_blurVertShader = loadQsbShader(QStringLiteral(":/shaders/mesh_fullscreen.vert.qsb"));
            m_blurFragShader = loadQsbShader(QStringLiteral(":/shaders/mesh_blur.frag.qsb"));
            m_pinchVertShader = loadQsbShader(QStringLiteral(":/shaders/mesh_pinch.vert.qsb"));
            m_pinchFragShader = loadQsbShader(QStringLiteral(":/shaders/mesh_pinch.frag.qsb"));
        }

        m_rotatePipe.reset(r->newGraphicsPipeline());
        m_rotatePipe->setCullMode(QRhiGraphicsPipeline::None);
        m_rotatePipe->setShaderStages({
            {QRhiShaderStage::Vertex, m_rotateVertShader},
            {QRhiShaderStage::Fragment, m_rotateFragShader},
        });
        m_rotatePipe->setShaderResourceBindings(m_rotateSrb.get());
        m_rotatePipe->setRenderPassDescriptor(m_renderRp.get());
        if (!m_rotatePipe->create()) qWarning("YouLyRhiBkg: m_rotatePipe->create() failed");

        m_blurPipe.reset(r->newGraphicsPipeline());
        m_blurPipe->setShaderStages({
            {QRhiShaderStage::Vertex, m_blurVertShader},
            {QRhiShaderStage::Fragment, m_blurFragShader},
        });
        m_blurPipe->setShaderResourceBindings(m_blurSrbH.get());
        m_blurPipe->setRenderPassDescriptor(m_blurRp.get());
        if (!m_blurPipe->create()) qWarning("YouLyRhiBkg: m_blurPipe->create() failed");

        QRhiVertexInputLayout pinchInput;
        pinchInput.setBindings({{6 * sizeof(float)}});
        pinchInput.setAttributes({
            {0, 0, QRhiVertexInputAttribute::Float2, 0},
            {0, 1, QRhiVertexInputAttribute::Float2, 2 * sizeof(float)},
            {0, 2, QRhiVertexInputAttribute::Float2, 4 * sizeof(float)},
        });

        m_pinchPipe.reset(r->newGraphicsPipeline());
        m_pinchPipe->setCullMode(QRhiGraphicsPipeline::None);
        m_pinchPipe->setShaderStages({
            {QRhiShaderStage::Vertex, m_pinchVertShader},
            {QRhiShaderStage::Fragment, m_pinchFragShader},
        });
        m_pinchPipe->setVertexInputLayout(pinchInput);
        m_pinchPipe->setShaderResourceBindings(m_pinchSrb.get());
        m_pinchPipe->setRenderPassDescriptor(renderTarget()->renderPassDescriptor());
        if (!m_pinchPipe->create()) qWarning("YouLyRhiBkg: m_pinchPipe->create() failed");
    }

    QSize m_lastOutSize;
    QSize m_scaledCanvasSize;
    QSize m_blurSize;
    bool m_lastLightweight = false;
    QElapsedTimer m_elapsed;

    std::unique_ptr<QRhiSampler> m_sampler;
    std::unique_ptr<QRhiBuffer> m_rotateUbo, m_blurUboH, m_blurUboV, m_pinchUbo;
    std::unique_ptr<QRhiBuffer> m_meshVbo, m_meshIbo;
    quint32 m_meshIndexCount = 0;
    bool m_meshActiveLandscape = true;
    double m_meshActiveStrength = -1.0;
    int m_meshActivePreset = -1;

    std::unique_ptr<QRhiTexture> m_artworkTex, m_prevArtworkTex, m_renderTex, m_blurTex;
    std::unique_ptr<QRhiTextureRenderTarget> m_renderRt, m_blurRt;
    std::unique_ptr<QRhiRenderPassDescriptor> m_renderRp, m_blurRp;
    QShader m_rotateVertShader, m_rotateFragShader;
    QShader m_blurVertShader, m_blurFragShader;
    QShader m_pinchVertShader, m_pinchFragShader;
    std::unique_ptr<QRhiShaderResourceBindings> m_rotateSrb, m_blurSrbH, m_blurSrbV, m_pinchSrb;
    std::unique_ptr<QRhiGraphicsPipeline> m_rotatePipe, m_blurPipe, m_pinchPipe;

    QImage m_pendingArtwork, m_pendingPrevious;
    quint64 m_uploadedGen = 0;
    bool m_artworkDirty = false;
    bool m_placeholderDirty = false;
    bool m_meshDirty = false;
    std::vector<float> m_pendingVerts;
    std::vector<uint16_t> m_pendingIdxs;

    bool m_playing = true;
    bool m_lightweight = false;
    bool m_reducedMotion = false;
    bool m_pinchEnabled = true;
    double m_blackScrim = 0.5, m_whiteScrim = 0.1, m_brightness = 1.0, m_contrast = 1.0;
    double m_saturate = 1.0, m_hueRotate = 0.0, m_opacity = 1.0, m_blurScale = 1.0;
    double m_pinchStrength = 1.0, m_warpTimeScale = 1.0, m_cssWidth = 1180.0;
    int m_presetIndex = 0;
    double m_transitionProgress = 1.0;
    std::array<double, 4> m_audioEnergy = {0, 0, 0, 0};

    double m_meshTime = 0.0, m_pinchProgress = 0.0, m_playSpeed = 0.0, m_blurRadius = 120.0, m_saturation = 2.4;
    bool m_stateInit = false;
    std::array<double, 4> m_specLevels = {0, 0, 0, 0};
    std::array<double, 4> m_specSmoothed = {0, 0, 0, 0};
    std::array<double, 4> m_specPower = {0, 0, 0, 0};
};

}

YouLyRhiBkg::YouLyRhiBkg(QQuickItem *parent) : QQuickRhiItem(parent) {
    m_presetIndex = QRandomGenerator::global()->bounded(5);
    m_frameTimer.setInterval(33);
    connect(&m_frameTimer, &QTimer::timeout, this, [this]() {
        if (!isVisible()) {
            return;
        }
        if (m_artworkTransitionProgress < 1.0) {
            m_artworkTransitionProgress = std::min(1.0, m_artworkTransitionProgress + (0.033 / kMeshCrossfadeDuration));
        }
        update();
    });
    if (isVisible()) {
        m_frameTimer.start();
    }
}

void YouLyRhiBkg::itemChange(ItemChange change, const ItemChangeData &value) {
    QQuickRhiItem::itemChange(change, value);
    if (change == ItemVisibleHasChanged) {
        if (value.boolValue) {
            if (!m_frameTimer.isActive()) {
                m_frameTimer.start();
            }
        } else {
            m_frameTimer.stop();
        }
    }
}

YouLyRhiBkg::~YouLyRhiBkg() {
    if (QPointer<QNetworkReply> r = m_activeReply) {
        m_activeReply.clear();
        r->disconnect(this);
        r->abort();
        if (r) r->deleteLater();
    }
}

QQuickRhiItemRenderer *YouLyRhiBkg::createRenderer() {
    return new YouLyRhiBkgRenderer();
}

void YouLyRhiBkg::decodeArtworkAsync(const QByteArray &bytes, quint64 gen) {
    QPointer<YouLyRhiBkg> self(this);
    QThreadPool::globalInstance()->start([self, bytes, gen]() {
        QImage img;
        if (!img.loadFromData(bytes) || img.isNull()) {
            return;
        }
        QImage sized = (img.width() == 512 && img.height() == 512)
            ? img
            : img.scaled(512, 512, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
        if (sized.format() != QImage::Format_RGBA8888) {
            sized = sized.convertToFormat(QImage::Format_RGBA8888);
        }
        if (QCoreApplication *app = QCoreApplication::instance()) {
            QMetaObject::invokeMethod(app, [self, sized, gen]() {
                if (!self || self->m_loadGen != gen) return;
                self->setArtworkImage(sized);
            }, Qt::QueuedConnection);
        }
    });
}

void YouLyRhiBkg::setArtworkUrl(const QUrl &url) {
    if (m_artworkUrl == url) {
        return;
    }
    m_artworkUrl = url;
    emit artworkUrlChanged();
    ++m_loadGen;
    const quint64 gen = m_loadGen;

    if (QPointer<QNetworkReply> r = m_activeReply) {
        m_activeReply.clear();
        r->disconnect(this);
        r->abort();
        if (r) r->deleteLater();
    }

    if (!url.isValid() || url.isEmpty()) {
        return;
    }

    if (url.isLocalFile() || url.scheme() == QLatin1String("qrc")) {
        const QString path = url.isLocalFile()
            ? url.toLocalFile()
            : QStringLiteral(":") + url.path();
        QPointer<YouLyRhiBkg> self(this);
        QThreadPool::globalInstance()->start([self, path, gen]() {
            QImage img(path);
            if (img.isNull()) return;
            QImage sized = (img.width() == 512 && img.height() == 512)
                ? img
                : img.scaled(512, 512, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
            if (sized.format() != QImage::Format_RGBA8888) {
                sized = sized.convertToFormat(QImage::Format_RGBA8888);
            }
            if (QCoreApplication *app = QCoreApplication::instance()) {
                QMetaObject::invokeMethod(app, [self, sized, gen]() {
                    if (!self || self->m_loadGen != gen) return;
                    self->setArtworkImage(sized);
                }, Qt::QueuedConnection);
            }
        });
        return;
    }

    // Apple Music artwork URLs often end in .webp; request .jpg for guaranteed Qt QImage decoding
    QUrl fetchUrl = url;
    QString urlStr = url.toString();
    if (urlStr.endsWith(QLatin1String(".webp"), Qt::CaseInsensitive)) {
        urlStr.chop(5);
        urlStr.append(QLatin1String(".jpg"));
        fetchUrl = QUrl(urlStr);
    }

    QQmlEngine *eng = qmlEngine(this);
    QNetworkAccessManager *nam = (eng && eng->networkAccessManager()) ? eng->networkAccessManager() : &m_nam;

    QNetworkRequest req(fetchUrl);
    req.setHeader(QNetworkRequest::UserAgentHeader, QStringLiteral("Mozilla/5.0"));
    req.setAttribute(QNetworkRequest::RedirectPolicyAttribute, QNetworkRequest::NoLessSafeRedirectPolicy);
    req.setAttribute(QNetworkRequest::CacheLoadControlAttribute, QNetworkRequest::PreferCache);
    QNetworkReply *reply = nam->get(req);
    m_activeReply = reply;
    QPointer<YouLyRhiBkg> self(this);
    QPointer<QNetworkReply> safeReply(reply);
    connect(reply, &QNetworkReply::finished, this, [self, safeReply, fetchUrl, gen]() {
        if (safeReply) safeReply->deleteLater();
        if (!self || !safeReply) return;
        if (self->m_activeReply == safeReply) {
            self->m_activeReply = nullptr;
        }
        if (self->m_loadGen == gen) {
            if (safeReply->error() == QNetworkReply::NoError) {
                const QByteArray bytes = safeReply->readAll();
                if (!bytes.isEmpty()) {
                    self->decodeArtworkAsync(bytes, gen);
                }
            } else {
                qWarning("YouLyRhiBkg: artwork fetch failed (%s): %s",
                         qPrintable(fetchUrl.toString()), qPrintable(safeReply->errorString()));
            }
        }
    });
}

void YouLyRhiBkg::setArtworkImage(const QImage &img) {
    if (!m_artworkImage.isNull()) {
        m_previousArtworkImage = m_artworkImage;
        m_artworkTransitionProgress = 0.0;
    } else {
        m_artworkTransitionProgress = 1.0;
    }
    m_artworkImage = img;
    ++m_artworkGeneration;
    emit artworkImageChanged();
    update();
}

void YouLyRhiBkg::setPlaying(bool v) { if (m_playing != v) { m_playing = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setLightweight(bool v) { if (m_lightweight != v) { m_lightweight = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setReducedMotion(bool v) { if (m_reducedMotion != v) { m_reducedMotion = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setBlackScrim(double v) { if (m_blackScrim != v) { m_blackScrim = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setWhiteScrim(double v) { if (m_whiteScrim != v) { m_whiteScrim = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setBrightness(double v) { if (m_brightness != v) { m_brightness = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setContrast(double v) { if (m_contrast != v) { m_contrast = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setSaturate(double v) { if (m_saturate != v) { m_saturate = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setHueRotate(double v) { if (m_hueRotate != v) { m_hueRotate = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setOpacityValue(double v) { if (m_opacityValue != v) { m_opacityValue = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setBlurScale(double v) { if (m_blurScale != v) { m_blurScale = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setPinchEnabled(bool v) { if (m_pinchEnabled != v) { m_pinchEnabled = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setPinchStrength(double v) { if (m_pinchStrength != v) { m_pinchStrength = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setMeshWarpTimeScale(double v) { if (m_meshWarpTimeScale != v) { m_meshWarpTimeScale = v; emit paramsChanged(); update(); } }
void YouLyRhiBkg::setPresetIndex(int v) { if (m_presetIndex != v) { m_presetIndex = v; emit paramsChanged(); update(); } }

void YouLyRhiBkg::setAudioEnergy(double e0, double e1, double e2, double e3) {
    m_audioEnergy = {e0, e1, e2, e3};
}

namespace {
QCache<QString, QImage> &sharedArtworkImageCache() {
    static QCache<QString, QImage> cache(24 * 1024 * 1024);
    return cache;
}
QMutex &sharedArtworkCacheMutex() {
    static QMutex mtx;
    return mtx;
}

class RoundedImageNode : public QSGGeometryNode {
public:
    ~RoundedImageNode() override {
        delete texture;
    }
    QSGTexture *texture = nullptr;
};
}

RoundedArtworkItem::RoundedArtworkItem(QQuickItem *parent) : QQuickItem(parent) {
    setFlag(ItemHasContents, true);
}

RoundedArtworkItem::~RoundedArtworkItem() {
    if (QPointer<QNetworkReply> r = m_reply) {
        m_reply.clear();
        r->disconnect(this);
        r->abort();
        if (r) r->deleteLater();
    }
}

void RoundedArtworkItem::setReady(bool r) {
    if (m_ready != r) {
        m_ready = r;
        emit readyChanged();
    }
}

void RoundedArtworkItem::setSource(const QUrl &url) {
    if (m_source == url) return;
    m_source = url;
    emit sourceChanged();
    startLoad();
}

void RoundedArtworkItem::setRadius(qreal r) {
    if (qFuzzyCompare(m_radius, r)) return;
    m_radius = r;
    emit radiusChanged();
    update();
}

void RoundedArtworkItem::setVerticalAlign(qreal align) {
    if (qFuzzyCompare(m_verticalAlign, align)) return;
    m_verticalAlign = align;
    emit verticalAlignChanged();
    update();
}

void RoundedArtworkItem::setSourceSize(const QSize &sz) {
    if (m_sourceSize == sz) return;
    const bool wasInvalid = !m_sourceSize.isValid() || m_sourceSize.isEmpty();
    m_sourceSize = sz;
    emit sourceSizeChanged();
    if (wasInvalid && m_sourceSize.isValid() && !m_sourceSize.isEmpty() && !m_source.isEmpty()) {
        startLoad();
    }
}

void RoundedArtworkItem::startLoad() {
    ++m_loadGen;
    if (QPointer<QNetworkReply> r = m_reply) {
        m_reply.clear();
        r->disconnect(this);
        r->abort();
        if (r) r->deleteLater();
    }
    if (m_source.isEmpty()) {
        m_image = QImage();
        m_textureDirty = true;
        setReady(false);
        update();
        return;
    }

    const QSize targetSize = (m_sourceSize.isValid() && !m_sourceSize.isEmpty())
        ? m_sourceSize
        : QSize(512, 512);
    const QString cacheKey = m_source.toString() + QStringLiteral("@")
        + QString::number(targetSize.width()) + QStringLiteral("x") + QString::number(targetSize.height());

    {
        QMutexLocker lock(&sharedArtworkCacheMutex());
        if (QImage *hit = sharedArtworkImageCache().object(cacheKey)) {
            m_image = *hit;
            m_textureDirty = true;
            setReady(true);
            update();
            return;
        }
    }

    const quint64 gen = m_loadGen;
    if (m_source.isLocalFile() || m_source.scheme() == QStringLiteral("qrc")) {
        QString path = m_source.isLocalFile()
            ? m_source.toLocalFile()
            : QStringLiteral(":") + m_source.path();
        QPointer<RoundedArtworkItem> self(this);
        QThreadPool::globalInstance()->start([self, path, cacheKey, targetSize, gen]() {
            QImageReader reader(path);
            reader.setAutoTransform(true);
            const QSize orig = reader.size();
            if (orig.isValid() && targetSize.isValid() && !targetSize.isEmpty()) {
                QSize scaled = orig.scaled(targetSize, Qt::KeepAspectRatioByExpanding);
                if (scaled.width() < orig.width() && scaled.height() < orig.height()) {
                    reader.setScaledSize(scaled);
                }
            }
            QImage img = reader.read();
            if (!img.isNull() && img.format() != QImage::Format_RGBA8888_Premultiplied) {
                img = img.convertToFormat(QImage::Format_RGBA8888_Premultiplied);
            }
            if (!img.isNull()) {
                QMutexLocker lock(&sharedArtworkCacheMutex());
                sharedArtworkImageCache().insert(cacheKey, new QImage(img), static_cast<int>(img.sizeInBytes()));
            }
            if (QCoreApplication *app = QCoreApplication::instance()) {
                QMetaObject::invokeMethod(app, [self, img, gen]() {
                    if (!self || self->m_loadGen != gen) return;
                    if (!img.isNull()) {
                        self->m_image = img;
                        self->m_textureDirty = true;
                        self->setReady(true);
                        self->update();
                    }
                }, Qt::QueuedConnection);
            }
        });
        return;
    }

    QQmlEngine *eng = qmlEngine(this);
    QNetworkAccessManager *nam = eng ? eng->networkAccessManager() : nullptr;
    if (!nam) return;

    QNetworkRequest req(m_source);
    req.setAttribute(QNetworkRequest::CacheLoadControlAttribute, QNetworkRequest::PreferCache);
    QNetworkReply *reply = nam->get(req);
    m_reply = reply;
    QPointer<RoundedArtworkItem> self(this);
    QPointer<QNetworkReply> safeReply(reply);
    connect(reply, &QNetworkReply::finished, this, [self, safeReply, cacheKey, targetSize, gen]() {
        if (safeReply) safeReply->deleteLater();
        if (!self || self->m_loadGen != gen || !safeReply) return;
        self->m_reply = nullptr;
        if (safeReply->error() != QNetworkReply::NoError) return;
        QByteArray bytes = safeReply->readAll();
        if (bytes.isEmpty()) return;
        self->decodeAsync(bytes, cacheKey, targetSize, gen);
    });
}

void RoundedArtworkItem::decodeAsync(const QByteArray &bytes, const QString &cacheKey, const QSize &targetSize, quint64 gen) {
    QPointer<RoundedArtworkItem> self(this);
    QThreadPool::globalInstance()->start([self, bytes, cacheKey, targetSize, gen]() {
        QBuffer buf;
        buf.setData(bytes);
        buf.open(QIODevice::ReadOnly);
        QImageReader reader(&buf);
        reader.setAutoTransform(true);
        const QSize orig = reader.size();
        if (orig.isValid() && targetSize.isValid() && !targetSize.isEmpty()) {
            QSize scaled = orig.scaled(targetSize, Qt::KeepAspectRatioByExpanding);
            if (scaled.width() < orig.width() && scaled.height() < orig.height()) {
                reader.setScaledSize(scaled);
            }
        }
        QImage img = reader.read();
        if (!img.isNull() && img.format() != QImage::Format_RGBA8888_Premultiplied) {
            img = img.convertToFormat(QImage::Format_RGBA8888_Premultiplied);
        }
        if (!img.isNull()) {
            QMutexLocker lock(&sharedArtworkCacheMutex());
            sharedArtworkImageCache().insert(cacheKey, new QImage(img), static_cast<int>(img.sizeInBytes()));
        }
        if (QCoreApplication *app = QCoreApplication::instance()) {
            QMetaObject::invokeMethod(app, [self, img, gen]() {
                if (!self || self->m_loadGen != gen) return;
                if (!img.isNull()) {
                    self->m_image = img;
                    self->m_textureDirty = true;
                    self->setReady(true);
                    self->update();
                }
            }, Qt::QueuedConnection);
        }
    });
}

QSGNode *RoundedArtworkItem::updatePaintNode(QSGNode *oldNode, UpdatePaintNodeData *) {
    if (m_image.isNull() || width() <= 0.0 || height() <= 0.0 || !window()) {
        delete oldNode;
        return nullptr;
    }

    auto *node = static_cast<RoundedImageNode *>(oldNode);
    if (!node) {
        node = new RoundedImageNode();
        auto *mat = new QSGTextureMaterial();
        mat->setFiltering(QSGTexture::Linear);
        node->setMaterial(mat);
        node->setFlag(QSGNode::OwnsMaterial, true);
        node->setFlag(QSGNode::OwnsGeometry, true);
        m_textureDirty = true;
    }

    auto *mat = static_cast<QSGTextureMaterial *>(node->material());
    if (m_textureDirty || !node->texture) {
        delete node->texture;
        node->texture = window()->createTextureFromImage(m_image, QQuickWindow::TextureHasAlphaChannel);
        mat->setTexture(node->texture);
        m_textureDirty = false;
        node->markDirty(QSGNode::DirtyMaterial);
    }

    const QSize imgSize = m_image.size();
    const bool geomDirty = !node->geometry()
        || !qFuzzyCompare(m_lastGeomW, width())
        || !qFuzzyCompare(m_lastGeomH, height())
        || !qFuzzyCompare(m_lastGeomRadius, m_radius)
        || !qFuzzyCompare(m_lastGeomVertAlign, m_verticalAlign)
        || m_lastGeomImgSize != imgSize;
    if (!geomDirty) {
        return node;
    }
    m_lastGeomW = width();
    m_lastGeomH = height();
    m_lastGeomRadius = m_radius;
    m_lastGeomVertAlign = m_verticalAlign;
    m_lastGeomImgSize = imgSize;

    const float w = static_cast<float>(width());
    const float h = static_cast<float>(height());
    const float r = std::clamp(static_cast<float>(m_radius), 0.0f, std::min(w, h) * 0.5f);

    const float imgW = static_cast<float>(std::max(1, m_image.width()));
    const float imgH = static_cast<float>(std::max(1, m_image.height()));
    const float imgAspect = imgW / imgH;
    const float itemAspect = w / h;
    float uScale = 1.0f, vScale = 1.0f, uOff = 0.0f, vOff = 0.0f;
    if (imgAspect > itemAspect) {
        uScale = itemAspect / imgAspect;
        uOff = (1.0f - uScale) * 0.5f;
    } else if (imgAspect < itemAspect) {
        vScale = imgAspect / itemAspect;
        vOff = (1.0f - vScale) * static_cast<float>(std::clamp(m_verticalAlign, 0.0, 1.0));
    }

    constexpr int kMaxSegs = 24;
    const int segs = (r > 20.0f) ? kMaxSegs : 8;
    const int vCount = (r > 0.5f) ? ((4 * segs + 4) * 3) : 4;
    QSGGeometry *geom = node->geometry();
    if (!geom || geom->vertexCount() != vCount) {
        geom = new QSGGeometry(QSGGeometry::defaultAttributes_TexturedPoint2D(), vCount);
        node->setGeometry(geom);
    }
    auto *verts = geom->vertexDataAsTexturedPoint2D();
    auto setV = [&](int idx, float x, float y) {
        verts[idx].set(x, y, uOff + (x / w) * uScale, vOff + (y / h) * vScale);
    };

    if (r <= 0.5f) {
        geom->setDrawingMode(QSGGeometry::DrawTriangleStrip);
        setV(0, 0.0f, 0.0f);
        setV(1, 0.0f, h);
        setV(2, w, 0.0f);
        setV(3, w, h);
    } else {
        geom->setDrawingMode(QSGGeometry::DrawTriangles);
        const float cx0 = w * 0.5f;
        const float cy0 = h * 0.5f;
        const struct { float cx; float cy; float start; } corners[4] = {
            {w - r, h - r, 0.0f},
            {r,     h - r, static_cast<float>(M_PI * 0.5)},
            {r,     r,     static_cast<float>(M_PI)},
            {w - r, r,     static_cast<float>(M_PI * 1.5)},
        };
        std::array<std::pair<float, float>, 4 * (kMaxSegs + 1)> ring{};
        int ri = 0;
        for (const auto &c : corners) {
            for (int s = 0; s <= segs; ++s) {
                const float a = c.start + (static_cast<float>(M_PI * 0.5) * s) / segs;
                ring[ri++] = {c.cx + r * std::cos(a), c.cy + r * std::sin(a)};
            }
        }
        int vi = 0;
        for (int i = 0; i < ri; ++i) {
            const auto &p0 = ring[i];
            const auto &p1 = ring[(i + 1) % ri];
            setV(vi++, cx0, cy0);
            setV(vi++, p0.first, p0.second);
            setV(vi++, p1.first, p1.second);
        }
    }
    node->markDirty(QSGNode::DirtyGeometry);
    return node;
}


// ============================================================================
// DualKawaseRhiBackdrop — Native Qt RHI Multi-Pass Dual Kawase Blur
// ============================================================================

namespace {

struct KawaseUniformBlock {
    float uHalfPixel[2];
    float uOffset;
    float uSaturation;
    float uFlipY;
    float uFlipUvY;
    float _pad[2];
};

class DualKawaseRhiRenderer : public QQuickRhiItemRenderer {
public:
    ~DualKawaseRhiRenderer() override {
        releaseResources();
    }

    void initialize(QRhiCommandBuffer * /*cb*/) override {
        if (m_rhi != rhi()) {
            releaseResources();
            m_rhi = rhi();
        }
        if (!m_rhi) {
            return;
        }
        if (!m_sampler) {
            m_sampler.reset(m_rhi->newSampler(
                QRhiSampler::Linear,
                QRhiSampler::Linear,
                QRhiSampler::None,
                QRhiSampler::ClampToEdge,
                QRhiSampler::ClampToEdge
            ));
            m_sampler->create();
        }
        if (!m_vertShader.isValid()) {
            m_vertShader = loadQsbShader(QStringLiteral(":/shaders/kawase_quad.vert.qsb"));
            m_downFrag = loadQsbShader(QStringLiteral(":/shaders/kawase_down.frag.qsb"));
            m_upFrag = loadQsbShader(QStringLiteral(":/shaders/kawase_up.frag.qsb"));
        }
        ensurePipelines();
        ensurePyramid(renderTarget() ? renderTarget()->pixelSize() : QSize(64, 64));
    }

    void synchronize(QQuickRhiItem *item) override {
        auto *backdrop = static_cast<DualKawaseRhiBackdrop *>(item);
        const double nextBlur = backdrop->blurStrength();
        const double nextSat = backdrop->saturation();
        const int nextIter = std::clamp(backdrop->iterations(), 1, kMaxLevels);
        if (!qFuzzyCompare(m_blurStrength, nextBlur)
            || !qFuzzyCompare(m_saturation, nextSat)
            || m_iterations != nextIter) {
            m_blurStrength = nextBlur;
            m_saturation = nextSat;
            m_iterations = nextIter;
            m_paramsDirty = true;
        }

        QQuickItem *srcItem = backdrop->textureSource();
        QSGTextureProvider *provider = (srcItem && srcItem->isTextureProvider())
            ? srcItem->textureProvider()
            : nullptr;

        if (provider != m_connectedProvider) {
            if (m_providerConn) {
                QObject::disconnect(m_providerConn);
            }
            m_connectedProvider = provider;
            m_boundSrcTex = nullptr;
            m_downSrb[0].reset();
            m_paramsDirty = true;
            if (provider) {
                auto genPtr = m_srcGen;
                m_providerConn = QObject::connect(
                    provider,
                    &QSGTextureProvider::textureChanged,
                    provider,
                    [genPtr]() { genPtr->fetch_add(1, std::memory_order_relaxed); },
                    Qt::DirectConnection
                );
            }
        }
    }

    void render(QRhiCommandBuffer *cb) override {
        QRhiRenderTarget *outRt = renderTarget();
        if (!m_rhi || !outRt) {
            return;
        }
        if (!m_finalUpPipeline || m_finalRp != outRt->renderPassDescriptor()) {
            ensurePipelines();
        }
        if (!m_finalUpPipeline) {
            return;
        }

        // Always re-query the live texture from the QPointer-guarded provider on the render thread
        // so we never dereference a freed QSGDynamicTexture or stale QRhiTexture.
        QRhiTexture *srcRhiTex = nullptr;
        QSize srcTexSize;
        if (m_connectedProvider) {
            if (QSGTexture *sgTex = m_connectedProvider->texture()) {
                if (auto *dynTex = qobject_cast<QSGDynamicTexture *>(sgTex)) {
                    if (dynTex->updateTexture()) {
                        m_srcGen->fetch_add(1, std::memory_order_relaxed);
                    }
                }
                if (QRhiTexture *tex = sgTex->rhiTexture()) {
                    if (!sgTex->textureSize().isEmpty()) {
                        srcRhiTex = tex;
                        srcTexSize = sgTex->textureSize();
                    }
                }
            }
        }

        const QSize outSize = outRt->pixelSize();
        if (outSize.isEmpty() || !srcRhiTex) {
            m_boundSrcTex = nullptr;
            m_downSrb[0].reset();
            if (!m_hasValidFrame) {
                cb->beginPass(outRt, Qt::transparent, {1.0f, 0});
                cb->endPass();
            }
            return;
        }

        const bool pyramidResized = (m_pyramidBaseSize != outSize || m_activeLevels <= 0);
        ensurePyramid(outSize);
        if (m_activeLevels <= 0 || !m_downPipeline || !m_upPipeline) {
            if (!m_hasValidFrame) {
                cb->beginPass(outRt, Qt::transparent, {1.0f, 0});
                cb->endPass();
            }
            return;
        }

        m_srcRhiTex = srcRhiTex;
        m_srcTexSize = srcTexSize;
        const uint64_t curGen = m_srcGen->load(std::memory_order_relaxed);
        if (m_hasValidFrame
            && !pyramidResized
            && !m_paramsDirty
            && m_boundSrcTex == m_srcRhiTex
            && curGen == m_lastRenderedGen) {
            return;
        }

        // Rebind level-0 downsample SRB if the ShaderEffectSource recreated its texture
        if (m_boundSrcTex != m_srcRhiTex || !m_downSrb[0]) {
            m_downSrb[0].reset(m_rhi->newShaderResourceBindings());
            m_downSrb[0]->setBindings({
                QRhiShaderResourceBinding::uniformBuffer(
                    0,
                    QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage,
                    m_downUbo[0].get()
                ),
                QRhiShaderResourceBinding::sampledTexture(
                    1,
                    QRhiShaderResourceBinding::FragmentStage,
                    m_srcRhiTex,
                    m_sampler.get()
                ),
            });
            m_downSrb[0]->create();
            m_boundSrcTex = m_srcRhiTex;
        }

        const int levels = std::min(m_iterations, m_activeLevels);
        const float flipY = m_rhi->isYUpInNDC() ? 1.0f : -1.0f;
        const float flipUvY = m_rhi->isYUpInFramebuffer() ? 0.0f : 1.0f;
        const float offset = std::clamp(static_cast<float>(m_blurStrength), 0.1f, 1.5f) * 0.85f;

        QRhiResourceUpdateBatch *u = m_rhi->nextResourceUpdateBatch();

        // Populate downsample UBOs
        QSize prevSize = m_srcTexSize.isEmpty() ? outSize : m_srcTexSize;
        for (int i = 0; i < levels; ++i) {
            KawaseUniformBlock ubo = {};
            ubo.uHalfPixel[0] = 0.5f / static_cast<float>(std::max(1, prevSize.width()));
            ubo.uHalfPixel[1] = 0.5f / static_cast<float>(std::max(1, prevSize.height()));
            ubo.uOffset = offset;
            ubo.uSaturation = 1.0f;
            ubo.uFlipY = flipY;
            ubo.uFlipUvY = flipUvY;
            u->updateDynamicBuffer(m_downUbo[i].get(), 0, sizeof(ubo), &ubo);
            prevSize = m_levelSizes[i];
        }

        // Populate upsample UBOs (from levels-1 back down to 0 -> outRt)
        for (int i = levels - 1; i >= 0; --i) {
            const QSize srcSz = m_levelSizes[i];
            KawaseUniformBlock ubo = {};
            ubo.uHalfPixel[0] = 0.5f / static_cast<float>(std::max(1, srcSz.width()));
            ubo.uHalfPixel[1] = 0.5f / static_cast<float>(std::max(1, srcSz.height()));
            ubo.uOffset = offset;
            ubo.uSaturation = (i == 0) ? static_cast<float>(m_saturation) : 1.0f;
            ubo.uFlipY = flipY;
            ubo.uFlipUvY = flipUvY;
            u->updateDynamicBuffer(m_upUbo[i].get(), 0, sizeof(ubo), &ubo);
        }

        cb->resourceUpdate(u);

        // 1. Downsample chain: src -> L0 -> L1 -> ... -> L(levels-1)
        for (int i = 0; i < levels; ++i) {
            const QSize dstSz = m_levelSizes[i];
            cb->beginPass(m_levelRt[i].get(), Qt::transparent, {1.0f, 0});
            cb->setGraphicsPipeline(m_downPipeline.get());
            cb->setViewport(QRhiViewport(0, 0, dstSz.width(), dstSz.height()));
            cb->setShaderResources(m_downSrb[i].get());
            cb->draw(3);
            cb->endPass();
        }

        // 2. Upsample chain: L(levels-1) -> ... -> L0 -> outRt
        for (int i = levels - 1; i >= 0; --i) {
            QRhiRenderTarget *dstRt = (i == 0) ? outRt : m_levelRt[i - 1].get();
            const QSize dstSz = (i == 0) ? outSize : m_levelSizes[i - 1];
            QRhiGraphicsPipeline *pipe = (i == 0) ? m_finalUpPipeline.get() : m_upPipeline.get();
            cb->beginPass(dstRt, Qt::transparent, {1.0f, 0});
            cb->setGraphicsPipeline(pipe);
            cb->setViewport(QRhiViewport(0, 0, dstSz.width(), dstSz.height()));
            cb->setShaderResources(m_upSrb[i].get());
            cb->draw(3);
            cb->endPass();
        }
        m_hasValidFrame = true;
        m_paramsDirty = false;
        m_lastRenderedGen = curGen;
    }

private:
    static constexpr int kMaxLevels = 4;

    void releaseResources() {
        if (m_providerConn) {
            QObject::disconnect(m_providerConn);
        }
        m_connectedProvider = nullptr;
        m_boundSrcTex = nullptr;
        m_srcRhiTex = nullptr;
        for (int i = 0; i < kMaxLevels; ++i) {
            m_downSrb[i].reset();
            m_upSrb[i].reset();
            m_downUbo[i].reset();
            m_upUbo[i].reset();
            m_levelRp[i].reset();
            m_levelRt[i].reset();
            m_levelTex[i].reset();
        }
        m_downPipeline.reset();
        m_upPipeline.reset();
        m_finalUpPipeline.reset();
        m_finalRp = nullptr;
        m_dummySrb.reset();
        m_dummyUbo.reset();
        m_dummyTex.reset();
        m_sampler.reset();
        m_pyramidBaseSize = QSize();
        m_activeLevels = 0;
        m_hasValidFrame = false;
        m_paramsDirty = true;
    }

    void ensurePipelines() {
        if (!m_rhi || !m_vertShader.isValid() || !m_downFrag.isValid() || !m_upFrag.isValid()) {
            return;
        }
        QRhiRenderTarget *outRt = renderTarget();
        if (!outRt) {
            return;
        }

        if (!m_dummyUbo) {
            m_dummyUbo.reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(KawaseUniformBlock)));
            m_dummyUbo->create();
        }
        if (!m_dummyTex) {
            m_dummyTex.reset(m_rhi->newTexture(QRhiTexture::RGBA8, QSize(4, 4), 1, QRhiTexture::RenderTarget));
            m_dummyTex->create();
        }
        if (!m_dummySrb) {
            m_dummySrb.reset(m_rhi->newShaderResourceBindings());
            m_dummySrb->setBindings({
                QRhiShaderResourceBinding::uniformBuffer(
                    0,
                    QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage,
                    m_dummyUbo.get()
                ),
                QRhiShaderResourceBinding::sampledTexture(
                    1,
                    QRhiShaderResourceBinding::FragmentStage,
                    m_dummyTex.get(),
                    m_sampler.get()
                ),
            });
            m_dummySrb->create();
        }

        if (!m_finalUpPipeline || m_finalRp != outRt->renderPassDescriptor()) {
            m_finalRp = outRt->renderPassDescriptor();
            m_finalUpPipeline.reset(m_rhi->newGraphicsPipeline());
            m_finalUpPipeline->setShaderStages({
                {QRhiShaderStage::Vertex, m_vertShader},
                {QRhiShaderStage::Fragment, m_upFrag},
            });
            m_finalUpPipeline->setVertexInputLayout(QRhiVertexInputLayout());
            m_finalUpPipeline->setShaderResourceBindings(m_dummySrb.get());
            m_finalUpPipeline->setRenderPassDescriptor(m_finalRp);
            m_finalUpPipeline->create();
        }
    }

    void ensurePyramid(const QSize &baseSize) {
        if (!m_rhi || baseSize.isEmpty()) {
            return;
        }
        if (m_pyramidBaseSize == baseSize && m_activeLevels > 0 && m_downPipeline && m_upPipeline) {
            return;
        }
        m_pyramidBaseSize = baseSize;
        m_boundSrcTex = nullptr;
        m_activeLevels = kMaxLevels;

        int w = baseSize.width();
        int h = baseSize.height();
        for (int i = 0; i < kMaxLevels; ++i) {
            w = std::max(2, (w + 1) / 2);
            h = std::max(2, (h + 1) / 2);
            m_levelSizes[i] = QSize(w, h);

            m_levelTex[i].reset(m_rhi->newTexture(
                QRhiTexture::RGBA8,
                m_levelSizes[i],
                1,
                QRhiTexture::RenderTarget
            ));
            m_levelTex[i]->create();

            QRhiTextureRenderTargetDescription rtDesc(QRhiColorAttachment(m_levelTex[i].get()));
            m_levelRt[i].reset(m_rhi->newTextureRenderTarget(rtDesc));
            m_levelRp[i].reset(m_levelRt[i]->newCompatibleRenderPassDescriptor());
            m_levelRt[i]->setRenderPassDescriptor(m_levelRp[i].get());
            m_levelRt[i]->create();

            if (!m_downUbo[i]) {
                m_downUbo[i].reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(KawaseUniformBlock)));
                m_downUbo[i]->create();
            }
            if (!m_upUbo[i]) {
                m_upUbo[i].reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(KawaseUniformBlock)));
                m_upUbo[i]->create();
            }
        }

        // Level 0 downsample SRB is created lazily once m_srcRhiTex is known
        m_downSrb[0].reset();
        for (int i = 1; i < kMaxLevels; ++i) {
            m_downSrb[i].reset(m_rhi->newShaderResourceBindings());
            m_downSrb[i]->setBindings({
                QRhiShaderResourceBinding::uniformBuffer(
                    0,
                    QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage,
                    m_downUbo[i].get()
                ),
                QRhiShaderResourceBinding::sampledTexture(
                    1,
                    QRhiShaderResourceBinding::FragmentStage,
                    m_levelTex[i - 1].get(),
                    m_sampler.get()
                ),
            });
            m_downSrb[i]->create();
        }
        for (int i = 0; i < kMaxLevels; ++i) {
            m_upSrb[i].reset(m_rhi->newShaderResourceBindings());
            m_upSrb[i]->setBindings({
                QRhiShaderResourceBinding::uniformBuffer(
                    0,
                    QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage,
                    m_upUbo[i].get()
                ),
                QRhiShaderResourceBinding::sampledTexture(
                    1,
                    QRhiShaderResourceBinding::FragmentStage,
                    m_levelTex[i].get(),
                    m_sampler.get()
                ),
            });
            m_upSrb[i]->create();
        }

        if (!m_downPipeline) {
            m_downPipeline.reset(m_rhi->newGraphicsPipeline());
            m_downPipeline->setShaderStages({
                {QRhiShaderStage::Vertex, m_vertShader},
                {QRhiShaderStage::Fragment, m_downFrag},
            });
            m_downPipeline->setVertexInputLayout(QRhiVertexInputLayout());
            m_downPipeline->setShaderResourceBindings(m_dummySrb.get());
            m_downPipeline->setRenderPassDescriptor(m_levelRp[0].get());
            m_downPipeline->create();
        }
        if (!m_upPipeline) {
            m_upPipeline.reset(m_rhi->newGraphicsPipeline());
            m_upPipeline->setShaderStages({
                {QRhiShaderStage::Vertex, m_vertShader},
                {QRhiShaderStage::Fragment, m_upFrag},
            });
            m_upPipeline->setVertexInputLayout(QRhiVertexInputLayout());
            m_upPipeline->setShaderResourceBindings(m_dummySrb.get());
            m_upPipeline->setRenderPassDescriptor(m_levelRp[0].get());
            m_upPipeline->create();
        }
    }

    QRhi *m_rhi = nullptr;
    std::unique_ptr<QRhiSampler> m_sampler;
    QShader m_vertShader;
    QShader m_downFrag;
    QShader m_upFrag;

    std::unique_ptr<QRhiBuffer> m_dummyUbo;
    std::unique_ptr<QRhiTexture> m_dummyTex;
    std::unique_ptr<QRhiShaderResourceBindings> m_dummySrb;
    std::unique_ptr<QRhiGraphicsPipeline> m_downPipeline;
    std::unique_ptr<QRhiGraphicsPipeline> m_upPipeline;
    std::unique_ptr<QRhiGraphicsPipeline> m_finalUpPipeline;
    QRhiRenderPassDescriptor *m_finalRp = nullptr;

    QSize m_pyramidBaseSize;
    int m_activeLevels = 0;
    std::array<QSize, kMaxLevels> m_levelSizes{};
    std::array<std::unique_ptr<QRhiTexture>, kMaxLevels> m_levelTex;
    std::array<std::unique_ptr<QRhiTextureRenderTarget>, kMaxLevels> m_levelRt;
    std::array<std::unique_ptr<QRhiRenderPassDescriptor>, kMaxLevels> m_levelRp;
    std::array<std::unique_ptr<QRhiBuffer>, kMaxLevels> m_downUbo;
    std::array<std::unique_ptr<QRhiBuffer>, kMaxLevels> m_upUbo;
    std::array<std::unique_ptr<QRhiShaderResourceBindings>, kMaxLevels> m_downSrb;
    std::array<std::unique_ptr<QRhiShaderResourceBindings>, kMaxLevels> m_upSrb;

    QPointer<QSGTextureProvider> m_connectedProvider;
    QMetaObject::Connection m_providerConn;
    QRhiTexture *m_srcRhiTex = nullptr;
    QRhiTexture *m_boundSrcTex = nullptr;
    QSize m_srcTexSize;
    std::shared_ptr<std::atomic<uint64_t>> m_srcGen = std::make_shared<std::atomic<uint64_t>>(1);
    uint64_t m_lastRenderedGen = 0;
    bool m_hasValidFrame = false;
    bool m_paramsDirty = true;

    double m_blurStrength = 0.90;
    double m_saturation = 1.85;
    int m_iterations = 4;
};

} // namespace

DualKawaseRhiBackdrop::DualKawaseRhiBackdrop(QQuickItem *parent)
    : QQuickRhiItem(parent) {
    setAlphaBlending(false);
}

DualKawaseRhiBackdrop::~DualKawaseRhiBackdrop() {
    if (m_syncConn) {
        QObject::disconnect(m_syncConn);
    }
}

void DualKawaseRhiBackdrop::itemChange(ItemChange change, const ItemChangeData &value) {
    QQuickRhiItem::itemChange(change, value);
    if (change == ItemSceneChange) {
        if (m_syncConn) {
            QObject::disconnect(m_syncConn);
        }
        if (QQuickWindow *win = value.window) {
            m_syncConn = QObject::connect(
                win,
                &QQuickWindow::afterAnimating,
                this,
                [this]() {
                    if (isVisible() && m_textureSource && m_textureSource->isVisible()) {
                        update();
                    }
                },
                Qt::DirectConnection
            );
        }
    }
}

QQuickRhiItemRenderer *DualKawaseRhiBackdrop::createRenderer() {
    return new DualKawaseRhiRenderer();
}

void DualKawaseRhiBackdrop::setTextureSource(QQuickItem *src) {
    if (m_textureSource == src) {
        return;
    }
    m_textureSource = src;
    emit textureSourceChanged();
    update();
}

void DualKawaseRhiBackdrop::setBlurStrength(double v) {
    if (qFuzzyCompare(m_blurStrength, v)) {
        return;
    }
    m_blurStrength = v;
    emit paramsChanged();
    update();
}

void DualKawaseRhiBackdrop::setSaturation(double v) {
    if (qFuzzyCompare(m_saturation, v)) {
        return;
    }
    m_saturation = v;
    emit paramsChanged();
    update();
}

void DualKawaseRhiBackdrop::setIterations(int v) {
    v = std::clamp(v, 1, 4);
    if (m_iterations == v) {
        return;
    }
    m_iterations = v;
    emit paramsChanged();
    update();
}

extern "C" void youly_register_rhi_qml_types() {
    qmlRegisterType<YouLyRhiBkg>("com.amuseic.rhi", 1, 0, "YouLyRhiBkg");
    qmlRegisterType<RoundedArtworkItem>("com.amuseic.rhi", 1, 0, "RoundedArtworkItem");
    qmlRegisterType<DualKawaseRhiBackdrop>("com.amuseic.rhi", 1, 0, "DualKawaseRhiBackdrop");
}

namespace {
class AmuseicCacheNamFactory : public QQmlNetworkAccessManagerFactory {
public:
    explicit AmuseicCacheNamFactory(const QString &cacheDir)
        : m_cacheDir(cacheDir) {}

    QNetworkAccessManager *create(QObject *parent) override {
        auto *nam = new QNetworkAccessManager(parent);
        auto *diskCache = new QNetworkDiskCache(nam);
        diskCache->setCacheDirectory(m_cacheDir);
        diskCache->setMaximumCacheSize(256LL * 1024 * 1024);
        nam->setCache(diskCache);
        return nam;
    }

private:
    QString m_cacheDir;
};

void pruneExpiredImageCache(const QString &cacheDir, qint64 maxAgeSecs) {
    const QDateTime now = QDateTime::currentDateTimeUtc();
    QDirIterator it(cacheDir, QDir::Files, QDirIterator::Subdirectories);
    while (it.hasNext()) {
        it.next();
        const QFileInfo fi = it.fileInfo();
        if (fi.lastModified().toUTC().secsTo(now) > maxAgeSecs) {
            QFile::remove(fi.filePath());
        }
    }
}
}

extern "C" void amuseic_install_image_disk_cache(void *qml_engine) {
    if (!qml_engine) return;
    auto *engine = static_cast<QQmlApplicationEngine *>(qml_engine);
    QString cacheRoot = QStandardPaths::writableLocation(QStandardPaths::CacheLocation);
    if (cacheRoot.isEmpty()) {
        cacheRoot = QDir::homePath() + QStringLiteral("/Library/Caches/amuseic");
    }
    const QString imageCacheDir = cacheRoot + QStringLiteral("/images");
    QDir().mkpath(imageCacheDir);
    QThreadPool::globalInstance()->start([imageCacheDir]() {
        pruneExpiredImageCache(imageCacheDir, 7LL * 24 * 60 * 60);
    });
    QPixmapCache::setCacheLimit(32 * 1024);
    static AmuseicCacheNamFactory *s_factory = nullptr;
    if (!s_factory) {
        s_factory = new AmuseicCacheNamFactory(imageCacheDir);
    }
    engine->setNetworkAccessManagerFactory(s_factory);
}

extern "C" void amuseic_clear_image_cache() {
    {
        QMutexLocker lock(&sharedArtworkCacheMutex());
        sharedArtworkImageCache().clear();
    }
    QPixmapCache::clear();
    QString cacheRoot = QStandardPaths::writableLocation(QStandardPaths::CacheLocation);
    if (cacheRoot.isEmpty()) {
        cacheRoot = QDir::homePath() + QStringLiteral("/Library/Caches/amuseic");
    }
    const QString imageCacheDir = cacheRoot + QStringLiteral("/images");
    QDirIterator it(imageCacheDir, QDir::Files, QDirIterator::Subdirectories);
    while (it.hasNext()) {
        it.next();
        QFile::remove(it.filePath());
    }
}
