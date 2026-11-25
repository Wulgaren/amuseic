#version 440


layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float uMaskPosX;
    float uItemWidth;
    float uFadeWidth;
    float uDimAlpha;
    float uRtl;
    float uState;
};

layout(binding = 1) uniform sampler2D source;

void main() {
    vec4 tex = texture(source, qt_TexCoord0);
    if (tex.a <= 0.0001) {
        fragColor = vec4(0.0);
        return;
    }

    float maskAlpha = 1.0;
    if (uState < 0.5) {
        maskAlpha = uDimAlpha;
    } else if (uState > 1.5) {
        maskAlpha = 1.0;
    } else {
        float totalW = 2.0 * uItemWidth + uFadeWidth;
        float px = qt_TexCoord0.x * uItemWidth;
        float gPos = px - uMaskPosX;
        float gNorm = clamp(gPos / max(totalW, 1.0), 0.0, 1.0);

        float halfFade = (uFadeWidth / max(totalW, 1.0)) * 0.5;
        float leftStop = 0.5 - halfFade;
        float rightStop = 0.5 + halfFade;

        float t;
        if (uRtl > 0.5) {
            float invNorm = 1.0 - gNorm;
            t = clamp((invNorm - leftStop) / max(rightStop - leftStop, 1e-5), 0.0, 1.0);
        } else {
            t = clamp((gNorm - leftStop) / max(rightStop - leftStop, 1e-5), 0.0, 1.0);
        }
        maskAlpha = mix(1.0, uDimAlpha, t);
    }

    fragColor = tex * (maskAlpha * qt_Opacity);
}
