#include "text_blur_rhi.h"

#include <QFile>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QSGRenderNode>
#include <QSGTexture>
#include <QSGTextureProvider>
#include <rhi/qrhi.h>
#include <rhi/qshader.h>

#include <algorithm>
#include <cmath>
#include <cstdint>

namespace {

QShader loadLyricsQsbShader(const QString &path) {
    QFile f(path);
    if (!f.open(QIODevice::ReadOnly)) {
        qWarning("TextBlurRhi: failed to open shader %s", qPrintable(path));
        return QShader();
    }
    return QShader::fromSerialized(f.readAll());
}

struct TextBlurUniformBlock {
    float uTexel[2];
    float uDir[2];
    float uSigma;
    int32_t uRadius;
    float uFlipY;
    float uFlipUvY;
    float uOpacity;
    float _pad0;
    float _pad1;
    float _pad2;
};

class TextBlurRenderNode : public QSGRenderNode {
public:
    explicit TextBlurRenderNode(std::shared_ptr<std::atomic<bool>> armed)
        : m_armed(std::move(armed)) {}

    ~TextBlurRenderNode() override {
        releaseResources();
    }

    RenderingFlags flags() const override {
        return BoundedRectRendering | NoExternalRendering;
    }

    StateFlags changedStates() const override {
        return ViewportState | ScissorState;
    }

    QRectF rect() const override {
        return QRectF(0.0, 0.0, m_itemWidth, m_itemHeight);
    }

    void sync(TextBlurRhiItem *blurItem) {
        m_window = blurItem->window();
        const double nextSigma = std::max(0.0, blurItem->sigma());
        const double nextWidth = std::max(1.0, blurItem->width());
        const double nextHeight = std::max(1.0, blurItem->height());
        if (!qFuzzyCompare(m_sigma, nextSigma)
            || !qFuzzyCompare(m_itemWidth, nextWidth)
            || !qFuzzyCompare(m_itemHeight, nextHeight)) {
            m_sigma = nextSigma;
            m_itemWidth = nextWidth;
            m_itemHeight = nextHeight;
            m_paramsDirty = true;
        }

        QQuickItem *srcItem = blurItem->textureSource();
        QSGTextureProvider *provider = (srcItem && srcItem->isTextureProvider())
            ? srcItem->textureProvider()
            : nullptr;

        if (provider != m_connectedProvider) {
            if (m_providerConn) {
                QObject::disconnect(m_providerConn);
            }
            m_connectedProvider = provider;
            m_boundSrcTex = nullptr;
            m_srcGen->fetch_add(1, std::memory_order_relaxed);
            m_paramsDirty = true;
            if (provider) {
                auto genPtr = m_srcGen;
                auto armedPtr = m_armed;
                m_providerConn = QObject::connect(
                    provider,
                    &QSGTextureProvider::textureChanged,
                    provider,
                    [genPtr, armedPtr]() {
                        genPtr->fetch_add(1, std::memory_order_relaxed);
                        if (armedPtr) {
                            armedPtr->store(true, std::memory_order_release);
                        }
                    },
                    Qt::DirectConnection
                );
            }
        }
    }

