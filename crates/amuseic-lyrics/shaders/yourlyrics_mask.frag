#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float uFillPx;
    float uItemWidth;
    float uFadeWidth;
    float uBrightAlpha;
    float uDarkAlpha;
    float uRtl;
};

layout(binding = 1) uniform sampler2D source;

void main() {
    vec4 tex = texture(source, qt_TexCoord0);
    if (tex.a <= 0.0001) {
        fragColor = vec4(0.0);
        return;
    }

    float px = (uRtl > 0.5)
        ? ((1.0 - qt_TexCoord0.x) * uItemWidth)
        : (qt_TexCoord0.x * uItemWidth);

    float midAlpha = uBrightAlpha * 0.44 + uDarkAlpha * 0.56;
    float fadeW = max(uFadeWidth, 0.0001);
    float halfFade = fadeW * 0.5;
    float localX = px - uFillPx;

    float maskAlpha;
    if (localX <= 0.0) {
        maskAlpha = uBrightAlpha;
    } else if (localX < halfFade) {
        maskAlpha = mix(uBrightAlpha, midAlpha, localX / halfFade);
    } else if (localX < fadeW) {
        maskAlpha = mix(midAlpha, uDarkAlpha, (localX - halfFade) / halfFade);
    } else {
        maskAlpha = uDarkAlpha;
    }

    fragColor = tex * (maskAlpha * qt_Opacity);
}
