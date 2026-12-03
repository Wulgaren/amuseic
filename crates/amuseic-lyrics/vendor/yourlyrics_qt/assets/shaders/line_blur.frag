#version 440
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float sigma;
    int radius;
    vec2 direction;
    vec2 texel;
};
layout(binding = 1) uniform sampler2D sourceTexture;

void main() {
    if (sigma <= 0.05 || radius <= 0) {
        fragColor = texture(sourceTexture, qt_TexCoord0) * qt_Opacity;
        return;
    }

    float sigma2 = sigma * sigma;
    vec4 sum = texture(sourceTexture, qt_TexCoord0);
    float total = 1.0;

    for (int i = 1; i <= radius; i += 2) {
        float fi = float(i);
        float w1 = exp(-0.5 * fi * fi / sigma2);
        float w = w1;
        float offset = fi;
        if (i < radius) {
            float fi2 = fi + 1.0;
            float w2 = exp(-0.5 * fi2 * fi2 / sigma2);
            w += w2;
            offset += w2 / w;
        }
        vec2 delta = direction * texel * offset;
        vec2 uvA = qt_TexCoord0 + delta;
        vec2 uvB = qt_TexCoord0 - delta;
        vec4 s = vec4(0.0);
        if (all(greaterThanEqual(uvA, vec2(0.0))) && all(lessThanEqual(uvA, vec2(1.0))))
            s += texture(sourceTexture, uvA);
        if (all(greaterThanEqual(uvB, vec2(0.0))) && all(lessThanEqual(uvB, vec2(1.0))))
            s += texture(sourceTexture, uvB);
        sum += s * w;
        total += 2.0 * w;
    }

    fragColor = (sum / total) * qt_Opacity;
}