    // Runs AFTER QSGRenderer::preprocess() has updated the lyric line's layer texture
    // and BEFORE cb->beginPass() starts the main/parent render pass.
    void prepare() override {
        m_canRender = false;

        QRhi *r = m_window ? m_window->rhi() : nullptr;
        QRhiCommandBuffer *cb = commandBuffer();
        QRhiRenderTarget *rt = renderTarget();
        if (!r || !cb || !rt) {
            return;
        }
        const float op = static_cast<float>(std::clamp(inheritedOpacity(), 0.0, 1.0));
        if (op <= 0.001f) {
            return;
        }

        if (m_rhi != r) {
            releaseRhiResources();
            m_rhi = r;
        }
        if (!ensureCoreResources()) {
            return;
        }

        QRhiTexture *srcRhiTex = nullptr;
        QSize srcTexSize;
        if (m_connectedProvider) {
            if (QSGTexture *sgTex = m_connectedProvider->texture()) {
                if (QRhiTexture *tex = sgTex->rhiTexture()) {
                    if (!sgTex->textureSize().isEmpty()) {
                        srcRhiTex = tex;
                        srcTexSize = sgTex->textureSize();
                    }
                }
            }
        }
        if (!srcRhiTex || srcTexSize.isEmpty()) {
            m_boundSrcTex = nullptr;
            m_srbH.reset();
            return;
        }

        const QSize rtPx = rt->pixelSize();
        if (rtPx.isEmpty()) {
            return;
        }
        const QMatrix4x4 proj = projectionMatrix() ? *projectionMatrix() : QMatrix4x4();
        const QMatrix4x4 mv = matrix() ? *matrix() : QMatrix4x4();
        const QMatrix4x4 mvp = proj * mv;
        const QVector4D c0 = mvp * QVector4D(0.0f, 0.0f, 0.0f, 1.0f);
        const QVector4D c1 = mvp * QVector4D(static_cast<float>(m_itemWidth), static_cast<float>(m_itemHeight), 0.0f, 1.0f);
        if (std::abs(c0.w()) < 1e-6f || std::abs(c1.w()) < 1e-6f) {
            return;
        }
        const float ndcX0 = c0.x() / c0.w();
        const float ndcY0 = c0.y() / c0.w();
        const float ndcX1 = c1.x() / c1.w();
        const float ndcY1 = c1.y() / c1.w();
        const float ySign = m_rhi->isYUpInNDC() ? 1.0f : -1.0f;
        const float pxX0 = (ndcX0 * 0.5f + 0.5f) * static_cast<float>(rtPx.width());
        const float pxX1 = (ndcX1 * 0.5f + 0.5f) * static_cast<float>(rtPx.width());
        const float pxY0 = (ndcY0 * ySign * 0.5f + 0.5f) * static_cast<float>(rtPx.height());
        const float pxY1 = (ndcY1 * ySign * 0.5f + 0.5f) * static_cast<float>(rtPx.height());
        const float vpX = std::min(pxX0, pxX1);
        const float vpY = std::min(pxY0, pxY1);
        const float wPx = std::abs(pxX1 - pxX0);
        const float hPx = std::abs(pxY1 - pxY0);
        if (wPx < 1.0f || hPx < 1.0f) {
            return;
        }
        const float dpr = static_cast<float>(srcTexSize.width()) / static_cast<float>(std::max(1.0, m_itemWidth));
        const float physSigma = static_cast<float>(m_sigma) * std::max(1.0f, dpr);
        const QSize blurSize = srcTexSize;
        const float blurSigma = physSigma;

        m_finalViewport = QRhiViewport(vpX, vpY, wPx, hPx);
        m_rtPixelSize = rtPx;

        ensureFinalPipeline(rt);
        if (!m_finalPipe) {
            return;
        }

        const bool tempResized = (m_tempSize != blurSize || !m_tempTex || !m_tempRt || !m_cachedTex || !m_cachedRt || !m_pipeH);
        ensureTempTarget(blurSize);
        if (!m_tempRt || !m_cachedRt || !m_pipeH || !m_uboH || !m_uboV || !m_uboBlit || !m_srbV || !m_srbBlit) {
            return;
        }

        const float flipY = m_rhi->isYUpInNDC() ? 1.0f : -1.0f;
        const float flipUvY = m_rhi->isYUpInFramebuffer() ? 0.0f : 1.0f;
        const bool targetInvertedY = ((ndcY0 - ndcY1) * ySign) < 0.0f;
        const float finalFlipY = targetInvertedY ? -flipY : flipY;
        const int radius = (blurSigma > 0.05f)
            ? std::clamp(static_cast<int>(std::ceil(blurSigma * 3.0f)), 1, 64)
            : 0;

        m_srcRhiTex = srcRhiTex;
        const uint64_t curGen = m_srcGen->load(std::memory_order_relaxed);
        const bool needBlur = !m_hasValidFrame
            || tempResized
            || m_paramsDirty
            || m_boundSrcTex != m_srcRhiTex
            || curGen != m_lastRenderedGen;

        if (m_boundSrcTex != m_srcRhiTex || !m_srbH) {
            m_srbH.reset(m_rhi->newShaderResourceBindings());
            m_srbH->setBindings({
                QRhiShaderResourceBinding::uniformBuffer(
                    0,
                    QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage,
                    m_uboH.get()
                ),
                QRhiShaderResourceBinding::sampledTexture(
                    1,
                    QRhiShaderResourceBinding::FragmentStage,
                    m_srcRhiTex,
                    m_sampler.get()
                ),
            });
            if (!m_srbH->create()) {
                m_srbH.reset();
                m_boundSrcTex = nullptr;
                return;
            }
            m_boundSrcTex = m_srcRhiTex;
        }

        QRhiResourceUpdateBatch *u = m_rhi->nextResourceUpdateBatch();

        if (needBlur) {
            const float invW = 1.0f / static_cast<float>(std::max(1, blurSize.width()));
            const float invH = 1.0f / static_cast<float>(std::max(1, blurSize.height()));

            TextBlurUniformBlock uboH = {};
            uboH.uTexel[0] = invW;
            uboH.uTexel[1] = invH;
            uboH.uDir[0] = 1.0f;
            uboH.uDir[1] = 0.0f;
            uboH.uSigma = blurSigma;
            uboH.uRadius = radius;
            uboH.uFlipY = flipY;
            uboH.uFlipUvY = 1.0f;
            uboH.uOpacity = 1.0f;
            u->updateDynamicBuffer(m_uboH.get(), 0, sizeof(uboH), &uboH);

            TextBlurUniformBlock uboV = {};
            uboV.uTexel[0] = invW;
            uboV.uTexel[1] = invH;
            uboV.uDir[0] = 0.0f;
            uboV.uDir[1] = 1.0f;
            uboV.uSigma = blurSigma;
            uboV.uRadius = radius;
            uboV.uFlipY = flipY;
            uboV.uFlipUvY = flipUvY;
            uboV.uOpacity = 1.0f;
            u->updateDynamicBuffer(m_uboV.get(), 0, sizeof(uboV), &uboV);
        }

        TextBlurUniformBlock uboBlit = {};
        uboBlit.uTexel[0] = 1.0f / static_cast<float>(std::max(1, blurSize.width()));
        uboBlit.uTexel[1] = 1.0f / static_cast<float>(std::max(1, blurSize.height()));
        uboBlit.uDir[0] = 0.0f;
        uboBlit.uDir[1] = 0.0f;
        uboBlit.uSigma = 0.0f;
        uboBlit.uRadius = 0;
        uboBlit.uFlipY = finalFlipY;
        uboBlit.uFlipUvY = flipUvY;
        uboBlit.uOpacity = op;
        u->updateDynamicBuffer(m_uboBlit.get(), 0, sizeof(uboBlit), &uboBlit);

        cb->resourceUpdate(u);

        if (needBlur) {
            const QRhiViewport offVp(0, 0, blurSize.width(), blurSize.height());
            cb->beginPass(m_tempRt.get(), Qt::transparent, {1.0f, 0});
            cb->setGraphicsPipeline(m_pipeH.get());
            cb->setViewport(offVp);
            cb->setShaderResources(m_srbH.get());
            cb->draw(3);
            cb->endPass();

            cb->beginPass(m_cachedRt.get(), Qt::transparent, {1.0f, 0});
            cb->setGraphicsPipeline(m_pipeH.get());
            cb->setViewport(offVp);
            cb->setShaderResources(m_srbV.get());
            cb->draw(3);
            cb->endPass();
        }

        m_hasValidFrame = true;
        m_paramsDirty = false;
        m_lastRenderedGen = curGen;
        m_canRender = true;
    }

