#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 uTexelStep;
    float uSigma;
    float uSaturation;
};

layout(binding = 1) uniform sampler2D source;

void main() {
    float sigma = max(uSigma, 0.25);
    float invTwoSigmaSq = 0.5 / (sigma * sigma);

    vec4 sum = texture(source, qt_TexCoord0);
    float total = 1.0;

    // 1D separable Gaussian blur with hardware bilinear paired taps (radius 18 -> 19 fetches)
    for (int i = 1; i <= 18; i += 2) {
        float fi = float(i);
        float w1 = exp(-fi * fi * invTwoSigmaSq);
        float fi2 = fi + 1.0;
        float w2 = exp(-fi2 * fi2 * invTwoSigmaSq);
        float w = w1 + w2;
        float offset = fi + (w2 / max(w, 1e-6));

        vec2 delta = uTexelStep * offset;
        vec2 uvA = clamp(qt_TexCoord0 + delta, vec2(0.0), vec2(1.0));
        vec2 uvB = clamp(qt_TexCoord0 - delta, vec2(0.0), vec2(1.0));
        sum += (texture(source, uvA) + texture(source, uvB)) * w;
        total += 2.0 * w;
    }

    vec4 col = sum / total;

    if (abs(uSaturation - 1.0) > 0.001 && col.a > 1e-4) {
        vec3 rgb = col.rgb / col.a;
        float luma = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
        rgb = clamp(mix(vec3(luma), rgb, uSaturation), 0.0, 1.0);
        col.rgb = rgb * col.a;
    }

    fragColor = col * qt_Opacity;
}
