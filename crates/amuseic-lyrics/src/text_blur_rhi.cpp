#include "text_blur_rhi.h"

#include <QFile>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QSGTexture>
#include <QSGTextureProvider>
#include <rhi/qrhi.h>
#include <rhi/qshader.h>

#include <algorithm>
#include <cmath>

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
};

class TextBlurRhiRenderer : public QQuickRhiItemRenderer {
public:
    explicit TextBlurRhiRenderer(std::shared_ptr<std::atomic<bool>> armed)
        : m_armed(std::move(armed)) {}

    ~TextBlurRhiRenderer() override {
        releaseResources();
    }

    void initialize(QRhiCommandBuffer *) override {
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
            m_vertShader = loadLyricsQsbShader(QStringLiteral(":/amuseic_lyrics/shaders/text_blur_rhi.vert.qsb"));
            m_fragShader = loadLyricsQsbShader(QStringLiteral(":/amuseic_lyrics/shaders/text_blur_rhi.frag.qsb"));
        }
        ensurePipelines();
    }

    void synchronize(QQuickRhiItem *item) override {
        auto *blurItem = qobject_cast<TextBlurRhiItem *>(item);
        if (!blurItem) {
            return;
        }

        const double nextSigma = std::max(0.0, blurItem->sigma());
        const double nextWidth = std::max(1.0, blurItem->width());
        if (!qFuzzyCompare(m_sigma, nextSigma) || !qFuzzyCompare(m_itemWidth, nextWidth)) {
            m_sigma = nextSigma;
            m_itemWidth = nextWidth;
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

    void render(QRhiCommandBuffer *cb) override {
        QRhiRenderTarget *outRt = renderTarget();
        if (!m_rhi || !outRt) {
            return;
        }
        if (!m_finalPipe || m_finalRp != outRt->renderPassDescriptor()) {
            ensurePipelines();
        }
        if (!m_finalPipe) {
            return;
        }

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
            m_srbH.reset();
            if (!m_hasValidFrame) {
                cb->beginPass(outRt, Qt::transparent, {1.0f, 0});
                cb->endPass();
            }
            return;
        }

        const float dpr = static_cast<float>(outSize.width()) / static_cast<float>(std::max(1.0, m_itemWidth));
        const float physSigma = static_cast<float>(m_sigma) * std::max(1.0f, dpr);

        const bool tempResized = (m_tempSize != outSize || !m_tempTex || !m_tempRt || !m_pipeH);
        ensureTempTarget(outSize);
        if (!m_tempRt || !m_pipeH) {
            if (!m_hasValidFrame) {
                cb->beginPass(outRt, Qt::transparent, {1.0f, 0});
                cb->endPass();
            }
            return;
        }

        m_srcRhiTex = srcRhiTex;
        const uint64_t curGen = m_srcGen->load(std::memory_order_relaxed);
        if (m_hasValidFrame
            && !tempResized
            && !m_paramsDirty
            && m_boundSrcTex == m_srcRhiTex
            && curGen == m_lastRenderedGen) {
            return;
        }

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
            m_srbH->create();
            m_boundSrcTex = m_srcRhiTex;
        }

        const float flipY = m_rhi->isYUpInNDC() ? 1.0f : -1.0f;
        const float flipUvY = m_rhi->isYUpInFramebuffer() ? 0.0f : 1.0f;
        const int radius = (physSigma > 0.05f)
            ? std::clamp(static_cast<int>(std::ceil(physSigma * 3.0f)), 1, 64)
            : 0;

        QRhiResourceUpdateBatch *u = m_rhi->nextResourceUpdateBatch();

        TextBlurUniformBlock uboH = {};
        uboH.uTexel[0] = 1.0f / static_cast<float>(std::max(1, srcTexSize.width()));
        uboH.uTexel[1] = 1.0f / static_cast<float>(std::max(1, srcTexSize.height()));
        uboH.uDir[0] = 1.0f;
        uboH.uDir[1] = 0.0f;
        uboH.uSigma = physSigma;
        uboH.uRadius = radius;
        uboH.uFlipY = flipY;
        uboH.uFlipUvY = 1.0f;
        u->updateDynamicBuffer(m_uboH.get(), 0, sizeof(uboH), &uboH);

        TextBlurUniformBlock uboV = uboH;
        uboV.uTexel[0] = 1.0f / static_cast<float>(std::max(1, outSize.width()));
        uboV.uTexel[1] = 1.0f / static_cast<float>(std::max(1, outSize.height()));
        uboV.uDir[0] = 0.0f;
        uboV.uDir[1] = 1.0f;
        uboV.uFlipUvY = flipUvY;
        u->updateDynamicBuffer(m_uboV.get(), 0, sizeof(uboV), &uboV);

        cb->resourceUpdate(u);

        // Pass 1: Horizontal blur -> m_tempRt
        cb->beginPass(m_tempRt.get(), Qt::transparent, {1.0f, 0});
        cb->setGraphicsPipeline(m_pipeH.get());
        cb->setViewport(QRhiViewport(0, 0, outSize.width(), outSize.height()));
        cb->setShaderResources(m_srbH.get());
        cb->draw(3);
        cb->endPass();

        // Pass 2: Vertical blur -> outRt
        cb->beginPass(outRt, Qt::transparent, {1.0f, 0});
        cb->setGraphicsPipeline(m_finalPipe.get());
        cb->setViewport(QRhiViewport(0, 0, outSize.width(), outSize.height()));
        cb->setShaderResources(m_srbV.get());
        cb->draw(3);
        cb->endPass();

        m_hasValidFrame = true;
        m_paramsDirty = false;
        m_lastRenderedGen = curGen;
    }