    void render(const RenderState *state) override {
        if (!m_canRender || !m_finalPipe || !m_srbBlit) {
            return;
        }
        QRhiCommandBuffer *cb = commandBuffer();
        if (!cb) {
            return;
        }
        const auto vp = m_finalViewport.viewport();
        int sx0 = static_cast<int>(std::floor(vp[0]));
        int sy0 = static_cast<int>(std::floor(vp[1]));
        int sx1 = static_cast<int>(std::ceil(vp[0] + vp[2]));
        int sy1 = static_cast<int>(std::ceil(vp[1] + vp[3]));
        if (state && state->scissorEnabled()) {
            const QRect sr = state->scissorRect();
            sx0 = std::max(sx0, sr.x());
            sy0 = std::max(sy0, sr.y());
            sx1 = std::min(sx1, sr.x() + sr.width());
            sy1 = std::min(sy1, sr.y() + sr.height());
        }
        sx0 = std::max(0, sx0);
        sy0 = std::max(0, sy0);
        sx1 = std::min(m_rtPixelSize.width(), sx1);
        sy1 = std::min(m_rtPixelSize.height(), sy1);
        if (sx1 <= sx0 || sy1 <= sy0) {
            return;
        }

        cb->setGraphicsPipeline(m_finalPipe.get());
        cb->setViewport(m_finalViewport);
        cb->setScissor(QRhiScissor(sx0, sy0, sx1 - sx0, sy1 - sy0));
        cb->setShaderResources(m_srbBlit.get());
        cb->draw(3);
    }

