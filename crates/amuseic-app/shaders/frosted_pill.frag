#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 uSize;
    vec2 uCenter;
    vec4 uPageBg;
    float uRadius;
    float uSaturation;
};

layout(binding = 1) uniform sampler2D source;

void main() {
    const float invTwoSigmaSq = 1.0 / (2.0 * 0.42 * 0.42);
    vec3 rgbSum = vec3(0.0);
    float weightSum = 0.0;

    for (int y = 0; y < 4; ++y) {
        float v = (float(y) + 0.5) * 0.25;
        for (int x = 0; x < 4; ++x) {
            float u = (float(x) + 0.5) * 0.25;
            vec2 uv = vec2(u, v);
            vec2 d = uv - uCenter;
            float w = exp(-dot(d, d) * invTwoSigmaSq);
            vec4 s = texture(source, uv);
            vec3 composited = s.rgb + uPageBg.rgb * (1.0 - s.a);
            rgbSum += composited * w;
            weightSum += w;
        }
    }

    vec3 rgb = (weightSum > 1e-5) ? (rgbSum / weightSum) : uPageBg.rgb;
    float luma = dot(rgb, vec3(0.2126, 0.7152, 0.0722));
    rgb = clamp(mix(vec3(luma), rgb, uSaturation), 0.0, 1.0);

    vec2 halfSize = max(uSize * 0.5, vec2(0.5));
    float r = clamp(uRadius, 0.0, min(halfSize.x, halfSize.y));
    vec2 p = abs(qt_TexCoord0 * uSize - halfSize) - (halfSize - vec2(r));
    float dist = length(max(p, vec2(0.0))) + min(max(p.x, p.y), 0.0) - r;
    float alpha = 1.0 - smoothstep(-0.75, 0.75, dist);

    fragColor = vec4(rgb, 1.0) * (alpha * qt_Opacity);
}