private:
    void releaseResources() {
        if (m_providerConn) {
            QObject::disconnect(m_providerConn);
        }
        m_connectedProvider = nullptr;
        m_boundSrcTex = nullptr;
        m_srcRhiTex = nullptr;
        m_srbH.reset();
        m_srbV.reset();
        m_uboH.reset();
        m_uboV.reset();
        m_pipeH.reset();
        m_finalPipe.reset();
        m_finalRp = nullptr;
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
    }

    void ensurePipelines() {
        if (!m_rhi || !m_vertShader.isValid() || !m_fragShader.isValid()) {
            return;
        }
        QRhiRenderTarget *outRt = renderTarget();
        if (!outRt) {
            return;
        }

        if (!m_dummyUbo) {
            m_dummyUbo.reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(TextBlurUniformBlock)));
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

        if (!m_finalPipe || m_finalRp != outRt->renderPassDescriptor()) {
            m_finalRp = outRt->renderPassDescriptor();
            m_finalPipe.reset(m_rhi->newGraphicsPipeline());
            m_finalPipe->setShaderStages({
                {QRhiShaderStage::Vertex, m_vertShader},
                {QRhiShaderStage::Fragment, m_fragShader},
            });
            m_finalPipe->setVertexInputLayout(QRhiVertexInputLayout());
            m_finalPipe->setShaderResourceBindings(m_dummySrb.get());
            m_finalPipe->setRenderPassDescriptor(m_finalRp);
            m_finalPipe->create();
        }
    }

    void ensureTempTarget(const QSize &size) {
        if (!m_rhi || size.isEmpty()) {
            return;
        }
        if (m_tempSize == size && m_tempTex && m_tempRt && m_pipeH) {
            return;
        }
        m_tempSize = size;
        m_pipeH.reset();
        m_srbV.reset();
        m_srbH.reset();
        m_boundSrcTex = nullptr;
        m_tempRt.reset();
        m_tempRp.reset();
        m_tempTex.reset();

        m_tempTex.reset(m_rhi->newTexture(QRhiTexture::RGBA8, size, 1, QRhiTexture::RenderTarget));
        m_tempTex->create();

        QRhiTextureRenderTargetDescription rtDesc(QRhiColorAttachment(m_tempTex.get()));
        m_tempRt.reset(m_rhi->newTextureRenderTarget(rtDesc));
        m_tempRp.reset(m_tempRt->newCompatibleRenderPassDescriptor());
        m_tempRt->setRenderPassDescriptor(m_tempRp.get());
        m_tempRt->create();

        if (!m_uboH) {
            m_uboH.reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(TextBlurUniformBlock)));
            m_uboH->create();
        }
        if (!m_uboV) {
            m_uboV.reset(m_rhi->newBuffer(QRhiBuffer::Dynamic, QRhiBuffer::UniformBuffer, sizeof(TextBlurUniformBlock)));
            m_uboV->create();
        }

        m_srbH.reset();
        m_boundSrcTex = nullptr;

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
        m_srbV->create();

        if (!m_pipeH) {
            m_pipeH.reset(m_rhi->newGraphicsPipeline());
            m_pipeH->setShaderStages({
                {QRhiShaderStage::Vertex, m_vertShader},
                {QRhiShaderStage::Fragment, m_fragShader},
            });
            m_pipeH->setVertexInputLayout(QRhiVertexInputLayout());
            m_pipeH->setShaderResourceBindings(m_dummySrb.get());
            m_pipeH->setRenderPassDescriptor(m_tempRp.get());
            m_pipeH->create();
        }
    }

    QRhi *m_rhi = nullptr;
    std::unique_ptr<QRhiSampler> m_sampler;
    QShader m_vertShader;
    QShader m_fragShader;

    std::unique_ptr<QRhiBuffer> m_dummyUbo;
    std::unique_ptr<QRhiTexture> m_dummyTex;
    std::unique_ptr<QRhiShaderResourceBindings> m_dummySrb;

    std::unique_ptr<QRhiBuffer> m_uboH;
    std::unique_ptr<QRhiBuffer> m_uboV;
    std::unique_ptr<QRhiTexture> m_tempTex;
    std::unique_ptr<QRhiTextureRenderTarget> m_tempRt;
    std::unique_ptr<QRhiRenderPassDescriptor> m_tempRp;
    std::unique_ptr<QRhiShaderResourceBindings> m_srbH;
    std::unique_ptr<QRhiShaderResourceBindings> m_srbV;
    std::unique_ptr<QRhiGraphicsPipeline> m_pipeH;
    std::unique_ptr<QRhiGraphicsPipeline> m_finalPipe;
    QRhiRenderPassDescriptor *m_finalRp = nullptr;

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
};

} // namespace

TextBlurRhiItem::TextBlurRhiItem(QQuickItem *parent)
    : QQuickRhiItem(parent) {
    setFlag(ItemHasContents, true);
    setAlphaBlending(true);
}

TextBlurRhiItem::~TextBlurRhiItem() {
    if (m_syncConn) {
        QObject::disconnect(m_syncConn);
    }
}

void TextBlurRhiItem::itemChange(ItemChange change, const ItemChangeData &value) {
    QQuickRhiItem::itemChange(change, value);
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

QQuickRhiItemRenderer *TextBlurRhiItem::createRenderer() {
    return new TextBlurRhiRenderer(m_armed);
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

extern "C" void amuseic_lyrics_register_rhi_qml_types() {
    qmlRegisterType<TextBlurRhiItem>("com.amuseic.lyrics.rhi", 1, 0, "TextBlurRhi");
    amuseic_lyrics_register_yourlyrics_types();
}