    void releaseResources() override {
        if (m_providerConn) {
            QObject::disconnect(m_providerConn);
        }
        m_connectedProvider = nullptr;
        releaseRhiResources();
    }

private:
    void releaseRhiResources() {
        m_boundSrcTex = nullptr;
        m_srcRhiTex = nullptr;
        m_srbH.reset();
        m_srbV.reset();
        m_srbBlit.reset();
        m_uboH.reset();
        m_uboV.reset();
        m_uboBlit.reset();
        m_pipeH.reset();
        m_finalPipe.reset();
        m_finalRpFormat.clear();
        m_finalSampleCount = 0;
        m_cachedRt.reset();
        m_cachedRp.reset();
        m_cachedTex.reset();
        m_tempRt.reset();
        m_tempRp.reset();
        m_tempTex.reset();
        m_dummySrb.reset();
        m_dummyUbo.reset();
        m_dummyTex.reset();
        m_sampler.reset();
        m_tempSize = QSize();
        m_hasValidFrame = false;
        m_paramsDirty = true;
        m_canRender = false;
    }

    bool ensureCoreResources() {
        if (!m_rhi) {
            return false;
        }
        if (!m_sampler) {
            m_sampler.reset(m_rhi->newSampler(
                QRhiSampler::Linear,
                QRhiSampler::Linear,
                QRhiSampler::None,
                QRhiSampler::ClampToEdge,
                QRhiSampler::ClampToEdge
            ));
            if (!m_sampler->create()) {
                m_sampler.reset();
                return false;
            }
        }
        if (!m_vertShader.isValid()) {
            m_vertShader = loadLyricsQsbShader(QStringLiteral(":/amuseic_lyrics/shaders/text_blur_rhi.vert.qsb"));
            m_fragShader = loadLyricsQsbShader(QStringLiteral(":/amuseic_lyrics/shaders/text_blur_rhi.frag.qsb"));
        }
        if (!m_vertShader.isValid() || !m_fragShader.isValid()) {
            return false;
        }
        if (!m_dummyUbo) {
            m_dummyUbo.reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(TextBlurUniformBlock)));
            if (!m_dummyUbo->create()) {
                m_dummyUbo.reset();
                return false;
            }
        }
        if (!m_dummyTex) {
            m_dummyTex.reset(m_rhi->newTexture(QRhiTexture::RGBA8, QSize(4, 4), 1, QRhiTexture::RenderTarget));
            if (!m_dummyTex->create()) {
                m_dummyTex.reset();
                return false;
            }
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
            if (!m_dummySrb->create()) {
                m_dummySrb.reset();
                return false;
            }
        }
        return true;
    }

    void ensureFinalPipeline(QRhiRenderTarget *rt) {
        if (!m_rhi || !rt || !rt->renderPassDescriptor()) {
            return;
        }
        const QVector<quint32> fmt = rt->renderPassDescriptor()->serializedFormat();
        const int samples = rt->sampleCount();
        if (m_finalPipe && m_finalRpFormat == fmt && m_finalSampleCount == samples) {
            return;
        }
        m_finalPipe.reset(m_rhi->newGraphicsPipeline());
        m_finalPipe->setShaderStages({
            {QRhiShaderStage::Vertex, m_vertShader},
            {QRhiShaderStage::Fragment, m_fragShader},
        });
        m_finalPipe->setVertexInputLayout(QRhiVertexInputLayout());
        m_finalPipe->setShaderResourceBindings(m_dummySrb.get());
        m_finalPipe->setRenderPassDescriptor(rt->renderPassDescriptor());
        m_finalPipe->setSampleCount(samples);
        m_finalPipe->setFlags(QRhiGraphicsPipeline::UsesScissor);
        QRhiGraphicsPipeline::TargetBlend blend;
        blend.enable = true;
        blend.srcColor = QRhiGraphicsPipeline::One;
        blend.dstColor = QRhiGraphicsPipeline::OneMinusSrcAlpha;
        blend.srcAlpha = QRhiGraphicsPipeline::One;
        blend.dstAlpha = QRhiGraphicsPipeline::OneMinusSrcAlpha;
        m_finalPipe->setTargetBlends({blend});
        if (!m_finalPipe->create()) {
            m_finalPipe.reset();
            return;
        }
        m_finalRpFormat = fmt;
        m_finalSampleCount = samples;
    }

    void ensureTempTarget(const QSize &size) {
        if (!m_rhi || size.isEmpty()) {
            return;
        }
        if (m_tempSize == size && m_tempTex && m_tempRt && m_cachedTex && m_cachedRt && m_pipeH) {
            return;
        }
        m_tempSize = size;
        m_pipeH.reset();
        m_srbV.reset();
        m_srbH.reset();
        m_srbBlit.reset();
        m_boundSrcTex = nullptr;
        m_cachedRt.reset();
        m_cachedRp.reset();
        m_cachedTex.reset();
        m_tempRt.reset();
        m_tempRp.reset();
        m_tempTex.reset();

        auto resetTemp = [this]() {
            m_pipeH.reset();
            m_srbV.reset();
            m_srbBlit.reset();
            m_cachedRt.reset();
            m_cachedRp.reset();
            m_cachedTex.reset();
            m_tempRt.reset();
            m_tempRp.reset();
            m_tempTex.reset();
            m_tempSize = QSize();
        };

        m_tempTex.reset(m_rhi->newTexture(QRhiTexture::RGBA8, size, 1, QRhiTexture::RenderTarget));
        if (!m_tempTex->create()) {
            resetTemp();
            return;
        }

        QRhiTextureRenderTargetDescription rtDesc(QRhiColorAttachment(m_tempTex.get()));
        m_tempRt.reset(m_rhi->newTextureRenderTarget(rtDesc));
        m_tempRp.reset(m_tempRt->newCompatibleRenderPassDescriptor());
        if (!m_tempRp) {
            resetTemp();
            return;
        }
        m_tempRt->setRenderPassDescriptor(m_tempRp.get());
        if (!m_tempRt->create()) {
            resetTemp();
            return;
        }

        m_cachedTex.reset(m_rhi->newTexture(QRhiTexture::RGBA8, size, 1, QRhiTexture::RenderTarget));
        if (!m_cachedTex->create()) {
            resetTemp();
            return;
        }

        QRhiTextureRenderTargetDescription cachedRtDesc(QRhiColorAttachment(m_cachedTex.get()));
        m_cachedRt.reset(m_rhi->newTextureRenderTarget(cachedRtDesc));
        m_cachedRp.reset(m_cachedRt->newCompatibleRenderPassDescriptor());
        if (!m_cachedRp) {
            resetTemp();
            return;
        }
        m_cachedRt->setRenderPassDescriptor(m_cachedRp.get());
        if (!m_cachedRt->create()) {
            resetTemp();
            return;
        }

        if (!m_uboH) {
            m_uboH.reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(TextBlurUniformBlock)));
            if (!m_uboH->create()) {
                m_uboH.reset();
                resetTemp();
                return;
            }
        }
        if (!m_uboV) {
            m_uboV.reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(TextBlurUniformBlock)));
            if (!m_uboV->create()) {
                m_uboV.reset();
                resetTemp();
                return;
            }
        }
        if (!m_uboBlit) {
            m_uboBlit.reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(TextBlurUniformBlock)));
            if (!m_uboBlit->create()) {
                m_uboBlit.reset();
                resetTemp();
                return;
            }
        }

        m_srbV.reset(m_rhi->newShaderResourceBindings());
        m_srbV->setBindings({
            QRhiShaderResourceBinding::uniformBuffer(
                0,
                QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage,
                m_uboV.get()
            ),
            QRhiShaderResourceBinding::sampledTexture(
                1,
                QRhiShaderResourceBinding::FragmentStage,
                m_tempTex.get(),
                m_sampler.get()
            ),
        });
        if (!m_srbV->create()) {
            resetTemp();
            return;
        }

        m_srbBlit.reset(m_rhi->newShaderResourceBindings());
        m_srbBlit->setBindings({
            QRhiShaderResourceBinding::uniformBuffer(
                0,
                QRhiShaderResourceBinding::VertexStage | QRhiShaderResourceBinding::FragmentStage,
                m_uboBlit.get()
            ),
            QRhiShaderResourceBinding::sampledTexture(
                1,
                QRhiShaderResourceBinding::FragmentStage,
                m_cachedTex.get(),
                m_sampler.get()
            ),
        });
        if (!m_srbBlit->create()) {
            resetTemp();
            return;
        }

        m_pipeH.reset(m_rhi->newGraphicsPipeline());
        m_pipeH->setShaderStages({
            {QRhiShaderStage::Vertex, m_vertShader},
            {QRhiShaderStage::Fragment, m_fragShader},
        });
        m_pipeH->setVertexInputLayout(QRhiVertexInputLayout());
        m_pipeH->setShaderResourceBindings(m_dummySrb.get());
        m_pipeH->setRenderPassDescriptor(m_tempRp.get());
        if (!m_pipeH->create()) {
            resetTemp();
            return;
        }
    }

    QPointer<QQuickWindow> m_window;
    QRhi *m_rhi = nullptr;
    std::unique_ptr<QRhiSampler> m_sampler;
    QShader m_vertShader;
    QShader m_fragShader;

    std::unique_ptr<QRhiBuffer> m_dummyUbo;
    std::unique_ptr<QRhiTexture> m_dummyTex;
    std::unique_ptr<QRhiShaderResourceBindings> m_dummySrb;

    std::unique_ptr<QRhiBuffer> m_uboH;
    std::unique_ptr<QRhiBuffer> m_uboV;
    std::unique_ptr<QRhiBuffer> m_uboBlit;
    std::unique_ptr<QRhiTexture> m_tempTex;
    std::unique_ptr<QRhiTextureRenderTarget> m_tempRt;
    std::unique_ptr<QRhiRenderPassDescriptor> m_tempRp;
    std::unique_ptr<QRhiTexture> m_cachedTex;
    std::unique_ptr<QRhiTextureRenderTarget> m_cachedRt;
    std::unique_ptr<QRhiRenderPassDescriptor> m_cachedRp;
    std::unique_ptr<QRhiShaderResourceBindings> m_srbH;
    std::unique_ptr<QRhiShaderResourceBindings> m_srbV;
    std::unique_ptr<QRhiShaderResourceBindings> m_srbBlit;
    std::unique_ptr<QRhiGraphicsPipeline> m_pipeH;
    std::unique_ptr<QRhiGraphicsPipeline> m_finalPipe;
    QVector<quint32> m_finalRpFormat;
    int m_finalSampleCount = 0;

    QRhiViewport m_finalViewport;
    QSize m_rtPixelSize;
    bool m_canRender = false;

    QPointer<QSGTextureProvider> m_connectedProvider;
    QMetaObject::Connection m_providerConn;
    std::shared_ptr<std::atomic<bool>> m_armed;
    QRhiTexture *m_srcRhiTex = nullptr;
    QRhiTexture *m_boundSrcTex = nullptr;

    std::shared_ptr<std::atomic<uint64_t>> m_srcGen = std::make_shared<std::atomic<uint64_t>>(1);
    uint64_t m_lastRenderedGen = 0;
    QSize m_tempSize;
    bool m_hasValidFrame = false;
    bool m_paramsDirty = true;
    double m_sigma = 0.0;
    double m_itemWidth = 1.0;
    double m_itemHeight = 1.0;
};

} // namespace

