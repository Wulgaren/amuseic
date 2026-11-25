#version 440


layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float uSigma;
    vec2 uTexSize;
};

layout(binding = 1) uniform sampler2D source;

void main() {
    if (uSigma <= 0.05) {
        fragColor = texture(source, qt_TexCoord0) * qt_Opacity;
        return;
    }

    float stepPx = max(0.35, (uSigma * 3.0) / 6.0);
    vec2 stepUv = stepPx / max(uTexSize, vec2(1.0));
    float invTwoSigmaSq = 1.0 / (2.0 * uSigma * uSigma);

    vec4 sum = vec4(0.0);
    float wSum = 0.0;

    for (int dy = -6; dy <= 6; ++dy) {
        for (int dx = -6; dx <= 6; ++dx) {
            float d2 = float(dx * dx + dy * dy) * (stepPx * stepPx);
            float w = exp(-d2 * invTwoSigmaSq);
            vec2 uv = qt_TexCoord0 + vec2(float(dx), float(dy)) * stepUv;
            if (uv.x >= 0.0 && uv.x <= 1.0 && uv.y >= 0.0 && uv.y <= 1.0) {
                sum += texture(source, uv) * w;
                wSum += w;
            }
        }
    }

    fragColor = (sum / max(wSum, 1e-5)) * qt_Opacity;
}
