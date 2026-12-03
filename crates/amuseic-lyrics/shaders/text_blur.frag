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

    vec2 texPx = vec2(textureSize(source, 0));
    float dprScale = max(1.0, texPx.x / max(uTexSize.x, 1.0));
    float stepPx = max(0.35, (uSigma * 3.0) / 6.0);
    float stepPhys = stepPx * dprScale;
    float lod = max(0.0, log2(max(1.0, stepPhys)));
    vec2 stepUv = stepPx / max(uTexSize, vec2(1.0));
    float s2 = (stepPx * stepPx) / (2.0 * uSigma * uSigma);

    float w1 = exp(-1.0 * s2);
    float w2 = exp(-4.0 * s2);
    float w12 = w1 + w2;
    float o12 = 1.0 + w2 / max(w12, 1e-6);

    float w3 = exp(-9.0 * s2);
    float w4 = exp(-16.0 * s2);
    float w34 = w3 + w4;
    float o34 = 3.0 + w4 / max(w34, 1e-6);

    float w5 = exp(-25.0 * s2);
    float w6 = exp(-36.0 * s2);
    float w56 = w5 + w6;
    float o56 = 5.0 + w6 / max(w56, 1e-6);

    float offs[7] = float[7](-o56, -o34, -o12, 0.0, o12, o34, o56);
    float wts[7]  = float[7]( w56,  w34,  w12, 1.0, w12, w34, w56);

    vec4 sum = vec4(0.0);
    float wSum = 0.0;

    for (int iy = 0; iy < 7; ++iy) {
        float uy = qt_TexCoord0.y + offs[iy] * stepUv.y;
        if (uy < 0.0 || uy > 1.0) continue;
        float wy = wts[iy];
        for (int ix = 0; ix < 7; ++ix) {
            float ux = qt_TexCoord0.x + offs[ix] * stepUv.x;
            if (ux < 0.0 || ux > 1.0) continue;
            float w = wy * wts[ix];
            sum += textureLod(source, vec2(ux, uy), lod) * w;
            wSum += w;
        }
    }

    fragColor = (sum / max(wSum, 1e-5)) * qt_Opacity;
}