TextBlurRhiItem::TextBlurRhiItem(QQuickItem *parent)
    : QQuickItem(parent) {
    setFlag(ItemHasContents, true);
}

TextBlurRhiItem::~TextBlurRhiItem() {
    if (m_syncConn) {
        QObject::disconnect(m_syncConn);
    }
}

void TextBlurRhiItem::itemChange(ItemChange change, const ItemChangeData &value) {
    QQuickItem::itemChange(change, value);
    if (change == ItemSceneChange) {
        if (m_syncConn) {
            QObject::disconnect(m_syncConn);
        }
        if (value.window) {
            m_syncConn = QObject::connect(
                value.window,
                &QQuickWindow::afterAnimating,
                this,
                [this]() {
                    if (isVisible() && m_textureSource && m_textureSource->isVisible()) {
                        if (m_armed->exchange(false, std::memory_order_acq_rel)) {
                            update();
                        }
                    }
                },
                Qt::DirectConnection
            );
        }
    } else if (change == ItemVisibleHasChanged && value.boolValue) {
        m_armed->store(true, std::memory_order_release);
        update();
    }
}

QSGNode *TextBlurRhiItem::updatePaintNode(QSGNode *oldNode, UpdatePaintNodeData *) {
    if (!isVisible() || width() <= 0.0 || height() <= 0.0 || !m_textureSource || !window()) {
        delete oldNode;
        return nullptr;
    }
    auto *node = static_cast<TextBlurRenderNode *>(oldNode);
    if (!node) {
        node = new TextBlurRenderNode(m_armed);
    }
    node->sync(this);
    node->markDirty(QSGNode::DirtyForceUpdate);
    return node;
}

void TextBlurRhiItem::setTextureSource(QQuickItem *src) {
    if (m_textureSource == src) {
        return;
    }
    m_textureSource = src;
    m_armed->store(true, std::memory_order_release);
    emit textureSourceChanged();
    update();
}

void TextBlurRhiItem::setSigma(double v) {
    v = std::max(0.0, v);
    if (qFuzzyCompare(m_sigma, v)) {
        return;
    }
    m_sigma = v;
    m_armed->store(true, std::memory_order_release);
    emit paramsChanged();
    update();
}

extern void amuseic_lyrics_register_yourlyrics_types();
extern void amuseic_lyrics_register_youly_state_types();

extern "C" void amuseic_lyrics_register_rhi_qml_types() {
    qmlRegisterType<TextBlurRhiItem>("com.amuseic.lyrics.rhi", 1, 0, "TextBlurRhi");
    amuseic_lyrics_register_youly_state_types();
    amuseic_lyrics_register_yourlyrics_types();
}
